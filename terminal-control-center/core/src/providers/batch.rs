//! Batch files (`*.cmd`, `*.bat`), described by their leading `rem` or `::` lines.

use super::{FoundEntry, ParsedFile, Provider, ProviderId, has_extension};
use crate::describe::leading_comment;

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
        vec![FoundEntry::script(file.path, description)]
    }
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
    fn reads_double_colon_lines() {
        assert_eq!(
            parse("double-colon.bat").description,
            "Deletes the empty folders under this one.\n\nAsks first."
        );
    }
}
