//! Runs, exposed to the UI: commands to start, attach to, type into, resize, stop, rerun and close them, the
//! `run-changed` event, and the forwarder that carries an attached terminal's output over a channel.

use std::mem;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{background, library::Library, tray};
use shirei_core::background::RunEnding;
use shirei_core::launch::WindowRunListener;
use shirei_core::runner::{
    OutputSink, RunId, RunInfo, RunListener, RunManager, SpawnSpec, TerminalSize,
};
use shirei_core::settings::RunsSettings;

/// Sent with a run's `RunInfo` when it starts or ends.
const RUN_CHANGED_EVENT: &str = "run-changed";

/// Sent with a run's `RunInfo` once a run closed while in progress has stopped ending.
const RUN_CLOSED_EVENT: &str = "run-closed";

/// The longest a terminal waits for output already read: at most one message a frame.
const FORWARD_INTERVAL: Duration = Duration::from_millis(16);

/// Output gathered past this is sent at once, so a flood of lines is a few large messages rather than one huge one.
const FORWARD_SIZE: usize = 64 * 1024;

/// The app's runs, and who hears of a run in an administrator's window of its own ending.
pub struct Runs(pub RunManager, pub Arc<dyn WindowRunListener>);

/// Tells the UI when a run starts or ends.
pub struct RunEvents(pub AppHandle);

impl RunListener for RunEvents {
    fn changed(&self, run: &RunInfo) {
        // Best effort: a UI that isn't listening reads the runs again with `list_runs` when it starts.
        let _ = self.0.emit(RUN_CHANGED_EVENT, run);
        tray::runs_changed(&self.0);
        background::run_ended(&self.0, Some(run.id), &run.title, RunEnding::of_run(run));
    }

    fn closed(&self, run: &RunInfo) {
        let _ = self.0.emit(RUN_CLOSED_EVENT, run);
        tray::runs_changed(&self.0);
    }
}

#[tauri::command]
pub async fn list_runs(runs: State<'_, Runs>) -> Result<Vec<RunInfo>, String> {
    Ok(runs.0.list())
}

/// Development only: runs `text` with `cmd` in the user's home folder, from the field above the terminal panel.
#[tauri::command]
pub async fn run_command_line(
    app: AppHandle,
    runs: State<'_, Runs>,
    text: String,
) -> Result<RunInfo, String> {
    if !cfg!(debug_assertions) {
        return Err("Running a command line is only in development builds.".into());
    }
    let home = app.path().home_dir().map_err(|error| error.to_string())?;
    let spec = SpawnSpec::command_line(&text, home);
    runs.0
        .start(text, spec, None, String::new())
        .map_err(|error| error.to_string())
}

