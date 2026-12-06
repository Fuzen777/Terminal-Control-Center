//! A root's config laid over the entries its scan found: names, descriptions, favorites, hiding, modes, confirmations
//! and presets, the custom commands, and the settings left without an entry.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

use globset::{Glob, GlobSet, GlobSetBuilder};
use regex::Regex;
use serde::Serialize;
use ts_rs::TS;

use super::{CustomCommand, Entry, EntryKey, names};
use crate::config::{
    CommandSettings, EntrySettings, RootConfig, RunMode, entry_key, split_entry_key,
};
use crate::providers::ProviderId;
use crate::roots::Root;
use crate::settings::Sources;
use crate::text::first_sentence;

/// Names that sound like something hard to take back.
static ASKS_FIRST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("(?i)deploy|publish|release|delete|remove|uninstall").expect("a valid pattern")
});

/// Whether an entry asks before running when its config doesn't say: a registry file, or a name or file stem that
/// sounds like something hard to take back.
pub fn confirm_by_default(provider: ProviderId, name: &str, path: &str) -> bool {
    let file_name = path.rsplit('/').next().unwrap_or(path);
    let stem = file_name
        .rsplit_once('.')
        .map_or(file_name, |(stem, _)| stem);
    provider == ProviderId::Registry || ASKS_FIRST.is_match(name) || ASKS_FIRST.is_match(stem)
}

/// The root's ignore globs as one set. A glob that doesn't parse is left out.
pub fn ignore_set(globs: &[String]) -> GlobSet {
    let mut builder = GlobSetBuilder::new();
    for glob in globs {
        if let Ok(glob) = Glob::new(glob.trim()) {
            builder.add(glob);
        }
    }
    builder.build().unwrap_or_else(|_| GlobSet::empty())
}

/// An entry found by the scan with its settings applied.
fn apply(found: &Entry, settings: Option<&EntrySettings>) -> Entry {
    let settings = settings.cloned().unwrap_or_default();
    let confirm_by_default = confirm_by_default(found.provider, &found.name, &found.key.path);
    let mut entry = found.clone();
    if let Some(name) = settings
        .name
        .as_deref()
        .filter(|name| !name.trim().is_empty())
    {
        entry.name = name.to_owned();
    }
    if let Some(description) = settings
        .description
        .as_deref()
        .filter(|text| !text.trim().is_empty())
    {
        entry.summary = first_sentence(description);
        entry.description = description.to_owned();
    }
    entry.favorite = settings.favorite;
    entry.hidden = settings.hidden;
    entry.mode = settings.mode.unwrap_or(found.mode_by_default);
    entry.confirm = settings.confirm.unwrap_or(confirm_by_default);
    entry.confirm_by_default = confirm_by_default;
    entry.presets = settings.presets.clone();
    entry.settings = settings;
    entry
}

/// The folders of a custom command's folder that place it, as a file's would: none for the root or an absolute one.
fn command_place(folder: &str, project_depth: u8) -> (Vec<String>, Vec<String>) {
    let folder = folder.trim().replace('\\', "/");
    let folder = folder.trim_matches('/');
    if folder.is_empty() || folder == "." || Path::new(folder).is_absolute() || folder.contains(':')
    {
        return (Vec::new(), Vec::new());
    }
    names::place(&format!("{folder}/command"), project_depth)
}

fn command_entry(root: &Root, name: &str, command: &CommandSettings) -> Entry {
    let folder = command.folder.clone().unwrap_or_default();
    let (project, subfolders) = command_place(&folder, root.project_depth);
    let description = command.description.clone().unwrap_or_default();
    let confirm_by_default = confirm_by_default(ProviderId::Custom, name, "");
    Entry {
        key: EntryKey {
            root: root.id.clone(),
            path: String::new(),
            task: Some(name.to_owned()),
        },
        provider: ProviderId::Custom,
        name: name.to_owned(),
        project,
        subfolders,
        summary: first_sentence(&description),
        description: description.clone(),
        mode: command.mode.unwrap_or_default(),
        confirm: command.confirm.unwrap_or(confirm_by_default),
        confirm_by_default,
        mode_by_default: RunMode::Terminal,
        registry_status: None,
        favorite: command.favorite,
        hidden: command.hidden,
        presets: Vec::new(),
        settings: EntrySettings {
            description: command.description.clone(),
            favorite: command.favorite,
            hidden: command.hidden,
            mode: command.mode,
            confirm: command.confirm,
            ..EntrySettings::default()
        },
        command: Some(CustomCommand {
            run: command.run.clone(),
            folder,
        }),
        last_run: None,
        run_count: 0,
    }
}

