//! The script types: each provider says which files it reads and how a file becomes entries, with their
//! descriptions. A new type is one module here, added to `ALL`.

mod autohotkey;
mod bash;
mod batch;
mod cargo;
mod dotnet;
mod npm;
mod powershell;
mod python;
mod registry;
mod vbscript;

use std::ffi::OsString;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::RunMode;
use crate::launch::EntryError;
use crate::runner::SpawnSpec;

pub use autohotkey::AutoHotkey;
pub use bash::Bash;
pub use batch::Batch;
pub use cargo::Cargo;
pub use dotnet::DotNet;
pub use npm::Npm;
pub use powershell::PowerShell;
pub use python::Python;
pub use registry::Registry;
pub use vbscript::VbScript;

/// A script type, which Settings → Sources switches on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProviderId {
    PowerShell,
    Batch,
    Registry,
    VbScript,
    AutoHotkey,
    Bash,
    Python,
    Npm,
    Cargo,
    DotNet,
    Custom,
}

impl ProviderId {
    /// Every type, in the order Settings lists them.
    pub const ALL: [ProviderId; 11] = [
        ProviderId::PowerShell,
        ProviderId::Batch,
        ProviderId::Registry,
        ProviderId::VbScript,
        ProviderId::AutoHotkey,
        ProviderId::Bash,
        ProviderId::Python,
        ProviderId::Npm,
        ProviderId::Cargo,
        ProviderId::DotNet,
        ProviderId::Custom,
    ];

    /// The name the index cache stores it under, as in `settings.json`.
    pub fn key(self) -> &'static str {
        match self {
            ProviderId::PowerShell => "powerShell",
            ProviderId::Batch => "batch",
            ProviderId::Registry => "registry",
            ProviderId::VbScript => "vbScript",
            ProviderId::AutoHotkey => "autoHotkey",
            ProviderId::Bash => "bash",
            ProviderId::Python => "python",
            ProviderId::Npm => "npm",
            ProviderId::Cargo => "cargo",
            ProviderId::DotNet => "dotNet",
            ProviderId::Custom => "custom",
        }
    }

    /// Whether it is on before the user changes anything: the types most files here are, and none that would crowd
    /// the list with entries few want (every `.py` helper, every crate's `cargo build`).
    pub fn on_by_default(self) -> bool {
        !matches!(
            self,
            ProviderId::Bash | ProviderId::Python | ProviderId::Cargo | ProviderId::DotNet
        )
    }
}

/// A file a provider reads: where it is in its root, and its text.
pub struct ParsedFile<'a> {
    /// Relative to the root, with forward slashes.
    pub path: &'a str,
    /// The whole path, for a provider whose entries depend on the files beside this one (Cargo's `src/main.rs`).
    pub absolute: &'a Path,
    pub text: &'a str,
}

/// What an entry's settings change in how it starts: where it runs, what runs a PowerShell or Python script, and the
/// mode it runs in (VBScript runs with another program in a terminal).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunOverrides {
    pub folder: Option<std::path::PathBuf>,
    pub interpreter: Option<String>,
    pub mode: RunMode,
}

/// An entry as a provider finds it in a file, before the index gives it its root and its place.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundEntry {
    /// The task inside a manifest (an npm script); none for a script, which is one entry.
    pub task: Option<String>,
    pub name: String,
    /// The description's first sentence, for the list.
    pub summary: String,
    pub description: String,
    /// For a batch file that only starts a PowerShell script beside it: that script's file name. The index leaves the
    /// batch file out when it has the script (`Index::scan`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wraps: Option<String>,
    /// For a Cargo task: whether its `Cargo.toml` holds a `[workspace]`, whose folders' own manifests then give no
    /// entries.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub workspace: bool,
    /// The mode this file runs in by default, when it isn't its type's: a registry file that writes outside
    /// `HKEY_CURRENT_USER` is Elevated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<RunMode>,
    /// Whether this entry runs indefinitely by default (a dev server or watcher).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ongoing: bool,
}

impl FoundEntry {
    /// A script's one entry, named after its file, with `description` from its header.
    fn script(path: &str, description: String) -> Self {
        let file_name = path.rsplit('/').next().unwrap_or(path);
        let name = file_name
            .rsplit_once('.')
            .map_or(file_name, |(stem, _)| stem)
            .to_owned();
        Self {
            task: None,
            name,
            summary: crate::text::first_sentence(&description),
            description,
            ..Self::default()
        }
    }

    /// A task with a stock description (`cargo build`, `dotnet test`), named after the task.
    fn stock_task(task: &str, description: &str) -> Self {
        Self {
            task: Some(task.to_owned()),
            name: task.to_owned(),
            summary: crate::text::first_sentence(description),
            description: description.to_owned(),
            ..Self::default()
        }
    }
}