/// Sends the run's output so far as one message, then its output as it comes, each message raw bytes (an
/// `ArrayBuffer` in the UI). Replaces the terminal attached before.
#[tauri::command]
pub async fn attach_run(
    runs: State<'_, Runs>,
    run: RunId,
    channel: Channel<InvokeResponseBody>,
) -> Result<(), String> {
    runs.0
        .attach(run, Box::new(ChannelSink::new(channel)))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn detach_run(runs: State<'_, Runs>, run: RunId) -> Result<(), String> {
    runs.0.detach(run);
    Ok(())
}

#[tauri::command]
pub async fn write_run(runs: State<'_, Runs>, run: RunId, text: String) -> Result<(), String> {
    runs.0
        .write(run, text.as_bytes())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn resize_run(
    runs: State<'_, Runs>,
    run: RunId,
    columns: u16,
    rows: u16,
) -> Result<(), String> {
    runs.0.resize(run, TerminalSize { columns, rows });
    Ok(())
}

#[tauri::command]
pub async fn stop_run(runs: State<'_, Runs>, run: RunId) -> Result<(), String> {
    runs.0.stop(run);
    Ok(())
}

/// Starts a finished run again in its tab. Its terminal attaches again afterwards.
#[tauri::command]
pub async fn restart_run(runs: State<'_, Runs>, run: RunId) -> Result<RunInfo, String> {
    runs.0.restart(run).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn close_run(app: AppHandle, runs: State<'_, Runs>, run: RunId) -> Result<(), String> {
    runs.0.close(run);
    // Refresh the tray immediately; `run-closed` follows once the process tree stops.
    tray::runs_changed(&app);
    Ok(())
}

/// Settings → Runs.
#[tauri::command]
pub fn runs_options(library: State<'_, Library>) -> RunsSettings {
    library.settings.get().runs
}

/// Saves Settings → Runs.
#[tauri::command]
pub fn save_runs_options(
    library: State<'_, Library>,
    options: RunsSettings,
) -> Result<RunsSettings, String> {
    library
        .settings
        .update(|settings| {
            settings.runs = options;
            settings.runs
        })
        .map_err(|error| error.to_string())
}

/// Output waiting to be sent to a terminal.
#[derive(Default)]
struct Pending {
    bytes: Vec<u8>,
    /// Set when the terminal detaches or its channel fails: the forwarder sends what is left and ends.
    closed: bool,
}

struct Forwarding {
    pending: Mutex<Pending>,
    wake: Condvar,
}

/// An attached terminal: output gathers here and a thread of its own sends it, at most every `FORWARD_INTERVAL` or
/// `FORWARD_SIZE`.
struct ChannelSink {
    channel: Channel<InvokeResponseBody>,
    forwarding: Arc<Forwarding>,
}

impl ChannelSink {
    fn new(channel: Channel<InvokeResponseBody>) -> Self {
        let forwarding = Arc::new(Forwarding {
            pending: Mutex::default(),
            wake: Condvar::new(),
        });
        let forwarder = Arc::clone(&forwarding);
        let sent_to = channel.clone();
        thread::spawn(move || forward(&forwarder, &sent_to));
        Self {
            channel,
            forwarding,
        }
    }
}

impl OutputSink for ChannelSink {
    fn scrollback(&mut self, bytes: Vec<u8>) {
        // Directly, before any output can reach the forwarder.
        if self.channel.send(InvokeResponseBody::Raw(bytes)).is_err() {
            self.forwarding
                .pending
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .closed = true;
        }
    }

    fn output(&mut self, bytes: &[u8]) {
        let mut pending = self
            .forwarding
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if !pending.closed {
            pending.bytes.extend_from_slice(bytes);
            self.forwarding.wake.notify_one();
        }
    }
}

impl Drop for ChannelSink {
    fn drop(&mut self) {
        self.forwarding
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .closed = true;
        self.forwarding.wake.notify_one();
    }
}

/// Sends gathered output: at once after a quiet moment (so typing echoes without delay), else once a frame, or sooner
/// once `FORWARD_SIZE` has gathered.
fn forward(forwarding: &Forwarding, channel: &Channel<InvokeResponseBody>) {
    let mut last_sent = Instant::now() - FORWARD_INTERVAL;
    let mut pending = forwarding
        .pending
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    loop {
        while pending.bytes.is_empty() && !pending.closed {
            pending = forwarding
                .wake
                .wait(pending)
                .unwrap_or_else(PoisonError::into_inner);
        }
        if pending.bytes.is_empty() {
            return;
        }
        let send_at = last_sent + FORWARD_INTERVAL;
        while pending.bytes.len() < FORWARD_SIZE && !pending.closed {
            let left = send_at.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            pending = forwarding
                .wake
                .wait_timeout(pending, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        let bytes = mem::take(&mut pending.bytes);
        drop(pending);
        let sent = channel.send(InvokeResponseBody::Raw(bytes));
        last_sent = Instant::now();
        pending = forwarding
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if sent.is_err() {
            // The page is gone (reloaded, or the window's WebView restarted): it attaches again when it can.
            pending.closed = true;
            pending.bytes.clear();
        }
    }
}
