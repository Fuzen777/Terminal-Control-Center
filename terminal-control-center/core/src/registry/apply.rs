//! Registry files as entries: their status in the list, the snapshot around each import (Apply), and Undo.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use ts_rs::TS;

use super::snapshot::{self, Snapshot};
use super::store::{SnapshotId, SnapshotStore};
use super::undo::{self, RegistryConflict};
use super::view::RegistryView;
use super::{RegistryStatus, parse};
use crate::database::{Database, DatabaseError};
use crate::index::{Entry, EntryKey};
use crate::launch::entry_file;
use crate::providers::ProviderId;
use crate::roots::Root;
use crate::runner::{RunHook, RunState, now_ms};
use crate::sync::lock;

/// What was done to a registry file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RegistryAction {
    Applied,
    Undone,
}

/// Told to the UI once an import or an undo of a registry file ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RegistryChange {
    pub entry: EntryKey,
    pub action: RegistryAction,
    pub succeeded: bool,
    /// Whether the entry has an import to undo now.
    pub can_undo: bool,
}

pub trait RegistryListener: Send + Sync {
    fn changed(&self, change: &RegistryChange);
}

/// The registry, the snapshots and where undo files go.
pub struct RegistryFiles {
    store: SnapshotStore,
    view: Arc<dyn RegistryView>,
    /// `<data folder>\undo`.
    undo_folder: PathBuf,
    listener: Arc<dyn RegistryListener>,
}

