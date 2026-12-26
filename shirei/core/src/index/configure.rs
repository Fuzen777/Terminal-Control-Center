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
use crate::icons::model::resolve_custom_icon;
use crate::icons::smart_action_icon;
use crate::providers::ProviderId;
use crate::roots::Root;
use crate::settings::Sources;
use crate::text::first_sentence;

/// Names that sound like something hard to take back.
static ASKS_FIRST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("(?i)deploy|publish|release|delete|remove|uninstall").expect("a valid pattern")
});

/// Commands that keep running indefinitely (dev servers, watchers, live reloaders).
static ONGOING_COMMAND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^|[\s;&|()])(?:nodemon|http-server|live-server|browser-sync|uvicorn|gunicorn|ts-node-dev|(?:tauri|next|nuxt|astro|remix|svelte-kit|wrangler|gatsby|expo|hugo|jekyll)\s+(?:dev|serve|server)|(?:cargo|dotnet|tsx|tsc|jest|vitest|pytest|webpack|esbuild|rollup|parcel|tailwindcss)\b[^\r\n]*(?:\bwatch\b|\bserve\b|--watch\b)|(?:npm|pnpm|yarn|bun)\s+(?:run\s+)?(?:dev|serve|watch|start|preview)\b|flask\s+run\b|python3?\s+-m\s+http\.server\b|ping\s+[^\r\n]*-t\b|--watch\b)",
    )
    .expect("a valid pattern")
});

static VITE_FINITE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bvite\s+(?:build|optimize)\b").expect("a valid pattern"));

static STORYBOOK_FINITE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bstorybook\s+build\b").expect("a valid pattern"));

static VITE_ANY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[\s;&|()])vite(?:[\s;&|()]|$)").expect("a valid pattern")
});

static STORYBOOK_ANY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[\s;&|()])storybook(?:[\s;&|()]|$)").expect("a valid pattern")
});

/// Splits `text` into lowercase ASCII word tokens on separators and camelCase boundaries.
pub(crate) fn name_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = text.chars().collect();
    for (index, &ch) in chars.iter().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            continue;
        }
        let prev = index.checked_sub(1).map(|i| chars[i]);
        let next = chars.get(index + 1).copied();
        let camel_boundary = ch.is_ascii_uppercase()
            && (prev.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit())
                || (prev.is_some_and(|p| p.is_ascii_uppercase())
                    && next.is_some_and(|n| n.is_ascii_lowercase())));
        if camel_boundary && !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
        current.push(ch.to_ascii_lowercase());
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

fn ongoing_name(text: &str) -> bool {
    let tokens = name_tokens(text);
    if tokens.is_empty() {
        return false;
    }
    if tokens.iter().any(|token| {
        matches!(
            token.as_str(),
            "serve" | "server" | "watch" | "storybook" | "listen" | "daemon" | "monitor" | "tail"
        )
    }) {
        return true;
    }
    let has_soft = tokens
        .iter()
        .any(|token| matches!(token.as_str(), "dev" | "start" | "preview" | "live"));
    let has_finite = tokens.iter().any(|token| {
        matches!(
            token.as_str(),
            "build"
                | "check"
                | "lint"
                | "fmt"
                | "format"
                | "clean"
                | "deploy"
                | "publish"
                | "release"
                | "uninstall"
                | "remove"
                | "delete"
                | "prune"
                | "migrate"
                | "bundle"
                | "pack"
                | "compile"
                | "install"
        )
    });
    has_soft && !has_finite
}

fn file_stem_of(path: &str) -> &str {
    let file_name = path.rsplit('/').next().unwrap_or(path);
    file_name
        .rsplit_once('.')
        .map_or(file_name, |(stem, _)| stem)
}

/// Whether `command` invokes a known dev server, watcher, or other ongoing process.
pub fn ongoing_command(command: &str) -> bool {
    let stripped = STORYBOOK_FINITE.replace_all(command, "");
    let stripped = VITE_FINITE.replace_all(&stripped, "");
    if VITE_ANY.is_match(&stripped) || STORYBOOK_ANY.is_match(&stripped) {
        return true;
    }
    // Check non-vite/non-storybook matches against the stripped text so `vite build` never matches.
    let without_finite = VITE_ANY.replace_all(&stripped, "");
    let without_finite = STORYBOOK_ANY.replace_all(&without_finite, "");
    ONGOING_COMMAND.is_match(&without_finite)
}

