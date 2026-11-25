//! Finding the files the enabled providers read under a root, in one parallel walk.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

use globset::GlobSet;
use ignore::{WalkBuilder, WalkState};

use crate::providers::{Provider, ProviderId};
use crate::sync::lock;

/// Folders never entered, whatever their case: dependencies, build output and tooling, which hold thousands of files
/// and no script of the user's.
pub const EXCLUDED_FOLDERS: [&str; 9] = [
    "node_modules",
    ".git",
    "target",
    "dist",
    ".venv",
    "venv",
    "__pycache__",
    "obj",
    ".vscode-test",
];

/// A file an enabled provider reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundFile {
    /// Relative to the root, with forward slashes.
    pub path: String,
    pub absolute: PathBuf,
    pub provider: ProviderId,
    pub size: u64,
    /// In milliseconds since 1970; 0 when it can't be read.
    pub modified: i64,
}

/// Every file under `root` that one of `providers` claims, sorted by path. Excluded folders and those `ignore`
/// matches (relative paths, with forward slashes) are never entered. Only names are looked at until a file is kept.
pub fn walk(root: &Path, providers: &[&dyn Provider], ignore: &GlobSet) -> Vec<FoundFile> {
    let found = Mutex::new(Vec::new());
    if providers.is_empty() {
        return Vec::new();
    }
    let root_for_filter = root.to_path_buf();
    let ignore_for_filter = ignore.clone();
    let walker = WalkBuilder::new(root)
        .standard_filters(false)
        .hidden(false)
        .follow_links(false)
        .filter_entry(move |entry| {
            if entry.depth() == 0 {
                return true;
            }
            let is_folder = entry.file_type().is_some_and(|kind| kind.is_dir());
            if is_folder && is_excluded(&entry.file_name().to_string_lossy()) {
                return false;
            }
            ignore_for_filter.is_empty()
                || relative_path(&root_for_filter, entry.path())
                    .is_none_or(|path| !ignore_for_filter.is_match(path))
        })
        .build_parallel();
    let found_so_far = &found;
    walker.run(|| {
        Box::new(move |entry| {
            let Ok(entry) = entry else {
                // A folder that can't be read (no permission) is left out; the rest of the walk goes on.
                return WalkState::Continue;
            };
            if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                return WalkState::Continue;
            }
            let name = entry.file_name().to_string_lossy();
            let claiming: Vec<ProviderId> = providers
                .iter()
                .filter(|provider| provider.claims(&name))
                .map(|provider| provider.id())
                .collect();
            if claiming.is_empty() {
                return WalkState::Continue;
            }
            let Some(path) = relative_path(root, entry.path()) else {
                return WalkState::Continue;
            };
            let metadata = entry.metadata().ok();
            let size = metadata.as_ref().map_or(0, |metadata| metadata.len());
            let modified = metadata
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |since| since.as_millis() as i64);
            let mut found = lock(found_so_far);
            for provider in claiming {
                found.push(FoundFile {
                    path: path.clone(),
                    absolute: entry.path().to_path_buf(),
                    provider,
                    size,
                    modified,
                });
            }
            WalkState::Continue
        })
    });
    let mut found = found
        .into_inner()
        .unwrap_or_else(|error| error.into_inner());
    found.sort_by(|a, b| a.path.cmp(&b.path).then(a.provider.cmp(&b.provider)));
    found
}

pub fn is_excluded(folder_name: &str) -> bool {
    EXCLUDED_FOLDERS
        .iter()
        .any(|excluded| excluded.eq_ignore_ascii_case(folder_name))
}

/// `path` relative to `root`, with forward slashes.
fn relative_path(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    let parts: Vec<_> = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect();
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{Batch, Npm, PowerShell};
    use std::fs;

    fn tree(files: &[&str]) -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        for file in files {
            let path = folder.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "rem x").unwrap();
        }
        folder
    }

    fn paths(found: &[FoundFile]) -> Vec<&str> {
        found.iter().map(|file| file.path.as_str()).collect()
    }

    #[test]
    fn keeps_only_what_an_enabled_provider_claims() {
        let folder = tree(&[
            "Apps/A/Scripts/Build.ps1",
            "Apps/A/Check.cmd",
            "Apps/A/package.json",
            "Apps/A/notes.md",
        ]);
        let found = walk(folder.path(), &[&PowerShell, &Batch], &GlobSet::empty());
        assert_eq!(
            paths(&found),
            ["Apps/A/Check.cmd", "Apps/A/Scripts/Build.ps1"]
        );
        assert_eq!(found[1].provider, ProviderId::PowerShell);
        assert_eq!(found[1].size, 5);
        assert!(found[1].modified > 0);
    }

    #[test]
    fn never_enters_an_excluded_folder() {
        let folder = tree(&[
            "Apps/A/node_modules/x/package.json",
            "Apps/A/Target/build.cmd",
            "Quartz/.vscode-test/y/package.json",
            "Apps/A/package.json",
            "Apps/.hidden/Run.cmd",
        ]);
        let found = walk(folder.path(), &[&Npm, &Batch], &GlobSet::empty());
        assert_eq!(
            paths(&found),
            ["Apps/.hidden/Run.cmd", "Apps/A/package.json"]
        );
    }

    #[test]
    fn leaves_out_what_the_ignore_globs_match() {
        let folder = tree(&["Apps/A/gradlew.bat", "Apps/A/Run.cmd", "Old/B/Run.cmd"]);
        let mut globs = globset::GlobSetBuilder::new();
        globs.add(globset::Glob::new("**/gradlew.bat").unwrap());
        globs.add(globset::Glob::new("Old").unwrap());
        let found = walk(folder.path(), &[&Batch], &globs.build().unwrap());
        assert_eq!(paths(&found), ["Apps/A/Run.cmd"]);
    }

    #[test]
    fn no_provider_finds_nothing() {
        let folder = tree(&["Run.cmd"]);
        assert!(walk(folder.path(), &[], &GlobSet::empty()).is_empty());
    }
}
