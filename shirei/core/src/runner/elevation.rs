//! Elevated runs: through Windows' `sudo` in the run's own tab when `sudo` runs inline, else in an administrator's
//! console window of its own, through Windows' prompt (`runas`), whose output the app never sees.

use std::ffi::OsString;
use std::path::PathBuf;

use serde::Serialize;
use ts_rs::TS;

use super::SpawnSpec;
use crate::registry::view::{LiveRegistry, RegistryView};
use crate::registry::{Hive, KeyPath, kind};

/// How `sudo` is set up (Settings → System → For Developers → Enable sudo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SudoMode {
    /// No `sudo.exe`: Windows before 24H2.
    Unavailable,
    Disabled,
    /// In a new window.
    NewWindow,
    /// In the same console, with its input closed.
    InputClosed,
    /// In the same console, as any other program.
    Inline,
}

/// `C:\Windows\System32\<program>`.
fn system_program(program: &str) -> PathBuf {
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| OsString::from(r"C:\Windows"));
    PathBuf::from(windows).join("System32").join(program)
}

pub fn sudo_path() -> PathBuf {
    system_program("sudo.exe")
}

/// The mode `sudo` runs in, from where Windows keeps it (`Enabled`: 1 a new window, 2 input closed, 3 inline).
pub fn sudo_mode() -> SudoMode {
    if !sudo_path().is_file() {
        return SudoMode::Unavailable;
    }
    let key = KeyPath::new(
        Hive::LocalMachine,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Sudo",
    );
    let enabled = LiveRegistry
        .value(&key, "Enabled")
        .ok()
        .flatten()
        .filter(|value| value.kind == kind::DWORD && value.data.len() == 4)
        .map_or(0, |value| {
            u32::from_le_bytes([value.data[0], value.data[1], value.data[2], value.data[3]])
        });
    match enabled {
        1 => SudoMode::NewWindow,
        2 => SudoMode::InputClosed,
        3 => SudoMode::Inline,
        _ => SudoMode::Disabled,
    }
}

/// `spec` run through `sudo` in the same console: `sudo --inline -E --chdir <folder> <program> <arguments…>`, so the
/// program gets the run's environment and folder. `spec`'s program is already a whole path.
pub fn inline_spec(spec: SpawnSpec, sudo: PathBuf) -> SpawnSpec {
    let mut arguments: Vec<OsString> = vec![
        "--inline".into(),
        "-E".into(),
        "--chdir".into(),
        spec.folder.clone().into_os_string(),
        spec.program.into_os_string(),
    ];
    arguments.extend(spec.arguments);
    SpawnSpec {
        program: sudo,
        arguments,
        folder: spec.folder,
    }
}

/// `cmd`'s parameters for the administrator's window: the program, then a pause so its output can be read, then its
/// own exit code (`/v:on` reads `!errorlevel!` once the program ended). Refused (with the character) when a part holds
/// `!`, which `/v:on` would expand.
pub fn window_parameters(spec: &SpawnSpec) -> Result<String, char> {
    let program = spec.program.to_string_lossy();
    if program.contains('!')
        || spec
            .arguments
            .iter()
            .any(|argument| argument.to_string_lossy().contains('!'))
    {
        return Err('!');
    }
    let arguments = super::arguments::join(&spec.arguments);
    let command = if arguments.is_empty() {
        format!("\"{program}\"")
    } else {
        format!("\"{program}\" {arguments}")
    };
    Ok(format!(
        "/d /v:on /s /c \"{command} & (set SHIREI_EXIT=!errorlevel!) & pause & exit /b !SHIREI_EXIT!\""
    ))
}

/// Why the administrator's window didn't open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowError {
    /// Windows' prompt was declined.
    Cancelled,
    Failed(String),
}

/// The program running in an administrator's window.
pub struct WindowProcess {
    #[cfg(windows)]
    handle: windows_sys::Win32::Foundation::HANDLE,
}

// SAFETY: a process handle can be waited on and closed from any thread.
unsafe impl Send for WindowProcess {}

