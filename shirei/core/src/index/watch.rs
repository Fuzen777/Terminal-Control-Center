//! Watching roots for changes: one recursive watcher per enabled root, and one on the app's folder of configs. Events
//! under an excluded folder are dropped at once; the rest are kept only when they touch a root's config or a file a
//! provider reads, then wait until the root has been quiet for a moment, so a burst (a checkout, a build) is one rescan.

use std::collections::HashMap;
use std::path::{Component, Path};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use notify::event::ModifyKind;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use super::walk::is_excluded;
use crate::config::is_root_config_file;
use crate::providers;
use crate::roots::{Root, RootId};

/// How long a root stays quiet before its changes are acted on.
pub const QUIET_TIME: Duration = Duration::from_millis(500);

/// What changed under a root.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Change {
    /// Its config file.
    pub config: bool,
    /// A file a provider reads, or a folder that may hold some.
    pub files: bool,
}

impl Change {
    pub fn any(self) -> bool {
        self.config || self.files
    }

    fn merge(&mut self, other: Change) {
        self.config |= other.config;
        self.files |= other.files;
    }
}

/// A root that changed, sent to the debouncer.
pub type Notice = (RootId, Change);

/// What an event of `kind` on `path` changes under the root at `root_path`.
pub fn classify(root_path: &Path, path: &Path, kind: &EventKind) -> Change {
    let Ok(relative) = path.strip_prefix(root_path) else {
        return Change::default();
    };
    let names: Vec<String> = relative
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    if names.iter().any(|name| is_excluded(name)) {
        return Change::default();
    }
    let Some(file_name) = names.last() else {
        return Change::default();
    };
    if names.len() == 1 && is_root_config_file(file_name) {
        return Change {
            config: true,
            files: false,
        };
    }
    let claimed = providers::ALL
        .iter()
        .any(|provider| provider.claims(file_name));
    // A folder made, moved or deleted may hold scripts, and no event comes for each of them.
    let folder_changed = !file_name.contains('.')
        && matches!(
            kind,
            EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_))
        );
    Change {
        config: false,
        files: claimed || folder_changed,
    }
}

/// Starts the thread that collects notices and calls `on_change` once per root when every root has been quiet for
/// `quiet`. It ends when every sender is dropped.
pub fn debouncer(
    quiet: Duration,
    on_change: impl Fn(RootId, Change) + Send + 'static,
) -> Sender<Notice> {
    let (sender, receiver) = mpsc::channel::<Notice>();
    thread::spawn(move || {
        while let Ok((root, change)) = receiver.recv() {
            let mut pending: HashMap<RootId, Change> = HashMap::from([(root, change)]);
            let ended = loop {
                match receiver.recv_timeout(quiet) {
                    Ok((root, change)) => pending.entry(root).or_default().merge(change),
                    Err(RecvTimeoutError::Timeout) => break false,
                    Err(RecvTimeoutError::Disconnected) => break true,
                }
            };
            for (root, change) in pending {
                on_change(root, change);
            }
            if ended {
                return;
            }
        }
    });
    sender
}

/// A running watcher; dropping it stops it.
pub struct FolderWatcher {
    _watcher: RecommendedWatcher,
}

/// Watches `root`'s folder and everything under it, sending a notice for each event that matters.
pub fn watch_root(root: &Root, notices: Sender<Notice>) -> notify::Result<FolderWatcher> {
    let root_id = root.id.clone();
    let root_path = root.path.clone();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        // An error (the watch's buffer overflowed) may have lost events: rescan to be sure.
        let change = match event {
            Ok(event) => event
                .paths
                .iter()
                .fold(Change::default(), |mut change, path| {
                    change.merge(classify(&root_path, path, &event.kind));
                    change
                }),
            Err(_) => Change {
                config: true,
                files: true,
            },
        };
        if change.any() {
            let _ = notices.send((root_id.clone(), change));
        }
    })?;
    watcher.watch(&root.path, RecursiveMode::Recursive)?;
    Ok(FolderWatcher { _watcher: watcher })
}

