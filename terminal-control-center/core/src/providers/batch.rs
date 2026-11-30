//! Batch files (`*.cmd`, `*.bat`), described by their leading `rem` or `::` lines.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::{
    FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, argument_list,
    cmd_unsafe_character, folder_of, has_extension,
};
use crate::describe::leading_comment;
use crate::launch::EntryError;
use crate::runner::SpawnSpec;

pub struct Batch;

impl Provider for Batch {
    fn id(&self) -> ProviderId {
        ProviderId::Batch
    }

    fn claims(&self, file_name: &str) -> bool {
        has_extension(file_name, ".cmd") || has_extension(file_name, ".bat")
    }

    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        let description = leading_comment(file.text, &["@rem ", "rem ", "::"], is_setup_line);
        let mut entry = FoundEntry::script(file.path, description);
        entry.wraps = wrapped_script(file.text);
        vec![entry]
    }

    /// `cmd /d /c call .\<name> <arguments…>` in the file's folder. Called by its name alone, so no folder name on the
    /// way can trip `cmd` (`a & b (c)`, `100%`); a name `cmd` would misread is refused.
    fn spawn_spec(
        &self,
        file: &Path,
        _task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        // Run from another folder, it is called by its whole path, which `cmd` must then read right.
        let name = if overrides.folder.is_some() {
            file.to_string_lossy().into_owned()
        } else {
            file.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        if let Some(character) = cmd_unsafe_character(&name) {
            return Err(EntryError::UnsafeName {
                name,
                character: character.to_string(),
            });
        }
        let call = if overrides.folder.is_some() {
            name
        } else {
            format!(".\\{name}")
        };
        Ok(SpawnSpec {
            program: "cmd".into(),
            arguments: argument_list(&["/d", "/c", "call", &call], arguments),
            folder: folder_of(file, overrides),
        })
    }
}

/// A line starting PowerShell on a script beside the batch file, passing on at most the batch file's own arguments:
/// `pwsh -NoProfile -File "%~dp0Restart Explorer.ps1" %*`. Options before `-File` are PowerShell's own.
static STARTS_A_SCRIPT_BESIDE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)^(?:pwsh|powershell)(?:\.exe)?\s(?:.*\s)?-File\s+"%~dp0([^"\\/]+\.ps1)"(?:\s+%\*)?$"#)
        .expect("a valid pattern")
});

/// The PowerShell script a batch file does nothing but start, by its file name: once its comments and the lines that
/// change nothing (`@echo off`, `title`, `setlocal`, `endlocal`, `pause`, `exit`) are left out, exactly one line is
/// left, and it starts the script beside it.
fn wrapped_script(text: &str) -> Option<String> {
    let mut lines = text
        .lines()
        .map(|line| line.trim().trim_start_matches('@').trim())
        .filter(|line| !line.is_empty() && !changes_nothing(line));
    let only = lines.next()?;
    if lines.next().is_some() {
        return None;
    }
    STARTS_A_SCRIPT_BESIDE
        .captures(only)
        .map(|captures| captures[1].to_owned())
}

/// A line of a batch file that neither runs anything nor passes anything on.
fn changes_nothing(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let word = lower.split_whitespace().next().unwrap_or_default();
    lower.starts_with("::")
        || matches!(
            word,
            "rem" | "title" | "setlocal" | "endlocal" | "pause" | "exit"
        )
        || lower == "echo off"
}