/// Reads and parses a registry file.
fn read(file: &Path) -> io::Result<super::RegFile> {
    let text = crate::text::decode(&std::fs::read(file)?);
    parse::parse(&text).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

impl RegistryFiles {
    pub fn new(
        database: Arc<Database>,
        view: Arc<dyn RegistryView>,
        undo_folder: PathBuf,
        listener: Arc<dyn RegistryListener>,
    ) -> Result<Self, DatabaseError> {
        Ok(Self {
            store: SnapshotStore::open(database)?,
            view,
            undo_folder,
            listener,
        })
    }

    /// The status of the registry file at `file`; none when it can't be read.
    pub fn status_of(&self, file: &Path) -> Option<RegistryStatus> {
        let parsed = read(file).ok()?;
        super::status::status(&parsed, self.view.as_ref()).ok()
    }

    /// Gives each registry entry its status, read now.
    pub fn annotate(&self, entries: &mut [Entry], roots: &[Root]) {
        for entry in entries
            .iter_mut()
            .filter(|entry| entry.provider == ProviderId::Registry)
        {
            entry.registry_status = roots
                .iter()
                .find(|root| root.id == entry.key.root)
                .and_then(|root| self.status_of(&entry_file(root, &entry.key)));
        }
    }

    /// The latest import of `key` that can be undone.
    pub fn latest(&self, key: &EntryKey) -> Result<Option<(SnapshotId, Snapshot)>, DatabaseError> {
        self.store.latest(key)
    }

    pub fn can_undo(&self, key: &EntryKey) -> bool {
        self.latest(key).ok().flatten().is_some()
    }

    /// What changed since the import `snapshot` was taken before, which an undo would overwrite.
    pub fn conflicts(&self, snapshot: &Snapshot) -> io::Result<Vec<RegistryConflict>> {
        undo::conflicts(snapshot, self.view.as_ref())
    }

    /// Where the undo of snapshot `id` is written.
    pub fn undo_file(&self, id: SnapshotId) -> PathBuf {
        self.undo_folder.join(format!("{id}.reg"))
    }

    /// The hook of an import of `file`, the entry `key`'s.
    pub fn apply_hook(self: &Arc<Self>, key: EntryKey, file: PathBuf) -> Arc<dyn RunHook> {
        Arc::new(ApplyHook {
            files: Arc::clone(self),
            key,
            file,
            pending: Mutex::new(None),
        })
    }

    /// The hook of the undo of snapshot `id`, of the entry `key`.
    pub fn undo_hook(self: &Arc<Self>, key: EntryKey, id: SnapshotId) -> Arc<dyn RunHook> {
        Arc::new(UndoHook {
            files: Arc::clone(self),
            key,
            id,
        })
    }
}

/// Takes the snapshot before an import, then keeps it if the import changed anything.
struct ApplyHook {
    files: Arc<RegistryFiles>,
    key: EntryKey,
    file: PathBuf,
    pending: Mutex<Option<(SnapshotId, Snapshot)>>,
}

impl RunHook for ApplyHook {
    fn starting(&self) -> Result<(), String> {
        let parsed = read(&self.file).map_err(|error| error.to_string())?;
        let taken = snapshot::take(&parsed, self.files.view.as_ref())
            .map_err(|error| format!("couldn't read the registry: {error}"))?;
        let id = self
            .files
            .store
            .insert(&self.key, &taken, now_ms())
            .map_err(|error| error.to_string())?;
        *lock(&self.pending) = Some((id, taken));
        Ok(())
    }

    fn ended(&self, state: RunState) {
        let Some((id, taken)) = lock(&self.pending).take() else {
            return;
        };
        // When the registry can't be read, the snapshot is kept: an undo is better offered than lost.
        let changed = snapshot::changed(&taken, self.files.view.as_ref()).unwrap_or(true);
        if let Err(error) = self.files.store.settle(id, changed) {
            eprintln!("Couldn't keep the snapshot of {}: {error}", self.key.path);
        }
        self.files.listener.changed(&RegistryChange {
            entry: self.key.clone(),
            action: RegistryAction::Applied,
            succeeded: state == RunState::Succeeded,
            can_undo: self.files.can_undo(&self.key),
        });
    }
}

/// Writes the undo file before its import, and marks the snapshot undone once it succeeded.
struct UndoHook {
    files: Arc<RegistryFiles>,
    key: EntryKey,
    id: SnapshotId,
}

impl RunHook for UndoHook {
    fn starting(&self) -> Result<(), String> {
        let taken = self
            .files
            .store
            .applied(self.id)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "this import was already undone".to_owned())?;
        let text = undo::inverse(&taken, self.files.view.as_ref())
            .map_err(|error| format!("couldn't read the registry: {error}"))?;
        undo::write_file(&self.files.undo_file(self.id), &text).map_err(|error| error.to_string())
    }

    fn ended(&self, state: RunState) {
        let succeeded = state == RunState::Succeeded;
        if succeeded && let Err(error) = self.files.store.mark_undone(self.id) {
            eprintln!("Couldn't mark the undo of {}: {error}", self.key.path);
        }
        self.files.listener.changed(&RegistryChange {
            entry: self.key.clone(),
            action: RegistryAction::Undone,
            succeeded,
            can_undo: self.files.can_undo(&self.key),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::view::FakeRegistry;
    use crate::registry::{Hive, KeyPath, Value};
    use crate::roots::RootId;

    #[derive(Default)]
    struct Changes(Mutex<Vec<RegistryChange>>);

    impl RegistryListener for Changes {
        fn changed(&self, change: &RegistryChange) {
            lock(&self.0).push(change.clone());
        }
    }

    /// An import and its undo, against the fake registry: the hooks do what the runs around `reg import` need.
    #[test]
    fn applies_then_undoes_through_the_hooks() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("Test.reg");
        std::fs::write(
            &file,
            "Windows Registry Editor Version 5.00\r\n[HKEY_CURRENT_USER\\Software\\Test]\r\n\"A\"=dword:00000002\r\n",
        )
        .unwrap();
        let registry = Arc::new(FakeRegistry::default());
        let key_path = KeyPath::new(Hive::CurrentUser, r"Software\Test");
        registry.set(&key_path, "A", Value::dword(1));
        let changes = Arc::new(Changes::default());
        let files = Arc::new(
            RegistryFiles::new(
                Arc::new(Database::open_in_memory().unwrap()),
                registry.clone(),
                folder.path().join("undo"),
                changes.clone(),
            )
            .unwrap(),
        );
        let key = EntryKey {
            root: RootId("0123abcd".into()),
            path: "Test.reg".into(),
            task: None,
        };
        assert_eq!(files.status_of(&file), Some(RegistryStatus::NotApplied));

        let apply = files.apply_hook(key.clone(), file.clone());
        apply.starting().unwrap();
        registry.import(&read(&file).unwrap());
        apply.ended(RunState::Succeeded);
        assert_eq!(files.status_of(&file), Some(RegistryStatus::Applied));
        let (id, _) = files.latest(&key).unwrap().unwrap();
        assert!(lock(&changes.0)[0].can_undo);

        let undo = files.undo_hook(key.clone(), id);
        undo.starting().unwrap();
        let text = crate::text::decode(&std::fs::read(files.undo_file(id)).unwrap());
        registry.import(&parse::parse(&text).unwrap());
        undo.ended(RunState::Succeeded);
        assert_eq!(
            registry.value(&key_path, "A").unwrap(),
            Some(Value::dword(1))
        );
        assert!(!files.can_undo(&key));
        assert_eq!(lock(&changes.0)[1].action, RegistryAction::Undone);
        assert!(
            undo.starting().is_err(),
            "an undone import can't be undone twice"
        );
    }

    #[test]
    fn an_import_that_changes_nothing_leaves_nothing_to_undo() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("Test.reg");
        std::fs::write(
            &file,
            "Windows Registry Editor Version 5.00\r\n[HKEY_CURRENT_USER\\Software\\Test]\r\n\"A\"=dword:00000001\r\n",
        )
        .unwrap();
        let registry = Arc::new(FakeRegistry::default());
        registry.set(
            &KeyPath::new(Hive::CurrentUser, r"Software\Test"),
            "A",
            Value::dword(1),
        );
        let files = Arc::new(
            RegistryFiles::new(
                Arc::new(Database::open_in_memory().unwrap()),
                registry.clone(),
                folder.path().join("undo"),
                Arc::new(Changes::default()),
            )
            .unwrap(),
        );
        let key = EntryKey {
            root: RootId("0123abcd".into()),
            path: "Test.reg".into(),
            task: None,
        };
        let apply = files.apply_hook(key.clone(), file.clone());
        apply.starting().unwrap();
        registry.import(&read(&file).unwrap());
        apply.ended(RunState::Succeeded);
        assert!(!files.can_undo(&key));
    }
}
