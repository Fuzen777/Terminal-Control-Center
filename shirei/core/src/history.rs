//! The runs of entries, kept in `shirei.db`: each entry's latest run and run count for the list (Recent and Most Used),
//! its last runs for the details, and the arguments it last ran with.
//!
//! `HistoryRecorder` sits between the `RunManager` and the app's own listener, so every run of an entry is recorded
//! when it starts and when it ends, whoever started it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rusqlite::{OptionalExtension, Row, params};
use serde::Serialize;
use ts_rs::TS;

use crate::config::RunMode;
use crate::database::{Database, DatabaseError};
use crate::index::{Entry, EntryKey};
use crate::providers::ProviderId;
use crate::roots::RootId;
use crate::runner::{RunId, RunInfo, RunListener, RunState};
use crate::sync::lock;

/// How many runs the details list.
pub const DETAILS_RUN_COUNT: usize = 5;

/// How a run went, as the history keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RunOutcome {
    Running,
    Succeeded,
    Failed,
    Stopped,
    /// Started with no terminal: how it ended isn't known.
    Detached,
    /// Elevated, but Windows' prompt was declined: it never started.
    Cancelled,
}

impl RunOutcome {
    fn key(self) -> &'static str {
        match self {
            RunOutcome::Running => "running",
            RunOutcome::Succeeded => "succeeded",
            RunOutcome::Failed => "failed",
            RunOutcome::Stopped => "stopped",
            RunOutcome::Detached => "detached",
            RunOutcome::Cancelled => "cancelled",
        }
    }

    /// The outcome stored as `key`; a run the app was closed during reads as stopped.
    fn from_key(key: &str) -> Self {
        match key {
            "running" => RunOutcome::Running,
            "succeeded" => RunOutcome::Succeeded,
            "failed" => RunOutcome::Failed,
            "detached" => RunOutcome::Detached,
            "cancelled" => RunOutcome::Cancelled,
            _ => RunOutcome::Stopped,
        }
    }
}

impl From<RunState> for RunOutcome {
    fn from(state: RunState) -> Self {
        match state {
            RunState::Running => RunOutcome::Running,
            RunState::Succeeded => RunOutcome::Succeeded,
            RunState::Failed => RunOutcome::Failed,
            RunState::Stopped => RunOutcome::Stopped,
        }
    }
}

/// A run of an entry, finished or not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PastRun {
    /// When it started, in milliseconds since 1970 (UTC).
    #[ts(type = "number")]
    pub started_at: u64,
    /// None while it runs.
    #[ts(type = "number | null")]
    pub duration_ms: Option<u64>,
    pub outcome: RunOutcome,
    /// None while it runs, or when it couldn't be read.
    pub exit_code: Option<u32>,
    /// As they were typed.
    pub arguments: String,
}

/// What the details show of an entry's history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EntryHistory {
    /// What the Arguments field starts from: the arguments of the entry's last run, if it ran.
    pub last_arguments: Option<String>,
    /// The latest runs, newest first, at most `DETAILS_RUN_COUNT`.
    pub runs: Vec<PastRun>,
}

/// `ms` since 1970 as `started` stores it: UTC, ISO 8601 with milliseconds (`2026-11-25T10:00:00.123Z`).
pub(crate) fn iso_8601(ms: u64) -> String {
    let days = (ms / 86_400_000) as i64;
    let in_day = ms % 86_400_000;
    // Howard Hinnant's `civil_from_days`, for days since 1970 (no dates before it occur).
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        in_day / 3_600_000,
        in_day / 60_000 % 60,
        in_day / 1_000 % 60,
        in_day % 1_000
    )
}

/// The columns `past_run` reads, `started` turned back into milliseconds.
const PAST_RUN_COLUMNS: &str = "CAST(round(unixepoch(started, 'subsec') * 1000) AS INTEGER), duration_ms, outcome, exit_code, arguments";

