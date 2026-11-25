//! The script types: each provider says which files it reads and how a file becomes entries, with their
//! descriptions. A new type is one module here, added to `ALL`.

mod batch;
mod npm;
mod powershell;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use batch::Batch;
pub use npm::Npm;
pub use powershell::PowerShell;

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
    pub text: &'a str,
}

/// An entry as a provider finds it in a file, before the index gives it its root and its place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundEntry {
    /// The task inside a manifest (an npm script); none for a script, which is one entry.
    pub task: Option<String>,
    pub name: String,
    /// The description's first sentence, for the list.
    pub summary: String,
    pub description: String,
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
        }
    }
}

pub trait Provider: Sync {
    fn id(&self) -> ProviderId;
    /// Whether this provider reads a file with this name. Looks at the name only, never the disk.
    fn claims(&self, file_name: &str) -> bool;
    /// The entries a file holds: one for a script, one per task for a manifest.
    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry>;
}

/// Every provider built so far.
pub static ALL: [&dyn Provider; 3] = [&PowerShell, &Batch, &Npm];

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
    fn matches_extensions_whatever_their_case() {
        assert!(has_extension("Build.PS1", ".ps1"));
        assert!(!has_extension(".ps1", ".ps1"));
        assert!(!has_extension("Build.ps1.txt", ".ps1"));
    }
}
