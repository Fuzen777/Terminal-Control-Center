//! Entries, exposed to the UI: running one, what the details show of it, its command line, and opening it in an editor
//! or its folder.

use tauri::State;
use tcc_core::index::EntryKey;
use tcc_core::launch::{EntryDetails, EntryError, Launcher, RunRequest, RunStart};

use crate::library::Library;
use crate::runs::Runs;
use crate::shell;

fn launcher<'a>(library: &'a Library, runs: &'a Runs) -> Launcher<'a> {
    Launcher {
        settings: &library.settings,
        index: &library.index,
        history: &library.history,
        runs: &runs.0,
    }
}

/// Starts the entry in a new tab, or returns its run in progress for the UI to show (unless Run Another); a Detached
/// entry starts with no tab.
#[tauri::command]
pub async fn run_entry(
    library: State<'_, Library>,
    runs: State<'_, Runs>,
    request: RunRequest,
) -> Result<RunStart, EntryError> {
    launcher(&library, &runs).run(request)
}

#[tauri::command]
pub async fn entry_details(
    library: State<'_, Library>,
    runs: State<'_, Runs>,
    entry: EntryKey,
) -> Result<EntryDetails, EntryError> {
    launcher(&library, &runs).details(&entry)
}

/// The command line a run of the entry would have with `arguments` (none: the arguments of its last run).
#[tauri::command]
pub async fn command_line(
    library: State<'_, Library>,
    runs: State<'_, Runs>,
    entry: EntryKey,
    arguments: Option<String>,
) -> Result<String, EntryError> {
    launcher(&library, &runs).command_line(&entry, arguments)
}

fn not_opened(detail: String) -> EntryError {
    EntryError::NotOpened { detail }
}

/// Opens the entry's file in an editor, never running it (`shell::edit_file`).
#[tauri::command]
pub async fn open_in_editor(
    library: State<'_, Library>,
    runs: State<'_, Runs>,
    entry: EntryKey,
) -> Result<(), EntryError> {
    let file = launcher(&library, &runs).file(&entry)?;
    shell::in_background(
        move || shell::edit_file(&file).map_err(|error| not_opened(error.to_string())),
        not_opened,
    )
    .await
}

/// Shows the entry's file in the default folder app, selected.
#[tauri::command]
pub async fn reveal_in_folder(
    library: State<'_, Library>,
    runs: State<'_, Runs>,
    entry: EntryKey,
) -> Result<(), EntryError> {
    let file = launcher(&library, &runs).file(&entry)?;
    shell::in_background(
        move || shell::show_in_folder(&file).map_err(|error| not_opened(error.to_string())),
        not_opened,
    )
    .await
}
