//! Virtual folders: app-wide groups of entries across roots, combining manual membership with optional
//! case-insensitive glob pattern rules. Stored in `settings.json`.

use std::collections::HashSet;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::icons::model::resolve_custom_icon;
use crate::icons::{IconColor, ResolvedIcon, smart_folder_icon};
use crate::index::{Entry, EntryKey};
use crate::settings::{SettingsError, SettingsStore};

/// A virtual folder's stable id, eight lowercase hex characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VirtualFolderId(pub String);

/// A virtual folder as stored in `settings.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualFolder {
    pub id: VirtualFolderId,
    pub name: String,
    #[serde(default)]
    pub rules: Vec<String>,
    #[serde(default)]
    pub entries: Vec<EntryKey>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub icon_color: Option<IconColor>,
}

/// The editable fields of a virtual folder, sent when creating or updating one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VirtualFolderDraft {
    pub name: String,
    pub rules: Vec<String>,
}

/// A virtual folder resolved against the live index: stale manual references are quietly omitted, while remaining
/// preserved in `settings.json`. Hidden entries are kept here so the UI can honor Show Hidden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResolvedVirtualFolder {
    pub id: VirtualFolderId,
    pub name: String,
    pub rules: Vec<String>,
    pub manual_entries: Vec<EntryKey>,
    pub rule_entries: Vec<EntryKey>,
    pub entries: Vec<EntryKey>,
    pub icon: Option<ResolvedIcon>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum VirtualFolderError {
    EmptyName,
    NameTaken { name: String },
    InvalidPattern { pattern: String, detail: String },
    UnknownFolder,
    NotSaved { detail: String },
}

/// Compiles one glob rule case-insensitively, normalizing Windows backslashes to forward slashes.
fn compile_rule(pattern: &str) -> Result<Glob, VirtualFolderError> {
    let normalized = pattern.replace('\\', "/");
    GlobBuilder::new(&normalized)
        .case_insensitive(true)
        .build()
        .map_err(|error| VirtualFolderError::InvalidPattern {
            pattern: pattern.to_owned(),
            detail: error.to_string(),
        })
}

/// Trims rules, drops blank lines, validates each glob pattern, and removes duplicates while keeping order.
pub fn normalize_rules(rules: &[String]) -> Result<Vec<String>, VirtualFolderError> {
    let mut seen = HashSet::new();
    let mut normalized = Vec::new();
    for raw in rules {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        compile_rule(trimmed)?;
        if seen.insert(trimmed.to_owned()) {
            normalized.push(trimmed.to_owned());
        }
    }
    Ok(normalized)
}

/// Compiles a folder's rules into one `GlobSet`, skipping any invalid pattern from a hand-edited `settings.json`.
fn compile_rule_set_lossy(rules: &[String]) -> GlobSet {
    let mut builder = GlobSetBuilder::new();
    for raw in rules {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(glob) = compile_rule(trimmed) {
            builder.add(glob);
        }
    }
    builder.build().unwrap_or_else(|_| GlobSet::empty())
}

/// Whether `entry` matches any pattern rule by its display name or its root-relative path.
fn entry_matches_rules(entry: &Entry, rules: &GlobSet) -> bool {
    if rules.is_empty() {
        return false;
    }
    rules.is_match(&entry.name) || (!entry.key.path.is_empty() && rules.is_match(&entry.key.path))
}

/// Resolves one virtual folder against the live index entries.
pub fn resolve_virtual_folder(folder: &VirtualFolder, entries: &[Entry]) -> ResolvedVirtualFolder {
    let live_keys: HashSet<&EntryKey> = entries.iter().map(|entry| &entry.key).collect();

    let mut manual_seen = HashSet::new();
    let mut manual_entries = Vec::new();
    for key in &folder.entries {
        if live_keys.contains(key) && manual_seen.insert(key) {
            manual_entries.push(key.clone());
        }
    }

    let rule_set = compile_rule_set_lossy(&folder.rules);
    let mut rule_seen = HashSet::new();
    let mut rule_entries = Vec::new();
    if !rule_set.is_empty() {
        for entry in entries {
            if entry_matches_rules(entry, &rule_set) && rule_seen.insert(&entry.key) {
                rule_entries.push(entry.key.clone());
            }
        }
    }

    let mut union_seen = HashSet::new();
    let mut union_entries = Vec::new();
    for key in manual_entries.iter().chain(rule_entries.iter()) {
        if union_seen.insert(key) {
            union_entries.push(key.clone());
        }
    }

    let icon = resolve_custom_icon(folder.icon.as_deref(), folder.icon_color, None)
        .or_else(|| smart_folder_icon(&folder.name));

    ResolvedVirtualFolder {
        id: folder.id.clone(),
        name: folder.name.clone(),
        rules: folder.rules.clone(),
        manual_entries,
        rule_entries,
        entries: union_entries,
        icon,
    }
}

