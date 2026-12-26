//! One run of a program in a pseudo-console: started, read, written to, resized and stopped.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};

use super::environment::fresh_environment;
use super::job::ProcessTree;
use super::scrollback::Scrollback;
use super::{OutputSink, RunError, SpawnSpec, TerminalSize};
use crate::sync::lock;

/// How much output is read at a time.
const READ_SIZE: usize = 8 * 1024;

/// How long after the program ends its last output is still read, before the pseudo-console is closed. Its output
/// pipe only ends when the pseudo-console closes, not when the program does; closing it at once can cut the last
/// lines.
const LAST_OUTPUT_DELAY: Duration = Duration::from_millis(150);

/// A run's output: kept for a terminal attached later, and passed on to the one attached now.
#[derive(Default)]
pub struct RunOutput {
    scrollback: Scrollback,
    sink: Option<Box<dyn OutputSink>>,
}

impl RunOutput {
    fn push(&mut self, bytes: &[u8]) {
        self.scrollback.push(bytes);
        if let Some(sink) = &mut self.sink {
            sink.output(bytes);
        }
    }

    /// Gives `sink` everything kept so far, then everything that comes. Done under the output's lock, so no byte is
    /// lost or sent twice between the two.
    pub fn attach(&mut self, mut sink: Box<dyn OutputSink>) {
        sink.scrollback(self.scrollback.contents());
        self.sink = Some(sink);
    }

    pub fn detach(&mut self) {
        self.sink = None;
    }

    /// Forgets the output, for a Rerun. The attached terminal is detached: it attaches again to start afresh.
    pub fn reset(&mut self) {
        self.scrollback.clear();
        self.sink = None;
    }
}

/// How a run ended.
#[derive(Debug, Clone, Copy)]
pub struct Ended {
    /// None when it couldn't be read.
    pub exit_code: Option<u32>,
    /// Whether Stop ended it.
    pub stopped: bool,
}

/// A program running in a pseudo-console.
pub struct RunSession {
    writer: Mutex<Option<Box<dyn Write + Send>>>,
    master: Mutex<Option<Box<dyn MasterPty + Send>>>,
    tree: ProcessTree,
    stop_requested: AtomicBool,
}

impl RunSession {
    /// Starts `spec` in a new pseudo-console of `size`, in the user's current environment. Its output goes to
    /// `output`; `on_end` is called once it has ended and all its output has been read.
    pub fn start(
        spec: &SpawnSpec,
        size: TerminalSize,
        output: Arc<Mutex<RunOutput>>,
        on_end: impl FnOnce(Ended) + Send + 'static,
    ) -> Result<Arc<Self>, RunError> {
        let program = spec.program.display().to_string();
        let start_error = |reason: String| RunError::Start {
            program: program.clone(),
            reason,
        };

        let tree = ProcessTree::new().map_err(|error| start_error(error.to_string()))?;
        let pair = native_pty_system()
            .openpty(pty_size(size))
            .map_err(|error| start_error(format!("{error:#}")))?;

        let mut command = CommandBuilder::new(&spec.program);
        command.args(&spec.arguments);
        command.env_clear();
        for (name, value) in fresh_environment() {
            command.env(name, value);
        }
        command.cwd(&spec.folder);

        let mut child = pair
            .slave
            .spawn_command(command)
            .map_err(|error| start_error(format!("{error:#}")))?;
        drop(pair.slave);
        // At once: the program needs tens of milliseconds before it can start anything, which then joins the job too.
        let joined = match child.process_id() {
            Some(process_id) => tree.add(process_id),
            None => Err(std::io::Error::other("its process id is unknown")),
        };
        if let Err(error) = joined {
            let _ = child.kill();
            return Err(start_error(error.to_string()));
        }

        let writer = pair
            .master
            .take_writer()
            .map_err(|error| start_error(format!("{error:#}")));
        let reader = pair
            .master
            .try_clone_reader()
            .map_err(|error| start_error(format!("{error:#}")));
        let (writer, mut reader) = match (writer, reader) {
            (Ok(writer), Ok(reader)) => (writer, reader),
            (Err(error), _) | (_, Err(error)) => {
                tree.end();
                return Err(error);
            }
        };

        let session = Arc::new(Self {
            writer: Mutex::new(Some(writer)),
            master: Mutex::new(Some(pair.master)),
            tree,
            stop_requested: AtomicBool::new(false),
        });

        let answering = Arc::clone(&session);
        let reading = thread::spawn(move || {
            let mut buffer = vec![0; READ_SIZE];
            let mut first_read = true;
            // A read of nothing, or a broken pipe, is the pseudo-console closing.
            while let Ok(count @ 1..) = reader.read(&mut buffer) {
                let mut bytes = &buffer[..count];
                let without_request;
                if std::mem::take(&mut first_read)
                    && let Some(rest) = answer_cursor_request(bytes, &answering)
                {
                    without_request = rest;
                    bytes = &without_request;
                }
                if !bytes.is_empty() {
                    lock(&output).push(bytes);
                }
            }
        });

        let waited = Arc::clone(&session);
        thread::spawn(move || {
            let exit_code = child.wait().ok().map(|status| status.exit_code());
            let stopped = waited.stop_requested.load(Ordering::SeqCst);
            if !stopped {
                waited.tree.release();
            }
            thread::sleep(LAST_OUTPUT_DELAY);
            waited.close();
            let _ = reading.join();
            on_end(Ended { exit_code, stopped });
        });

        Ok(session)
    }

