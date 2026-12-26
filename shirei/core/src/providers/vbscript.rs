//! VBScript files (`*.vbs`), described by their leading `'` lines. They run Detached by default, with `wscript`, as a
//! double-click would; in a terminal, with `cscript`, so what they echo shows.

use std::ffi::OsString;
use std::path::Path;

use super::{FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, folder_of, has_extension};
use crate::config::RunMode;
use crate::describe::leading_comment;
use crate::launch::EntryError;
use crate::runner::SpawnSpec;

pub struct VbScript;

impl Provider for VbScript {
    fn id(&self) -> ProviderId {
        ProviderId::VbScript
    }

    fn claims(&self, file_name: &str) -> bool {
        has_extension(file_name, ".vbs")
    }

    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        let description = leading_comment(file.text, &["'", "rem "], |line| {
            line.eq_ignore_ascii_case("option explicit")
        });
        vec![FoundEntry::script(file.path, description)]
    }

    fn default_mode(&self) -> RunMode {
        RunMode::Detached
    }

    /// `wscript <file> <arguments…>`, or `cscript //nologo <file> <arguments…>` in a terminal.
    fn spawn_spec(
        &self,
        file: &Path,
        _task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        let (program, mut list) = match overrides.mode {
            RunMode::Detached => ("wscript", Vec::new()),
            _ => ("cscript", vec![OsString::from("//nologo")]),
        };
        list.push(file.into());
        list.extend(arguments.iter().map(OsString::from));
        Ok(SpawnSpec {
            program: program.into(),
            arguments: list,
            folder: folder_of(file, overrides),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_leading_quote_lines() {
        let text = "' Hidden, no-flash launcher for the dev tray.\r\n' Double-click to start.\r\n\r\nOption Explicit\r\n";
        let entry = VbScript
            .parse(&ParsedFile {
                path: "Apps/Kotodama/kotodama/scripts/start-tray.vbs",
                absolute: Path::new("start-tray.vbs"),
                text,
            })
            .remove(0);
        assert_eq!(entry.name, "start-tray");
        assert_eq!(
            entry.description,
            "Hidden, no-flash launcher for the dev tray. Double-click to start."
        );
    }

    #[test]
    fn runs_with_wscript_detached_and_cscript_in_a_terminal() {
        let file = Path::new(r"C:\Coding\start-tray.vbs");
        let detached = RunOverrides {
            mode: RunMode::Detached,
            ..RunOverrides::default()
        };
        let spec = VbScript.spawn_spec(file, None, &[], &detached).unwrap();
        assert_eq!(spec.program, Path::new("wscript"));
        assert_eq!(spec.arguments, [OsString::from(file)]);
        let spec = VbScript
            .spawn_spec(file, None, &["x".into()], &RunOverrides::default())
            .unwrap();
        assert_eq!(spec.program, Path::new("cscript"));
        assert_eq!(
            spec.arguments,
            [OsString::from("//nologo"), file.into(), "x".into()]
        );
        assert_eq!(VbScript.default_mode(), RunMode::Detached);
    }
}