fn past_run(row: &Row, first: usize) -> rusqlite::Result<PastRun> {
    Ok(PastRun {
        started_at: row.get::<_, i64>(first)?.try_into().unwrap_or(0),
        duration_ms: row
            .get::<_, Option<i64>>(first + 1)?
            .and_then(|duration| duration.try_into().ok()),
        outcome: RunOutcome::from_key(&row.get::<_, String>(first + 2)?),
        exit_code: row
            .get::<_, Option<i64>>(first + 3)?
            .and_then(|code| code.try_into().ok()),
        arguments: row.get(first + 4)?,
    })
}

/// The task as the tables key it: '' for an entry that isn't a task.
fn task_of(key: &EntryKey) -> &str {
    key.task.as_deref().unwrap_or_default()
}

pub struct History {
    database: Arc<Database>,
}

impl History {
    /// Reads the history in `database`. Runs still marked running are from a session that ended with them (the app
    /// quit or crashed, which ends its runs): they become stopped.
    pub fn open(database: Arc<Database>) -> Result<Self, DatabaseError> {
        database.lock().execute(
            "UPDATE runs SET outcome = 'stopped' WHERE outcome = 'running'",
            [],
        )?;
        Ok(Self { database })
    }

    /// Records a run of `key` in a terminal that started at `started_at` (milliseconds since 1970), and remembers its
    /// arguments for the entry's next run. Returns the run's row, for `ended`.
    pub fn started(
        &self,
        key: &EntryKey,
        arguments: &str,
        started_at: u64,
    ) -> Result<i64, DatabaseError> {
        self.started_in(key, arguments, started_at, RunMode::Terminal)
    }

    /// `started`, for a run in `mode`: Terminal, or Elevated (in a tab through `sudo`, or in a window of its own).
    pub fn started_in(
        &self,
        key: &EntryKey,
        arguments: &str,
        started_at: u64,
        mode: RunMode,
    ) -> Result<i64, DatabaseError> {
        self.insert(key, arguments, started_at, RunOutcome::Running, mode)
    }

    /// Records a Detached run of `key`, which has no end to record.
    pub fn detached(
        &self,
        key: &EntryKey,
        arguments: &str,
        started_at: u64,
    ) -> Result<(), DatabaseError> {
        self.insert(
            key,
            arguments,
            started_at,
            RunOutcome::Detached,
            RunMode::Detached,
        )
        .map(drop)
    }

    /// Records an Elevated run of `key` whose prompt was declined.
    pub fn cancelled(
        &self,
        key: &EntryKey,
        arguments: &str,
        started_at: u64,
    ) -> Result<(), DatabaseError> {
        self.insert(
            key,
            arguments,
            started_at,
            RunOutcome::Cancelled,
            RunMode::Elevated,
        )
        .map(drop)
    }