    /// Sends typed input to the program.
    pub fn write(&self, bytes: &[u8]) -> Result<(), RunError> {
        let mut writer = lock(&self.writer);
        let Some(writer) = writer.as_mut() else {
            // The run has ended: input to it goes nowhere, as in a closed console.
            return Ok(());
        };
        writer
            .write_all(bytes)
            .and_then(|()| writer.flush())
            .map_err(RunError::Input)
    }

    pub fn resize(&self, size: TerminalSize) {
        if let Some(master) = lock(&self.master).as_ref() {
            // Best effort: a pseudo-console closing as this runs has nothing left to lay out.
            let _ = master.resize(pty_size(size));
        }
    }

    /// Ends the program and everything it started.
    pub fn stop(&self) {
        self.stop_requested.store(true, Ordering::SeqCst);
        self.tree.end();
    }

    /// Closes the pseudo-console, which ends its output pipe and so the reading thread.
    fn close(&self) {
        lock(&self.writer).take();
        lock(&self.master).take();
    }

    #[cfg(all(test, windows))]
    pub fn active_processes(&self) -> u32 {
        self.tree.active_processes()
    }
}

/// The pseudo-console starts by asking where the cursor is (`ESC [ 6 n`), and holds the program back until it hears.
/// A run must start even with no terminal attached (the window hidden), and a terminal attached later must not answer
/// a second time into the program's input, so the session answers it, top left as the terminal is reset for each run,
/// and leaves the request out of the output. Gives the output without the request, or `None` when it wasn't there.
fn answer_cursor_request(bytes: &[u8], session: &RunSession) -> Option<Vec<u8>> {
    const CURSOR_POSITION_REQUEST: &[u8] = b"\x1b[6n";
    const CURSOR_AT_TOP_LEFT: &[u8] = b"\x1b[1;1R";

    let position = bytes
        .windows(CURSOR_POSITION_REQUEST.len())
        .position(|window| window == CURSOR_POSITION_REQUEST)?;
    // Best effort: if the answer can't be sent, the program has already gone.
    let _ = session.write(CURSOR_AT_TOP_LEFT);
    Some(
        [
            &bytes[..position],
            &bytes[position + CURSOR_POSITION_REQUEST.len()..],
        ]
        .concat(),
    )
}

fn pty_size(size: TerminalSize) -> PtySize {
    PtySize {
        rows: size.rows.max(1),
        cols: size.columns.max(1),
        pixel_width: 0,
        pixel_height: 0,
    }
}
