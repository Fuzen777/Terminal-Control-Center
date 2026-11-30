//! Python scripts (`*.py`), described by their module docstring or their leading `#` lines. Only files meant to be run
//! are listed: those with a `__main__` guard, or sitting in a `scripts` or `tools` folder; never tests.

use std::ffi::OsString;
use std::path::Path;

use super::{
    FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, file_name, folder_of, has_extension,
};
use crate::describe::{join_comment_lines, leading_comment};
use crate::launch::EntryError;
use crate::runner::SpawnSpec;

pub struct Python;

impl Provider for Python {
    fn id(&self) -> ProviderId {
        ProviderId::Python
    }

    fn claims(&self, file_name: &str) -> bool {
        has_extension(file_name, ".py")
    }

    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        if !is_listed(file.path, file.text) {
            return Vec::new();
        }
        vec![FoundEntry::script(file.path, describe(file.text))]
    }

    /// `py <file> <arguments…>`, or with the interpreter its settings give (`python`, a virtual environment's).
    fn spawn_spec(
        &self,
        file: &Path,
        _task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        let mut list = vec![OsString::from(file)];
        list.extend(arguments.iter().map(OsString::from));
        Ok(SpawnSpec {
            program: overrides.interpreter.as_deref().unwrap_or("py").into(),
            arguments: list,
            folder: folder_of(file, overrides),
        })
    }
}

/// Whether a file at `path` (relative to its root) holding `text` is a script to list.
fn is_listed(path: &str, text: &str) -> bool {
    let name = file_name(path).to_ascii_lowercase();
    let is_test = name.starts_with("test_") || name.ends_with("_test.py") || name == "conftest.py";
    if is_test {
        return false;
    }
    let folder = path
        .rsplit_once('/')
        .map(|(folder, _)| file_name(folder))
        .unwrap_or_default();
    let in_script_folder =
        folder.eq_ignore_ascii_case("scripts") || folder.eq_ignore_ascii_case("tools");
    in_script_folder || text.lines().any(is_main_guard)
}

/// `if __name__ == "__main__":`, with either quotes and any spacing.
fn is_main_guard(line: &str) -> bool {
    let compact: String = line
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect::<String>()
        .replace('\'', "\"");
    compact.starts_with("if__name__==\"__main__\"")
        || compact.starts_with("if\"__main__\"==__name__")
}

/// Lines before a docstring that say nothing: the shebang, the encoding.
fn is_directive(line: &str) -> bool {
    line.starts_with("#!") || (line.starts_with('#') && line.contains("coding"))
}

/// The module docstring, else the leading `#` lines.
fn describe(text: &str) -> String {
    docstring(text).unwrap_or_else(|| leading_comment(text, &["#"], is_directive))
}

/// The module's docstring: the string the file starts with, past blank lines and comments.
fn docstring(text: &str) -> Option<String> {
    let start = text
        .lines()
        .map(str::trim)
        .position(|line| !line.is_empty() && !line.starts_with('#'))?;
    let rest: Vec<&str> = text.lines().skip(start).collect();
    let first = rest.first()?.trim();
    let first = first.trim_start_matches(['r', 'R', 'u', 'U']);
    let quote = ["\"\"\"", "'''", "\"", "'"]
        .into_iter()
        .find(|quote| first.starts_with(quote))?;
    let opened = &first[quote.len()..];
    if let Some((inside, _)) = opened.split_once(quote) {
        return Some(join_comment_lines([inside]));
    }
    if quote.len() == 1 {
        return None;
    }
    let mut lines = vec![opened];
    for line in &rest[1..] {
        match line.split_once(quote) {
            Some((inside, _)) => {
                lines.push(inside);
                return Some(join_comment_lines(lines));
            }
            None => lines.push(line),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(path: &str, text: &str) -> Vec<FoundEntry> {
        Python.parse(&ParsedFile {
            path,
            absolute: Path::new(path),
            text,
        })
    }

    #[test]
    fn lists_scripts_with_a_main_guard_or_in_a_scripts_folder() {
        assert_eq!(
            parse(
                "Tools/Sorter/sort.py",
                "def main(): pass\nif __name__ == '__main__':\n    main()\n"
            )
            .len(),
            1
        );
        assert_eq!(
            parse("Apps/Kotodama/scripts/fetch.py", "print(1)\n").len(),
            1
        );
        assert_eq!(parse("Apps/Kotodama/Tools/fetch.py", "print(1)\n").len(), 1);
        assert!(parse("Apps/Kotodama/lib/helpers.py", "def helper(): pass\n").is_empty());
    }

    #[test]
    fn never_lists_tests() {
        let guarded = "if __name__ == \"__main__\":\n    pass\n";
        assert!(parse("scripts/test_sort.py", guarded).is_empty());
        assert!(parse("scripts/sort_test.py", guarded).is_empty());
        assert!(parse("scripts/conftest.py", guarded).is_empty());
    }

    #[test]
    fn reads_the_docstring_first() {
        let text = "#!/usr/bin/env python3\n# -*- coding: utf-8 -*-\n\"\"\"Fetches the covers.\n\nThen resizes them.\n\"\"\"\nimport os\n";
        assert_eq!(describe(text), "Fetches the covers.\n\nThen resizes them.");
        assert_eq!(describe("'''One line.'''\n"), "One line.");
        assert_eq!(describe("r\"\"\"Raw.\"\"\"\n"), "Raw.");
    }

    #[test]
    fn reads_leading_comments_without_a_docstring() {
        let text = "#!/usr/bin/env python3\n# Renames the photos.\nimport os\n";
        assert_eq!(describe(text), "Renames the photos.");
        assert_eq!(describe("import os\n"), "");
    }

    #[test]
    fn runs_with_py_unless_told_otherwise() {
        let file = Path::new(r"C:\Coding\scripts\fetch.py");
        let spec = Python
            .spawn_spec(file, None, &["--all".into()], &RunOverrides::default())
            .unwrap();
        assert_eq!(spec.program, Path::new("py"));
        assert_eq!(spec.arguments, [OsString::from(file), "--all".into()]);
        let python = RunOverrides {
            interpreter: Some("python".into()),
            ..RunOverrides::default()
        };
        assert_eq!(
            Python.spawn_spec(file, None, &[], &python).unwrap().program,
            Path::new("python")
        );
    }
}
