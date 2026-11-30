//! Entries turned into runs: the program an entry's type starts it with, the command line shown for it, starting it
//! (or showing the run already in progress), and what the details show of it.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use serde::Serialize;
use ts_rs::TS;

use crate::config::RunMode;
use crate::history::{EntryHistory, History};
use crate::index::{Entry, EntryKey, Index};
use crate::providers::{self, RunOverrides};
use crate::roots::Root;
use crate::runner::environment::fresh_environment;
use crate::runner::interpreters::{self, MissingProgram};
use crate::runner::{RunInfo, RunManager, SpawnSpec, arguments, detached};
use crate::settings::SettingsStore;

/// Why an entry couldn't run or be opened. The UI words each kind.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum EntryError {
    #[error("the entry is no longer there")]
    UnknownEntry,
    /// `cmd` would read `character` in `name` (a file's or a task's) as its own.
    #[error("{name} holds {character}, which cmd misreads")]
    UnsafeName { name: String, character: String },
    /// The program the run needs (`py`, `bash`, `AutoHotkey`) isn't installed.
    #[error("{program} isn't installed")]
    MissingProgram { program: String },
    #[error("{detail}")]
    NotStarted { detail: String },
    #[error("{detail}")]
    NotOpened { detail: String },
}

/// What the details show of an entry besides what the list has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EntryDetails {
    /// The entry's file, whole.
    #[ts(type = "string")]
    pub path: PathBuf,
    pub history: EntryHistory,
}

/// What the UI asks to run.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RunRequest {
    pub entry: EntryKey,
    /// The Arguments field's text; none runs with the arguments of the entry's last run.
    pub arguments: Option<String>,
    /// Starts a second run even when the entry is running (Run Another).
    pub another: bool,
    /// The tab's title: the entry's name line.
    pub title: String,
}

/// What running an entry did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum RunStart {
    /// It runs in a tab: a new run, or the one already in progress.
    Tab { run: RunInfo },
    /// It was started Detached: no tab, nothing more to hear of it.
    Detached,
}

/// The file an entry is in.
pub fn entry_file(root: &Root, key: &EntryKey) -> PathBuf {
    key.path
        .split('/')
        .fold(root.path.clone(), |path, part| path.join(part))
}

/// A folder as a root's config writes it: absolute, or relative to the root (`.` or empty is the root).
pub fn config_folder(root: &Root, folder: &str) -> PathBuf {
    let folder = folder.trim();
    if Path::new(folder).is_absolute() {
        return PathBuf::from(folder);
    }
    folder
        .split(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != ".")
        .fold(root.path.clone(), |path, part| path.join(part))
}

/// Where the details point for an entry: its file, or a custom command's folder.
pub fn entry_path(root: &Root, entry: &Entry) -> PathBuf {
    match &entry.command {
        Some(command) => config_folder(root, &command.folder),
        None => entry_file(root, &entry.key),
    }
}

/// How `entry` of `root` starts with `arguments` (as typed). A custom command runs as
/// `pwsh -NoProfile -Command <run> <arguments…>` in its folder.
pub fn spawn_spec(root: &Root, entry: &Entry, arguments: &str) -> Result<SpawnSpec, EntryError> {
    let arguments = arguments::split(arguments);
    if let Some(command) = &entry.command {
        let mut list: Vec<OsString> = ["-NoProfile", "-Command", command.run.as_str()]
            .map(OsString::from)
            .to_vec();
        list.extend(arguments.iter().map(OsString::from));
        return Ok(SpawnSpec {
            program: "pwsh".into(),
            arguments: list,
            folder: config_folder(root, &command.folder),
        });
    }
    let provider = providers::ALL
        .iter()
        .find(|provider| provider.id() == entry.provider)
        .ok_or(EntryError::UnknownEntry)?;
    let overrides = RunOverrides {
        folder: entry
            .settings
            .folder
            .as_deref()
            .map(|folder| config_folder(root, folder)),
        interpreter: entry.settings.interpreter.clone(),
        mode: entry.mode,
    };
    provider.spawn_spec(
        &entry_file(root, &entry.key),
        entry.key.task.as_deref(),
        &arguments,
        &overrides,
    )
}

/// The command line a run of `spec` has, as the details show it and Copy Command copies it: each part quoted as the
/// run quotes it, when it holds a space or is empty.
pub fn command_line(spec: &SpawnSpec) -> String {
    std::iter::once(spec.program.as_os_str())
        .chain(spec.arguments.iter().map(|argument| argument.as_os_str()))
        .map(quoted)
        .collect::<Vec<_>>()
        .join(" ")
}

fn quoted(part: &OsStr) -> String {
    let text = part.to_string_lossy();
    if !text.is_empty()
        && !text
            .chars()
            .any(|character| character.is_whitespace() || character == '"')
    {
        return text.into_owned();
    }
    format!("\"{}\"", text.replace('"', "\\\""))
}

