//! The roots and the index, exposed to the UI: commands to list, add, change and remove roots, to list the entries and
//! scan again, and the `index-changed` event. Each enabled root is watched, so a script added or a config edited by
//! hand reaches the list on its own.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

use shirei_core::config::{ConfigListener, ConfigStore};
use shirei_core::history::History;
use shirei_core::index::watch::{self, Change, FolderWatcher, Notice};
use shirei_core::index::{Index, IndexListener, IndexSnapshot};
use shirei_core::providers::ProviderId;
use shirei_core::roots::{self, Root, RootChanges, RootError, RootId};
use shirei_core::settings::{SettingsStore, SourceSetting};
use tauri::{AppHandle, Emitter, State};

use crate::registry::Registry;

/// Sent, with nothing more, when the entries change or a scan starts or ends: the UI reads `list_entries` again.
const INDEX_CHANGED_EVENT: &str = "index-changed";
/// Sent, with nothing more, when a root's config starts or stops failing to parse: the UI reads `config_errors` again.
const CONFIG_ERROR_EVENT: &str = "config-error";

/// The app's roots, their configs and their entries. Cloning it shares the same state.
#[derive(Clone)]
pub struct Library {
    pub settings: Arc<SettingsStore>,
    pub index: Arc<Index>,
    pub history: Arc<History>,
    pub configs: Arc<ConfigStore>,
    watchers: Arc<Mutex<HashMap<RootId, FolderWatcher>>>,
    /// The watchers' way to the debouncer, once watching started.
    notices: Arc<OnceLock<Sender<Notice>>>,
    app_configs_watcher: Arc<OnceLock<FolderWatcher>>,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Library {
    pub fn new(
        settings: Arc<SettingsStore>,
        index: Arc<Index>,
        history: Arc<History>,
        configs: Arc<ConfigStore>,
    ) -> Self {
        Self {
            settings,
            index,
            history,
            configs,
            watchers: Arc::default(),
            notices: Arc::default(),
            app_configs_watcher: Arc::default(),
        }
    }

    /// The root with `id`, as the settings hold it now.
    pub fn root(&self, id: &RootId) -> Result<Root, RootError> {
        roots::find_root(&self.settings, id)
    }

    /// Reads the root's config again and applies it, scanning when `scan` is asked or the config changed what a scan
    /// finds (its ignore globs or types). A root whose config was just written passes `false`.
    pub fn refresh(&self, root: &Root, scan: bool) {
        let config = self.configs.reload(root);
        let sources = self.settings.get().sources;
        if scan || !self.index.reconfigure(root, &sources, &config) {
            self.rescan(root);
        }
    }

    /// Scans `root` with its config and the current Sources, and in development says what it read, so a second start
    /// can be seen to read nothing that didn't change.
    fn rescan(&self, root: &Root) {
        let config = self.configs.current(&root.id);
        match self
            .index
            .rescan(root, &self.settings.get().sources, &config)
        {
            Ok(report) if cfg!(debug_assertions) => eprintln!(
                "Scanned {}: {} files, {} parsed, {} entries, in {} ms",
                root.name,
                report.files,
                report.parsed,
                report.entries,
                report.duration.as_millis()
            ),
            Ok(_) => {}
            Err(error) => eprintln!("Couldn't scan {}: {error}", root.name),
        }
    }

    /// Reads the root's config and scans it, on a thread of its own, so the caller never waits on the disk.
    pub fn refresh_in_background(&self, root: Root) {
        let library = self.clone();
        thread::spawn(move || library.refresh(&root, true));
    }

    /// Reads and scans every enabled root, one after the other.
    fn refresh_enabled(&self) {
        for root in self.settings.get().roots.iter().filter(|root| root.enabled) {
            self.refresh(root, true);
        }
    }

    /// Reads and scans every enabled root on a thread of its own: at startup.
    pub fn refresh_all_in_background(&self) {
        let library = self.clone();
        thread::spawn(move || library.refresh_enabled());
    }

    /// Starts watching every enabled root and the app's folder of configs.
    pub fn start_watching(&self) {
        let library = self.clone();
        let notices = watch::debouncer(watch::QUIET_TIME, move |root, change| {
            library.on_change(&root, change)
        });
        let _ = self.notices.set(notices.clone());
        let folder = self.configs.app_folder().to_path_buf();
        if let Err(error) = fs::create_dir_all(&folder) {
            eprintln!("Couldn't make {}: {error}", folder.display());
        }
        match watch::watch_app_configs(&folder, notices) {
            Ok(watcher) => {
                let _ = self.app_configs_watcher.set(watcher);
            }
            Err(error) => eprintln!("Couldn't watch {}: {error}", folder.display()),
        }
        for root in self.settings.get().roots.iter().filter(|root| root.enabled) {
            self.watch(root);
        }
    }

    /// Watches `root`, replacing its watcher if it had one. A folder that is missing isn't watched.
    fn watch(&self, root: &Root) {
        let Some(notices) = self.notices.get() else {
            return;
        };
        if !root.path.is_dir() {
            self.unwatch(&root.id);
            return;
        }
        match watch::watch_root(root, notices.clone()) {
            Ok(watcher) => {
                lock(&self.watchers).insert(root.id.clone(), watcher);
            }
            Err(error) => eprintln!("Couldn't watch {}: {error}", root.name),
        }
    }

    fn unwatch(&self, id: &RootId) {
        lock(&self.watchers).remove(id);
    }

    /// A watched root changed: its config is read again, and it is scanned when a file changed.
    fn on_change(&self, id: &RootId, change: Change) {
        let Ok(root) = self.root(id) else { return };
        if root.enabled {
            self.refresh(&root, change.files);
        }
    }
}

/// Tells the UI when the index changes.
pub struct IndexEvents(pub AppHandle);

impl IndexListener for IndexEvents {
    fn changed(&self) {
        // Best effort: a UI that isn't listening reads the entries when it starts.
        let _ = self.0.emit(INDEX_CHANGED_EVENT, ());
    }
}

/// Tells the UI when a root's config starts or stops failing to parse.
pub struct ConfigEvents(pub AppHandle);

impl ConfigListener for ConfigEvents {
    fn errors_changed(&self) {
        let _ = self.0.emit(CONFIG_ERROR_EVENT, ());
    }
}

#[tauri::command]
pub fn list_roots(library: State<'_, Library>) -> Vec<Root> {
    library.settings.get().roots
}

/// Adds the folder the UI picked, then reads, scans and watches it.
#[tauri::command]
pub fn add_root(library: State<'_, Library>, path: PathBuf) -> Result<Root, RootError> {
    let root = roots::add_root(&library.settings, &path)?;
    library.watch(&root);
    library.refresh_in_background(root.clone());
    Ok(root)
}

/// Changes a root's name, Enabled or Project Depth. An enabled root is scanned again, which places its entries anew
/// and reads nothing that didn't change; a disabled one leaves the list and isn't watched.
#[tauri::command]
pub fn update_root(
    library: State<'_, Library>,
    id: RootId,
    changes: RootChanges,
) -> Result<Root, RootError> {
    let root = roots::update_root(&library.settings, &id, changes)?;
    if root.enabled {
        library.watch(&root);
        library.refresh_in_background(root.clone());
    } else {
        library.unwatch(&root.id);
        library.index.hide(&root.id);
    }
    Ok(root)
}

#[tauri::command]
pub fn remove_root(library: State<'_, Library>, id: RootId) -> Result<(), RootError> {
    let root = roots::remove_root(&library.settings, &id)?;
    library.unwatch(&root.id);
    library.configs.forget(&root.id);
    if let Err(error) = library.index.forget(&root.id) {
        // The cache rows left behind are for an id no root will have again: harmless.
        eprintln!("Couldn't clear the cache of {}: {error}", root.name);
    }
    Ok(())
}

/// Every entry, with its latest run and run count.
#[tauri::command]
pub fn list_entries(library: State<'_, Library>, registry: State<'_, Registry>) -> IndexSnapshot {
    let mut snapshot = library.index.snapshot();
    if let Err(error) = library.history.annotate(&mut snapshot.entries) {
        // The list still shows; Recent and Most Used then sort as if nothing ran.
        eprintln!("Couldn't read the runs: {error}");
    }
    // Read now, so a change made outside the app shows the next time the list is read.
    registry
        .inner()
        .0
        .annotate(&mut snapshot.entries, &library.settings.get().roots);
    snapshot
}

/// Every type, with whether it is on (Settings → Sources).
#[tauri::command]
pub fn sources(library: State<'_, Library>) -> Vec<SourceSetting> {
    library.settings.get().sources.list()
}

/// Switches a type on or off, then scans every enabled root again in the background: a type switched on is read, one
/// switched off leaves the list and isn't walked for.
#[tauri::command]
pub fn set_source(
    library: State<'_, Library>,
    provider: ProviderId,
    enabled: bool,
) -> Result<Vec<SourceSetting>, String> {
    let settings = library
        .settings
        .update(|settings| {
            settings.sources.set(provider, enabled);
            settings.sources.list()
        })
        .map_err(|error| error.to_string())?;
    library.refresh_all_in_background();
    Ok(settings)
}

/// Reads and scans every enabled root again, and returns once done.
#[tauri::command]
pub async fn rescan_roots(library: State<'_, Library>) -> Result<(), String> {
    let library = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || library.refresh_enabled())
        .await
        .map_err(|error| error.to_string())
}
