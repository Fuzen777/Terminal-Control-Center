//! Roots' configs, exposed to the UI: an entry's settings and presets, custom commands, ignore globs, orphaned settings,
//! where a config lives, and the configs that don't parse. Each change is written to the file at once, then applied to
//! the list (`config-error` is sent from `library::ConfigEvents`).

use shirei_core::config::edit::{self, Defaults, Document, Section};
use shirei_core::config::{
    ArgumentPreset, CommandDraft, ConfigError, ConfigWriteError, EntrySetting, RootConfig,
    entry_key,
};
use shirei_core::index::{Entry, EntryKey, OrphanedEntry};
use shirei_core::roots::{self, ConfigLocation, Root, RootId};
use tauri::State;

use crate::library::Library;

fn root_of(library: &Library, id: &RootId) -> Result<Root, ConfigWriteError> {
    library.root(id).map_err(|_| ConfigWriteError::UnknownRoot)
}

/// Applies the config just written to the list.
fn applied(library: &Library, root: &Root, config: &RootConfig) {
    if !library
        .index
        .reconfigure(root, &library.settings.get().sources, config)
    {
        library.refresh_in_background(root.clone());
    }
}

/// Writes `change` to the root's config, then applies it.
pub(crate) fn change_root(
    library: &Library,
    id: &RootId,
    change: impl FnOnce(&mut Document) -> Result<(), edit::EditError>,
) -> Result<(), ConfigWriteError> {
    let root = root_of(library, id)?;
    let ((), config) = library.configs.edit(&root, change)?;
    applied(library, &root, &config);
    Ok(())
}

/// The indexed entry and where its settings go: `commands.<name>` for a custom command, else `entries.<path#task>`.
pub(crate) fn settings_of(
    library: &Library,
    key: &EntryKey,
) -> Result<(Entry, Section, String), ConfigWriteError> {
    let entry = library
        .index
        .entry(key)
        .ok_or(ConfigWriteError::UnknownEntry)?;
    Ok(match (&entry.command, &key.task) {
        (Some(_), Some(name)) => {
            let name = name.clone();
            (entry, Section::Commands, name)
        }
        _ => {
            let name = entry_key(&key.path, key.task.as_deref());
            (entry, Section::Entries, name)
        }
    })
}

#[tauri::command]
pub async fn set_entry_setting(
    library: State<'_, Library>,
    entry: EntryKey,
    setting: EntrySetting,
) -> Result<(), ConfigWriteError> {
    let (found, section, name) = settings_of(&library, &entry)?;
    let ongoing_default = library
        .history
        .ongoing_default(&entry, found.provider, found.ongoing_by_default)
        .unwrap_or(found.ongoing_by_default);
    change_root(&library, &entry.root, |document| {
        let defaults = Defaults {
            confirm: found.confirm_by_default,
            ongoing: ongoing_default,
            mode: found.mode_by_default,
        };
        edit::set_entry_setting(document, section, &name, setting, defaults);
        Ok(())
    })
}

/// Adds a preset to the entry's, or replaces the one with its name.
#[tauri::command]
pub async fn save_preset(
    library: State<'_, Library>,
    entry: EntryKey,
    preset: ArgumentPreset,
) -> Result<(), ConfigWriteError> {
    if preset.name.trim().is_empty() {
        return Err(ConfigWriteError::EmptyName);
    }
    let (_, _, name) = settings_of(&library, &entry)?;
    change_root(&library, &entry.root, |document| {
        edit::save_preset(document, &name, &preset);
        Ok(())
    })
}

#[tauri::command]
pub async fn remove_preset(
    library: State<'_, Library>,
    entry: EntryKey,
    preset: String,
) -> Result<(), ConfigWriteError> {
    let (_, _, name) = settings_of(&library, &entry)?;
    change_root(&library, &entry.root, |document| {
        edit::remove_preset(document, &name, &preset);
        Ok(())
    })
}

/// Writes a custom command; `original` is its name before an edit, none for a new one.
#[tauri::command]
pub async fn save_command(
    library: State<'_, Library>,
    root: RootId,
    original: Option<String>,
    command: CommandDraft,
) -> Result<(), ConfigWriteError> {
    change_root(&library, &root, |document| {
        edit::save_command(document, original.as_deref(), &command)
    })
}

#[tauri::command]
pub async fn remove_command(
    library: State<'_, Library>,
    root: RootId,
    name: String,
) -> Result<(), ConfigWriteError> {
    change_root(&library, &root, |document| {
        edit::remove(document, Section::Commands, &name);
        Ok(())
    })
}

/// The root's ignore globs, as its config has them now.
#[tauri::command]
pub fn ignore_globs(library: State<'_, Library>, root: RootId) -> Vec<String> {
    library.configs.current(&root).ignore
}

/// Replaces the root's ignore globs, then scans it with them.
#[tauri::command]
pub async fn set_ignore_globs(
    library: State<'_, Library>,
    root: RootId,
    globs: Vec<String>,
) -> Result<(), ConfigWriteError> {
    change_root(&library, &root, |document| {
        edit::set_ignore(document, &globs);
        Ok(())
    })
}

/// The settings in the root's config that no indexed entry has, each with the entries it may now be.
#[tauri::command]
pub fn orphaned_entries(
    library: State<'_, Library>,
    root: RootId,
) -> Result<Vec<OrphanedEntry>, ConfigWriteError> {
    let found = root_of(&library, &root)?;
    Ok(library
        .index
        .orphans(&found, &library.configs.current(&root)))
}

/// Gives orphaned settings to the entry `to` names (as the config would).
#[tauri::command]
pub async fn relink_entry(
    library: State<'_, Library>,
    root: RootId,
    from: String,
    to: String,
) -> Result<(), ConfigWriteError> {
    change_root(&library, &root, |document| {
        edit::rename(document, Section::Entries, &from, &to)
    })
}

/// Removes an entry's settings from its root's config: orphaned settings no longer wanted.
#[tauri::command]
pub async fn remove_entry_settings(
    library: State<'_, Library>,
    root: RootId,
    key: String,
) -> Result<(), ConfigWriteError> {
    change_root(&library, &root, |document| {
        edit::remove(document, Section::Entries, &key);
        Ok(())
    })
}

/// Moves the root's config into the root or into the app. When both have one, fails with `BothExist` unless `keep`
/// says which stays.
#[tauri::command]
pub async fn set_config_location(
    library: State<'_, Library>,
    root: RootId,
    location: ConfigLocation,
    keep: Option<ConfigLocation>,
) -> Result<Root, ConfigWriteError> {
    let found = root_of(&library, &root)?;
    library.configs.move_to(&found, location, keep)?;
    let moved =
        roots::set_config_location(&library.settings, &root, location).map_err(|error| {
            ConfigWriteError::NotSaved {
                detail: error.to_string(),
            }
        })?;
    library.refresh(&moved, false);
    Ok(moved)
}

/// Every root's config that doesn't parse now.
#[tauri::command]
pub fn config_errors(library: State<'_, Library>) -> Vec<ConfigError> {
    library.configs.errors()
}
