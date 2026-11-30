//! .NET solutions (`*.sln`, `*.slnx`) and projects (`*.csproj`): a solution builds and tests; a project that makes a
//! program runs.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::{FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, folder_of, has_extension};
use crate::launch::EntryError;
use crate::runner::SpawnSpec;

pub struct DotNet;

/// A project's `<OutputType>` that makes a program.
static MAKES_A_PROGRAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)<OutputType>\s*(?:Exe|WinExe)\s*</OutputType>").expect("a valid pattern")
});

fn is_solution(file_name: &str) -> bool {
    has_extension(file_name, ".sln") || has_extension(file_name, ".slnx")
}

impl Provider for DotNet {
    fn id(&self) -> ProviderId {
        ProviderId::DotNet
    }

    fn claims(&self, file_name: &str) -> bool {
        is_solution(file_name) || has_extension(file_name, ".csproj")
    }

    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        if is_solution(file.path) {
            return vec![
                FoundEntry::stock_task("build", "Builds every project of the solution."),
                FoundEntry::stock_task("test", "Runs the tests of every project of the solution."),
            ];
        }
        if MAKES_A_PROGRAM.is_match(file.text) {
            return vec![FoundEntry::stock_task(
                "run",
                "Builds and runs the program.",
            )];
        }
        Vec::new()
    }

    /// `dotnet build <file>` and `dotnet test <file>`; `dotnet run --project <file>`, whose arguments go to the
    /// program after a `--`.
    fn spawn_spec(
        &self,
        file: &Path,
        task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        let task = task.unwrap_or("build");
        let mut list: Vec<std::ffi::OsString> = vec![task.into()];
        if task == "run" {
            list.push("--project".into());
        }
        list.push(file.into());
        if task == "run" && !arguments.is_empty() {
            list.push("--".into());
        }
        list.extend(arguments.iter().map(Into::into));
        Ok(SpawnSpec {
            program: "dotnet".into(),
            arguments: list,
            folder: folder_of(file, overrides),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    fn names(path: &str, text: &str) -> Vec<String> {
        DotNet
            .parse(&ParsedFile {
                path,
                absolute: Path::new(path),
                text,
            })
            .into_iter()
            .map(|entry| entry.name)
            .collect()
    }

    #[test]
    fn a_solution_builds_and_tests() {
        assert_eq!(names("Apps/Tool/Tool.sln", ""), ["build", "test"]);
        assert_eq!(
            names("Apps/Tool/Tool.slnx", "<Solution />"),
            ["build", "test"]
        );
    }

    #[test]
    fn only_a_project_making_a_program_runs() {
        let program = "<Project>\n  <PropertyGroup>\n    <OutputType>WinExe</OutputType>\n  </PropertyGroup>\n</Project>";
        assert_eq!(names("Apps/Tool/Tool.csproj", program), ["run"]);
        assert!(
            names(
                "Apps/Tool/Lib.csproj",
                "<Project><PropertyGroup><OutputType>Library</OutputType></PropertyGroup></Project>"
            )
            .is_empty()
        );
    }

    #[test]
    fn names_the_file_to_dotnet() {
        let file = Path::new(r"C:\Coding\Apps\Tool\Tool.csproj");
        let spec = DotNet
            .spawn_spec(file, Some("run"), &["x".into()], &RunOverrides::default())
            .unwrap();
        assert_eq!(spec.program, Path::new("dotnet"));
        assert_eq!(
            spec.arguments,
            [
                OsString::from("run"),
                "--project".into(),
                file.into(),
                "--".into(),
                "x".into()
            ]
        );
        let spec = DotNet
            .spawn_spec(
                Path::new(r"C:\a\b.sln"),
                Some("test"),
                &[],
                &RunOverrides::default(),
            )
            .unwrap();
        assert_eq!(
            spec.arguments,
            [OsString::from("test"), r"C:\a\b.sln".into()]
        );
    }
}
