//! The roots and the index, exposed to the UI: commands to list, add, change and remove roots, to list the entries and
//! scan again, and the `index-changed` event.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use tauri::{AppHandle, Emitter, State};
use tcc_core::history::History;
use tcc_core::index::{Index, IndexListener, IndexSnapshot};
use tcc_core::roots::{self, Root, RootChanges, RootError, RootId};
use tcc_core::settings::SettingsStore;

/// Sent, with nothing more, when the entries change or a scan starts or ends: the UI reads `list_entries` again.
const INDEX_CHANGED_EVENT: &str = "index-changed";

/// The app's roots and their entries.
pub struct Library {
    pub settings: Arc<SettingsStore>,
    pub index: Arc<Index>,
    pub history: Arc<History>,
}

impl Library {
    /// Scans `root` on a thread of its own, so the caller never waits on the disk.
    fn rescan_in_background(&self, root: Root) {
        let settings = self.settings.clone();
        let index = self.index.clone();
        thread::spawn(move || rescan(&settings, &index, &root));
    }

    /// Scans every enabled root, one after the other, on a thread of its own: at startup.
    pub fn rescan_all_in_background(&self) {
        let settings = self.settings.clone();
        let index = self.index.clone();
        thread::spawn(move || rescan_enabled(&settings, &index));
    }
}

/// Scans `root` with the current Sources, and in development says what it read, so a second start can be seen to read
/// nothing that didn't change.
fn rescan(settings: &SettingsStore, index: &Index, root: &Root) {
    match index.rescan(root, &settings.get().sources) {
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

/// Scans every enabled root, one after the other.
fn rescan_enabled(settings: &SettingsStore, index: &Index) {
    for root in settings.get().roots.iter().filter(|root| root.enabled) {
        rescan(settings, index, root);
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

#[tauri::command]
pub fn list_roots(library: State<'_, Library>) -> Vec<Root> {
    library.settings.get().roots
}

/// Adds the folder the UI picked, then scans it.
#[tauri::command]
pub fn add_root(library: State<'_, Library>, path: PathBuf) -> Result<Root, RootError> {
    let root = roots::add_root(&library.settings, &path)?;
    library.rescan_in_background(root.clone());
    Ok(root)
}

/// Changes a root's name, Enabled or Project Depth. An enabled root is scanned again, which places its entries anew
/// and reads nothing that didn't change; a disabled one leaves the list.
#[tauri::command]
pub fn update_root(
    library: State<'_, Library>,
    id: RootId,
    changes: RootChanges,
) -> Result<Root, RootError> {
    let root = roots::update_root(&library.settings, &id, changes)?;
    if root.enabled {
        library.rescan_in_background(root.clone());
    } else {
        library.index.hide(&root.id);
    }
    Ok(root)
}

#[tauri::command]
pub fn remove_root(library: State<'_, Library>, id: RootId) -> Result<(), RootError> {
    let root = roots::remove_root(&library.settings, &id)?;
    if let Err(error) = library.index.forget(&root.id) {
        // The cache rows left behind are for an id no root will have again: harmless.
        eprintln!("Couldn't clear the cache of {}: {error}", root.name);
    }
    Ok(())
}

/// Every entry, with its latest run and run count.
#[tauri::command]
pub fn list_entries(library: State<'_, Library>) -> IndexSnapshot {
    let mut snapshot = library.index.snapshot();
    if let Err(error) = library.history.annotate(&mut snapshot.entries) {
        // The list still shows; Recent and Most Used then sort as if nothing ran.
        eprintln!("Couldn't read the runs: {error}");
    }
    snapshot
}

/// Scans every enabled root again, and returns once done.
#[tauri::command]
pub async fn rescan_roots(library: State<'_, Library>) -> Result<(), String> {
    let settings = library.settings.clone();
    let index = library.index.clone();
    tauri::async_runtime::spawn_blocking(move || rescan_enabled(&settings, &index))
        .await
        .map_err(|error| error.to_string())
}