/// What the app's run commands need.
pub struct Launcher<'a> {
    pub settings: &'a SettingsStore,
    pub index: &'a Index,
    pub history: &'a History,
    pub runs: &'a RunManager,
}

impl Launcher<'_> {
    /// The entry and its root, as the index and the settings hold them now.
    pub fn find(&self, key: &EntryKey) -> Result<(Root, Entry), EntryError> {
        let entry = self.index.entry(key).ok_or(EntryError::UnknownEntry)?;
        let root = self
            .settings
            .get()
            .roots
            .into_iter()
            .find(|root| root.id == key.root)
            .ok_or(EntryError::UnknownEntry)?;
        Ok((root, entry))
    }

    /// The arguments a run of `key` gets when the field's text isn't given: those of its last run.
    fn arguments(&self, key: &EntryKey, typed: Option<String>) -> String {
        typed
            .or_else(|| self.history.last_arguments(key).ok().flatten())
            .unwrap_or_default()
    }

    /// Starts the entry, or, when it is already running in a tab and `another` isn't asked, returns that run for the
    /// UI to show. A Detached entry (and an AutoHotkey script, always) starts with no tab, every time.
    pub fn run(&self, request: RunRequest) -> Result<RunStart, EntryError> {
        if !request.another
            && let Some(running) = self.runs.running_run_of(&request.entry)
        {
            return Ok(RunStart::Tab { run: running });
        }
        let (root, entry) = self.find(&request.entry)?;
        let arguments = self.arguments(&request.entry, request.arguments);
        let mut spec = spawn_spec(&root, &entry, &arguments)?;
        let provider = providers::of(entry.provider);
        if provider.is_some_and(|provider| provider.opens_by_association()) {
            detached::open(&spec.program, &spec.arguments, &spec.folder).map_err(|error| {
                match error {
                    // Only AutoHotkey scripts open by association.
                    detached::OpenError::NoAssociation => EntryError::MissingProgram {
                        program: "AutoHotkey".to_owned(),
                    },
                    detached::OpenError::Failed(detail) => EntryError::NotStarted { detail },
                }
            })?;
            return self.record_detached(&request.entry, &arguments);
        }
        let environment = fresh_environment();
        let path_variable = interpreters::path_variable(&environment);
        let missing = |MissingProgram(program)| EntryError::MissingProgram { program };
        if let Some(needed) = provider.and_then(|provider| provider.needs()) {
            interpreters::resolve(Path::new(needed), path_variable, &spec.folder)
                .map_err(missing)?;
        }
        spec.program =
            interpreters::resolve(&spec.program, path_variable, &spec.folder).map_err(missing)?;
        if entry.mode == RunMode::Detached {
            detached::start(&spec).map_err(|error| EntryError::NotStarted {
                detail: error.to_string(),
            })?;
            return self.record_detached(&request.entry, &arguments);
        }
        self.runs
            .start(request.title, spec, Some(request.entry), arguments)
            .map(|run| RunStart::Tab { run })
            .map_err(|error| EntryError::NotStarted {
                detail: error.to_string(),
            })
    }

    fn record_detached(&self, key: &EntryKey, arguments: &str) -> Result<RunStart, EntryError> {
        if let Err(error) = self
            .history
            .detached(key, arguments, crate::runner::now_ms())
        {
            // It runs; only its line in the history is missing.
            eprintln!("Couldn't record the run of {}: {error}", key.path);
        }
        Ok(RunStart::Detached)
    }

    /// What the details show of `key`.
    pub fn details(&self, key: &EntryKey) -> Result<EntryDetails, EntryError> {
        let (root, entry) = self.find(key)?;
        let history = self
            .history
            .of_entry(key)
            .map_err(|error| EntryError::NotOpened {
                detail: error.to_string(),
            })?;
        Ok(EntryDetails {
            path: entry_path(&root, &entry),
            history,
        })
    }

    /// The entry's file, for Open in Editor and Reveal in Folder; a custom command's folder.
    pub fn file(&self, key: &EntryKey) -> Result<PathBuf, EntryError> {
        let (root, entry) = self.find(key)?;
        Ok(entry_path(&root, &entry))
    }

    /// The command line a run of `key` would have with `arguments` (the field's text, or none for its last ones).
    pub fn command_line(
        &self,
        key: &EntryKey,
        arguments: Option<String>,
    ) -> Result<String, EntryError> {
        let (root, entry) = self.find(key)?;
        let arguments = self.arguments(key, arguments);
        spawn_spec(&root, &entry, &arguments).map(|spec| command_line(&spec))
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use super::*;
    use crate::config::RootConfig;
    use crate::database::Database;
    use crate::history::HistoryRecorder;
    use crate::index::IndexListener;
    use crate::roots::{ConfigLocation, RootId};
    use crate::runner::{OutputSink, RunListener, RunState};
    use crate::settings::Sources;
    use crate::sync::lock;

    /// The longest a test waits for a run to end.
    const TIME_LIMIT: Duration = Duration::from_secs(10);

    struct Quiet;

    impl IndexListener for Quiet {
        fn changed(&self) {}
    }

    /// Sends every run that ended.
    struct Ends(Mutex<mpsc::Sender<RunInfo>>);

    impl RunListener for Ends {
        fn changed(&self, run: &RunInfo) {
            if run.state != RunState::Running {
                let _ = lock(&self.0).send(run.clone());
            }
        }
    }

    #[derive(Clone, Default)]
    struct Collector(Arc<Mutex<Vec<u8>>>);

    impl OutputSink for Collector {
        fn scrollback(&mut self, bytes: Vec<u8>) {
            lock(&self.0).extend(bytes);
        }

        fn output(&mut self, bytes: &[u8]) {
            lock(&self.0).extend_from_slice(bytes);
        }
    }

    #[test]
    fn shows_a_command_line_as_it_runs() {
        let spec = SpawnSpec {
            program: "pwsh".into(),
            arguments: ["-File", r"C:\My Scripts\Build.ps1", "", "-Tag"]
                .map(Into::into)
                .to_vec(),
            folder: PathBuf::from(r"C:\My Scripts"),
        };
        assert_eq!(
            command_line(&spec),
            r#"pwsh -File "C:\My Scripts\Build.ps1" "" -Tag"#
        );
    }

    #[test]
    fn finds_an_entrys_file() {
        let root = Root {
            id: RootId("0123abcd".into()),
            path: PathBuf::from(r"C:\Coding"),
            name: "Coding".into(),
            enabled: true,
            project_depth: 2,
            config_location: ConfigLocation::InRoot,
        };
        let key = EntryKey {
            root: root.id.clone(),
            path: "Apps/Tsundoku/Scripts/Check.cmd".into(),
            task: None,
        };
        assert_eq!(
            entry_file(&root, &key),
            Path::new(r"C:\Coding\Apps\Tsundoku\Scripts\Check.cmd")
        );
    }

    /// A batch file in a folder named `a & b (c)` runs from there, by its name, and its arguments arrive whole.
    #[cfg(windows)]
    #[test]
    fn runs_a_batch_file_in_a_folder_cmd_would_misread() {
        let folder = tempfile::tempdir().unwrap();
        let scripts = folder.path().join("Apps").join("a & b (c)");
        std::fs::create_dir_all(&scripts).unwrap();
        std::fs::write(
            scripts.join("Where.cmd"),
            "@echo off\r\nrem Says where it is.\r\necho folder=\"%~dp0\" first=%1\r\n",
        )
        .unwrap();
        let settings = SettingsStore::open(folder.path().join("settings.json")).unwrap();
        let root = crate::roots::add_root(&settings, folder.path()).unwrap();
        let database = Arc::new(Database::open_in_memory().unwrap());
        let index = Index::new(database.clone(), Arc::new(Quiet));
        index
            .rescan(&root, &Sources::default(), &RootConfig::default())
            .unwrap();
        let history = Arc::new(History::open(database).unwrap());
        let (ended, ends) = mpsc::channel();
        let runs = RunManager::new(Arc::new(HistoryRecorder::new(
            history.clone(),
            Arc::new(Ends(Mutex::new(ended))),
        )));
        let launcher = Launcher {
            settings: &settings,
            index: &index,
            history: &history,
            runs: &runs,
        };
        let key = index.snapshot().entries[0].key.clone();

        let RunStart::Tab { run } = launcher
            .run(RunRequest {
                entry: key.clone(),
                arguments: Some(r#""two words""#.into()),
                another: false,
                title: "Where".into(),
            })
            .unwrap()
        else {
            panic!("a batch file runs in a tab");
        };
        let output = Collector::default();
        runs.attach(run.id, Box::new(output.clone())).unwrap();
        let ended = ends.recv_timeout(TIME_LIMIT).unwrap_or_else(|_| {
            runs.stop_all();
            panic!("the run didn't end within {TIME_LIMIT:?}");
        });
        assert_eq!(ended.state, RunState::Succeeded);
        let text = String::from_utf8_lossy(&lock(&output.0)).into_owned();
        assert!(
            text.contains(&format!("folder=\"{}\\\"", scripts.display())),
            "output: {text:?}"
        );
        assert!(text.contains(r#"first="two words""#), "output: {text:?}");
        assert_eq!(
            history.last_arguments(&key).unwrap().as_deref(),
            Some(r#""two words""#)
        );
    }
}