pub trait Provider: Sync {
    fn id(&self) -> ProviderId;
    /// Whether this provider reads a file with this name. Looks at the name only, never the disk.
    fn claims(&self, file_name: &str) -> bool;
    /// The entries a file holds: one for a script, one per task for a manifest.
    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry>;
    /// The mode its entries run in unless their settings say otherwise.
    fn default_mode(&self) -> RunMode {
        RunMode::Terminal
    }
    /// A program its runs need besides the one they start: `npm`, which runs through `cmd`.
    fn needs(&self) -> Option<&'static str> {
        None
    }
    /// Whether its entries start through Windows' file association rather than a program of their own (AutoHotkey):
    /// such a run is always Detached, and its spec's program is the file itself.
    fn opens_by_association(&self) -> bool {
        false
    }
    /// How the entry in `file` (its `task`, for a manifest) starts with `arguments` and its settings' `overrides`.
    fn spawn_spec(
        &self,
        file: &Path,
        task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError>;
}

/// Where the entry in `file` runs: the folder its settings give, else the one holding it.
fn folder_of(file: &Path, overrides: &RunOverrides) -> std::path::PathBuf {
    overrides
        .folder
        .clone()
        .unwrap_or_else(|| file.parent().unwrap_or(file).to_path_buf())
}

/// `fixed` then `arguments`, as a program's argument list.
fn argument_list(fixed: &[&str], arguments: &[String]) -> Vec<OsString> {
    fixed
        .iter()
        .map(OsString::from)
        .chain(arguments.iter().map(OsString::from))
        .collect()
}

/// The character in `text` that `cmd` would read as its own when `text` is one of its arguments, if any. A run's
/// arguments are quoted only when they hold a space (portable-pty), and `cmd` splits an unquoted one at `&`, `(`, `)`,
/// `,`, `;` and `=`; it expands `%` and doubles `^` (after `call`) even inside quotes.
fn cmd_unsafe_character(text: &str) -> Option<char> {
    let quoted = text.chars().any(char::is_whitespace);
    text.chars().find(|&character| {
        matches!(character, '%' | '^')
            || (!quoted && matches!(character, '&' | '(' | ')' | ',' | ';' | '='))
    })
}

/// Every provider of a file type: all but custom commands, which come from the config.
pub static ALL: [&dyn Provider; 10] = [
    &PowerShell,
    &Batch,
    &Registry,
    &VbScript,
    &AutoHotkey,
    &Bash,
    &Python,
    &Npm,
    &Cargo,
    &DotNet,
];

/// The provider of `id`, if it reads files.
pub fn of(id: ProviderId) -> Option<&'static dyn Provider> {
    ALL.iter().copied().find(|provider| provider.id() == id)
}

/// The script's name as its folder's files call it: the part after the last `/`.
fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Whether `file_name` ends with `extension` (with its dot), whatever its case.
fn has_extension(file_name: &str, extension: &str) -> bool {
    file_name.len() > extension.len()
        && file_name
            .get(file_name.len() - extension.len()..)
            .is_some_and(|end| end.eq_ignore_ascii_case(extension))
}

#[cfg(test)]
pub(crate) mod tests_support {
    use std::path::Path;

    /// A file from `tests/fixtures/scripts`, shaped like the real scripts it stands for.
    pub fn fixture(name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/scripts")
            .join(name);
        crate::text::decode(&std::fs::read(path).expect("the fixture exists"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_a_script_after_its_file() {
        let entry = FoundEntry::script(
            "Apps/Tsundoku/Scripts/Check.cmd",
            "Checks. Then more.".into(),
        );
        assert_eq!(entry.name, "Check");
        assert_eq!(entry.summary, "Checks.");
        assert_eq!(entry.task, None);
    }

    #[test]
    fn finds_what_cmd_would_read_as_its_own() {
        assert_eq!(cmd_unsafe_character("Deploy.cmd"), None);
        assert_eq!(cmd_unsafe_character("a&b.cmd"), Some('&'));
        assert_eq!(cmd_unsafe_character("a(b).cmd"), Some('('));
        assert_eq!(cmd_unsafe_character("x y & (z).cmd"), None, "quoted whole");
        assert_eq!(
            cmd_unsafe_character("x 100% y.cmd"),
            Some('%'),
            "expanded even quoted"
        );
        assert_eq!(
            cmd_unsafe_character("x ^ y.cmd"),
            Some('^'),
            "doubled even quoted"
        );
        assert_eq!(cmd_unsafe_character("a!b'c[d].cmd"), None);
    }

    #[test]
    fn matches_extensions_whatever_their_case() {
        assert!(has_extension("Build.PS1", ".ps1"));
        assert!(!has_extension(".ps1", ".ps1"));
        assert!(!has_extension("Build.ps1.txt", ".ps1"));
    }
}