/// Whether any non-comment line of a script body invokes a known ongoing command.
pub fn ongoing_script_body(text: &str) -> bool {
    text.lines().map(str::trim).any(|line| {
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with(';')
            || line.starts_with('\'')
            || line.starts_with("::")
            || line.starts_with("//")
        {
            return false;
        }
        let lower = line.to_ascii_lowercase();
        if lower == "rem" || lower.starts_with("rem ") || lower.starts_with("rem\t") {
            return false;
        }
        ongoing_command(line)
    })
}

/// Whether an entry defaults to ongoing before run-history learning or `.shirei.toml` overrides.
pub fn ongoing_by_default(
    provider: ProviderId,
    name: &str,
    path: &str,
    body_ongoing: bool,
    command_text: Option<&str>,
) -> bool {
    if provider == ProviderId::Registry {
        return false;
    }
    body_ongoing
        || ongoing_name(name)
        || ongoing_name(file_stem_of(path))
        || command_text.is_some_and(ongoing_command)
}

/// Whether an entry asks before running when its config doesn't say: a registry file, or a name or file stem that
/// sounds like something hard to take back.
pub fn confirm_by_default(provider: ProviderId, name: &str, path: &str) -> bool {
    let stem = file_stem_of(path);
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
    let command_text = (found.provider == ProviderId::Npm).then_some(found.description.as_str());
    let ongoing_by_default = ongoing_by_default(
        found.provider,
        &found.name,
        &found.key.path,
        found.ongoing_by_default,
        command_text,
    );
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
    entry.ongoing = settings.ongoing.unwrap_or(ongoing_by_default);
    entry.ongoing_by_default = ongoing_by_default;
    entry.presets = settings.presets.clone();
    entry.custom_icon = resolve_custom_icon(
        settings.icon.as_deref(),
        settings.icon_color,
        Some(&found.key.root),
    );
    entry.smart_icon =
        smart_action_icon(found.provider, &entry.name, &entry.key.path, command_text);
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
    let ongoing_by_default =
        ongoing_by_default(ProviderId::Custom, name, "", false, Some(&command.run));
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
        ongoing: command.ongoing.unwrap_or(ongoing_by_default),
        ongoing_by_default,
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
            ongoing: command.ongoing,
            icon: command.icon.clone(),
            icon_color: command.icon_color,
            ..EntrySettings::default()
        },
        custom_icon: resolve_custom_icon(
            command.icon.as_deref(),
            command.icon_color,
            Some(&root.id),
        ),
        smart_icon: smart_action_icon(ProviderId::Custom, name, "", Some(&command.run)),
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
    fn ongoing_matches_dev_and_watch_names_with_word_boundaries() {
        for name in ["Dev", "dev", "devServer", "test:watch", "preview", "serve"] {
            assert!(
                ongoing_by_default(ProviderId::Npm, name, "A/package.json", false, None),
                "expected ongoing for {name}"
            );
        }
        assert!(ongoing_by_default(
            ProviderId::Batch,
            "Run",
            "A/Start-Server.cmd",
            false,
            None
        ));
        for name in [
            "Restart Explorer",
            "Preserve",
            "Develop",
            "Check",
            "Build-Portable",
            "build:dev",
            "deploy-dev",
        ] {
            assert!(
                !ongoing_by_default(ProviderId::Batch, name, "A/Check.cmd", false, None),
                "did not expect ongoing for {name}"
            );
        }
        assert!(!ongoing_by_default(
            ProviderId::Registry,
            "dev-server",
            "A/dev.reg",
            true,
            Some("vite")
        ));
    }

    #[test]
    fn ongoing_matches_commands_and_skips_comment_lines() {
        for cmd in [
            "vite",
            "vite --port 5173",
            "vite preview",
            "tauri dev",
            "nodemon src/index.js",
            "cargo watch -x test",
            "npm run dev",
            "dotnet watch run",
            "python -m http.server 8080",
            "ping -t 127.0.0.1",
            "vitest --watch",
        ] {
            assert!(ongoing_command(cmd), "expected ongoing command: {cmd}");
        }
        for cmd in [
            "vite build",
            "vite optimize",
            "storybook build",
            "vitest run",
            "cargo test",
        ] {
            assert!(!ongoing_command(cmd), "expected finite command: {cmd}");
        }
        assert!(!ongoing_script_body(
            "# Runs vite dev later\nrem tauri dev\necho done\n"
        ));
        assert!(ongoing_script_body(
            "@echo off\nrem Starts the app\ncall npm run dev\n"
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
