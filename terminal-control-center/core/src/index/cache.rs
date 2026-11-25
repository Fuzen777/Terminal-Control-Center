//! What each file held when it was last read, in `tcc.db`, so a scan re-reads only the files whose size or modified
//! time changed.

use std::collections::HashMap;
use std::sync::Arc;

use rusqlite::params;

use super::walk::FoundFile;
use crate::database::{Database, DatabaseError};
use crate::providers::FoundEntry;
use crate::roots::RootId;

pub struct IndexCache {
    database: Arc<Database>,
}

/// A file found by a scan, with its entries.
pub struct ReadFile {
    pub file: FoundFile,
    pub entries: Vec<FoundEntry>,
}

/// What a scan read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Refreshed {
    /// Files read and parsed, because they were new or had changed.
    pub parsed: usize,
    /// Files whose entries came from the cache.
    pub reused: usize,
}

/// A cached row: the file's size and modified time when read, and its entries as JSON.
struct CachedRow {
    size: i64,
    modified: i64,
    entries_json: String,
}

impl IndexCache {
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// The entries of each of `files`, a root's whole scan: from the cache when the file's size and modified time
    /// match, else from `read`, whose result is stored. `read` gives none for a file it couldn't read, which is left
    /// out and tried again next time. Rows for files no longer found are deleted.
    pub fn refresh(
        &self,
        root: &RootId,
        files: Vec<FoundFile>,
        read: impl Fn(&FoundFile) -> Option<Vec<FoundEntry>>,
    ) -> Result<(Vec<ReadFile>, Refreshed), DatabaseError> {
        let mut cached = self.rows(root)?;
        let mut report = Refreshed::default();
        let mut read_files = Vec::with_capacity(files.len());
        let mut changed = Vec::new();
        for file in files {
            let key = (file.path.clone(), file.provider.key().to_owned());
            let from_cache = cached
                .remove(&key)
                .filter(|row| row.size == file.size as i64 && row.modified == file.modified)
                .and_then(|row| serde_json::from_str::<Vec<FoundEntry>>(&row.entries_json).ok());
            if let Some(entries) = from_cache {
                report.reused += 1;
                read_files.push(ReadFile { file, entries });
                continue;
            }
            report.parsed += 1;
            if let Some(entries) = read(&file) {
                changed.push((file.clone(), entries.clone()));
                read_files.push(ReadFile { file, entries });
            }
        }
        // What is left in `cached` wasn't found by this scan. A file that couldn't be read keeps its old row, whose size
        // or time no longer matches, so it is read again next time.
        let gone: Vec<_> = cached.into_keys().collect();
        self.store(root, &changed, &gone)?;
        Ok((read_files, report))
    }

    /// Deletes every row of a root that was removed.
    pub fn forget_root(&self, root: &RootId) -> Result<(), DatabaseError> {
        self.database
            .lock()
            .execute("DELETE FROM index_cache WHERE root_id = ?1", [&root.0])?;
        Ok(())
    }

    fn rows(&self, root: &RootId) -> Result<HashMap<(String, String), CachedRow>, DatabaseError> {
        let connection = self.database.lock();
        let mut statement = connection.prepare(
            "SELECT path, provider, size, modified, entries_json FROM index_cache WHERE root_id = ?1",
        )?;
        let rows = statement.query_map([&root.0], |row| {
            Ok((
                (row.get(0)?, row.get(1)?),
                CachedRow {
                    size: row.get(2)?,
                    modified: row.get(3)?,
                    entries_json: row.get(4)?,
                },
            ))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    fn store(
        &self,
        root: &RootId,
        changed: &[(FoundFile, Vec<FoundEntry>)],
        gone: &[(String, String)],
    ) -> Result<(), DatabaseError> {
        if changed.is_empty() && gone.is_empty() {
            return Ok(());
        }
        let mut connection = self.database.lock();
        let transaction = connection.transaction()?;
        {
            let mut upsert = transaction.prepare(
                "INSERT OR REPLACE INTO index_cache (root_id, path, provider, size, modified, entries_json)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
            for (file, entries) in changed {
                let entries_json =
                    serde_json::to_string(entries).expect("entries always serialize to JSON");
                upsert.execute(params![
                    root.0,
                    file.path,
                    file.provider.key(),
                    file.size as i64,
                    file.modified,
                    entries_json
                ])?;
            }
            let mut delete = transaction.prepare(
                "DELETE FROM index_cache WHERE root_id = ?1 AND path = ?2 AND provider = ?3",
            )?;
            for (path, provider) in gone {
                delete.execute(params![root.0, path, provider])?;
            }
        }
        transaction.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::ProviderId;
    use std::cell::Cell;

    fn file(path: &str, size: u64, modified: i64) -> FoundFile {
        FoundFile {
            path: path.into(),
            absolute: path.into(),
            provider: ProviderId::Batch,
            size,
            modified,
        }
    }

    fn entry(name: &str) -> FoundEntry {
        FoundEntry {
            task: None,
            name: name.into(),
            summary: String::new(),
            description: String::new(),
        }
    }

    fn root() -> RootId {
        RootId("0123abcd".into())
    }

    fn row_count(cache: &IndexCache) -> i64 {
        cache
            .database
            .lock()
            .query_row("SELECT COUNT(*) FROM index_cache", [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn rereads_only_changed_files_and_drops_removed_ones() {
        let cache = IndexCache::new(Arc::new(Database::open_in_memory().unwrap()));
        let reads = Cell::new(0);
        let read = |file: &FoundFile| {
            reads.set(reads.get() + 1);
            Some(vec![entry(&format!("{}@{}", file.path, file.modified))])
        };

        let (first, report) = cache
            .refresh(
                &root(),
                vec![file("a.cmd", 1, 10), file("b.cmd", 1, 10)],
                read,
            )
            .unwrap();
        assert_eq!(first.len(), 2);
        assert_eq!(
            report,
            Refreshed {
                parsed: 2,
                reused: 0
            }
        );

        let (second, report) = cache
            .refresh(
                &root(),
                vec![file("a.cmd", 1, 10), file("b.cmd", 1, 20)],
                read,
            )
            .unwrap();
        assert_eq!(
            report,
            Refreshed {
                parsed: 1,
                reused: 1
            }
        );
        assert_eq!(
            second[0].entries,
            [entry("a.cmd@10")],
            "unchanged, from the cache"
        );
        assert_eq!(
            second[1].entries,
            [entry("b.cmd@20")],
            "changed, read again"
        );
        assert_eq!(reads.get(), 3);

        let (third, _) = cache
            .refresh(&root(), vec![file("a.cmd", 1, 10)], read)
            .unwrap();
        assert_eq!(third.len(), 1);
        assert_eq!(row_count(&cache), 1, "the removed file left the cache");

        cache.forget_root(&root()).unwrap();
        assert_eq!(row_count(&cache), 0);
    }

    #[test]
    fn a_file_that_cant_be_read_is_tried_again() {
        let cache = IndexCache::new(Arc::new(Database::open_in_memory().unwrap()));
        let (read, report) = cache
            .refresh(&root(), vec![file("a.cmd", 1, 10)], |_| None)
            .unwrap();
        assert!(read.is_empty());
        assert_eq!(report.parsed, 1);
        let (_, report) = cache
            .refresh(&root(), vec![file("a.cmd", 1, 10)], |_| Some(vec![]))
            .unwrap();
        assert_eq!(report.parsed, 1);
    }
}
