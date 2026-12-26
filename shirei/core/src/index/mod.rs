//! The index: every entry of every enabled root, found by a walk, read through the cache, and placed in its project.

pub mod cache;
pub mod configure;
pub mod names;
pub mod walk;
pub mod watch;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::{ArgumentPreset, EntrySettings, RootConfig, RunMode};
use crate::database::{Database, DatabaseError};
use crate::history::PastRun;
use crate::icons::{FolderIcon, IconCache, ResolvedIcon, resolve_root_folder_icons};
use crate::providers::{self, FoundEntry, ParsedFile, Provider, ProviderId};
use crate::registry::RegistryStatus;
use crate::roots::{Root, RootId};
use crate::settings::Sources;
use crate::sync::lock;
use crate::text::decode;
use cache::IndexCache;
pub use configure::OrphanedEntry;
use walk::FoundFile;

/// An entry's identity: its root, its path in the root, and the task inside a manifest. In `.shirei.toml` it is written
/// `path#task`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EntryKey {
    pub root: RootId,
    /// Relative to the root, with forward slashes.
    pub path: String,
    pub task: Option<String>,
}

/// A script or task the list shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Entry {
    pub key: EntryKey,
    pub provider: ProviderId,
    /// The file's name without its extension, or the task's name.
    pub name: String,
    /// The root's first `project_depth` folders on the way to the file.
    pub project: Vec<String>,
    /// The folders between the project and the file worth showing (`index::names`).
    pub subfolders: Vec<String>,
    /// The description's first sentence.
    pub summary: String,
    pub description: String,
    pub mode: RunMode,
    /// Whether Run asks to be pressed again: its config's `confirm`, or `configure::confirm_by_default`.
    pub confirm: bool,
    /// Whether this entry runs indefinitely (closes without tab confirmation): its config's `ongoing`, history
    /// learning, or `configure::ongoing_by_default`.
    pub ongoing: bool,
    pub favorite: bool,
    pub hidden: bool,
    pub presets: Vec<ArgumentPreset>,
    /// Its settings as its root's config writes them, for the details panel's fields.
    pub settings: EntrySettings,
    /// Explicit per-entry custom icon override from `.shirei.toml`.
    pub custom_icon: Option<ResolvedIcon>,
    /// Automatic action icon matched from the entry's name, path, or command text.
    pub smart_icon: Option<ResolvedIcon>,
    /// What a custom command runs, and where; none for a file's entry.
    pub command: Option<CustomCommand>,
    /// What `confirm` is when the config doesn't say: a setting equal to it is removed from the file.
    #[serde(skip)]
    #[ts(skip)]
    pub confirm_by_default: bool,
    /// What `ongoing` is when the config doesn't say: a setting equal to it is removed from the file.
    #[serde(skip)]
    #[ts(skip)]
    pub ongoing_by_default: bool,
    /// What `mode` is when the config doesn't say: its type's (`Provider::default_mode`).
    #[serde(skip)]
    #[ts(skip)]
    pub mode_by_default: RunMode,
    /// A registry file's status, read when the list is (`RegistryFiles::annotate`); none for other types, or a file
    /// that can't be read.
    pub registry_status: Option<RegistryStatus>,
    /// Its latest run, from the history (`History::annotate`).
    pub last_run: Option<PastRun>,
    pub run_count: u32,
}

/// A custom command's settings, as its root's config writes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CustomCommand {
    pub run: String,
    /// Relative to the root, or absolute; empty is the root.
    pub folder: String,
}

/// The whole index, as the UI reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct IndexSnapshot {
    pub entries: Vec<Entry>,
    /// The roots being scanned now.
    pub scanning: Vec<RootId>,
    /// Resolved icons for roots, categories, and projects (custom, `desktop.ini`, project files, smart keywords).
    pub folder_icons: Vec<FolderIcon>,
}

/// What a scan of a root did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanReport {
    pub files: usize,
    /// Files read and parsed: new or changed since the last scan.
    pub parsed: usize,
    pub entries: usize,
    pub duration: Duration,
}