/// Resolves all virtual folders against the live index entries.
pub fn resolve_virtual_folders(
    folders: &[VirtualFolder],
    entries: &[Entry],
) -> Vec<ResolvedVirtualFolder> {
    folders
        .iter()
        .map(|folder| resolve_virtual_folder(folder, entries))
        .collect()
}

pub fn create_virtual_folder(
    store: &SettingsStore,
    draft: VirtualFolderDraft,
) -> Result<VirtualFolder, VirtualFolderError> {
    let rules = normalize_rules(&draft.rules)?;
    store
        .update(|settings| {
            let name = validate_name(&draft.name, &settings.virtual_folders, None)?;
            let folder = VirtualFolder {
                id: new_virtual_folder_id(&settings.virtual_folders),
                name,
                rules,
                entries: Vec::new(),
                icon: None,
                icon_color: None,
            };
            settings.virtual_folders.push(folder.clone());
            Ok(folder)
        })
        .map_err(not_saved)?
}

pub fn update_virtual_folder(
    store: &SettingsStore,
    id: &VirtualFolderId,
    draft: VirtualFolderDraft,
) -> Result<VirtualFolder, VirtualFolderError> {
    let rules = normalize_rules(&draft.rules)?;
    store
        .update(|settings| {
            let name = validate_name(&draft.name, &settings.virtual_folders, Some(id))?;
            let folder = settings
                .virtual_folders
                .iter_mut()
                .find(|folder| &folder.id == id)
                .ok_or(VirtualFolderError::UnknownFolder)?;
            folder.name = name;
            folder.rules = rules;
            Ok(folder.clone())
        })
        .map_err(not_saved)?
}

pub fn rename_virtual_folder(
    store: &SettingsStore,
    id: &VirtualFolderId,
    name: &str,
) -> Result<VirtualFolder, VirtualFolderError> {
    store
        .update(|settings| {
            let valid_name = validate_name(name, &settings.virtual_folders, Some(id))?;
            let folder = settings
                .virtual_folders
                .iter_mut()
                .find(|folder| &folder.id == id)
                .ok_or(VirtualFolderError::UnknownFolder)?;
            folder.name = valid_name;
            Ok(folder.clone())
        })
        .map_err(not_saved)?
}

pub fn delete_virtual_folder(
    store: &SettingsStore,
    id: &VirtualFolderId,
) -> Result<(), VirtualFolderError> {
    store
        .update(|settings| {
            let before = settings.virtual_folders.len();
            settings.virtual_folders.retain(|folder| &folder.id != id);
            if settings.virtual_folders.len() == before {
                return Err(VirtualFolderError::UnknownFolder);
            }
            Ok(())
        })
        .map_err(not_saved)?
}

pub fn set_virtual_folder_entry(
    store: &SettingsStore,
    id: &VirtualFolderId,
    entry: EntryKey,
    member: bool,
) -> Result<VirtualFolder, VirtualFolderError> {
    store
        .update(|settings| {
            let folder = settings
                .virtual_folders
                .iter_mut()
                .find(|folder| &folder.id == id)
                .ok_or(VirtualFolderError::UnknownFolder)?;
            if member {
                if !folder.entries.contains(&entry) {
                    folder.entries.push(entry);
                }
            } else {
                folder.entries.retain(|existing| existing != &entry);
            }
            Ok(folder.clone())
        })
        .map_err(not_saved)?
}

/// Sets or clears a virtual folder's custom icon and optional badge color in `settings.json`.
pub fn set_virtual_folder_icon(
    store: &SettingsStore,
    id: &VirtualFolderId,
    icon: Option<String>,
    icon_color: Option<IconColor>,
) -> Result<VirtualFolder, VirtualFolderError> {
    let cleaned_icon = icon
        .map(|raw| raw.trim().to_owned())
        .filter(|raw| !raw.is_empty());
    let cleaned_color = cleaned_icon.is_some().then_some(icon_color).flatten();
    store
        .update(|settings| {
            let folder = settings
                .virtual_folders
                .iter_mut()
                .find(|folder| &folder.id == id)
                .ok_or(VirtualFolderError::UnknownFolder)?;
            folder.icon = cleaned_icon;
            folder.icon_color = cleaned_color;
            Ok(folder.clone())
        })
        .map_err(not_saved)?
}

