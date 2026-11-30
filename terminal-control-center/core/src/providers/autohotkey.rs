//! AutoHotkey scripts (`*.ahk`), described by their leading `;` lines. They always run Detached, opened through their
//! file association, so the AutoHotkey launcher picks the version their `#Requires` asks for; running one that is
//! already running reloads it (`#SingleInstance`).

use std::ffi::OsString;
use std::path::Path;

use super::{FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, folder_of, has_extension};
use crate::config::RunMode;
use crate::describe::leading_comment;
use crate::launch::EntryError;
use crate::runner::SpawnSpec;

pub struct AutoHotkey;

impl Provider for AutoHotkey {
    fn id(&self) -> ProviderId {
        ProviderId::AutoHotkey
    }

    fn claims(&self, file_name: &str) -> bool {
        has_extension(file_name, ".ahk")
    }

    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        vec![FoundEntry::script(file.path, describe(file.text))]
    }

    fn default_mode(&self) -> RunMode {
        RunMode::Detached
    }

    fn opens_by_association(&self) -> bool {
        true
    }

    /// The file itself with its arguments, for Windows to open.
    fn spawn_spec(
        &self,
        file: &Path,
        _task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        Ok(SpawnSpec {
            program: file.to_path_buf(),
            arguments: arguments.iter().map(OsString::from).collect(),
            folder: folder_of(file, overrides),
        })
    }
}

/// The leading `;` lines, past the directives that say nothing about the script.
fn describe(text: &str) -> String {
    leading_comment(text, &[";"], |line| {
        let lower = line.to_ascii_lowercase();
        lower.starts_with("#requires") || lower.starts_with("#singleinstance")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_leading_semicolon_lines_past_the_directives() {
        let text = "#Requires AutoHotkey v2.0\r\n#SingleInstance Force\r\n; Typography shortcuts:\r\n; dashes and quotes.\r\n\r\n; Later.\r\n";
        assert_eq!(describe(text), "Typography shortcuts:\ndashes and quotes.");
        assert_eq!(
            describe("; Initial Configuration\n\n#SingleInstance Force\n"),
            "Initial Configuration"
        );
    }

    #[test]
    fn opens_the_file_itself() {
        let file = Path::new(r"C:\Coding\AutoHotkey\Typography.ahk");
        let spec = AutoHotkey
            .spawn_spec(file, None, &[], &RunOverrides::default())
            .unwrap();
        assert_eq!(spec.program, file);
        assert_eq!(spec.folder, Path::new(r"C:\Coding\AutoHotkey"));
        assert!(AutoHotkey.opens_by_association());
    }
}
