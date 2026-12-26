//! Detached runs: started with no window and no terminal, in no job, so they outlive the app. Nothing of them is kept
//! but the history's line.

use std::path::Path;

use super::SpawnSpec;
use super::environment::fresh_environment;

/// Starts `spec` (whose program is already a path) in the user's current environment, with no console window. Its
/// output goes nowhere.
#[cfg(windows)]
pub fn start(spec: &SpawnSpec) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    use windows_sys::Win32::System::Threading::{
        CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW,
    };

    let command = |flags: u32| {
        let mut command = Command::new(&spec.program);
        command
            .args(&spec.arguments)
            .current_dir(&spec.folder)
            .env_clear()
            .envs(fresh_environment())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(flags);
        command
    };
    let flags = CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP;
    // When the app itself is in a job (started from a terminal that holds one), the run leaves it if the job allows,
    // so closing that terminal doesn't end it.
    let started = command(flags | CREATE_BREAKAWAY_FROM_JOB)
        .spawn()
        .or_else(|_| command(flags).spawn())?;
    // Dropping the handle neither waits for it nor ends it.
    drop(started);
    Ok(())
}

#[cfg(not(windows))]
pub fn start(spec: &SpawnSpec) -> std::io::Result<()> {
    std::process::Command::new(&spec.program)
        .args(&spec.arguments)
        .current_dir(&spec.folder)
        .envs(fresh_environment())
        .spawn()
        .map(drop)
}

/// Why `open` failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// No program is associated with the file's type.
    NoAssociation,
    Failed(String),
}

/// Opens `file` with the program Windows associates with its type (the `open` verb), with `arguments` and in
/// `folder`: how an AutoHotkey script starts, so its `#Requires` picks the right AutoHotkey.
#[cfg(windows)]
pub fn open(file: &Path, arguments: &[std::ffi::OsString], folder: &Path) -> Result<(), OpenError> {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;

    use windows_sys::Win32::UI::Shell::{SE_ERR_ASSOCINCOMPLETE, SE_ERR_NOASSOC, ShellExecuteW};
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide = |text: &std::ffi::OsStr| -> Vec<u16> { text.encode_wide().chain([0]).collect() };
    let verb = wide("open".as_ref());
    let file_wide = wide(file.as_os_str());
    let parameters = wide(super::arguments::join(arguments).as_ref());
    let folder_wide = wide(folder.as_os_str());
    // SAFETY: every string is NUL-terminated and outlives the call; no window owns the call.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            file_wide.as_ptr(),
            parameters.as_ptr(),
            folder_wide.as_ptr(),
            SW_SHOWNORMAL,
        )
    } as isize;
    // Above 32 is success; below, one of the `SE_ERR_` codes.
    match result {
        code if code > 32 => Ok(()),
        code if code == SE_ERR_NOASSOC as isize || code == SE_ERR_ASSOCINCOMPLETE as isize => {
            Err(OpenError::NoAssociation)
        }
        code => Err(OpenError::Failed(
            std::io::Error::from_raw_os_error(code as i32).to_string(),
        )),
    }
}

#[cfg(not(windows))]
pub fn open(
    _file: &Path,
    _arguments: &[std::ffi::OsString],
    _folder: &Path,
) -> Result<(), OpenError> {
    Err(OpenError::NoAssociation)
}
