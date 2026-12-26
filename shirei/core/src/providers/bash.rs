//! Bash scripts (`*.sh`), described by the `#` lines after their shebang, run with Git Bash.

use std::ffi::OsString;
use std::path::Path;

use super::{FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, folder_of, has_extension};
use crate::describe::leading_comment;
use crate::launch::EntryError;
use crate::runner::SpawnSpec;
use crate::runner::interpreters::BASH;

pub struct Bash;

impl Provider for Bash {
    fn id(&self) -> ProviderId {
        ProviderId::Bash
    }

    fn claims(&self, file_name: &str) -> bool {
        has_extension(file_name, ".sh")
    }

    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        let description = leading_comment(file.text, &["#"], |line| line.starts_with("#!"));
        vec![FoundEntry::script(file.path, description)]
    }

    /// `bash <file> <arguments…>`, the path with forward slashes, which Git Bash reads as Windows' own.
    fn spawn_spec(
        &self,
        file: &Path,
        _task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        let mut list = vec![OsString::from(file.to_string_lossy().replace('\\', "/"))];
        list.extend(arguments.iter().map(OsString::from));
        Ok(SpawnSpec {
            program: BASH.into(),
            arguments: list,
            folder: folder_of(file, overrides),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_lines_after_the_shebang() {
        let text = "#!/usr/bin/env bash\n# Syncs the vault.\n# Twice.\nset -e\n";
        let entry = Bash
            .parse(&ParsedFile {
                path: "Tools/sync.sh",
                absolute: Path::new("sync.sh"),
                text,
            })
            .remove(0);
        assert_eq!(entry.description, "Syncs the vault. Twice.");
    }

    #[test]
    fn runs_with_bash_and_forward_slashes() {
        let spec = Bash
            .spawn_spec(
                Path::new(r"C:\My Tools\sync.sh"),
                None,
                &["-v".into()],
                &RunOverrides::default(),
            )
            .unwrap();
        assert_eq!(spec.program, Path::new("bash"));
        assert_eq!(
            spec.arguments,
            ["C:/My Tools/sync.sh", "-v"].map(OsString::from)
        );
        assert_eq!(spec.folder, Path::new(r"C:\My Tools"));
    }
}