    fn insert(
        &self,
        key: &EntryKey,
        arguments: &str,
        started_at: u64,
        outcome: RunOutcome,
        mode: RunMode,
    ) -> Result<i64, DatabaseError> {
        let mode = match mode {
            RunMode::Terminal => "terminal",
            RunMode::Detached => "detached",
            RunMode::Elevated => "elevated",
        };
        let connection = self.database.lock();
        connection.execute(
            "INSERT INTO runs (root_id, path, task, arguments, mode, started, outcome)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                key.root.0,
                key.path,
                task_of(key),
                arguments,
                mode,
                iso_8601(started_at),
                outcome.key()
            ],
        )?;
        let row = connection.last_insert_rowid();
        connection.execute(
            "INSERT INTO last_arguments (root_id, path, task, arguments) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (root_id, path, task) DO UPDATE SET arguments = excluded.arguments",
            params![key.root.0, key.path, task_of(key), arguments],
        )?;
        Ok(row)
    }

    /// Records how the run in `row` ended.
    pub fn ended(&self, row: i64, run: &RunInfo) -> Result<(), DatabaseError> {
        let duration = run
            .ended_at
            .map(|ended_at| ended_at.saturating_sub(run.started_at));
        self.finished(row, RunOutcome::from(run.state), run.exit_code, duration)
    }

    /// Records how the run in `row` ended, after `duration_ms`: also a run in a window of its own, which has no
    /// `RunInfo`.
    pub fn finished(
        &self,
        row: i64,
        outcome: RunOutcome,
        exit_code: Option<u32>,
        duration_ms: Option<u64>,
    ) -> Result<(), DatabaseError> {
        self.database.lock().execute(
            "UPDATE runs SET duration_ms = ?1, exit_code = ?2, outcome = ?3 WHERE id = ?4",
            params![
                duration_ms.map(|duration| duration as i64),
                exit_code,
                outcome.key(),
                row
            ],
        )?;
        Ok(())
    }

    /// Resolves an entry's effective default `ongoing` flag from static heuristics and run history.
    /// Explicit `.shirei.toml` overrides are applied by callers on top of this result.
    pub fn resolve_ongoing_default(
        provider: ProviderId,
        static_default: bool,
        succeeded: u32,
        stopped: u32,
    ) -> bool {
        if provider == ProviderId::Registry {
            return false;
        }
        if stopped >= 2 && succeeded == 0 {
            return true;
        }
        if succeeded >= 2 && stopped == 0 {
            return false;
        }
        static_default
    }

    /// Gives each entry its latest run, run count, and history-informed ongoing default.
    pub fn annotate(&self, entries: &mut [Entry]) -> Result<(), DatabaseError> {
        let connection = self.database.lock();
        // With `max()`, SQLite takes the other bare columns from the row holding the maximum: the latest run.
        let mut statement = connection.prepare(&format!(
            "SELECT root_id, path, task, count(*), max(started), {PAST_RUN_COLUMNS},
                    SUM(CASE WHEN outcome = 'succeeded' THEN 1 ELSE 0 END),
                    SUM(CASE WHEN outcome = 'stopped' THEN 1 ELSE 0 END)
             FROM runs GROUP BY root_id, path, task"
        ))?;
        let summaries: HashMap<EntryKey, (PastRun, u32, u32, u32)> = statement
            .query_map([], |row| {
                let task: String = row.get(2)?;
                let key = EntryKey {
                    root: RootId(row.get(0)?),
                    path: row.get(1)?,
                    task: (!task.is_empty()).then_some(task),
                };
                let count = row.get::<_, i64>(3)?.try_into().unwrap_or(u32::MAX);
                let succeeded = row.get::<_, i64>(10)?.try_into().unwrap_or(0);
                let stopped = row.get::<_, i64>(11)?.try_into().unwrap_or(0);
                Ok((key, (past_run(row, 5)?, count, succeeded, stopped)))
            })?
            .collect::<Result<_, _>>()?;
        for entry in entries {
            let summary = summaries.get(&entry.key);
            entry.last_run = summary.map(|(run, _, _, _)| run.clone());
            entry.run_count = summary.map_or(0, |(_, count, _, _)| *count);
            let (succeeded, stopped) = summary.map_or((0, 0), |(_, _, s, st)| (*s, *st));
            let effective_default = Self::resolve_ongoing_default(
                entry.provider,
                entry.ongoing_by_default,
                succeeded,
                stopped,
            );
            entry.ongoing_by_default = effective_default;
            entry.ongoing = entry.settings.ongoing.unwrap_or(effective_default);
        }
        Ok(())
    }

    /// The history-informed default `ongoing` flag for a single entry.
    pub fn ongoing_default(
        &self,
        key: &EntryKey,
        provider: ProviderId,
        static_default: bool,
    ) -> Result<bool, DatabaseError> {
        let (succeeded, stopped): (i64, i64) = self.database.lock().query_row(
            "SELECT COALESCE(SUM(CASE WHEN outcome = 'succeeded' THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN outcome = 'stopped' THEN 1 ELSE 0 END), 0)
             FROM runs WHERE root_id = ?1 AND path = ?2 AND task = ?3",
            params![key.root.0, key.path, task_of(key)],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok(Self::resolve_ongoing_default(
            provider,
            static_default,
            succeeded.try_into().unwrap_or(0),
            stopped.try_into().unwrap_or(0),
        ))
    }

    /// The arguments `key` last ran with, if it ran.
    pub fn last_arguments(&self, key: &EntryKey) -> Result<Option<String>, DatabaseError> {
        Ok(self
            .database
            .lock()
            .query_row(
                "SELECT arguments FROM last_arguments WHERE root_id = ?1 AND path = ?2 AND task = ?3",
                params![key.root.0, key.path, task_of(key)],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// What the details show of `key`'s history.
    pub fn of_entry(&self, key: &EntryKey) -> Result<EntryHistory, DatabaseError> {
        let last_arguments = self.last_arguments(key)?;
        let connection = self.database.lock();
        let mut statement = connection.prepare(&format!(
            "SELECT {PAST_RUN_COLUMNS} FROM runs WHERE root_id = ?1 AND path = ?2 AND task = ?3
             ORDER BY started DESC, id DESC LIMIT ?4"
        ))?;
        let runs = statement
            .query_map(
                params![key.root.0, key.path, task_of(key), DETAILS_RUN_COUNT as i64],
                |row| past_run(row, 0),
            )?
            .collect::<Result<_, _>>()?;
        Ok(EntryHistory {
            last_arguments,
            runs,
        })
    }
}

/// Records every run of an entry in the history, then passes the change on to `inner`, so the history is up to date
/// by the time the UI hears of it.
pub struct HistoryRecorder {
    history: Arc<History>,
    inner: Arc<dyn RunListener>,
    /// The history row of each run of an entry in progress. A Rerun is a new run, under the same id.
    rows: Mutex<HashMap<RunId, i64>>,
}

impl HistoryRecorder {
    pub fn new(history: Arc<History>, inner: Arc<dyn RunListener>) -> Self {
        Self {
            history,
            inner,
            rows: Mutex::default(),
        }
    }

    fn record(&self, run: &RunInfo, key: &EntryKey) -> Result<(), DatabaseError> {
        let mode = if run.elevated {
            RunMode::Elevated
        } else {
            RunMode::Terminal
        };
        if run.state == RunState::Running {
            let row = self
                .history
                .started_in(key, &run.arguments, run.started_at, mode)?;
            lock(&self.rows).insert(run.id, row);
            return Ok(());
        }
        let row = lock(&self.rows).remove(&run.id);
        // A run that ended before its start was recorded (never seen) is recorded whole.
        let row = match row {
            Some(row) => row,
            None => self
                .history
                .started_in(key, &run.arguments, run.started_at, mode)?,
        };
        self.history.ended(row, run)
    }
}

impl RunListener for HistoryRecorder {
    fn changed(&self, run: &RunInfo) {
        if let Some(key) = &run.entry
            && let Err(error) = self.record(run, key)
        {
            // The run goes on; only its line in the history is missing.
            eprintln!("Couldn't record the run of {}: {error}", key.path);
        }
        self.inner.changed(run);
    }

    fn closed(&self, run: &RunInfo) {
        if let Some(key) = &run.entry
            && let Err(error) = self.record(run, key)
        {
            eprintln!("Couldn't record the run of {}: {error}", key.path);
        }
        self.inner.closed(run);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(path: &str, task: Option<&str>) -> EntryKey {
        EntryKey {
            root: RootId("0123abcd".into()),
            path: path.into(),
            task: task.map(str::to_owned),
        }
    }

    fn run(id: u32, entry: &EntryKey, state: RunState, started_at: u64) -> RunInfo {
        RunInfo {
            id: RunId(id),
            title: "Check".into(),
            entry: Some(entry.clone()),
            arguments: "-Fast".into(),
            state,
            started_at,
            ended_at: (state != RunState::Running).then_some(started_at + 1_500),
            exit_code: match state {
                RunState::Succeeded => Some(0),
                RunState::Failed => Some(2),
                _ => None,
            },
            elevated: false,
            ongoing: false,
        }
    }

    fn entry(key: &EntryKey) -> Entry {
        Entry {
            key: key.clone(),
            provider: crate::providers::ProviderId::Batch,
            name: "Check".into(),
            project: Vec::new(),
            subfolders: Vec::new(),
            summary: String::new(),
            description: String::new(),
            mode: crate::config::RunMode::Terminal,
            confirm: false,
            ongoing: false,
            favorite: false,
            hidden: false,
            presets: Vec::new(),
            settings: crate::config::EntrySettings::default(),
            custom_icon: None,
            smart_icon: None,
            command: None,
            confirm_by_default: false,
            ongoing_by_default: false,
            mode_by_default: crate::config::RunMode::Terminal,
            registry_status: None,
            last_run: None,
            run_count: 0,
        }
    }

    #[derive(Default)]
    struct Silent;

    impl RunListener for Silent {
        fn changed(&self, _run: &RunInfo) {}
    }

    /// 2026-11-25 10:00:00.123 UTC.
    const MORNING: u64 = 1_795_600_800_123;

    #[test]
    fn writes_times_as_iso_8601() {
        assert_eq!(iso_8601(MORNING), "2026-11-25T10:00:00.123Z");
        assert_eq!(iso_8601(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso_8601(951_782_400_000), "2000-02-29T00:00:00.000Z");
    }

    #[test]
    fn counts_runs_and_keeps_the_latest() {
        let history =
            Arc::new(History::open(Arc::new(Database::open_in_memory().unwrap())).unwrap());
        let recorder = HistoryRecorder::new(history.clone(), Arc::new(Silent));
        let check = key("Apps/Tsundoku/Scripts/Check.cmd", None);
        let dev = key("Apps/Tsundoku/tsundoku/package.json", Some("dev"));
        for (id, started_at, state) in [
            (1, MORNING, RunState::Succeeded),
            (2, MORNING + 60_000, RunState::Failed),
        ] {
            recorder.changed(&run(id, &check, RunState::Running, started_at));
            recorder.changed(&run(id, &check, state, started_at));
        }
        recorder.changed(&run(3, &dev, RunState::Running, MORNING + 5_000));

        let mut entries = [entry(&check), entry(&dev), entry(&key("Other.cmd", None))];
        history.annotate(&mut entries).unwrap();
        assert_eq!(entries[0].run_count, 2);
        assert_eq!(
            entries[0].last_run,
            Some(PastRun {
                started_at: MORNING + 60_000,
                duration_ms: Some(1_500),
                outcome: RunOutcome::Failed,
                exit_code: Some(2),
                arguments: "-Fast".into(),
            })
        );
        assert_eq!(entries[1].run_count, 1);
        assert_eq!(
            entries[1].last_run.as_ref().map(|run| run.outcome),
            Some(RunOutcome::Running)
        );
        assert_eq!(
            (entries[2].run_count, entries[2].last_run.is_none()),
            (0, true)
        );

        let details = history.of_entry(&check).unwrap();
        assert_eq!(details.last_arguments.as_deref(), Some("-Fast"));
        assert_eq!(
            details
                .runs
                .iter()
                .map(|run| run.started_at)
                .collect::<Vec<_>>(),
            [MORNING + 60_000, MORNING]
        );
    }

    #[test]
    fn a_rerun_is_a_new_run() {
        let history =
            Arc::new(History::open(Arc::new(Database::open_in_memory().unwrap())).unwrap());
        let recorder = HistoryRecorder::new(history.clone(), Arc::new(Silent));
        let check = key("Check.cmd", None);
        for started_at in [MORNING, MORNING + 10_000] {
            recorder.changed(&run(1, &check, RunState::Running, started_at));
            recorder.changed(&run(1, &check, RunState::Succeeded, started_at));
        }
        let runs = history.of_entry(&check).unwrap().runs;
        assert_eq!(runs.len(), 2);
        assert!(runs.iter().all(|run| run.outcome == RunOutcome::Succeeded));
    }

    #[test]
    fn runs_left_running_become_stopped_at_the_next_start() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("shirei.db");
        let check = key("Check.cmd", None);
        {
            let history = History::open(Arc::new(Database::open(&path).unwrap())).unwrap();
            history.started(&check, "", MORNING).unwrap();
        }
        let history = History::open(Arc::new(Database::open(&path).unwrap())).unwrap();
        let runs = history.of_entry(&check).unwrap().runs;
        assert_eq!(runs[0].outcome, RunOutcome::Stopped);
        assert_eq!(runs[0].started_at, MORNING);
    }

    #[test]
    fn a_command_line_run_is_not_recorded() {
        let history =
            Arc::new(History::open(Arc::new(Database::open_in_memory().unwrap())).unwrap());
        let recorder = HistoryRecorder::new(history.clone(), Arc::new(Silent));
        let mut typed = run(1, &key("x", None), RunState::Running, MORNING);
        typed.entry = None;
        recorder.changed(&typed);
        let count: i64 = history
            .database
            .lock()
            .query_row("SELECT count(*) FROM runs", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn a_closed_running_run_is_recorded_as_stopped() {
        let history =
            Arc::new(History::open(Arc::new(Database::open_in_memory().unwrap())).unwrap());
        let recorder = HistoryRecorder::new(history.clone(), Arc::new(Silent));
        let check = key("Check.cmd", None);
        recorder.changed(&run(1, &check, RunState::Running, MORNING));
        recorder.closed(&run(1, &check, RunState::Stopped, MORNING));
        let runs = history.of_entry(&check).unwrap().runs;
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].outcome, RunOutcome::Stopped);
        assert_eq!(runs[0].duration_ms, Some(1_500));
    }

    #[test]
    fn history_promotes_and_demotes_ongoing_defaults_and_respects_overrides() {
        let history =
            Arc::new(History::open(Arc::new(Database::open_in_memory().unwrap())).unwrap());
        let recorder = HistoryRecorder::new(history.clone(), Arc::new(Silent));
        let stopped_twice = key("CustomLoop.cmd", None);
        let succeeded_twice = key("DevHelper.cmd", None);
        let mixed = key("Flaky.cmd", None);
        let overridden = key("Forced.cmd", None);
        let reg = key("Dev.reg", None);

        for (id, started_at) in [(1, MORNING), (2, MORNING + 10_000)] {
            recorder.changed(&run(id, &stopped_twice, RunState::Running, started_at));
            recorder.changed(&run(id, &stopped_twice, RunState::Stopped, started_at));
            recorder.changed(&run(
                id + 10,
                &succeeded_twice,
                RunState::Running,
                started_at,
            ));
            recorder.changed(&run(
                id + 10,
                &succeeded_twice,
                RunState::Succeeded,
                started_at,
            ));
            recorder.changed(&run(id + 20, &overridden, RunState::Running, started_at));
            recorder.changed(&run(id + 20, &overridden, RunState::Stopped, started_at));
            recorder.changed(&run(id + 30, &reg, RunState::Running, started_at));
            recorder.changed(&run(id + 30, &reg, RunState::Stopped, started_at));
        }
        recorder.changed(&run(50, &mixed, RunState::Running, MORNING));
        recorder.changed(&run(50, &mixed, RunState::Stopped, MORNING));
        recorder.changed(&run(51, &mixed, RunState::Running, MORNING + 10_000));
        recorder.changed(&run(51, &mixed, RunState::Succeeded, MORNING + 10_000));

        let promoted = entry(&stopped_twice);
        let mut demoted = entry(&succeeded_twice);
        demoted.ongoing_by_default = true;
        demoted.ongoing = true;
        let mut unchanged = entry(&mixed);
        unchanged.ongoing_by_default = true;
        unchanged.ongoing = true;
        let mut explicit = entry(&overridden);
        explicit.settings.ongoing = Some(false);
        let mut reg_entry = entry(&reg);
        reg_entry.provider = ProviderId::Registry;

        let mut entries = [promoted, demoted, unchanged, explicit, reg_entry];
        history.annotate(&mut entries).unwrap();
        assert!(entries[0].ongoing && entries[0].ongoing_by_default);
        assert!(!entries[1].ongoing && !entries[1].ongoing_by_default);
        assert!(entries[2].ongoing && entries[2].ongoing_by_default);
        assert!(!entries[3].ongoing && entries[3].ongoing_by_default);
        assert!(!entries[4].ongoing && !entries[4].ongoing_by_default);
    }
}
