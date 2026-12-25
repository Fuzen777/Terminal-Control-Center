//! Running programs in pseudo-consoles: each run is a program with its output kept and shown in a terminal tab, its
//! input typed there, and its processes held in a job so Stop ends them all.
//!
//! `RunManager` holds the runs. The app crate implements `RunListener` (state changes, as events) and `OutputSink` (a
//! terminal's live output, over a channel), so this module stays free of Tauri.

pub mod arguments;
pub mod detached;
pub mod elevation;
pub mod environment;
pub mod interpreters;
pub mod job;
pub mod manager;
pub mod scrollback;
pub mod session;

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use manager::RunManager;

use crate::index::EntryKey;

/// What to start. Arguments are a list, never one glued string: each is quoted for the program as Windows' own rules
/// need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnSpec {
    /// A path, or a name found on the run's PATH.
    pub program: PathBuf,
    pub arguments: Vec<OsString>,
    /// The folder it starts in.
    pub folder: PathBuf,
}

impl SpawnSpec {
    /// `text` run by `cmd` in `folder`, as if typed at its prompt: `cmd /d /c <text>`. The text is split as Windows
    /// splits a command line, so quoted parts stay whole and are quoted again for `cmd`.
    pub fn command_line(text: &str, folder: PathBuf) -> Self {
        let mut arguments: Vec<OsString> = vec!["/d".into(), "/c".into()];
        arguments.extend(arguments::split(text).into_iter().map(OsString::from));
        Self {
            program: "cmd".into(),
            arguments,
            folder,
        }
    }
}

/// A run, as the UI names it. Stable for the run's life, across Rerun; never reused while the app runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RunId(pub u32);

/// Where a run is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RunState {
    Running,
    /// Ended by itself with exit code 0.
    Succeeded,
    /// Ended by itself with another exit code, or its end couldn't be read.
    Failed,
    /// Ended by Stop, whatever its exit code.
    Stopped,
}

/// What the UI shows of a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RunInfo {
    pub id: RunId,
    pub title: String,
    /// The entry it runs; none for a command line typed in development.
    pub entry: Option<EntryKey>,
    /// The arguments as they were typed, for the history.
    pub arguments: String,
    pub state: RunState,
    /// When it started, in milliseconds since 1970 (UTC).
    #[ts(type = "number")]
    pub started_at: u64,
    /// When it ended, in milliseconds since 1970 (UTC); none while it runs.
    #[ts(type = "number | null")]
    pub ended_at: Option<u64>,
    /// None while it runs, or when it couldn't be read.
    pub exit_code: Option<u32>,
    /// Whether it runs as an administrator, through `sudo`.
    pub elevated: bool,
    /// Snapshot of whether the entry is ongoing (closing its running tab skips confirmation).
    pub ongoing: bool,
}

/// A terminal's size in character cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalSize {
    pub columns: u16,
    pub rows: u16,
}

impl Default for TerminalSize {
    /// The size a run starts at before its terminal reports its own.
    fn default() -> Self {
        Self {
            columns: 120,
            rows: 30,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error("Couldn't start {program}: {reason}")]
    Start { program: String, reason: String },
    #[error("This run is no longer there.")]
    UnknownRun,
    #[error("This run is still running.")]
    StillRunning,
    #[error("Couldn't send the input: {0}")]
    Input(std::io::Error),
}

/// Told when a run starts or ends.
pub trait RunListener: Send + Sync {
    fn changed(&self, run: &RunInfo);

    /// A run closed while still in progress has finished ending (its process tree stopped).
    fn closed(&self, _run: &RunInfo) {}
}

/// Where an attached terminal's output goes.
pub trait OutputSink: Send {
    /// Everything the run kept so far, once, when the sink is attached and before any `output`.
    fn scrollback(&mut self, bytes: Vec<u8>);
    /// Output as it comes, after the scrollback.
    fn output(&mut self, bytes: &[u8]);
}

/// What a run of an entry does around its program: a registry file's snapshot before the import, and its status after.
pub trait RunHook: Send + Sync {
    /// Before the run starts, and before each Rerun. An error keeps it from starting, and says why.
    fn starting(&self) -> Result<(), String>;
    /// Once it has ended (or failed to start after `starting`), before any listener hears of it.
    fn ended(&self, state: RunState);
}

/// How `RunManager::start_with` starts a run.
#[derive(Clone, Default)]
pub struct StartOptions {
    pub hook: Option<Arc<dyn RunHook>>,
    /// Shown on the run: its program is `sudo`.
    pub elevated: bool,
    /// Snapshot of whether the run closes without confirmation while running.
    pub ongoing: bool,
}

/// Milliseconds since 1970 (UTC).
pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_line_keeps_its_quoted_parts_whole() {
        let spec = SpawnSpec::command_line(
            r#"pwsh -Command "cmd /c ping -t 127.0.0.1""#,
            PathBuf::from("C:\\"),
        );
        assert_eq!(spec.program, PathBuf::from("cmd"));
        assert_eq!(
            spec.arguments,
            ["/d", "/c", "pwsh", "-Command", "cmd /c ping -t 127.0.0.1"].map(OsString::from)
        );
    }
}
