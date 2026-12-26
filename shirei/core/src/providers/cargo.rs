//! Rust crates and workspaces (`Cargo.toml`): the usual Cargo commands as tasks, with stock descriptions. A manifest
//! inside a workspace gives none of its own (`Index::scan`), so a workspace lists its commands once.

use std::path::Path;

use super::{FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, argument_list, folder_of};
use crate::launch::EntryError;
use crate::runner::SpawnSpec;

pub struct Cargo;

/// The tasks every crate and workspace has, with what they do.
const TASKS: [(&str, &str, &str); 5] = [
    (
        "build",
        "Builds the crate.",
        "Builds every crate of the workspace.",
    ),
    (
        "check",
        "Checks the crate for errors without building it.",
        "Checks every crate of the workspace for errors without building them.",
    ),
    (
        "test",
        "Runs the crate's tests.",
        "Runs the tests of every crate of the workspace.",
    ),
    (
        "clippy",
        "Lints the crate with Clippy.",
        "Lints every crate of the workspace with Clippy.",
    ),
    (
        "fmt",
        "Formats the crate's code with rustfmt.",
        "Formats the workspace's code with rustfmt.",
    ),
];

impl Provider for Cargo {
    fn id(&self) -> ProviderId {
        ProviderId::Cargo
    }

    fn claims(&self, file_name: &str) -> bool {
        file_name.eq_ignore_ascii_case("Cargo.toml")
    }

    /// `build`, `check`, `test`, `clippy` and `fmt`, then `run` for a crate with a program: a `[[bin]]`, or a
    /// `src/main.rs` beside the manifest (looked for when the manifest is read).
    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        let Ok(manifest) = file.text.parse::<toml::Table>() else {
            return Vec::new();
        };
        let workspace = manifest.contains_key("workspace");
        let package = manifest.contains_key("package");
        if !workspace && !package {
            return Vec::new();
        }
        let has_program = manifest.contains_key("bin")
            || (package
                && file
                    .absolute
                    .parent()
                    .is_some_and(|folder| folder.join("src").join("main.rs").is_file()));
        let mut entries: Vec<FoundEntry> = TASKS
            .iter()
            .map(|(task, of_crate, of_workspace)| {
                FoundEntry::stock_task(task, if package { of_crate } else { of_workspace })
            })
            .collect();
        if has_program {
            entries.push(FoundEntry::stock_task(
                "run",
                "Builds and runs the program.",
            ));
        }
        for entry in &mut entries {
            entry.workspace = workspace;
        }
        entries
    }

    /// `cargo <task> <arguments…>` in the manifest's folder; `run` passes them to the program, after a `--`.
    fn spawn_spec(
        &self,
        file: &Path,
        task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        let task = task.unwrap_or("build");
        let mut fixed = vec![task];
        if task == "run" && !arguments.is_empty() {
            fixed.push("--");
        }
        Ok(SpawnSpec {
            program: "cargo".into(),
            arguments: argument_list(&fixed, arguments),
            folder: folder_of(file, overrides),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tasks(text: &str, absolute: &Path) -> Vec<(String, bool)> {
        Cargo
            .parse(&ParsedFile {
                path: "Apps/Tsundoku/tsundoku/Cargo.toml",
                absolute,
                text,
            })
            .into_iter()
            .map(|entry| (entry.name, entry.workspace))
            .collect()
    }

    #[test]
    fn a_crate_with_a_main_runs() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("src")).unwrap();
        std::fs::write(folder.path().join("src/main.rs"), "fn main() {}").unwrap();
        let manifest = folder.path().join("Cargo.toml");
        let found = tasks("[package]\nname = \"tool\"\n", &manifest);
        let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["build", "check", "test", "clippy", "fmt", "run"]);
        assert!(found.iter().all(|(_, workspace)| !workspace));
    }

    #[test]
    fn a_library_or_a_virtual_workspace_doesnt_run() {
        let nowhere = Path::new(r"Z:\nowhere\Cargo.toml");
        assert_eq!(tasks("[package]\nname = \"lib\"\n", nowhere).len(), 5);
        let workspace = tasks("[workspace]\nmembers = [\"core\"]\n", nowhere);
        assert_eq!(workspace.len(), 5);
        assert!(workspace.iter().all(|(_, workspace)| *workspace));
        assert_eq!(
            tasks("[package]\nname = \"x\"\n[[bin]]\nname = \"x\"\n", nowhere).len(),
            6
        );
    }

    #[test]
    fn a_broken_or_empty_manifest_gives_nothing() {
        let nowhere = Path::new(r"Z:\nowhere\Cargo.toml");
        assert!(tasks("[package", nowhere).is_empty());
        assert!(tasks("[dependencies]\nserde = \"1\"\n", nowhere).is_empty());
    }

    #[test]
    fn runs_cargo_in_the_manifests_folder() {
        let file = Path::new(r"C:\Coding\Apps\Tsundoku\tsundoku\Cargo.toml");
        let spec = Cargo
            .spawn_spec(
                file,
                Some("run"),
                &["--fast".into()],
                &RunOverrides::default(),
            )
            .unwrap();
        assert_eq!(spec.program, Path::new("cargo"));
        assert_eq!(
            spec.arguments,
            ["run", "--", "--fast"].map(std::ffi::OsString::from)
        );
        assert_eq!(spec.folder, Path::new(r"C:\Coding\Apps\Tsundoku\tsundoku"));
    }
}
