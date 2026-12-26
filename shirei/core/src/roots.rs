//! The roots: the folders searched for entries, each with its own settings, kept in `settings.json`.

use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::BuildHasher;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::settings::SettingsStore;

/// A root's identity: 8 random hex characters, kept for the root's life, so its history follows it when its folder
/// moves.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RootId(pub String);

/// Where a root's `.shirei.toml` lives: in the root itself, or in the app's data folder for a root that shouldn't hold
/// one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ConfigLocation {
    #[default]
    InRoot,
    InApp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Root {
    pub id: RootId,
    #[ts(type = "string")]
    pub path: PathBuf,
    pub name: String,
    pub enabled: bool,
    /// How many folder levels under the root name a project (`Apps › Tsundoku` is 2).
    pub project_depth: u8,
    pub config_location: ConfigLocation,
}

/// What Settings → Roots changes on a root.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RootChanges {
    /// Empty names the root after its folder again.
    pub name: String,
    pub enabled: bool,
    pub project_depth: u8,
}

/// The deepest project depth offered as a number; anything deeper is All.
pub const MAX_PROJECT_DEPTH: u8 = 4;

/// Project Depth's All: every folder down to the file's is a level of its project (`names::place`). Stored as this
/// number, which no real folder tree reaches.
pub const ALL_PROJECT_DEPTH: u8 = 100;

/// The project depth of a new root: `Apps › Tsundoku` in the Coding folder.
const DEFAULT_PROJECT_DEPTH: u8 = 2;

/// Why a root couldn't be added, changed or removed. The UI words each kind.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum RootError {
    #[error("the folder doesn't exist")]
    NotAFolder,
    #[error("the folder is already the root {root}")]
    AlreadyAdded { root: String },
    #[error("the folder is inside the root {root}")]
    InsideRoot { root: String },
    #[error("the folder holds the root {root}")]
    HoldsRoot { root: String },
    #[error("no such root")]
    UnknownRoot,
    #[error("{detail}")]
    NotSaved { detail: String },
}

/// Adds the folder at `path` as a root, enabled, named after its folder.
pub fn add_root(store: &SettingsStore, path: &Path) -> Result<Root, RootError> {
    if !path.is_dir() {
        return Err(RootError::NotAFolder);
    }
    store
        .update(|settings| {
            check_not_nested(path, &settings.roots)?;
            let root = Root {
                id: new_root_id(&settings.roots),
                path: path.to_path_buf(),
                name: folder_name(path),
                enabled: true,
                project_depth: DEFAULT_PROJECT_DEPTH,
                config_location: ConfigLocation::InRoot,
            };
            settings.roots.push(root.clone());
            Ok(root)
        })
        .map_err(not_saved)?
}

pub fn update_root(
    store: &SettingsStore,
    id: &RootId,
    changes: RootChanges,
) -> Result<Root, RootError> {
    store
        .update(|settings| {
            let root = settings
                .roots
                .iter_mut()
                .find(|root| &root.id == id)
                .ok_or(RootError::UnknownRoot)?;
            let name = changes.name.trim();
            root.name = if name.is_empty() {
                folder_name(&root.path)
            } else {
                name.to_owned()
            };
            root.enabled = changes.enabled;
            root.project_depth = if changes.project_depth > MAX_PROJECT_DEPTH {
                ALL_PROJECT_DEPTH
            } else {
                changes.project_depth
            };
            Ok(root.clone())
        })
        .map_err(not_saved)?
}

pub fn remove_root(store: &SettingsStore, id: &RootId) -> Result<Root, RootError> {
    store
        .update(|settings| {
            let position = settings
                .roots
                .iter()
                .position(|root| &root.id == id)
                .ok_or(RootError::UnknownRoot)?;
            Ok(settings.roots.remove(position))
        })
        .map_err(not_saved)?
}

/// Records where the root's config now lives; moving the file is `ConfigStore::move_to`.
pub fn set_config_location(
    store: &SettingsStore,
    id: &RootId,
    location: ConfigLocation,
) -> Result<Root, RootError> {
    store
        .update(|settings| {
            let root = settings
                .roots
                .iter_mut()
                .find(|root| &root.id == id)
                .ok_or(RootError::UnknownRoot)?;
            root.config_location = location;
            Ok(root.clone())
        })
        .map_err(not_saved)?
}

/// The root with `id`, as the settings hold it now.
pub fn find_root(store: &SettingsStore, id: &RootId) -> Result<Root, RootError> {
    store
        .get()
        .roots
        .into_iter()
        .find(|root| &root.id == id)
        .ok_or(RootError::UnknownRoot)
}

