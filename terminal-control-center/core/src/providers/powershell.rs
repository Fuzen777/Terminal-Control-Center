//! PowerShell scripts (`*.ps1`), described by their comment-based help or their leading `#` lines.

use std::ffi::OsString;
use std::path::Path;

use super::{
    FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, argument_list, folder_of,
    has_extension,
};
use crate::describe::{join_comment_lines, leading_comment};
use crate::launch::EntryError;
use crate::runner::SpawnSpec;

pub struct PowerShell;

impl Provider for PowerShell {
    fn id(&self) -> ProviderId {
        ProviderId::PowerShell
    }

    fn claims(&self, file_name: &str) -> bool {
        has_extension(file_name, ".ps1")
    }

    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        vec![FoundEntry::script(file.path, describe(file.text))]
    }

    /// `pwsh -NoProfile -ExecutionPolicy Bypass -File <file> <arguments…>` in the file's folder, or with the interpreter
    /// and in the folder its settings give.
    fn spawn_spec(
        &self,
        file: &Path,
        _task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        let mut list = argument_list(&["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"], &[]);
        list.push(OsString::from(file));
        list.extend(arguments.iter().map(OsString::from));
        Ok(SpawnSpec {
            program: overrides.interpreter.as_deref().unwrap_or("pwsh").into(),
            arguments: list,
            folder: folder_of(file, overrides),
        })
    }
}

/// Lines before the description that say nothing about the script.
fn is_directive(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.starts_with("#requires") || lower.starts_with("#!")
}

/// The script's description: its first `<# … #>` block when that comes first, else its leading `#` lines.
fn describe(text: &str) -> String {
    let start = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !is_directive(line));
    match start {
        Some(line) if line.starts_with("<#") => {
            block_comment(text).map_or_else(String::new, describe_block)
        }
        _ => leading_comment(text, &["#"], is_directive),
    }
}

/// The lines inside the first `<# … #>` block.
fn block_comment(text: &str) -> Option<Vec<&str>> {
    let (_, after_start) = text.split_once("<#")?;
    let inside = after_start
        .split_once("#>")
        .map_or(after_start, |(inside, _)| inside);
    Some(inside.lines().collect())
}

/// Comment-based help: the text under `.SYNOPSIS`, then the text under `.DESCRIPTION` as the rest. A block with no
/// keyword at all is the description as it is.
fn describe_block(lines: Vec<&str>) -> String {
    if !lines.iter().any(|line| keyword(line).is_some()) {
        return join_comment_lines(lines);
    }
    let section = |name: &str| {
        let body = lines
            .iter()
            .skip_while(|line| keyword(line).is_none_or(|found| !found.eq_ignore_ascii_case(name)))
            .skip(1)
            .take_while(|line| keyword(line).is_none())
            .copied();
        join_comment_lines(body)
    };
    let synopsis = section("SYNOPSIS");
    let description = section("DESCRIPTION");
    match (synopsis.is_empty(), description.is_empty()) {
        (_, true) => synopsis,
        (true, false) => description,
        (false, false) => format!("{synopsis}\n\n{description}"),
    }
}

/// The help keyword a line names (`.SYNOPSIS`, `.PARAMETER Path`), without its dot.
fn keyword(line: &str) -> Option<&str> {
    let word = line.trim().strip_prefix('.')?.split_whitespace().next()?;
    word.chars()
        .all(|character| character.is_ascii_alphabetic())
        .then_some(word)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::tests_support::fixture;

    #[test]
    fn runs_the_file_with_pwsh_from_its_folder() {
        let file = Path::new("C:\\Coding\\Game Mods\\\u{201c}New\u{201d} Mod\\Build.ps1");
        let spec = PowerShell
            .spawn_spec(
                file,
                None,
                &["-Tag".into(), "v1 final".into()],
                &RunOverrides::default(),
            )
            .unwrap();
        assert_eq!(spec.program, Path::new("pwsh"));
        assert_eq!(
            spec.arguments,
            [
                OsString::from("-NoProfile"),
                "-ExecutionPolicy".into(),
                "Bypass".into(),
                "-File".into(),
                file.into(),
                "-Tag".into(),
                "v1 final".into(),
            ]
        );
        assert_eq!(
            spec.folder,
            Path::new("C:\\Coding\\Game Mods\\\u{201c}New\u{201d} Mod")
        );
    }

    fn description(name: &str) -> String {
        describe(&fixture(name))
    }

    #[test]
    fn claims_ps1_files() {
        assert!(PowerShell.claims("Build.ps1"));
        assert!(PowerShell.claims("Build.PS1"));
        assert!(!PowerShell.claims("Build.psm1"));
    }

    #[test]
    fn reads_the_synopsis_then_the_description() {
        assert_eq!(
            description("synopsis.ps1"),
            "Swaps a new version of the app into its install folder, and puts the old one back if the new one \
             doesn't come up.\n\nWritten for Windows PowerShell 5.1, which every Windows has.\n\n1. Takes the new \
             version. 2. Starts it."
        );
    }

    #[test]
    fn a_block_without_keywords_is_the_description() {
        assert_eq!(
            description("block-without-keywords.ps1"),
            "Captures the fixtures the tests read, from the live sites. Run it again when a site changes."
        );
    }

    #[test]
    fn reads_leading_lines_after_requires() {
        assert_eq!(
            description("requires.ps1"),
            "Restarts Explorer and reopens its windows."
        );
    }

    #[test]
    fn has_no_description_without_a_header() {
        assert_eq!(describe("param([string]$Path)\n# Late comment."), "");
    }

    #[test]
    fn a_lone_synopsis_is_the_whole_description() {
        assert_eq!(
            describe("<#\n.Synopsis\nDoes it.\n.Parameter X\nThe X.\n#>"),
            "Does it."
        );
    }
}