/// Told when the index changes: a scan starts or ends, or a root leaves it.
pub trait IndexListener: Send + Sync {
    fn changed(&self);
}

/// What a root's last scan found, before its config was applied, and what it was scanned with.
struct Scanned {
    entries: Vec<Entry>,
    ignore: Vec<String>,
    sources: Sources,
}

pub struct Index {
    cache: IndexCache,
    icon_cache: Arc<IconCache>,
    /// Each root's entries as the list shows them.
    entries: Mutex<HashMap<RootId, Vec<Entry>>>,
    /// Each root's resolved folder/project icons.
    folder_icons: Mutex<HashMap<RootId, Vec<FolderIcon>>>,
    scanned: Mutex<HashMap<RootId, Scanned>>,
    scanning: Mutex<HashSet<RootId>>,
    /// One scan at a time, so two scans of a root never write its cache at once.
    scan_lock: Mutex<()>,
    listener: Arc<dyn IndexListener>,
}

impl Index {
    pub fn new(
        database: Arc<Database>,
        icon_cache: Arc<IconCache>,
        listener: Arc<dyn IndexListener>,
    ) -> Self {
        Self {
            cache: IndexCache::new(database),
            icon_cache,
            entries: Mutex::new(HashMap::new()),
            folder_icons: Mutex::new(HashMap::new()),
            scanned: Mutex::new(HashMap::new()),
            scanning: Mutex::new(HashSet::new()),
            scan_lock: Mutex::new(()),
            listener,
        }
    }

    pub fn snapshot(&self) -> IndexSnapshot {
        let entries = lock(&self.entries).values().flatten().cloned().collect();
        let folder_icons = lock(&self.folder_icons)
            .values()
            .flatten()
            .cloned()
            .collect();
        let mut scanning: Vec<RootId> = lock(&self.scanning).iter().cloned().collect();
        scanning.sort();
        IndexSnapshot {
            entries,
            scanning,
            folder_icons,
        }
    }

    /// The entry `key` names, if the index holds it.
    pub fn entry(&self, key: &EntryKey) -> Option<Entry> {
        lock(&self.entries)
            .get(&key.root)?
            .iter()
            .find(|entry| entry.key == *key)
            .cloned()
    }

    /// Finds the root's entries again, reading only the files that changed, and replaces the ones held, with `config`
    /// applied. A root whose folder is missing (a drive not plugged in) has no entries, and its cache is kept for when it
    /// comes back.
    pub fn rescan(
        &self,
        root: &Root,
        sources: &Sources,
        config: &RootConfig,
    ) -> Result<ScanReport, DatabaseError> {
        let _one_at_a_time = lock(&self.scan_lock);
        let started = Instant::now();
        lock(&self.scanning).insert(root.id.clone());
        self.listener.changed();
        let sources = sources.with_overrides(&config.types);
        let result = self.scan(root, &sources, &config.ignore);
        lock(&self.scanning).remove(&root.id);
        let (found, files, parsed) = match result {
            Ok(scanned) => scanned,
            Err(error) => {
                self.listener.changed();
                return Err(error);
            }
        };
        let entries = configure::configure(root, &found, config, &sources);
        let folder_icons = resolve_root_folder_icons(root, &entries, config, &self.icon_cache);
        let report = ScanReport {
            files,
            parsed,
            entries: entries.len(),
            duration: started.elapsed(),
        };
        lock(&self.scanned).insert(
            root.id.clone(),
            Scanned {
                entries: found,
                ignore: config.ignore.clone(),
                sources,
            },
        );
        lock(&self.entries).insert(root.id.clone(), entries);
        lock(&self.folder_icons).insert(root.id.clone(), folder_icons);
        self.listener.changed();
        Ok(report)
    }

