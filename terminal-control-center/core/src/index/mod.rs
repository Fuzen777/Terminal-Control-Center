//! The index: every entry of every enabled root, found by a walk, read through the cache, and placed in its project.

pub mod cache;
pub mod names;
pub mod walk;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use globset::GlobSet;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::database::{Database, DatabaseError};
use crate::history::PastRun;
use crate::providers::{self, FoundEntry, ParsedFile, Provider, ProviderId};
use crate::roots::{Root, RootId};
use crate::settings::Sources;
use crate::sync::lock;
use crate::text::decode;
use cache::IndexCache;
use walk::FoundFile;

/// An entry's identity: its root, its path in the root, and the task inside a manifest. In `.tcc.toml` it is written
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
    /// Its latest run, from the history (`History::annotate`).
    pub last_run: Option<PastRun>,
    pub run_count: u32,
}

/// The whole index, as the UI reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct IndexSnapshot {
    pub entries: Vec<Entry>,
    /// The roots being scanned now.
    pub scanning: Vec<RootId>,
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

pub struct Index {
    cache: IndexCache,
    entries: Mutex<HashMap<RootId, Vec<Entry>>>,
    scanning: Mutex<HashSet<RootId>>,
    /// One scan at a time, so two scans of a root never write its cache at once.
    scan_lock: Mutex<()>,
    listener: Arc<dyn IndexListener>,
}

impl Index {
    pub fn new(database: Arc<Database>, listener: Arc<dyn IndexListener>) -> Self {
        Self {
            cache: IndexCache::new(database),
            entries: Mutex::new(HashMap::new()),
            scanning: Mutex::new(HashSet::new()),
            scan_lock: Mutex::new(()),
            listener,
        }
    }

    pub fn snapshot(&self) -> IndexSnapshot {
        let entries = lock(&self.entries).values().flatten().cloned().collect();
        let mut scanning: Vec<RootId> = lock(&self.scanning).iter().cloned().collect();
        scanning.sort();
        IndexSnapshot { entries, scanning }
    }

    /// The entry `key` names, if the index holds it.
    pub fn entry(&self, key: &EntryKey) -> Option<Entry> {
        lock(&self.entries)
            .get(&key.root)?
            .iter()
            .find(|entry| entry.key == *key)
            .cloned()
    }

    /// Finds the root's entries again, reading only the files that changed, and replaces the ones held. A root whose
    /// folder is missing (a drive not plugged in) has no entries, and its cache is kept for when it comes back.
    pub fn rescan(&self, root: &Root, sources: &Sources) -> Result<ScanReport, DatabaseError> {
        let _one_at_a_time = lock(&self.scan_lock);
        let started = Instant::now();
        lock(&self.scanning).insert(root.id.clone());
        self.listener.changed();
        let result = self.scan(root, sources);
        lock(&self.scanning).remove(&root.id);
        let (entries, files, parsed) = match result {
            Ok(scanned) => scanned,
            Err(error) => {
                self.listener.changed();
                return Err(error);
            }
        };
        let report = ScanReport {
            files,
            parsed,
            entries: entries.len(),
            duration: started.elapsed(),
        };
        lock(&self.entries).insert(root.id.clone(), entries);
        self.listener.changed();
        Ok(report)
    }

    /// Drops a root's entries from the list, keeping its cache: a root that was disabled.
    pub fn hide(&self, root: &RootId) {
        lock(&self.entries).remove(root);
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
    ) -> Result<(Vec<Entry>, usize, usize), DatabaseError> {
        if !root.path.is_dir() {
            return Ok((Vec::new(), 0, 0));
        }
        let enabled: Vec<&dyn Provider> = providers::ALL
            .iter()
            .copied()
            .filter(|provider| sources.enabled(provider.id()))
            .collect();
        // Each root's own ignore globs come with its config (`.tcc.toml`).
        let files = walk::walk(&root.path, &enabled, &GlobSet::empty());
        let file_count = files.len();
        let (read_files, refreshed) = self.cache.refresh(&root.id, files, read_entries)?;
        let entries = read_files
            .into_iter()
            .flat_map(|read| {
                let (project, subfolders) = names::place(&read.file.path, root.project_depth);
                read.entries.into_iter().map(move |found| Entry {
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
                    last_run: None,
                    run_count: 0,
                })
            })
            .collect();
        Ok((entries, file_count, refreshed.parsed))
    }
}

/// Reads a file and has its provider parse it; none when it can't be read.
fn read_entries(file: &FoundFile) -> Option<Vec<FoundEntry>> {
    let provider = providers::ALL
        .iter()
        .find(|provider| provider.id() == file.provider)?;
    let text = decode(&fs::read(&file.absolute).ok()?);
    Some(provider.parse(&ParsedFile {
        path: &file.path,
        text: &text,
    }))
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
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            listener.clone(),
        );

        let report = index
            .rescan(&root(folder.path()), &Sources::default())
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

    #[test]
    fn a_second_scan_reads_only_what_changed() {
        let folder = tempfile::tempdir().unwrap();
        write(folder.path(), "A/B/One.cmd", "rem One.");
        write(folder.path(), "A/B/Two.cmd", "rem Two.");
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(CountingListener::default()),
        );
        let root = root(folder.path());
        index.rescan(&root, &Sources::default()).unwrap();
        assert_eq!(index.rescan(&root, &Sources::default()).unwrap().parsed, 0);
        write(folder.path(), "A/B/Two.cmd", "rem Two, longer.");
        assert_eq!(index.rescan(&root, &Sources::default()).unwrap().parsed, 1);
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
            Arc::new(CountingListener::default()),
        );
        let mut sources = Sources::default();
        sources.set(ProviderId::Npm, false);
        let report = index.rescan(&root(folder.path()), &sources).unwrap();
        assert_eq!((report.files, report.parsed, report.entries), (1, 1, 1));
    }

    #[test]
    fn a_missing_folder_has_no_entries() {
        let folder = tempfile::tempdir().unwrap();
        let index = Index::new(
            Arc::new(Database::open_in_memory().unwrap()),
            Arc::new(CountingListener::default()),
        );
        let report = index
            .rescan(&root(&folder.path().join("Unplugged")), &Sources::default())
            .unwrap();
        assert_eq!(report.entries, 0);
        index.forget(&RootId("0123abcd".into())).unwrap();
        assert!(index.snapshot().entries.is_empty());
    }
}