/// Opens `spec` in an administrator's console window. Returns once Windows' prompt is answered.
#[cfg(windows)]
pub fn start_in_window(spec: &SpawnSpec) -> Result<WindowProcess, WindowError> {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Foundation::{ERROR_CANCELLED, GetLastError};
    use windows_sys::Win32::UI::Shell::{
        SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide = |text: &std::ffi::OsStr| -> Vec<u16> { text.encode_wide().chain([0]).collect() };
    let parameters = window_parameters(spec)
        .map_err(|character| WindowError::Failed(format!("{character} can't be passed")))?;
    let verb = wide("runas".as_ref());
    let file = wide(system_program("cmd.exe").as_os_str());
    let parameters = wide(parameters.as_ref());
    let folder = wide(spec.folder.as_os_str());
    // SAFETY: an all-zero SHELLEXECUTEINFOW is valid: null strings and handles, no flags.
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = parameters.as_ptr();
    info.lpDirectory = folder.as_ptr();
    info.nShow = SW_SHOWNORMAL;
    // SAFETY: every string is NUL-terminated and outlives the call; `info` is set up as the call requires.
    let opened = unsafe { ShellExecuteExW(&mut info) } != 0;
    if !opened {
        // SAFETY: reads the calling thread's last error, right after the call that set it.
        let code = unsafe { GetLastError() };
        if code == ERROR_CANCELLED {
            return Err(WindowError::Cancelled);
        }
        return Err(WindowError::Failed(
            std::io::Error::from_raw_os_error(code as i32).to_string(),
        ));
    }
    if info.hProcess.is_null() {
        return Err(WindowError::Failed("Windows gave no process".into()));
    }
    Ok(WindowProcess {
        handle: info.hProcess,
    })
}

#[cfg(not(windows))]
pub fn start_in_window(_spec: &SpawnSpec) -> Result<WindowProcess, WindowError> {
    Err(WindowError::Failed("only on Windows".into()))
}

impl WindowProcess {
    /// Waits for the window's program to end, and gives its exit code; none when it can't be read.
    #[cfg(windows)]
    pub fn wait(self) -> Option<u32> {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            GetExitCodeProcess, INFINITE, WaitForSingleObject,
        };

        let mut code = 0u32;
        // SAFETY: the handle is the process's, owned here, and closed once below.
        let read = unsafe {
            WaitForSingleObject(self.handle, INFINITE);
            GetExitCodeProcess(self.handle, &mut code) != 0
        };
        // SAFETY: as above.
        unsafe { CloseHandle(self.handle) };
        read.then_some(code)
    }

    #[cfg(not(windows))]
    pub fn wait(self) -> Option<u32> {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn spec(arguments: &[&str]) -> SpawnSpec {
        SpawnSpec {
            program: PathBuf::from(r"C:\Windows\System32\reg.exe"),
            arguments: arguments.iter().map(OsString::from).collect(),
            folder: PathBuf::from(r"C:\Coding\Registry"),
        }
    }

    #[test]
    fn runs_inline_through_sudo_in_the_runs_folder() {
        let inline = inline_spec(
            spec(&["import", "AAC Enable.reg"]),
            PathBuf::from(r"C:\Windows\System32\sudo.exe"),
        );
        assert_eq!(inline.program, Path::new(r"C:\Windows\System32\sudo.exe"));
        assert_eq!(
            inline.arguments,
            [
                "--inline",
                "-E",
                "--chdir",
                r"C:\Coding\Registry",
                r"C:\Windows\System32\reg.exe",
                "import",
                "AAC Enable.reg"
            ]
            .map(OsString::from)
        );
        assert_eq!(inline.folder, Path::new(r"C:\Coding\Registry"));
    }

    #[test]
    fn the_window_pauses_then_ends_with_the_programs_exit_code() {
        assert_eq!(
            window_parameters(&spec(&["import", "AAC Enable.reg"])).unwrap(),
            r#"/d /v:on /s /c ""C:\Windows\System32\reg.exe" import "AAC Enable.reg" & (set SHIREI_EXIT=!errorlevel!) & pause & exit /b !SHIREI_EXIT!""#
        );
        assert_eq!(window_parameters(&spec(&["Hi!.reg"])), Err('!'));
    }

    #[test]
    fn reads_sudos_mode_without_failing() {
        // Whatever this PC has, reading it never fails.
        let _ = sudo_mode();
    }
}