    /// Applies a changed config to what the root's last scan found, without scanning. False when that can't be done:
    /// the root was never scanned, or its ignore globs or types changed, so it needs `rescan`.
    pub fn reconfigure(&self, root: &Root, sources: &Sources, config: &RootConfig) -> bool {
        let sources = sources.with_overrides(&config.types);
        let entries = {
            let scanned = lock(&self.scanned);
            let Some(scanned) = scanned.get(&root.id) else {
                return false;
            };
            if scanned.ignore != config.ignore || scanned.sources != sources {
                return false;
            }
            configure::configure(root, &scanned.entries, config, &sources)
        };
        let folder_icons = resolve_root_folder_icons(root, &entries, config, &self.icon_cache);
        lock(&self.entries).insert(root.id.clone(), entries);
        lock(&self.folder_icons).insert(root.id.clone(), folder_icons);
        self.listener.changed();
        true
    }

    /// The settings in `config` that no entry of the root's last scan has.
    pub fn orphans(&self, root: &Root, config: &RootConfig) -> Vec<OrphanedEntry> {
        lock(&self.scanned)
            .get(&root.id)
            .map(|scanned| configure::orphans(root, &scanned.entries, config))
            .unwrap_or_default()
    }

    /// Drops a root's entries from the list, keeping its cache: a root that was disabled.
    pub fn hide(&self, root: &RootId) {
        lock(&self.entries).remove(root);
        lock(&self.folder_icons).remove(root);
        lock(&self.scanned).remove(root);
        self.listener.changed();
    }

    /// Drops a root's entries and its cache: a root that was removed.
    pub fn forget(&self, root: &RootId) -> Result<(), DatabaseError> {
        self.hide(root);
        self.cache.forget_root(root)
    }

    fn scan(
        &self,
        root: &Root,
        sources: &Sources,
        ignore: &[String],
    ) -> Result<(Vec<Entry>, usize, usize), DatabaseError> {
        if !root.path.is_dir() {
            return Ok((Vec::new(), 0, 0));
        }
        let enabled: Vec<&dyn Provider> = providers::ALL
            .iter()
            .copied()
            .filter(|provider| sources.enabled(provider.id()))
            .collect();
        let files = walk::walk(&root.path, &enabled, &configure::ignore_set(ignore));
        let file_count = files.len();
        let (read_files, refreshed) = self.cache.refresh(&root.id, files, read_entries)?;
        let entries = without_redundant_files(read_files)
            .into_iter()
            .flat_map(|read| {
                let type_mode = providers::of(read.file.provider)
                    .map_or(RunMode::Terminal, |provider| provider.default_mode());
                let (project, subfolders) = names::place(&read.file.path, root.project_depth);
                read.entries.into_iter().map(move |found| {
                    let mode = found.mode.unwrap_or(type_mode);
                    Entry {
                        key: EntryKey {
                            root: root.id.clone(),
                            path: read.file.path.clone(),
                            task: found.task,
                        },
                        provider: read.file.provider,
                        name: found.name,
                        project: project.clone(),
                        subfolders: subfolders.clone(),
                        summary: found.summary,
                        description: found.description,
                        mode,
                        confirm: false,
                        ongoing: found.ongoing,
                        favorite: false,
                        hidden: false,
                        presets: Vec::new(),
                        settings: EntrySettings::default(),
                        custom_icon: None,
                        smart_icon: None,
                        command: None,
                        confirm_by_default: false,
                        ongoing_by_default: found.ongoing,
                        mode_by_default: mode,
                        registry_status: None,
                        last_run: None,
                        run_count: 0,
                    }
                })
            })
            .collect();
        Ok((entries, file_count, refreshed.parsed))
    }
}

