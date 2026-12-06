//! Registry files (`*.reg`), described by their leading `;` lines, else by what they write. They run as `reg import`,
//! Elevated by default when they write outside `HKEY_CURRENT_USER`; the app takes a snapshot around each import
//! (`registry::apply`).

use std::path::Path;

use super::{FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, folder_of, has_extension};
use crate::config::RunMode;
use crate::describe::leading_comment;
use crate::launch::EntryError;
use crate::registry::{Operation, RegFile, parse};
use crate::runner::SpawnSpec;

pub struct Registry;

/// A sentence saying what `file` writes: its first key and how many values, when its header says nothing.
fn generated_description(file: &RegFile) -> String {
    let Some(first) = file.operations.first() else {
        return "Writes nothing yet.".to_owned();
    };
    let values = file
        .operations
        .iter()
        .filter(|operation| operation.value_name().is_some())
        .count();
    match (values, first) {
        (0, Operation::DeleteKey { key }) => format!("Deletes {key}."),
        (0, _) => format!("Writes {}.", first.key()),
        (1, _) => format!("Sets 1 value under {}.", first.key()),
        (count, _) => format!("Sets {count} values under {}.", first.key()),
    }
}

impl Provider for Registry {
    fn id(&self) -> ProviderId {
        ProviderId::Registry
    }

    fn claims(&self, file_name: &str) -> bool {
        has_extension(file_name, ".reg")
    }

    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        let parsed = parse::parse(file.text).unwrap_or_default();
        let comment = leading_comment(file.text, &[";"], |line| {
            line.eq_ignore_ascii_case("Windows Registry Editor Version 5.00")
                || line.eq_ignore_ascii_case("REGEDIT4")
        });
        let description = if comment.is_empty() {
            generated_description(&parsed)
        } else {
            comment
        };
        let mut entry = FoundEntry::script(file.path, description);
        entry.mode = parsed.needs_elevation().then_some(RunMode::Elevated);
        vec![entry]
    }

    /// `reg import <file>`. Typed arguments are left out: `reg import` takes none.
    fn spawn_spec(
        &self,
        file: &Path,
        _task: Option<&str>,
        _arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        Ok(SpawnSpec {
            program: "reg".into(),
            arguments: vec!["import".into(), file.into()],
            folder: folder_of(file, overrides),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::*;

    fn parsed(path: &str, text: &str) -> FoundEntry {
        Registry
            .parse(&ParsedFile {
                path,
                absolute: Path::new(path),
                text,
            })
            .remove(0)
    }

    #[test]
    fn describes_a_file_by_its_comment_else_by_what_it_writes() {
        let commented = parsed(
            "Registry/Pin to Start.reg",
            "Windows Registry Editor Version 5.00\r\n\r\n; Adds Pin to Start to every file.\r\n\r\n[HKEY_CURRENT_USER\\Software\\Classes\\*\\shell\\pintostartscreen]\r\n\"MUIVerb\"=\"Pin to Start\"\r\n",
        );
        assert_eq!(commented.name, "Pin to Start");
        assert_eq!(commented.description, "Adds Pin to Start to every file.");
        assert_eq!(commented.mode, None, "only HKEY_CURRENT_USER");

        let bare = parsed(
            "Registry/AAC Enable.reg",
            "Windows Registry Editor Version 5.00\r\n\r\n[HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Services\\BthA2dp\\Parameters]\r\n\r\n\"BluetoothAacEnable\"=dword:00000001\r\n",
        );
        assert_eq!(
            bare.description,
            r"Sets 1 value under HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\BthA2dp\Parameters."
        );
        assert_eq!(bare.mode, Some(RunMode::Elevated));
    }

    #[test]
    fn imports_with_reg() {
        let file = Path::new(r"C:\Coding\Registry\“New File” Collection.reg");
        let spec = Registry
            .spawn_spec(file, None, &["ignored".into()], &RunOverrides::default())
            .unwrap();
        assert_eq!(spec.program, Path::new("reg"));
        assert_eq!(spec.arguments, [OsString::from("import"), file.into()]);
        assert_eq!(spec.folder, Path::new(r"C:\Coding\Registry"));
    }
}
