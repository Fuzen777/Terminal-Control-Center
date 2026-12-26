//! What a root's `.shirei.toml` holds, as PROJECT.md → Data and State → Root Config describes it. Keys this version
//! doesn't know are ignored, so a file written by a later version still reads.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::icons::IconColor;

/// How an entry runs: in a tab, with no console, or elevated.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RunMode {
    #[default]
    Terminal,
    Detached,
    Elevated,
}

/// Arguments saved under a name, offered beside the Arguments field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArgumentPreset {
    pub name: String,
    pub args: String,
}

/// An entry's settings as the file writes them: `[entries."path#task"]`. A key left out takes its default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct EntrySettings {
    pub name: Option<String>,
    pub description: Option<String>,
    pub favorite: bool,
    pub hidden: bool,
    /// The folder it runs in: relative to the root, or absolute.
    pub folder: Option<String>,
    pub mode: Option<RunMode>,
    /// The program a PowerShell script runs with, in place of `pwsh`.
    pub interpreter: Option<String>,
    pub confirm: Option<bool>,
    pub ongoing: Option<bool>,
    pub presets: Vec<ArgumentPreset>,
    pub icon: Option<String>,
    pub icon_color: Option<IconColor>,
}

/// A custom command: `[commands."Name"]`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CommandSettings {
    /// What PowerShell runs.
    pub run: String,
    /// Where: relative to the root (`.` is the root itself), or absolute.
    pub folder: Option<String>,
    pub description: Option<String>,
    pub favorite: bool,
    pub hidden: bool,
    pub mode: Option<RunMode>,
    pub confirm: Option<bool>,
    pub ongoing: Option<bool>,
    pub icon: Option<String>,
    pub icon_color: Option<IconColor>,
}

/// A folder or project's settings: `[folders."Apps/Shirei"]` (or `"."` for the root itself).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FolderSettings {
    pub icon: Option<String>,
    pub icon_color: Option<IconColor>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct RootConfig {
    /// Globs, relative to the root with forward slashes, left out of the index.
    pub ignore: Vec<String>,
    /// Types switched on or off for this root, by their `ProviderId::key`, over Settings → Sources.
    pub types: BTreeMap<String, bool>,
    /// By `path` or `path#task`.
    pub entries: BTreeMap<String, EntrySettings>,
    /// By name.
    pub commands: BTreeMap<String, CommandSettings>,
    /// By forward-slash path relative to the root, or `"."` for the root itself.
    pub folders: BTreeMap<String, FolderSettings>,
}

/// How an entry is named in the file: `path`, or `path#task` for a task inside a manifest.
pub fn entry_key(path: &str, task: Option<&str>) -> String {
    match task {
        Some(task) => format!("{path}#{task}"),
        None => path.to_owned(),
    }
}

/// The path and task a key of `entries` names. The first `#` ends the path: a path holding one can't be named.
pub fn split_entry_key(key: &str) -> (&str, Option<&str>) {
    match key.split_once('#') {
        Some((path, task)) => (path, Some(task)),
        None => (key, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_example_of_project_md() {
        let config: RootConfig = toml::from_str(
            r#"
ignore = ["Quartz/.vscode-test/**", "**/gradlew.bat"]
fromTheFuture = 1

[types]
python = false

[entries."Apps/Tsundoku/Scripts/Check.cmd"]
favorite = true

[entries."Apps/Kotodama/kotodama/scripts/release.ps1"]
description = "Tags, pushes, builds, installs and restarts."
confirm = true
mode = "elevated"
presets = [{ name = "Dry Run", args = "-DryRun" }]

[commands."Pull Workspace"]
run = "git pull"
folder = "."
"#,
        )
        .unwrap();
        assert_eq!(config.ignore.len(), 2);
        assert_eq!(config.types.get("python"), Some(&false));
        assert!(config.entries["Apps/Tsundoku/Scripts/Check.cmd"].favorite);
        let release = &config.entries["Apps/Kotodama/kotodama/scripts/release.ps1"];
        assert_eq!(release.confirm, Some(true));
        assert_eq!(release.mode, Some(RunMode::Elevated));
        assert_eq!(release.presets[0].args, "-DryRun");
        assert_eq!(config.commands["Pull Workspace"].run, "git pull");
    }

    #[test]
    fn names_entries_with_their_task() {
        assert_eq!(
            entry_key("a/package.json", Some("dev")),
            "a/package.json#dev"
        );
        assert_eq!(
            split_entry_key("a/package.json#dev"),
            ("a/package.json", Some("dev"))
        );
        assert_eq!(split_entry_key("a/Run.cmd"), ("a/Run.cmd", None));
    }
}