/// The folder part of a path relative to the root (`""` at the root).
fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// The files whose entries would only repeat others': a batch file that does nothing but start a PowerShell script
/// the scan found beside it (`FoundEntry::wraps`), and a `Cargo.toml` in a folder under a workspace's.
fn without_redundant_files(read_files: Vec<cache::ReadFile>) -> Vec<cache::ReadFile> {
    let scripts: HashSet<&str> = read_files
        .iter()
        .filter(|read| read.file.provider == ProviderId::PowerShell)
        .map(|read| read.file.path.as_str())
        .collect();
    let workspaces: HashSet<&str> = read_files
        .iter()
        .filter(|read| read.entries.iter().any(|entry| entry.workspace))
        .map(|read| folder_of(&read.file.path))
        .collect();
    let redundant: HashSet<(String, ProviderId)> = read_files
        .iter()
        .filter(|read| {
            let path = &read.file.path;
            let folder = folder_of(path);
            let folds = read.entries.iter().any(|entry| {
                entry.wraps.as_deref().is_some_and(|script| {
                    let beside = if folder.is_empty() {
                        script.to_owned()
                    } else {
                        format!("{folder}/{script}")
                    };
                    scripts.contains(beside.as_str())
                })
            });
            let under_workspace = read.file.provider == ProviderId::Cargo
                && workspaces.iter().any(|workspace| {
                    workspace.is_empty() && !folder.is_empty()
                        || folder.len() > workspace.len()
                            && folder.starts_with(workspace)
                            && folder.as_bytes()[workspace.len()] == b'/'
                });
            folds || under_workspace
        })
        .map(|read| (read.file.path.clone(), read.file.provider))
        .collect();
    read_files
        .into_iter()
        .filter(|read| !redundant.contains(&(read.file.path.clone(), read.file.provider)))
        .collect()
}