fn not_saved(error: crate::settings::SettingsError) -> RootError {
    RootError::NotSaved {
        detail: error.to_string(),
    }
}

/// Refuses a folder that is a root already, is inside one, or holds one: an entry belongs to one root.
fn check_not_nested(path: &Path, roots: &[Root]) -> Result<(), RootError> {
    let new = comparable(path);
    for root in roots {
        let existing = comparable(&root.path);
        let name = root.name.clone();
        if new == existing {
            return Err(RootError::AlreadyAdded { root: name });
        }
        if new.starts_with(&existing) {
            return Err(RootError::InsideRoot { root: name });
        }
        if existing.starts_with(&new) {
            return Err(RootError::HoldsRoot { root: name });
        }
    }
    Ok(())
}

/// The path as two spellings of the same folder compare equal: through its real name where it exists (no `..`, no
/// junction), and without regard to case, as Windows names files.
fn comparable(path: &Path) -> PathBuf {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    PathBuf::from(real.to_string_lossy().to_lowercase())
}

/// The folder's own name, or the whole path for a drive (`D:\`).
fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// An id no root has yet.
fn new_root_id(roots: &[Root]) -> RootId {
    loop {
        // Each `RandomState` is seeded from the system's random source.
        let random = RandomState::new().hash_one(roots.len()) as u32;
        let id = RootId(format!("{random:08x}"));
        if roots.iter().all(|root| root.id != id) {
            return id;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        folder: tempfile::TempDir,
        store: SettingsStore,
    }

    fn fixture() -> Fixture {
        let folder = tempfile::tempdir().unwrap();
        for name in ["Coding/Apps/Tsundoku", "Other"] {
            fs::create_dir_all(folder.path().join(name)).unwrap();
        }
        let store = SettingsStore::open(folder.path().join("settings.json")).unwrap();
        Fixture { folder, store }
    }

    #[test]
    fn a_new_root_is_named_after_its_folder() {
        let fixture = fixture();
        let root = add_root(&fixture.store, &fixture.folder.path().join("Coding")).unwrap();
        assert_eq!(root.name, "Coding");
        assert_eq!(root.project_depth, 2);
        assert!(root.enabled);
        assert_eq!(root.id.0.len(), 8);
        assert!(
            root.id
                .0
                .chars()
                .all(|character| character.is_ascii_hexdigit())
        );
        assert_eq!(fixture.store.get().roots, [root]);
    }

    #[test]
    fn refuses_a_missing_folder() {
        let fixture = fixture();
        let missing = fixture.folder.path().join("Missing");
        assert_eq!(
            add_root(&fixture.store, &missing),
            Err(RootError::NotAFolder)
        );
    }

    #[test]
    fn refuses_nested_roots_whatever_the_case() {
        let fixture = fixture();
        let path = fixture.folder.path();
        add_root(&fixture.store, &path.join("Coding/Apps")).unwrap();
        let apps = || "Apps".to_owned();
        assert_eq!(
            add_root(&fixture.store, &path.join("coding/apps/Tsundoku")),
            Err(RootError::InsideRoot { root: apps() })
        );
        assert_eq!(
            add_root(&fixture.store, &path.join("CODING")),
            Err(RootError::HoldsRoot { root: apps() })
        );
        assert_eq!(
            add_root(&fixture.store, &path.join("Coding/Apps/../apps")),
            Err(RootError::AlreadyAdded { root: apps() })
        );
        add_root(&fixture.store, &path.join("Other")).unwrap();
        assert_eq!(fixture.store.get().roots.len(), 2);
    }

    #[test]
    fn changes_and_removes_a_root() {
        let fixture = fixture();
        let root = add_root(&fixture.store, &fixture.folder.path().join("Coding")).unwrap();
        let changes = RootChanges {
            name: "  Code  ".into(),
            enabled: false,
            project_depth: 9,
        };
        let changed = update_root(&fixture.store, &root.id, changes).unwrap();
        assert_eq!(
            (
                changed.name.as_str(),
                changed.enabled,
                changed.project_depth
            ),
            ("Code", false, ALL_PROJECT_DEPTH)
        );
        let renamed_back = RootChanges {
            name: String::new(),
            enabled: true,
            project_depth: 0,
        };
        assert_eq!(
            update_root(&fixture.store, &root.id, renamed_back)
                .unwrap()
                .name,
            "Coding"
        );
        remove_root(&fixture.store, &root.id).unwrap();
        assert!(fixture.store.get().roots.is_empty());
        assert_eq!(
            remove_root(&fixture.store, &root.id),
            Err(RootError::UnknownRoot)
        );
    }
}