/// The lines a batch file starts with before saying what it does: `@echo off`, `setlocal …`, `title …`, `chcp …`.
fn is_setup_line(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let command = lower.strip_prefix('@').unwrap_or(&lower);
    command == "echo off"
        || command == "setlocal"
        || ["setlocal ", "title ", "chcp "]
            .iter()
            .any(|prefix| command.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::tests_support::fixture;

    fn parse(name: &str) -> FoundEntry {
        let text = fixture(name);
        Batch
            .parse(&ParsedFile {
                path: &format!("Apps/Tsundoku/Scripts/{name}"),
                absolute: Path::new(name),
                text: &text,
            })
            .remove(0)
    }

    #[test]
    fn claims_cmd_and_bat_files() {
        assert!(Batch.claims("Check.cmd"));
        assert!(Batch.claims("RUN.BAT"));
        assert!(!Batch.claims("Check.cmd.txt"));
    }

    #[test]
    fn reads_rem_lines_past_the_setup() {
        let entry = parse("rem-with-title.cmd");
        assert_eq!(entry.name, "rem-with-title");
        assert_eq!(
            entry.description,
            "Checks the Rust code's formatting, runs Clippy with warnings as errors and the Rust tests, then \
             type-checks, lints and tests the UI. Stops at the first failure."
        );
        assert_eq!(
            entry.summary,
            "Checks the Rust code's formatting, runs Clippy with warnings as errors and the Rust tests, then \
             type-checks, lints and tests the UI."
        );
    }

    #[test]
    fn run_from_another_folder_it_is_called_by_its_whole_path() {
        let overrides = RunOverrides {
            folder: Some(r"C:\Coding".into()),
            ..RunOverrides::default()
        };
        let spec = Batch
            .spawn_spec(
                Path::new(r"C:\Coding\My Tools\Go.cmd"),
                None,
                &[],
                &overrides,
            )
            .unwrap();
        assert_eq!(spec.folder, Path::new(r"C:\Coding"));
        assert_eq!(spec.arguments[3], r"C:\Coding\My Tools\Go.cmd");
        assert!(
            Batch
                .spawn_spec(Path::new(r"C:&b\Go.cmd"), None, &[], &overrides)
                .is_err()
        );
    }

    #[test]
    fn calls_the_file_by_its_name_from_its_folder() {
        let spec = Batch
            .spawn_spec(
                Path::new(r"C:\Coding\a & b (c)\Deploy Now.cmd"),
                None,
                &["-y".into()],
                &RunOverrides::default(),
            )
            .unwrap();
        assert_eq!(spec.program, Path::new("cmd"));
        assert_eq!(
            spec.arguments,
            ["/d", "/c", "call", r".\Deploy Now.cmd", "-y"].map(std::ffi::OsString::from)
        );
        assert_eq!(spec.folder, Path::new(r"C:\Coding\a & b (c)"));
    }

    #[test]
    fn refuses_a_name_cmd_would_misread() {
        assert_eq!(
            Batch.spawn_spec(
                Path::new(r"C:\a\Fix&Go.cmd"),
                None,
                &[],
                &RunOverrides::default()
            ),
            Err(EntryError::UnsafeName {
                name: "Fix&Go.cmd".into(),
                character: "&".into()
            })
        );
        assert!(
            Batch
                .spawn_spec(
                    Path::new(r"C:\a\100% done.cmd"),
                    None,
                    &[],
                    &RunOverrides::default()
                )
                .is_err()
        );
    }

    #[test]
    fn a_wrapper_names_the_script_it_starts() {
        assert_eq!(
            wrapped_script(&fixture("Restart Explorer.bat")).as_deref(),
            Some("Restart Explorer.ps1")
        );
        assert_eq!(
            wrapped_script(
                "@echo off\nrem Builds.\npwsh -File \"%~dp0Build.ps1\" %*\npause\nexit /b\n"
            )
            .as_deref(),
            Some("Build.ps1")
        );
    }

    #[test]
    fn a_wrapper_passing_more_stays_itself() {
        assert_eq!(wrapped_script(&fixture("start-app-visible.cmd")), None);
        assert_eq!(
            wrapped_script("pwsh -File \"%~dp0Build.ps1\" -Release"),
            None
        );
        assert_eq!(
            wrapped_script(r#"pwsh -File "%~dp0..\Build.ps1""#),
            None,
            "not beside it"
        );
        assert_eq!(wrapped_script("node build.js"), None);
    }

    #[test]
    fn reads_double_colon_lines() {
        assert_eq!(
            parse("double-colon.bat").description,
            "Deletes the empty folders under this one.\n\nAsks first."
        );
    }
}
