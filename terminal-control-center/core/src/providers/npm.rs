//! npm scripts: one entry per script in a `package.json`, described from a list of the usual names.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

use super::{
    FoundEntry, ParsedFile, Provider, ProviderId, RunOverrides, argument_list,
    cmd_unsafe_character, folder_of,
};
use crate::launch::EntryError;
use crate::runner::SpawnSpec;

pub struct Npm;

impl Provider for Npm {
    fn id(&self) -> ProviderId {
        ProviderId::Npm
    }

    fn claims(&self, file_name: &str) -> bool {
        file_name.eq_ignore_ascii_case("package.json")
    }

    fn needs(&self) -> Option<&'static str> {
        Some("npm")
    }

    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry> {
        let Ok(manifest) = serde_json::from_str::<Manifest>(file.text) else {
            return Vec::new();
        };
        let scripts = manifest.scripts;
        scripts
            .iter()
            .filter(|(name, _)| !is_lifecycle_script(name, &scripts))
            .map(|(name, command)| {
                let (summary, description) = match known_description(name) {
                    Some(known) => (known.clone(), format!("{known}\n\n{command}")),
                    None => (command.clone(), command.clone()),
                };
                FoundEntry {
                    task: Some(name.clone()),
                    name: name.clone(),
                    summary,
                    description,
                    ongoing: crate::index::configure::ongoing_command(command),
                    ..FoundEntry::default()
                }
            })
            .collect()
    }

    /// `cmd /d /c npm run <task>` in the manifest's folder, the arguments after a `--` so they reach the script, not
    /// npm. `npm` is a batch file (`npm.cmd`), which only `cmd` starts; a task name `cmd` would misread is refused.
    fn spawn_spec(
        &self,
        file: &Path,
        task: Option<&str>,
        arguments: &[String],
        overrides: &RunOverrides,
    ) -> Result<SpawnSpec, EntryError> {
        let task = task.unwrap_or_default();
        if let Some(character) = cmd_unsafe_character(task) {
            return Err(EntryError::UnsafeName {
                name: task.to_owned(),
                character: character.to_string(),
            });
        }
        let mut fixed = vec!["/d", "/c", "npm", "run", task];
        if !arguments.is_empty() {
            fixed.push("--");
        }
        Ok(SpawnSpec {
            program: "cmd".into(),
            arguments: argument_list(&fixed, arguments),
            folder: folder_of(file, overrides),
        })
    }
}

#[derive(Deserialize)]
struct Manifest {
    /// A script that isn't text (never seen, but JSON allows it) leaves the whole list out.
    #[serde(default)]
    scripts: BTreeMap<String, String>,
}

/// `pre<x>` and `post<x>` where `<x>` is another script: npm runs them with it, so they aren't entries of their own.
fn is_lifecycle_script(name: &str, scripts: &BTreeMap<String, String>) -> bool {
    ["pre", "post"].iter().any(|prefix| {
        name.strip_prefix(prefix)
            .is_some_and(|main| !main.is_empty() && scripts.contains_key(main))
    })
}

/// What the usual script names do. `test:<x>`, `build:<x>` and `lint:<x>` are variants of their main name.
fn known_description(name: &str) -> Option<String> {
    let known = match name {
        "dev" => "Starts the development server.",
        "start" => "Starts the app.",
        "build" => "Builds for production.",
        "preview" => "Serves the production build to look at.",
        "test" => "Runs the tests.",
        "lint" => "Checks the code with the linter.",
        "format" => "Formats the code.",
        "check" => "Runs the checks.",
        "tauri" => "Runs the Tauri command line.",
        "clean" => "Removes what builds left behind.",
        "typecheck" => "Checks the types.",
        _ => {
            let (main, variant) = name.split_once(':')?;
            return match main {
                "test" => Some(format!("Runs the {variant} tests.")),
                "build" => Some(format!("Builds {variant}.")),
                "lint" => Some(format!("Lints {variant}.")),
                _ => None,
            };
        }
    };
    Some(known.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::tests_support::fixture;

    #[test]
    fn runs_the_task_with_npm_in_the_manifests_folder() {
        let file = Path::new(r"C:\Coding\Apps\Tsundoku\tsundoku\package.json");
        let spec = Npm
            .spawn_spec(file, Some("dev"), &[], &RunOverrides::default())
            .unwrap();
        assert_eq!(spec.program, Path::new("cmd"));
        assert_eq!(
            spec.arguments,
            ["/d", "/c", "npm", "run", "dev"].map(std::ffi::OsString::from)
        );
        assert_eq!(spec.folder, Path::new(r"C:\Coding\Apps\Tsundoku\tsundoku"));
        let with_arguments = Npm
            .spawn_spec(
                file,
                Some("test"),
                &["--watch".into()],
                &RunOverrides::default(),
            )
            .unwrap();
        assert_eq!(
            with_arguments.arguments,
            ["/d", "/c", "npm", "run", "test", "--", "--watch"].map(std::ffi::OsString::from)
        );
    }

    fn parse(text: &str) -> Vec<FoundEntry> {
        Npm.parse(&ParsedFile {
            path: "Apps/Tsundoku/tsundoku/package.json",
            absolute: Path::new("package.json"),
            text,
        })
    }

    #[test]
    fn claims_package_json_only() {
        assert!(Npm.claims("package.json"));
        assert!(!Npm.claims("package-lock.json"));
    }

    #[test]
    fn lists_scripts_without_their_lifecycle_scripts() {
        let entries = parse(&fixture("package.json"));
        let names: Vec<_> = entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, ["build", "dev", "prettier", "test:e2e"]);
        assert!(
            entries
                .iter()
                .all(|entry| entry.task.as_deref() == Some(&entry.name))
        );
    }

    #[test]
    fn describes_the_usual_names_and_shows_the_command() {
        let entries = parse(&fixture("package.json"));
        let dev = &entries[1];
        assert_eq!(dev.summary, "Starts the development server.");
        assert_eq!(dev.description, "Starts the development server.\n\nvite");
        assert_eq!(entries[3].summary, "Runs the e2e tests.");
        let unknown = &entries[2];
        assert_eq!(unknown.summary, "prettier --write .");
        assert_eq!(unknown.description, "prettier --write .");
    }

    #[test]
    fn a_manifest_without_scripts_or_that_isnt_json_has_no_entries() {
        assert!(parse(r#"{ "name": "x" }"#).is_empty());
        assert!(parse("not json").is_empty());
    }
}