fn validate_name(
    raw: &str,
    existing: &[VirtualFolder],
    ignore: Option<&VirtualFolderId>,
) -> Result<String, VirtualFolderError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(VirtualFolderError::EmptyName);
    }
    let lowered = trimmed.to_lowercase();
    let taken = existing.iter().any(|folder| {
        ignore.is_none_or(|ignored| &folder.id != ignored) && folder.name.to_lowercase() == lowered
    });
    if taken {
        return Err(VirtualFolderError::NameTaken {
            name: trimmed.to_owned(),
        });
    }
    Ok(trimmed.to_owned())
}

fn new_virtual_folder_id(folders: &[VirtualFolder]) -> VirtualFolderId {
    loop {
        let random = RandomState::new().hash_one(folders.len()) as u32;
        let id = VirtualFolderId(format!("{random:08x}"));
        if folders.iter().all(|folder| folder.id != id) {
            return id;
        }
    }
}

fn not_saved(error: SettingsError) -> VirtualFolderError {
    VirtualFolderError::NotSaved {
        detail: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{EntrySettings, RunMode};
    use crate::providers::ProviderId;
    use crate::roots::RootId;

    fn store_in(folder: &tempfile::TempDir) -> SettingsStore {
        SettingsStore::open(folder.path().join("settings.json")).unwrap()
    }

    fn key(root: &str, path: &str, task: Option<&str>) -> EntryKey {
        EntryKey {
            root: RootId(root.into()),
            path: path.into(),
            task: task.map(str::to_owned),
        }
    }

    fn entry(root: &str, path: &str, name: &str, task: Option<&str>, hidden: bool) -> Entry {
        Entry {
            key: key(root, path, task),
            provider: if task.is_some() && path.is_empty() {
                ProviderId::Custom
            } else {
                ProviderId::Batch
            },
            name: name.into(),
            project: Vec::new(),
            subfolders: Vec::new(),
            summary: String::new(),
            description: String::new(),
            mode: RunMode::Terminal,
            confirm: false,
            ongoing: false,
            favorite: false,
            hidden,
            presets: Vec::new(),
            settings: EntrySettings::default(),
            custom_icon: None,
            smart_icon: None,
            command: None,
            confirm_by_default: false,
            ongoing_by_default: false,
            mode_by_default: RunMode::Terminal,
            registry_status: None,
            last_run: None,
            run_count: 0,
        }
    }

    #[test]
    fn creates_updates_renames_deletes_and_persists_folders() {
        let dir = tempfile::tempdir().unwrap();
        let store = store_in(&dir);
        let created = create_virtual_folder(
            &store,
            VirtualFolderDraft {
                name: "  Build Portable  ".into(),
                rules: vec![
                    " *Build-Portable* ".into(),
                    "".into(),
                    "*Build-Portable*".into(),
                ],
            },
        )
        .unwrap();
        assert_eq!(created.id.0.len(), 8);
        assert!(created.id.0.chars().all(|ch| ch.is_ascii_hexdigit()));
        assert_eq!(created.name, "Build Portable");
        assert_eq!(created.rules, ["*Build-Portable*"]);
        assert!(created.entries.is_empty());

        let manual = key("root1", "Tools/Cleanup.cmd", None);
        let with_entry =
            set_virtual_folder_entry(&store, &created.id, manual.clone(), true).unwrap();
        assert_eq!(with_entry.entries, std::slice::from_ref(&manual));
        // Idempotent add.
        let again = set_virtual_folder_entry(&store, &created.id, manual.clone(), true).unwrap();
        assert_eq!(again.entries, std::slice::from_ref(&manual));

        // Update preserves manual entries and allows same name with different case.
        let updated = update_virtual_folder(
            &store,
            &created.id,
            VirtualFolderDraft {
                name: "build portable".into(),
                rules: vec!["Apps\\**\\*.cmd".into()],
            },
        )
        .unwrap();
        assert_eq!(updated.name, "build portable");
        assert_eq!(updated.rules, ["Apps\\**\\*.cmd"]);
        assert_eq!(updated.entries, std::slice::from_ref(&manual));

        let renamed = rename_virtual_folder(&store, &created.id, "Portable Builds").unwrap();
        assert_eq!(renamed.name, "Portable Builds");

        // Reopen from disk.
        let reopened = store_in(&dir);
        assert_eq!(
            reopened.get().virtual_folders,
            std::slice::from_ref(&renamed)
        );

        let removed = set_virtual_folder_entry(&store, &created.id, manual, false).unwrap();
        assert!(removed.entries.is_empty());
        // Idempotent remove.
        let removed_again = set_virtual_folder_entry(
            &store,
            &created.id,
            key("root1", "Tools/Cleanup.cmd", None),
            false,
        )
        .unwrap();
        assert!(removed_again.entries.is_empty());

        delete_virtual_folder(&store, &created.id).unwrap();
        assert!(store_in(&dir).get().virtual_folders.is_empty());
        assert_eq!(
            delete_virtual_folder(&store, &created.id),
            Err(VirtualFolderError::UnknownFolder)
        );
    }

    #[test]
    fn rejects_empty_duplicate_names_and_invalid_patterns() {
        let dir = tempfile::tempdir().unwrap();
        let store = store_in(&dir);
        assert_eq!(
            create_virtual_folder(
                &store,
                VirtualFolderDraft {
                    name: "   ".into(),
                    rules: vec![],
                }
            ),
            Err(VirtualFolderError::EmptyName)
        );

        let first = create_virtual_folder(
            &store,
            VirtualFolderDraft {
                name: "Releases".into(),
                rules: vec![],
            },
        )
        .unwrap();

        assert_eq!(
            create_virtual_folder(
                &store,
                VirtualFolderDraft {
                    name: "releases".into(),
                    rules: vec![],
                }
            ),
            Err(VirtualFolderError::NameTaken {
                name: "releases".into()
            })
        );

        let invalid = create_virtual_folder(
            &store,
            VirtualFolderDraft {
                name: "Broken".into(),
                rules: vec!["[unclosed".into()],
            },
        );
        assert!(matches!(
            invalid,
            Err(VirtualFolderError::InvalidPattern { pattern, .. }) if pattern == "[unclosed"
        ));

        let unknown = VirtualFolderId("deadbeef".into());
        assert_eq!(
            rename_virtual_folder(&store, &unknown, "Other"),
            Err(VirtualFolderError::UnknownFolder)
        );
        assert_eq!(
            set_virtual_folder_entry(&store, &unknown, key("r", "a.cmd", None), true),
            Err(VirtualFolderError::UnknownFolder)
        );

        let second = create_virtual_folder(
            &store,
            VirtualFolderDraft {
                name: "Tools".into(),
                rules: vec![],
            },
        )
        .unwrap();
        assert_eq!(
            rename_virtual_folder(&store, &second.id, "RELEASES"),
            Err(VirtualFolderError::NameTaken {
                name: "RELEASES".into()
            })
        );
        assert_eq!(
            rename_virtual_folder(&store, &first.id, "RELEASES")
                .unwrap()
                .name,
            "RELEASES"
        );
    }

    #[test]
    fn resolves_case_insensitive_rules_unions_manual_entries_and_omits_stale_refs() {
        let entries = vec![
            entry(
                "a",
                "Apps/One/Alpha - Build-Portable.cmd",
                "Alpha - Build-Portable",
                None,
                false,
            ),
            entry(
                "b",
                "Tools/Beta - build-portable.ps1",
                "Beta - build-portable",
                None,
                true,
            ),
            entry("a", "Apps/Two/Check.cmd", "Check", None, false),
            entry(
                "a",
                "",
                "Build-Portable Custom",
                Some("Build-Portable Custom"),
                false,
            ),
        ];
        let alpha = entries[0].key.clone();
        let beta = entries[1].key.clone();
        let check = entries[2].key.clone();
        let custom = entries[3].key.clone();
        let stale = key("deleted", "Old/Missing.cmd", None);

        let folder = VirtualFolder {
            id: VirtualFolderId("01234567".into()),
            name: "Builds".into(),
            rules: vec![
                "*build-portable*".into(),
                "Apps\\Two\\*.cmd".into(),
                "[broken".into(),
            ],
            entries: vec![alpha.clone(), stale.clone(), check.clone()],
            icon: None,
            icon_color: None,
        };

        let resolved = resolve_virtual_folder(&folder, &entries);
        // Stale ref is omitted; hidden rule match (beta) is kept for Show Hidden filtering in the UI.
        assert_eq!(resolved.manual_entries, [alpha.clone(), check.clone()]);
        assert_eq!(
            resolved.rule_entries,
            [alpha.clone(), beta.clone(), check.clone(), custom.clone()]
        );
        // Union is deduplicated and preserves manual-first order.
        assert_eq!(resolved.entries, [alpha, check, beta, custom]);
        // Original stored refs stay untouched.
        assert!(folder.entries.contains(&stale));
    }
}
