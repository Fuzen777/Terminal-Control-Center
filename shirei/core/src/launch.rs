//! Entries turned into runs: the program an entry's type starts it with, the command line shown for it, starting it
//! (or showing the run already in progress), and what the details show of it.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use ts_rs::TS;

use crate::config::RunMode;
use crate::guidance::{self, EntryGuidance, SourcePreview};
use crate::history::{EntryHistory, History};
use crate::index::{Entry, EntryKey, Index};
use crate::providers::{self, ProviderId, RunOverrides};
use crate::registry::apply::RegistryFiles;
use crate::registry::snapshot::Snapshot;
use crate::registry::store::SnapshotId;
use crate::registry::undo::{self, RegistryConflict};
use crate::roots::Root;
use crate::runner::elevation::{self, SudoMode, WindowError};
use crate::runner::environment::fresh_environment;
use crate::runner::interpreters::{self, MissingProgram};
use crate::runner::{
    RunError, RunHook, RunId, RunInfo, RunManager, RunState, SpawnSpec, StartOptions, arguments,
    detached,
};
use crate::settings::{AlreadyRunningAction, SettingsStore};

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
    /// A registry file with no import left to undo.
    #[error("there is nothing to undo")]
    NothingToUndo,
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
    /// A registry file's: whether an import of it can be undone (Undo Last Apply).
    pub can_undo: bool,
    /// Structured script parameter or registry change guidance extracted from the entry.
    pub guidance: EntryGuidance,
    /// Bounded read-only preview of the entry's source file or custom command.
    pub source: Option<SourcePreview>,
}

/// What the caller chose when the entry already has a live terminal tab.
/// `None` uses `settings.runs.already_running` (except registry files, which always focus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RunningOverride {
    FocusExisting,
    StopAndRestart,
    RunInNewTab,
}

/// What the UI asks to run.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RunRequest {
    pub entry: EntryKey,
    /// The Arguments field's text; none runs with the arguments of the entry's last run.
    pub arguments: Option<String>,
    /// Override for when the entry already has a live tab (`None` uses Settings → Runs).
    #[serde(default)]
    pub when_running: Option<RunningOverride>,
    /// The tab's title: the entry's name line.
    pub title: String,
}

/// What running an entry did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum RunStart {
    /// It runs in a tab: a new run, the one already in progress, or a reused/restarted tab.
    Tab {
        run: RunInfo,
        /// True when an existing tab was reused/restarted and its xterm.js terminal must reset and reattach.
        reused: bool,
    },
    /// It was started Detached: no tab, nothing more to hear of it.
    Detached,
    /// It runs elevated in an administrator's window of its own, whose output the app doesn't see.
    Window,
    /// Elevated, but Windows' prompt was declined.
    Cancelled,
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

/// A run in an administrator's window of its own, once it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowRunEnd {
    pub entry: Option<EntryKey>,
    pub title: String,
    pub state: RunState,
    pub exit_code: Option<u32>,
    pub duration_ms: u64,
}

/// Told when a run in an administrator's window of its own ends: no `run-changed` follows for it.
pub trait WindowRunListener: Send + Sync {
    fn ended(&self, end: &WindowRunEnd);
}

/// A run about to start, wherever it goes.
struct Start {
    spec: SpawnSpec,
    elevated: bool,
    ongoing: bool,
    title: String,
    entry: Option<EntryKey>,
    arguments: String,
    hook: Option<Arc<dyn RunHook>>,
}