/// Reads a file and has its provider parse it; none when it can't be read.
fn read_entries(file: &FoundFile) -> Option<Vec<FoundEntry>> {
    let provider = providers::of(file.provider)?;
    let text = decode(&fs::read(&file.absolute).ok()?);
    let mut entries = provider.parse(&ParsedFile {
        path: &file.path,
        absolute: &file.absolute,
        text: &text,
    });
    if matches!(
        file.provider,
        ProviderId::PowerShell
            | ProviderId::Batch
            | ProviderId::Bash
            | ProviderId::Python
            | ProviderId::VbScript
            | ProviderId::AutoHotkey
    ) && configure::ongoing_script_body(&text)
    {
        for entry in &mut entries {
            entry.ongoing = true;
        }
    }
    Some(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roots::ConfigLocation;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct CountingListener(AtomicUsize);

    impl IndexListener for CountingListener {
        fn changed(&self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn root(path: &std::path::Path) -> Root {
        Root {
            id: RootId("0123abcd".into()),
            path: path.to_path_buf(),
            name: "Coding".into(),
            enabled: true,
            project_depth: 2,
            config_location: ConfigLocation::InRoot,
        }
    }

    fn write(folder: &std::path::Path, path: &str, text: &str) {
        let path = folder.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn scans_a_root_into_placed_entries() {
        let folder = tempfile::tempdir().unwrap();
        write(
            folder.path(),
            "Apps/Tsundoku/Scripts/Check.cmd",
            "@echo off\nrem Checks it all. Then more.\n",
        );
        write(
            folder.path(),
            "Apps/Tsundoku/tsundoku/package.json",
            r#"{"scripts": {"dev": "vite"}}"#,
        );
        write(folder.path(), "Apps/Tsundoku/tsundoku/build.py", "print()");
        let listener = Arc::new(CountingListener::default());
        let index = test_index(listener.clone());

        let report = index
            .rescan(
                &root(folder.path()),
                &Sources::default(),
                &RootConfig::default(),
            )
            .unwrap();
        assert_eq!((report.files, report.parsed, report.entries), (2, 2, 2));
        assert_eq!(
            listener.0.load(Ordering::Relaxed),
            2,
            "when the scan starts and ends"
        );

        let mut entries = index.snapshot().entries;
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        let check = &entries[0];
        assert_eq!(check.name, "Check");
        assert_eq!(check.project, ["Apps", "Tsundoku"]);
        assert!(check.subfolders.is_empty());
        assert_eq!(check.summary, "Checks it all.");
        assert_eq!(check.key.path, "Apps/Tsundoku/Scripts/Check.cmd");
        let dev = &entries[1];
        assert_eq!(
            (dev.provider, dev.key.task.as_deref()),
            (ProviderId::Npm, Some("dev"))
        );
        assert!(dev.subfolders.is_empty());
        assert!(index.snapshot().scanning.is_empty());
    }

    /// The numbers in AGENTS.md → Performance: a first scan of a real folder with an empty cache, then a second one.
    /// Run in release, with the folder in `SHIREI_SCAN_ROOT`:
    /// `cargo test --release -p shirei-core measures_a_real_root -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads a real folder, named in SHIREI_SCAN_ROOT"]
    fn measures_a_real_root() {
        let Some(path) = std::env::var_os("SHIREI_SCAN_ROOT") else {
            return;
        };
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            Arc::new(CountingListener::default()),
        );
        let root = root(std::path::Path::new(&path));
        for pass in ["empty cache", "warm cache"] {
            let report = index
                .rescan(&root, &Sources::default(), &RootConfig::default())
                .unwrap();
            println!(
                "{pass}: {} files, {} parsed, {} entries, in {} ms",
                report.files,
                report.parsed,
                report.entries,
                report.duration.as_millis()
            );
        }
    }

    #[test]
    fn a_second_scan_reads_only_what_changed() {
        let folder = tempfile::tempdir().unwrap();
        write(folder.path(), "A/B/One.cmd", "rem One.");
        write(folder.path(), "A/B/Two.cmd", "rem Two.");
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            Arc::new(CountingListener::default()),
        );
        let root = root(folder.path());
        index
            .rescan(&root, &Sources::default(), &RootConfig::default())
            .unwrap();
        assert_eq!(
            index
                .rescan(&root, &Sources::default(), &RootConfig::default())
                .unwrap()
                .parsed,
            0
        );
        write(folder.path(), "A/B/Two.cmd", "rem Two, longer.");
        assert_eq!(
            index
                .rescan(&root, &Sources::default(), &RootConfig::default())
                .unwrap()
                .parsed,
            1
        );
    }

    #[test]
    fn a_disabled_type_is_never_read() {
        let folder = tempfile::tempdir().unwrap();
        write(folder.path(), "A/B/One.cmd", "rem One.");
        write(
            folder.path(),
            "A/B/package.json",
            r#"{"scripts": {"dev": "vite"}}"#,
        );
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            Arc::new(CountingListener::default()),
        );
        let mut sources = Sources::default();
        sources.set(ProviderId::Npm, false);
        let report = index
            .rescan(&root(folder.path()), &sources, &RootConfig::default())
            .unwrap();
        assert_eq!((report.files, report.parsed, report.entries), (1, 1, 1));
    }

    #[test]
    fn a_missing_folder_has_no_entries() {
        let folder = tempfile::tempdir().unwrap();
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            Arc::new(CountingListener::default()),
        );
        let report = index
            .rescan(
                &root(&folder.path().join("Unplugged")),
                &Sources::default(),
                &RootConfig::default(),
            )
            .unwrap();
        assert_eq!(report.entries, 0);
        index.forget(&RootId("0123abcd".into())).unwrap();
        assert!(index.snapshot().entries.is_empty());
    }

    fn test_index(listener: Arc<dyn IndexListener>) -> Index {
        Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            listener,
        )
    }

    fn config(text: &str) -> RootConfig {
        toml::from_str(text).unwrap()
    }

    fn named(index: &Index, name: &str) -> Entry {
        index
            .snapshot()
            .entries
            .into_iter()
            .find(|entry| entry.name == name)
            .unwrap_or_else(|| panic!("no entry named {name}"))
    }

    #[test]
    fn applies_the_config_and_its_confirm_defaults() {
        let folder = tempfile::tempdir().unwrap();
        write(folder.path(), "A/B/Check.cmd", "rem Checks.");
        write(folder.path(), "A/B/Deploy.cmd", "rem Deploys.");
        write(folder.path(), "A/B/Release.cmd", "rem Releases.");
        write(folder.path(), "A/B/publish-all.ps1", "# Publishes.");
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            Arc::new(CountingListener::default()),
        );
        let root = root(folder.path());
        let config = config(
            r#"
[entries."A/B/Check.cmd"]
name = "Check All"
description = "Checks everything. Twice."
favorite = true
hidden = true
presets = [{ name = "Quick", args = "-q" }]

[entries."A/B/Release.cmd"]
confirm = false

[commands."Pull Workspace"]
run = "git pull"
folder = "A/B"
"#,
        );
        index.rescan(&root, &Sources::default(), &config).unwrap();

        let check = named(&index, "Check All");
        assert_eq!(check.summary, "Checks everything.");
        assert!(check.favorite && check.hidden && !check.confirm);
        assert_eq!(check.presets[0].args, "-q");
        assert_eq!(check.settings.name.as_deref(), Some("Check All"));
        assert!(named(&index, "Deploy").confirm);
        assert!(named(&index, "publish-all").confirm);
        assert!(!named(&index, "Release").confirm, "an explicit false wins");

        let pull = named(&index, "Pull Workspace");
        assert_eq!(pull.provider, ProviderId::Custom);
        assert_eq!(
            (pull.key.path.as_str(), pull.key.task.as_deref()),
            ("", Some("Pull Workspace"))
        );
        assert_eq!(pull.project, ["A", "B"]);
        assert_eq!(pull.command.unwrap().run, "git pull");
    }

    #[test]
    fn a_config_change_applies_without_a_scan_unless_the_walk_changes() {
        let folder = tempfile::tempdir().unwrap();
        write(folder.path(), "A/B/Check.cmd", "rem Checks.");
        write(folder.path(), "A/B/gradlew.bat", "rem Gradle.");
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            Arc::new(CountingListener::default()),
        );
        let root = root(folder.path());
        index
            .rescan(&root, &Sources::default(), &RootConfig::default())
            .unwrap();

        let renamed = config("[entries.\"A/B/Check.cmd\"]\nname = \"Renamed\"\n");
        assert!(index.reconfigure(&root, &Sources::default(), &renamed));
        assert_eq!(named(&index, "Renamed").key.path, "A/B/Check.cmd");

        let ignoring = config("ignore = [\"**/gradlew.bat\"]\n");
        assert!(
            !index.reconfigure(&root, &Sources::default(), &ignoring),
            "needs a scan"
        );
        let report = index.rescan(&root, &Sources::default(), &ignoring).unwrap();
        assert_eq!(report.entries, 1, "the ignore glob removes gradlew");

        let no_batch = config("[types]\nbatch = false\n");
        let report = index.rescan(&root, &Sources::default(), &no_batch).unwrap();
        assert_eq!(report.entries, 0, "a root's types win over Sources");
    }

    #[test]
    fn finds_orphaned_settings_and_where_they_went() {
        let folder = tempfile::tempdir().unwrap();
        write(folder.path(), "A/B/Build.cmd", "rem Builds.");
        write(folder.path(), "Old/Build Renamed.cmd", "rem Renamed.");
        write(
            folder.path(),
            "A/C/package.json",
            r#"{"scripts": {"dev": "vite"}}"#,
        );
        write(folder.path(), "A/C/Off.py", "print()");
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            Arc::new(CountingListener::default()),
        );
        let root = root(folder.path());
        let config = config(
            r#"
[entries."Old/Build.cmd"]
favorite = true
[entries."A/C/package.json#gone"]
hidden = true
[entries."A/C/package.json#dev"]
hidden = true
[entries."A/C/Off.py"]
hidden = true
"#,
        );
        index.rescan(&root, &Sources::default(), &config).unwrap();
        let orphans = index.orphans(&root, &config);
        assert_eq!(
            orphans,
            [
                OrphanedEntry {
                    key: "A/C/package.json#gone".into(),
                    candidates: vec![],
                },
                OrphanedEntry {
                    key: "Old/Build.cmd".into(),
                    candidates: vec!["A/B/Build.cmd".into(), "Old/Build Renamed.cmd".into()],
                },
            ],
            "a file whose type is off isn't orphaned"
        );
    }

    fn scanned(folder: &std::path::Path, sources: &Sources) -> Vec<Entry> {
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            Arc::new(CountingListener::default()),
        );
        index
            .rescan(&root(folder), sources, &RootConfig::default())
            .unwrap();
        let mut entries = index.snapshot().entries;
        entries.sort_by(|a, b| (&a.key.path, &a.key.task).cmp(&(&b.key.path, &b.key.task)));
        entries
    }

    fn paths(entries: &[Entry]) -> Vec<&str> {
        let mut paths: Vec<&str> = entries
            .iter()
            .map(|entry| entry.key.path.as_str())
            .collect();
        paths.dedup();
        paths
    }

    #[test]
    fn a_wrapper_folds_into_the_script_beside_it() {
        let folder = tempfile::tempdir().unwrap();
        let wrapper = "@echo off\r\npowershell -NoProfile -File \"%~dp0Restart Explorer.ps1\"\r\n";
        write(folder.path(), "PowerShell/Restart Explorer.bat", wrapper);
        write(
            folder.path(),
            "PowerShell/Restart Explorer.ps1",
            "# Restarts Explorer.\r\n",
        );
        write(
            folder.path(),
            "Other/Lonely.cmd",
            "pwsh -File \"%~dp0Lonely.ps1\"\r\r\n",
        );
        let entries = scanned(folder.path(), &Sources::default());
        assert_eq!(
            paths(&entries),
            ["Other/Lonely.cmd", "PowerShell/Restart Explorer.ps1"]
        );

        let mut without_powershell = Sources::default();
        without_powershell.set(ProviderId::PowerShell, false);
        let entries = scanned(folder.path(), &without_powershell);
        assert_eq!(
            paths(&entries),
            ["Other/Lonely.cmd", "PowerShell/Restart Explorer.bat"]
        );
    }

    #[test]
    fn a_crate_inside_a_workspace_gives_no_entries() {
        let folder = tempfile::tempdir().unwrap();
        write(
            folder.path(),
            "Apps/Tsundoku/tsundoku/Cargo.toml",
            "[workspace]\r\nmembers = [\"core\"]\r\n",
        );
        write(
            folder.path(),
            "Apps/Tsundoku/tsundoku/core/Cargo.toml",
            "[package]\r\nname = \"core\"\r\n",
        );
        write(
            folder.path(),
            "Apps/Tsundokusan/Cargo.toml",
            "[package]\r\nname = \"beside\"\r\n",
        );
        let mut sources = Sources::default();
        sources.set(ProviderId::Cargo, true);
        let entries = scanned(folder.path(), &sources);
        assert_eq!(
            paths(&entries),
            [
                "Apps/Tsundoku/tsundoku/Cargo.toml",
                "Apps/Tsundokusan/Cargo.toml"
            ]
        );
    }

    #[test]
    fn a_type_that_is_off_is_never_read() {
        let folder = tempfile::tempdir().unwrap();
        write(folder.path(), "Tools/scripts/fetch.py", "print()\r\n");
        write(folder.path(), "Tools/tray.vbs", "' Starts the tray.\r\n");
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(IconCache::new(
                std::env::temp_dir().join("shirei-test-icons"),
            )),
            Arc::new(CountingListener::default()),
        );
        let report = index
            .rescan(
                &root(folder.path()),
                &Sources::default(),
                &RootConfig::default(),
            )
            .unwrap();
        assert_eq!(
            (report.files, report.parsed),
            (1, 1),
            "Python is off by default"
        );
        let entries = index.snapshot().entries;
        assert_eq!(
            entries[0].mode,
            RunMode::Detached,
            "VBScript runs Detached by default"
        );
        assert_eq!(entries[0].mode_by_default, RunMode::Detached);
    }
}
