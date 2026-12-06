//! `tcc.db`: the SQLite database holding the index cache, the runs, the registry snapshots, and its migrations.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

use crate::sync::lock;

/// Each entry upgrades the database by one version, recorded in `PRAGMA user_version`. Never change an entry once
/// released; add one.
const MIGRATIONS: &[&str] = &[
    // 1: what each file a provider reads held when it was last read (index/cache.rs), so a start re-reads only the
    // files that changed. `modified` is in milliseconds since 1970; `entries_json` is the file's `FoundEntry` list.
    "CREATE TABLE index_cache (
        root_id TEXT NOT NULL,
        path TEXT NOT NULL,
        provider TEXT NOT NULL,
        size INTEGER NOT NULL,
        modified INTEGER NOT NULL,
        entries_json TEXT NOT NULL,
        PRIMARY KEY (root_id, path, provider)
    );",
    // 2: the runs of entries (history.rs), and the arguments each entry last ran with. `task` is '' for an entry that
    // isn't a task, so it can be part of a key. `started` is UTC, ISO 8601 with milliseconds, which sorts by time;
    // `duration_ms` and `exit_code` are null while it runs, and `exit_code` also when it couldn't be read. `outcome` is
    // `running`, `succeeded`, `failed` or `stopped` (later `cancelled`, and `detached` from version 3 on).
    "CREATE TABLE runs (
        id INTEGER PRIMARY KEY,
        root_id TEXT NOT NULL,
        path TEXT NOT NULL,
        task TEXT NOT NULL,
        arguments TEXT NOT NULL,
        mode TEXT NOT NULL,
        started TEXT NOT NULL,
        duration_ms INTEGER,
        exit_code INTEGER,
        outcome TEXT NOT NULL
    );
    CREATE INDEX runs_by_entry ON runs (root_id, path, task, started);
    CREATE TABLE last_arguments (
        root_id TEXT NOT NULL,
        path TEXT NOT NULL,
        task TEXT NOT NULL,
        arguments TEXT NOT NULL,
        PRIMARY KEY (root_id, path, task)
    );",
    // 3: entries cached before 0.0.6 lack what M5's scan reads (a batch file's wrapped script, a Cargo workspace), so
    // every file is read once more.
    "DELETE FROM index_cache;",
    // 4: registry snapshots (registry/store.rs), taken before each import of a registry file: `snapshot_json` is the
    // `Snapshot`, `taken` is ISO 8601 as `runs.started`. `state` is `pending` while the import runs, `applied` once it
    // changed something, `undone` after its undo; an import that changed nothing leaves no row.
    "CREATE TABLE registry_snapshots (
        id INTEGER PRIMARY KEY,
        root_id TEXT NOT NULL,
        path TEXT NOT NULL,
        taken TEXT NOT NULL,
        snapshot_json TEXT NOT NULL,
        state TEXT NOT NULL
    );
    CREATE INDEX registry_snapshots_by_entry ON registry_snapshots (root_id, path, state);",
];

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum DatabaseError {
    #[error("the database is from a newer version of Terminal Control Center (version {version})")]
    NewerVersion { version: i64 },
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

pub struct Database {
    connection: Mutex<Connection>,
}

impl Database {
    /// Opens the database, creating or upgrading it as needed. A database from a newer version of the app is refused
    /// rather than read.
    pub fn open(path: &Path) -> Result<Self, DatabaseError> {
        Self::with_connection(Connection::open(path)?)
    }

    /// A database kept in memory, for tests.
    pub fn open_in_memory() -> Result<Self, DatabaseError> {
        Self::with_connection(Connection::open_in_memory()?)
    }

    fn with_connection(mut connection: Connection) -> Result<Self, DatabaseError> {
        connection.pragma_update(None, "foreign_keys", true)?;
        // Write-ahead logging: a crash mid-write can't damage the database, and reads don't wait on writes.
        connection
            .pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get::<_, String>(0))?;
        migrate(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Connection> {
        lock(&self.connection)
    }
}

fn migrate(connection: &mut Connection) -> Result<(), DatabaseError> {
    let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let latest = MIGRATIONS.len() as i64;
    if version > latest {
        return Err(DatabaseError::NewerVersion { version });
    }
    for (index, migration) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        let transaction = connection.transaction()?;
        transaction.execute_batch(migration)?;
        transaction.pragma_update(None, "user_version", index as i64 + 1)?;
        transaction.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(database: &Database) -> i64 {
        database
            .lock()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn creates_the_database_at_the_latest_version() {
        let database = Database::open_in_memory().unwrap();
        assert_eq!(version(&database), MIGRATIONS.len() as i64);
    }

    #[test]
    fn reopens_a_database_it_made() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("tcc.db");
        drop(Database::open(&path).unwrap());
        assert_eq!(
            version(&Database::open(&path).unwrap()),
            MIGRATIONS.len() as i64
        );
    }

    #[test]
    fn refuses_a_database_from_a_newer_version() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("tcc.db");
        Connection::open(&path)
            .unwrap()
            .pragma_update(None, "user_version", 99)
            .unwrap();
        assert_eq!(
            Database::open(&path).err(),
            Some(DatabaseError::NewerVersion { version: 99 })
        );
    }
}
