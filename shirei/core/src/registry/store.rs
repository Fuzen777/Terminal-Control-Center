//! Registry snapshots, kept in `shirei.db`: each entry's imports that can still be undone, latest first.

use std::sync::Arc;

use rusqlite::{OptionalExtension, params};

use super::snapshot::Snapshot;
use crate::database::{Database, DatabaseError};
use crate::index::EntryKey;

/// A snapshot's row.
pub type SnapshotId = i64;

pub struct SnapshotStore {
    database: Arc<Database>,
}

impl SnapshotStore {
    /// Reads the snapshots in `database`. One still pending is from an import the app was closed during: it may have
    /// changed something, so it can be undone.
    pub fn open(database: Arc<Database>) -> Result<Self, DatabaseError> {
        database.lock().execute(
            "UPDATE registry_snapshots SET state = 'applied' WHERE state = 'pending'",
            [],
        )?;
        Ok(Self { database })
    }

    /// Keeps `snapshot`, taken before an import of `key` that is about to run.
    pub fn insert(
        &self,
        key: &EntryKey,
        snapshot: &Snapshot,
        taken_at: u64,
    ) -> Result<SnapshotId, DatabaseError> {
        let json = serde_json::to_string(snapshot).unwrap_or_default();
        let connection = self.database.lock();
        connection.execute(
            "INSERT INTO registry_snapshots (root_id, path, taken, snapshot_json, state)
             VALUES (?1, ?2, ?3, ?4, 'pending')",
            params![
                key.root.0,
                key.path,
                crate::history::iso_8601(taken_at),
                json
            ],
        )?;
        Ok(connection.last_insert_rowid())
    }

    /// Once the import ended: keeps the snapshot when it changed something, else forgets it.
    pub fn settle(&self, id: SnapshotId, changed: bool) -> Result<(), DatabaseError> {
        let connection = self.database.lock();
        if changed {
            connection.execute(
                "UPDATE registry_snapshots SET state = 'applied' WHERE id = ?1",
                [id],
            )?;
        } else {
            connection.execute("DELETE FROM registry_snapshots WHERE id = ?1", [id])?;
        }
        Ok(())
    }

    /// The latest import of `key` that isn't undone yet.
    pub fn latest(&self, key: &EntryKey) -> Result<Option<(SnapshotId, Snapshot)>, DatabaseError> {
        let row: Option<(SnapshotId, String)> = self
            .database
            .lock()
            .query_row(
                "SELECT id, snapshot_json FROM registry_snapshots
                 WHERE root_id = ?1 AND path = ?2 AND state = 'applied'
                 ORDER BY id DESC LIMIT 1",
                params![key.root.0, key.path],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        // A snapshot that no longer reads (from a later version) can't be undone.
        Ok(row.and_then(|(id, json)| {
            serde_json::from_str(&json)
                .ok()
                .map(|snapshot| (id, snapshot))
        }))
    }

    /// The snapshot `id`, if it is still applied.
    pub fn applied(&self, id: SnapshotId) -> Result<Option<Snapshot>, DatabaseError> {
        let json: Option<String> = self
            .database
            .lock()
            .query_row(
                "SELECT snapshot_json FROM registry_snapshots WHERE id = ?1 AND state = 'applied'",
                [id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(json.and_then(|json| serde_json::from_str(&json).ok()))
    }

    pub fn mark_undone(&self, id: SnapshotId) -> Result<(), DatabaseError> {
        self.database.lock().execute(
            "UPDATE registry_snapshots SET state = 'undone' WHERE id = ?1",
            [id],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roots::RootId;

    #[test]
    fn keeps_imports_that_changed_something_latest_first() {
        let database = Arc::new(Database::open_in_memory().unwrap());
        let store = SnapshotStore::open(database).unwrap();
        let key = EntryKey {
            root: RootId("0123abcd".into()),
            path: "Registry/Test.reg".into(),
            task: None,
        };
        let snapshot = Snapshot {
            operations: Vec::new(),
            created_keys: Vec::new(),
            values: Vec::new(),
            deleted_keys: Vec::new(),
        };
        let first = store.insert(&key, &snapshot, 1_000).unwrap();
        assert_eq!(store.latest(&key).unwrap(), None, "pending");
        store.settle(first, true).unwrap();
        let second = store.insert(&key, &snapshot, 2_000).unwrap();
        store.settle(second, false).unwrap();
        assert_eq!(store.latest(&key).unwrap().map(|(id, _)| id), Some(first));
        let third = store.insert(&key, &snapshot, 3_000).unwrap();
        store.settle(third, true).unwrap();
        assert_eq!(store.latest(&key).unwrap().map(|(id, _)| id), Some(third));
        store.mark_undone(third).unwrap();
        assert_eq!(store.applied(third).unwrap(), None);
        assert_eq!(store.latest(&key).unwrap().map(|(id, _)| id), Some(first));
    }
}