/// Watches the app's folder of configs (`<root id>.toml`), sending a config notice for the root a file belongs to.
pub fn watch_app_configs(folder: &Path, notices: Sender<Notice>) -> notify::Result<FolderWatcher> {
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        let Ok(event) = event else { return };
        for path in &event.paths {
            let is_toml = path
                .extension()
                .is_some_and(|extension| extension == "toml");
            let Some(stem) = path.file_stem().filter(|_| is_toml) else {
                continue;
            };
            let change = Change {
                config: true,
                files: false,
            };
            let _ = notices.send((RootId(stem.to_string_lossy().into_owned()), change));
        }
    })?;
    watcher.watch(folder, RecursiveMode::NonRecursive)?;
    Ok(FolderWatcher { _watcher: watcher })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use notify::event::{CreateKind, DataChange, RemoveKind};

    use super::*;
    use crate::roots::ConfigLocation;

    /// The longest a test waits for a watcher.
    const TIME_LIMIT: Duration = Duration::from_secs(10);

    fn modified() -> EventKind {
        EventKind::Modify(ModifyKind::Data(DataChange::Any))
    }

    #[test]
    fn drops_what_happens_under_an_excluded_folder() {
        let root = PathBuf::from(r"C:\Coding");
        assert!(
            !classify(
                &root,
                &root.join(r"Apps\A\target\debug\build.cmd"),
                &modified()
            )
            .any()
        );
        assert!(
            !classify(
                &root,
                &root.join(r"Apps\A\node_modules\x\package.json"),
                &modified()
            )
            .any()
        );
        assert!(
            !classify(
                &root,
                &root.join(r"Apps\A\target"),
                &EventKind::Remove(RemoveKind::Folder)
            )
            .any()
        );
    }

    #[test]
    fn keeps_the_config_scripts_and_folders() {
        let root = PathBuf::from(r"C:\Coding");
        assert_eq!(
            classify(&root, &root.join(".shirei.toml"), &modified()),
            Change {
                config: true,
                files: false
            }
        );
        assert_eq!(
            classify(&root, &root.join(".tcc.toml"), &modified()),
            Change {
                config: true,
                files: false
            }
        );
        assert!(!classify(&root, &root.join(r"Apps\.shirei.toml"), &modified()).any());
        assert!(!classify(&root, &root.join(r"Apps\.tcc.toml"), &modified()).any());
        assert!(!classify(&root, &root.join(".shirei.toml.tmp"), &modified()).any());
        assert!(!classify(&root, &root.join(".tcc.toml.tmp"), &modified()).any());
        assert!(
            classify(
                &root,
                &root.join(r"Apps\A\New.cmd"),
                &EventKind::Create(CreateKind::File)
            )
            .files
        );
        assert!(!classify(&root, &root.join(r"Apps\A\notes.md"), &modified()).any());
        assert!(
            classify(
                &root,
                &root.join(r"Apps\Old"),
                &EventKind::Remove(RemoveKind::Any)
            )
            .files
        );
        assert!(!classify(&root, &root.join(r"Apps\Old"), &modified()).any());
    }

    #[test]
    fn a_burst_is_one_notice_per_root() {
        let (sender, receiver) = mpsc::channel();
        let notices = debouncer(Duration::from_millis(50), move |root, change| {
            let _ = sender.send((root, change));
        });
        let root = RootId("0123abcd".into());
        notices
            .send((
                root.clone(),
                Change {
                    config: false,
                    files: true,
                },
            ))
            .unwrap();
        notices
            .send((
                root.clone(),
                Change {
                    config: true,
                    files: false,
                },
            ))
            .unwrap();
        let (got, change) = receiver.recv_timeout(TIME_LIMIT).unwrap();
        assert_eq!(got, root);
        assert_eq!(
            change,
            Change {
                config: true,
                files: true
            }
        );
        assert!(receiver.recv_timeout(Duration::from_millis(200)).is_err());
    }

    #[test]
    fn a_new_script_and_a_config_edit_are_seen() {
        let folder = tempfile::tempdir().unwrap();
        let root = Root {
            id: RootId("0123abcd".into()),
            path: folder.path().canonicalize().unwrap(),
            name: "Coding".into(),
            enabled: true,
            project_depth: 2,
            config_location: ConfigLocation::InRoot,
        };
        fs::create_dir_all(root.path.join("target")).unwrap();
        let (sender, receiver) = mpsc::channel();
        let notices = debouncer(Duration::from_millis(100), move |root, change| {
            let _ = sender.send((root, change));
        });
        let _watcher = watch_root(&root, notices).unwrap();

        fs::write(root.path.join("target").join("Ignored.cmd"), "rem x").unwrap();
        assert!(
            receiver.recv_timeout(Duration::from_millis(500)).is_err(),
            "nothing for a build folder"
        );
        fs::write(root.path.join("New.cmd"), "rem x").unwrap();
        let (_, change) = receiver
            .recv_timeout(TIME_LIMIT)
            .expect("a notice for the script");
        assert!(change.files);
        fs::write(root.path.join(".shirei.toml"), "ignore = []\n").unwrap();
        let (_, change) = receiver
            .recv_timeout(TIME_LIMIT)
            .expect("a notice for the config");
        assert!(change.config);
    }
}