/// The root's entries as the list shows them: the scan's, with their settings, then its custom commands when that type
/// is on.
pub fn configure(
    root: &Root,
    found: &[Entry],
    config: &RootConfig,
    sources: &Sources,
) -> Vec<Entry> {
    let mut entries: Vec<Entry> = found
        .iter()
        .map(|entry| {
            let key = entry_key(&entry.key.path, entry.key.task.as_deref());
            apply(entry, config.entries.get(&key))
        })
        .collect();
    if sources.enabled(ProviderId::Custom) {
        entries.extend(
            config
                .commands
                .iter()
                .filter(|(_, command)| !command.run.trim().is_empty())
                .map(|(name, command)| command_entry(root, name, command)),
        );
    }
    entries
}

/// Settings in a root's config whose entry the index doesn't have: its file was renamed, moved or deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OrphanedEntry {
    /// As the config names it: `path` or `path#task`.
    pub key: String,
    /// Indexed entries with the same file name (and task), as the config would name them: likely where it went.
    pub candidates: Vec<String>,
}

/// The settings of `config` that no entry found by the scan has. Settings for a file that is still there but wasn't
/// indexed (its type is off, or an ignore glob leaves it out) aren't orphaned.
pub fn orphans(root: &Root, found: &[Entry], config: &RootConfig) -> Vec<OrphanedEntry> {
    let indexed: HashSet<String> = found
        .iter()
        .map(|entry| entry_key(&entry.key.path, entry.key.task.as_deref()))
        .collect();
    let indexed_paths: HashSet<&str> = found.iter().map(|entry| entry.key.path.as_str()).collect();
    config
        .entries
        .keys()
        .filter(|key| !indexed.contains(*key))
        .filter_map(|key| {
            let (path, task) = split_entry_key(key);
            let file = path
                .split('/')
                .fold(root.path.clone(), |file, part| file.join(part));
            // The file is there and the index has none of it: left out on purpose, not gone.
            if file.is_file() && !indexed_paths.contains(path) {
                return None;
            }
            let (folder, file_name) = path.rsplit_once('/').unwrap_or(("", path));
            let extension = file_name.rsplit_once('.').map(|(_, extension)| extension);
            let mut candidates: Vec<String> = found
                .iter()
                .filter(|entry| {
                    let (entry_folder, entry_name) = entry
                        .key
                        .path
                        .rsplit_once('/')
                        .unwrap_or(("", &entry.key.path));
                    // Moved: the same name elsewhere. Renamed: another file of its type in its folder.
                    let moved = entry_name == file_name;
                    let renamed = entry_folder == folder
                        && entry_name.rsplit_once('.').map(|(_, extension)| extension) == extension;
                    entry.key.task.as_deref() == task && (moved || renamed)
                })
                .map(|entry| entry_key(&entry.key.path, entry.key.task.as_deref()))
                .filter(|candidate| !config.entries.contains_key(candidate))
                .collect();
            candidates.sort();
            Some(OrphanedEntry {
                key: key.clone(),
                candidates,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirm_defaults_to_names_that_sound_final() {
        assert!(confirm_by_default(
            ProviderId::Batch,
            "Deploy",
            "A/Deploy.cmd"
        ));
        assert!(confirm_by_default(
            ProviderId::Npm,
            "publish",
            "A/package.json"
        ));
        assert!(confirm_by_default(
            ProviderId::PowerShell,
            "Make",
            "A/Release-All.ps1"
        ));
        assert!(confirm_by_default(
            ProviderId::Batch,
            "Clean",
            "A/Uninstall.cmd"
        ));
        assert!(confirm_by_default(
            ProviderId::Registry,
            "Theme",
            "A/Theme.reg"
        ));
        assert!(!confirm_by_default(
            ProviderId::Batch,
            "Check",
            "A/Check.cmd"
        ));
    }

    #[test]
    fn places_a_command_by_its_folder() {
        assert_eq!(command_place(".", 2), (vec![], vec![]));
        assert_eq!(command_place(r"C:\Tools", 2), (vec![], vec![]));
        assert_eq!(
            command_place(r"Apps\Tsundoku\tools", 2).0,
            ["Apps".to_owned(), "Tsundoku".to_owned()]
        );
    }
}