/// What the app's run commands need.
pub struct Launcher<'a> {
    pub settings: &'a SettingsStore,
    pub index: &'a Index,
    pub history: &'a Arc<History>,
    pub runs: &'a RunManager,
    pub registry: &'a Arc<RegistryFiles>,
    pub window_runs: &'a Arc<dyn WindowRunListener>,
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

    /// Starts the entry, reusing its newest finished tab with current settings/arguments (unless `RunInNewTab`).
    /// When the entry already has a live tab, honors `when_running` or `settings.runs.already_running` (registry
    /// files always focus their live import). A Detached entry (and an AutoHotkey script, always) starts with no tab.
    pub fn run(&self, request: RunRequest) -> Result<RunStart, EntryError> {
        let (root, entry) = self.find(&request.entry)?;
        let is_registry = entry.provider == ProviderId::Registry;
        let running = self.runs.running_run_of(&request.entry);
        let mut stop_and_restart_id: Option<RunId> = None;
        let mut force_new_tab = request.when_running == Some(RunningOverride::RunInNewTab);

        if let Some(running) = running {
            if is_registry {
                return Ok(RunStart::Tab {
                    run: running,
                    reused: false,
                });
            }
            let action = match request.when_running {
                Some(RunningOverride::FocusExisting) => AlreadyRunningAction::FocusExisting,
                Some(RunningOverride::StopAndRestart) => AlreadyRunningAction::StopAndRestart,
                Some(RunningOverride::RunInNewTab) => AlreadyRunningAction::RunInNewTab,
                None => self.settings.get().runs.already_running,
            };
            match action {
                AlreadyRunningAction::FocusExisting | AlreadyRunningAction::Ask => {
                    return Ok(RunStart::Tab {
                        run: running,
                        reused: false,
                    });
                }
                AlreadyRunningAction::StopAndRestart => {
                    stop_and_restart_id = Some(running.id);
                }
                AlreadyRunningAction::RunInNewTab => {
                    force_new_tab = true;
                }
            }
        }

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
        if entry.mode == RunMode::Detached && !is_registry {
            detached::start(&spec).map_err(|error| EntryError::NotStarted {
                detail: error.to_string(),
            })?;
            return self.record_detached(&request.entry, &arguments);
        }
        let hook = is_registry.then(|| {
            self.registry
                .apply_hook(request.entry.clone(), entry_file(&root, &entry.key))
        });
        let ongoing = entry.settings.ongoing.unwrap_or_else(|| {
            self.history
                .ongoing_default(&entry.key, entry.provider, entry.ongoing_by_default)
                .unwrap_or(entry.ongoing_by_default)
        });
        let start = Start {
            spec,
            elevated: entry.mode == RunMode::Elevated,
            ongoing,
            title: request.title,
            entry: Some(request.entry),
            arguments,
            hook,
        };
        if let Some(id) = stop_and_restart_id {
            return self.stop_and_restart(id, start);
        }
        if force_new_tab {
            return self.start_always_new(start);
        }
        self.start(start)
    }

    fn prepare_inline(start: Start) -> Start {
        if start.elevated {
            let sudo = elevation::sudo_path();
            Start {
                spec: elevation::inline_spec(start.spec, sudo),
                ..start
            }
        } else {
            start
        }
    }

    fn start_always_new(&self, start: Start) -> Result<RunStart, EntryError> {
        if start.elevated && elevation::sudo_mode() != SudoMode::Inline {
            return self.start_in_window(start);
        }
        self.start_new_tab(Self::prepare_inline(start))
    }

    fn stop_and_restart(&self, id: RunId, start: Start) -> Result<RunStart, EntryError> {
        if start.elevated && elevation::sudo_mode() != SudoMode::Inline {
            return self.start_in_window(start);
        }
        let start = Self::prepare_inline(start);
        let options = StartOptions {
            hook: start.hook.clone(),
            elevated: start.elevated,
            ongoing: start.ongoing,
        };
        match self.runs.stop_and_restart_with(
            id,
            start.title.clone(),
            start.spec.clone(),
            start.entry.clone(),
            start.arguments.clone(),
            options,
        ) {
            Ok(run) => Ok(RunStart::Tab { run, reused: true }),
            Err(RunError::UnknownRun) => self.start_new_tab(start),
            Err(error) => Err(EntryError::NotStarted {
                detail: error.to_string(),
            }),
        }
    }

    /// Starts `start` in a tab, or, elevated while `sudo` doesn't run inline, in an administrator's window.
    fn start(&self, start: Start) -> Result<RunStart, EntryError> {
        if start.elevated && elevation::sudo_mode() != SudoMode::Inline {
            return self.start_in_window(start);
        }
        self.start_in_tab(Self::prepare_inline(start))
    }

    fn start_in_tab(&self, start: Start) -> Result<RunStart, EntryError> {
        if let Some(finished) = start
            .entry
            .as_ref()
            .and_then(|key| self.runs.finished_run_of(key))
        {
            let options = StartOptions {
                hook: start.hook.clone(),
                elevated: start.elevated,
                ongoing: start.ongoing,
            };
            match self.runs.restart_with(
                finished.id,
                start.title.clone(),
                start.spec.clone(),
                start.entry.clone(),
                start.arguments.clone(),
                options,
            ) {
                Ok(run) => return Ok(RunStart::Tab { run, reused: true }),
                Err(RunError::UnknownRun) => {}
                Err(error) => {
                    return Err(EntryError::NotStarted {
                        detail: error.to_string(),
                    });
                }
            }
        }
        self.start_new_tab(start)
    }

    fn start_new_tab(&self, start: Start) -> Result<RunStart, EntryError> {
        self.runs
            .start_with(
                start.title,
                start.spec,
                start.entry,
                start.arguments,
                StartOptions {
                    hook: start.hook,
                    elevated: start.elevated,
                    ongoing: start.ongoing,
                },
            )
            .map(|run| RunStart::Tab { run, reused: false })
            .map_err(|error| EntryError::NotStarted {
                detail: error.to_string(),
            })
    }

    /// Opens the run in an administrator's console window, once Windows' prompt is answered, and waits for it on a
    /// thread of its own. A declined prompt is a cancelled run.
    fn start_in_window(&self, start: Start) -> Result<RunStart, EntryError> {
        if let Err(character) = elevation::window_parameters(&start.spec) {
            return Err(EntryError::UnsafeName {
                name: start.title,
                character: character.to_string(),
            });
        }
        if let Some(hook) = &start.hook {
            hook.starting()
                .map_err(|detail| EntryError::NotStarted { detail })?;
        }
        let started_at = crate::runner::now_ms();
        let process = match elevation::start_in_window(&start.spec) {
            Ok(process) => process,
            Err(error) => {
                if let Some(hook) = &start.hook {
                    hook.ended(RunState::Stopped);
                }
                return match error {
                    WindowError::Cancelled => {
                        if let Some(key) = &start.entry
                            && let Err(error) =
                                self.history.cancelled(key, &start.arguments, started_at)
                        {
                            eprintln!("Couldn't record the run of {}: {error}", key.path);
                        }
                        Ok(RunStart::Cancelled)
                    }
                    WindowError::Failed(detail) => Err(EntryError::NotStarted { detail }),
                };
            }
        };
        let row = start.entry.as_ref().and_then(|key| {
            self.history
                .started_in(key, &start.arguments, started_at, RunMode::Elevated)
                .map_err(|error| eprintln!("Couldn't record the run of {}: {error}", key.path))
                .ok()
        });
        let history = Arc::clone(self.history);
        let window_runs = Arc::clone(self.window_runs);
        let Start {
            entry, hook, title, ..
        } = start;
        std::thread::spawn(move || {
            let exit_code = process.wait();
            let state = if exit_code == Some(0) {
                RunState::Succeeded
            } else {
                RunState::Failed
            };
            if let Some(hook) = hook {
                hook.ended(state);
            }
            let duration_ms = crate::runner::now_ms().saturating_sub(started_at);
            if let Some(row) = row
                && let Err(error) =
                    history.finished(row, state.into(), exit_code, Some(duration_ms))
            {
                eprintln!("Couldn't record the end of a run: {error}");
            }
            window_runs.ended(&WindowRunEnd {
                entry,
                title,
                state,
                exit_code,
                duration_ms,
            });
        });
        Ok(RunStart::Window)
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

    /// The latest import of the registry file `key` that can be undone.
    fn latest_import(&self, key: &EntryKey) -> Result<(SnapshotId, Snapshot), EntryError> {
        self.registry
            .latest(key)
            .map_err(|error| EntryError::NotStarted {
                detail: error.to_string(),
            })?
            .ok_or(EntryError::NothingToUndo)
    }

    /// What changed since the latest import of the registry file `key`, which undoing it would overwrite.
    pub fn registry_conflicts(&self, key: &EntryKey) -> Result<Vec<RegistryConflict>, EntryError> {
        let (_, snapshot) = self.latest_import(key)?;
        self.registry
            .conflicts(&snapshot)
            .map_err(|error| EntryError::NotStarted {
                detail: error.to_string(),
            })
    }

    /// Undoes the latest import of the registry file `key`: its undo file is imported as the file was, in a tab named
    /// `title` (elevated when it writes outside `HKEY_CURRENT_USER`).
    pub fn undo_registry(&self, key: &EntryKey, title: String) -> Result<RunStart, EntryError> {
        self.find(key)?;
        let (id, snapshot) = self.latest_import(key)?;
        let undo_file = self.registry.undo_file(id);
        let environment = fresh_environment();
        let folder = undo_file
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let program = interpreters::resolve(
            Path::new("reg"),
            interpreters::path_variable(&environment),
            &folder,
        )
        .map_err(|MissingProgram(program)| EntryError::MissingProgram { program })?;
        self.start(Start {
            spec: SpawnSpec {
                program,
                arguments: vec!["import".into(), undo_file.into_os_string()],
                folder,
            },
            elevated: undo::needs_elevation(&snapshot),
            ongoing: false,
            title,
            // Not a run of the entry: its history and its Run stay its imports'.
            entry: None,
            arguments: String::new(),
            hook: Some(self.registry.undo_hook(key.clone(), id)),
        })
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
        let (guidance, source) = match &entry.command {
            Some(command) => (
                EntryGuidance::None,
                Some(guidance::source_preview_from_text(&command.run)),
            ),
            None => guidance::inspect_file(&entry_file(&root, &entry.key), entry.provider),
        };
        Ok(EntryDetails {
            path: entry_path(&root, &entry),
            history,
            can_undo: entry.provider == ProviderId::Registry && self.registry.can_undo(key),
            guidance,
            source,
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

    struct NoWindows;

    impl WindowRunListener for NoWindows {
        fn ended(&self, _end: &WindowRunEnd) {}
    }

    struct NoRegistryChanges;

    impl crate::registry::apply::RegistryListener for NoRegistryChanges {
        fn changed(&self, _change: &crate::registry::apply::RegistryChange) {}
    }

    /// The live registry's files, with their undo files under `folder`.
    fn registry_files(database: Arc<Database>, folder: &Path) -> Arc<RegistryFiles> {
        Arc::new(
            RegistryFiles::new(
                database,
                Arc::new(crate::registry::view::LiveRegistry),
                folder.join("undo"),
                Arc::new(NoRegistryChanges),
            )
            .unwrap(),
        )
    }

    /// The only key live tests write: `HKEY_CURRENT_USER\<TEST_KEY>`.
    #[cfg(windows)]
    const TEST_KEY: &str = r"Software\ShireiTest";

    /// Deletes the test key when dropped, so a live test leaves the registry as it found it, pass or fail.
    #[cfg(windows)]
    struct TestKeyCleanup;

    #[cfg(windows)]
    impl Drop for TestKeyCleanup {
        fn drop(&mut self) {
            crate::registry::view::delete_user_key(TEST_KEY);
        }
    }

    /// Runs `reg` with `arguments`, failing the test if it fails or takes longer than `TIME_LIMIT` (then ending it).
    #[cfg(windows)]
    fn reg(arguments: &[&str]) {
        let mut child = std::process::Command::new("reg")
            .args(arguments)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let deadline = std::time::Instant::now() + TIME_LIMIT;
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert!(status.success(), "reg {arguments:?} failed");
                return;
            }
            if std::time::Instant::now() > deadline {
                let _ = child.kill();
                panic!("reg {arguments:?} didn't end within {TIME_LIMIT:?}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Applies a registry file under the test key through the app's own path (a run of `reg import` in a
    /// pseudo-console, with its snapshot), checks it shows Applied, then undoes it and checks the key is as before,
    /// value for value.
    #[cfg(windows)]
    #[test]
    fn applies_then_undoes_a_registry_file_for_real() {
        use crate::registry::RegistryStatus;
        use crate::registry::view::{LiveRegistry, RegistryView};
        use crate::registry::{Hive, KeyPath};

        crate::registry::view::delete_user_key(TEST_KEY);
        let _cleanup = TestKeyCleanup;
        reg(&[
            "add",
            r"HKCU\Software\ShireiTest",
            "/v",
            "Kept",
            "/t",
            "REG_DWORD",
            "/d",
            "1",
            "/f",
        ]);
        let test_key = KeyPath::new(Hive::CurrentUser, TEST_KEY);
        let before = LiveRegistry.subtree(&test_key).unwrap();

        let folder = tempfile::tempdir().unwrap();
        let root_folder = folder.path().join("Root");
        std::fs::create_dir_all(&root_folder).unwrap();
        let file = root_folder.join("Test.reg");
        std::fs::write(
            &file,
            "Windows Registry Editor Version 5.00\r\n\r\n; Only for the app's tests.\r\n\r\n[HKEY_CURRENT_USER\\Software\\ShireiTest]\r\n\"Kept\"=dword:00000002\r\n\"Added\"=\"new\"\r\n\r\n[HKEY_CURRENT_USER\\Software\\ShireiTest\\Made]\r\n\"Inner\"=\"x\"\r\n",
        )
        .unwrap();
        let settings = SettingsStore::open(folder.path().join("settings.json")).unwrap();
        let root = crate::roots::add_root(&settings, &root_folder).unwrap();
        let database = Arc::new(Database::open_in_memory().unwrap());
        let index = Index::new(
            database.clone(),
            Arc::new(crate::icons::IconCache::new(
                std::env::temp_dir().join("shirei-launch-test-icons"),
            )),
            Arc::new(Quiet),
        );
        index
            .rescan(&root, &Sources::default(), &RootConfig::default())
            .unwrap();
        let history = Arc::new(History::open(database.clone()).unwrap());
        let (ended, ends) = mpsc::channel();
        let runs = RunManager::new(Arc::new(HistoryRecorder::new(
            history.clone(),
            Arc::new(Ends(Mutex::new(ended))),
        )));
        let registry = registry_files(database, folder.path());
        let window_runs: Arc<dyn WindowRunListener> = Arc::new(NoWindows);
        let launcher = Launcher {
            settings: &settings,
            index: &index,
            history: &history,
            runs: &runs,
            registry: &registry,
            window_runs: &window_runs,
        };
        let entry = index.snapshot().entries.remove(0);
        assert_eq!(entry.provider, ProviderId::Registry);
        assert_eq!(entry.mode, RunMode::Terminal, "only HKEY_CURRENT_USER");
        assert_eq!(registry.status_of(&file), Some(RegistryStatus::NotApplied));
        let wait_for_end = || {
            ends.recv_timeout(TIME_LIMIT).unwrap_or_else(|_| {
                runs.stop_all();
                panic!("the import didn't end within {TIME_LIMIT:?}");
            })
        };

        let started = launcher
            .run(RunRequest {
                entry: entry.key.clone(),
                arguments: None,
                when_running: None,
                title: "Test".into(),
            })
            .unwrap();
        assert!(matches!(started, RunStart::Tab { .. }));
        assert_eq!(wait_for_end().state, RunState::Succeeded);
        assert_eq!(registry.status_of(&file), Some(RegistryStatus::Applied));
        assert!(launcher.details(&entry.key).unwrap().can_undo);
        assert!(launcher.registry_conflicts(&entry.key).unwrap().is_empty());

        let started = launcher
            .undo_registry(&entry.key, "Undo Test".into())
            .unwrap();
        assert!(matches!(started, RunStart::Tab { .. }));
        assert_eq!(wait_for_end().state, RunState::Succeeded);
        assert_eq!(LiveRegistry.subtree(&test_key).unwrap(), before);
        assert!(!launcher.details(&entry.key).unwrap().can_undo);
        assert_eq!(
            launcher.undo_registry(&entry.key, "Undo Test".into()),
            Err(EntryError::NothingToUndo)
        );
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
        let index = Index::new(
            database.clone(),
            Arc::new(crate::icons::IconCache::new(
                std::env::temp_dir().join("shirei-launch-test-icons"),
            )),
            Arc::new(Quiet),
        );
        index
            .rescan(&root, &Sources::default(), &RootConfig::default())
            .unwrap();
        let history = Arc::new(History::open(database.clone()).unwrap());
        let (ended, ends) = mpsc::channel();
        let runs = RunManager::new(Arc::new(HistoryRecorder::new(
            history.clone(),
            Arc::new(Ends(Mutex::new(ended))),
        )));
        let registry = registry_files(database, folder.path());
        let window_runs: Arc<dyn WindowRunListener> = Arc::new(NoWindows);
        let launcher = Launcher {
            settings: &settings,
            index: &index,
            history: &history,
            runs: &runs,
            registry: &registry,
            window_runs: &window_runs,
        };
        let key = index.snapshot().entries[0].key.clone();

        let RunStart::Tab { run, .. } = launcher
            .run(RunRequest {
                entry: key.clone(),
                arguments: Some(r#""two words""#.into()),
                when_running: None,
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

    #[cfg(windows)]
    #[test]
    fn reuses_newest_finished_tab_with_fresh_arguments_and_records_history() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(
            folder.path().join("Echo.cmd"),
            "@echo off\r\nrem Echoes first arg.\r\necho arg=%1\r\n",
        )
        .unwrap();
        let settings = SettingsStore::open(folder.path().join("settings.json")).unwrap();
        let root = crate::roots::add_root(&settings, folder.path()).unwrap();
        let database = Arc::new(Database::open_in_memory().unwrap());
        let index = Index::new(
            database.clone(),
            Arc::new(crate::icons::IconCache::new(
                std::env::temp_dir().join("shirei-launch-test-icons"),
            )),
            Arc::new(Quiet),
        );
        index
            .rescan(&root, &Sources::default(), &RootConfig::default())
            .unwrap();
        let history = Arc::new(History::open(database.clone()).unwrap());
        let (ended, ends) = mpsc::channel();
        let runs = RunManager::new(Arc::new(HistoryRecorder::new(
            history.clone(),
            Arc::new(Ends(Mutex::new(ended))),
        )));
        let registry = registry_files(database, folder.path());
        let window_runs: Arc<dyn WindowRunListener> = Arc::new(NoWindows);
        let launcher = Launcher {
            settings: &settings,
            index: &index,
            history: &history,
            runs: &runs,
            registry: &registry,
            window_runs: &window_runs,
        };
        let key = index.snapshot().entries[0].key.clone();
        let wait_end = || {
            ends.recv_timeout(TIME_LIMIT).unwrap_or_else(|_| {
                runs.stop_all();
                panic!("run didn't end within {TIME_LIMIT:?}");
            })
        };

        let RunStart::Tab { run: first, reused } = launcher
            .run(RunRequest {
                entry: key.clone(),
                arguments: Some("first".into()),
                when_running: None,
                title: "Echo".into(),
            })
            .unwrap()
        else {
            panic!("expected tab");
        };
        assert!(!reused);
        assert_eq!(wait_end().state, RunState::Succeeded);

        let RunStart::Tab {
            run: second,
            reused,
        } = launcher
            .run(RunRequest {
                entry: key.clone(),
                arguments: Some("second".into()),
                when_running: None,
                title: "Echo".into(),
            })
            .unwrap()
        else {
            panic!("expected reused tab");
        };
        assert!(reused);
        assert_eq!(second.id, first.id);
        let output = Collector::default();
        runs.attach(second.id, Box::new(output.clone())).unwrap();
        assert_eq!(wait_end().state, RunState::Succeeded);
        assert!(String::from_utf8_lossy(&lock(&output.0)).contains("arg=second"));
        assert_eq!(history.of_entry(&key).unwrap().runs.len(), 2);

        let RunStart::Tab { run: third, reused } = launcher
            .run(RunRequest {
                entry: key.clone(),
                arguments: Some("third".into()),
                when_running: Some(RunningOverride::RunInNewTab),
                title: "Echo".into(),
            })
            .unwrap()
        else {
            panic!("expected new tab");
        };
        assert!(!reused);
        assert_ne!(third.id, first.id);
        assert_eq!(wait_end().state, RunState::Succeeded);
    }

    #[cfg(windows)]
    #[test]
    fn stop_and_restart_records_stopped_then_restarts_in_same_tab() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(
            folder.path().join("WaitOrEcho.cmd"),
            "@echo off\r\nrem Waits or echoes.\r\nif \"%1\"==\"wait\" (ping -n 30 127.0.0.1 >nul) else (echo done=%1)\r\n",
        )
        .unwrap();
        let settings = SettingsStore::open(folder.path().join("settings.json")).unwrap();
        let root = crate::roots::add_root(&settings, folder.path()).unwrap();
        let database = Arc::new(Database::open_in_memory().unwrap());
        let index = Index::new(
            database.clone(),
            Arc::new(crate::icons::IconCache::new(
                std::env::temp_dir().join("shirei-launch-test-icons"),
            )),
            Arc::new(Quiet),
        );
        index
            .rescan(&root, &Sources::default(), &RootConfig::default())
            .unwrap();
        let history = Arc::new(History::open(database.clone()).unwrap());
        let (ended, ends) = mpsc::channel();
        let runs = RunManager::new(Arc::new(HistoryRecorder::new(
            history.clone(),
            Arc::new(Ends(Mutex::new(ended))),
        )));
        let registry = registry_files(database, folder.path());
        let window_runs: Arc<dyn WindowRunListener> = Arc::new(NoWindows);
        let launcher = Launcher {
            settings: &settings,
            index: &index,
            history: &history,
            runs: &runs,
            registry: &registry,
            window_runs: &window_runs,
        };
        let key = index.snapshot().entries[0].key.clone();
        let wait_end = || {
            ends.recv_timeout(TIME_LIMIT).unwrap_or_else(|_| {
                runs.stop_all();
                panic!("run didn't end within {TIME_LIMIT:?}");
            })
        };

        let RunStart::Tab { run: first, reused } = launcher
            .run(RunRequest {
                entry: key.clone(),
                arguments: Some("wait".into()),
                when_running: None,
                title: "WaitOrEcho".into(),
            })
            .unwrap()
        else {
            panic!("expected tab");
        };
        assert!(!reused);
        std::thread::sleep(Duration::from_millis(500));

        let RunStart::Tab {
            run: restarted,
            reused,
        } = launcher
            .run(RunRequest {
                entry: key.clone(),
                arguments: Some("fast".into()),
                when_running: Some(RunningOverride::StopAndRestart),
                title: "WaitOrEcho".into(),
            })
            .unwrap()
        else {
            panic!("expected restarted tab");
        };
        assert!(reused);
        assert_eq!(restarted.id, first.id);
        let output = Collector::default();
        runs.attach(restarted.id, Box::new(output.clone())).unwrap();

        assert_eq!(wait_end().state, RunState::Stopped);
        assert_eq!(wait_end().state, RunState::Succeeded);
        assert!(String::from_utf8_lossy(&lock(&output.0)).contains("done=fast"));

        let past = history.of_entry(&key).unwrap().runs;
        assert_eq!(past.len(), 2);
        assert_eq!(past[0].outcome, crate::history::RunOutcome::Succeeded);
        assert_eq!(past[1].outcome, crate::history::RunOutcome::Stopped);
    }

    #[cfg(windows)]
    #[test]
    fn launcher_snapshots_ongoing_flag_onto_run_info() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("Dev.cmd"), "@echo off\r\necho dev\r\n").unwrap();
        std::fs::write(
            folder.path().join("Check.cmd"),
            "@echo off\r\necho check\r\n",
        )
        .unwrap();
        let settings = SettingsStore::open(folder.path().join("settings.json")).unwrap();
        let root = crate::roots::add_root(&settings, folder.path()).unwrap();
        let database = Arc::new(Database::open_in_memory().unwrap());
        let index = Index::new(
            database.clone(),
            Arc::new(crate::icons::IconCache::new(
                std::env::temp_dir().join("shirei-launch-test-icons"),
            )),
            Arc::new(Quiet),
        );
        let config: RootConfig =
            toml::from_str("[entries.\"Dev.cmd\"]\nongoing = false\n").unwrap();
        index.rescan(&root, &Sources::default(), &config).unwrap();
        let history = Arc::new(History::open(database.clone()).unwrap());
        let (ended, ends) = mpsc::channel();
        let runs = RunManager::new(Arc::new(HistoryRecorder::new(
            history.clone(),
            Arc::new(Ends(Mutex::new(ended))),
        )));
        let registry = registry_files(database, folder.path());
        let window_runs: Arc<dyn WindowRunListener> = Arc::new(NoWindows);
        let launcher = Launcher {
            settings: &settings,
            index: &index,
            history: &history,
            runs: &runs,
            registry: &registry,
            window_runs: &window_runs,
        };
        let entries = index.snapshot().entries;
        let dev = entries.iter().find(|e| e.name == "Dev").unwrap();
        let check = entries.iter().find(|e| e.name == "Check").unwrap();
        assert!(!dev.ongoing && dev.ongoing_by_default);
        assert!(!check.ongoing && !check.ongoing_by_default);

        // Explicit override keeps Dev finite.
        let RunStart::Tab { run: dev_run, .. } = launcher
            .run(RunRequest {
                entry: dev.key.clone(),
                arguments: Some(String::new()),
                when_running: None,
                title: "Dev".into(),
            })
            .unwrap()
        else {
            panic!("expected tab");
        };
        assert!(!dev_run.ongoing);
        let _ = ends.recv_timeout(TIME_LIMIT).unwrap();

        // Two Stopped runs promote Check to ongoing even without a static name match.
        for started_at in [1_795_600_800_000, 1_795_600_810_000] {
            let row = history.started(&check.key, "", started_at).unwrap();
            history
                .finished(row, crate::history::RunOutcome::Stopped, None, Some(1_000))
                .unwrap();
        }
        let RunStart::Tab { run: check_run, .. } = launcher
            .run(RunRequest {
                entry: check.key.clone(),
                arguments: Some(String::new()),
                when_running: None,
                title: "Check".into(),
            })
            .unwrap()
        else {
            panic!("expected tab");
        };
        assert!(check_run.ongoing);
        let _ = ends.recv_timeout(TIME_LIMIT).unwrap();
    }
}
