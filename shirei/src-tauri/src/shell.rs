//! The one place that shows files in their folder or opens them in an editor, through Windows' shell. From Tsundoku's
//! `shell.rs`, with Open in Editor added.
//!
//! Folders open in Windows' default folder app (File Explorer, unless another file manager took over), with File
//! Explorer itself (`explorer.exe`) as the fallback. A file manager that was set as the folder handler and then
//! uninstalled leaves the default verb naming a program that's gone, and `SHOpenFolderAndSelectItems` then shows
//! Windows' "Application not found" and waits until it's closed: the default app is only asked in ways that show
//! nothing (`folder_app`). Each function here runs only on a blocking thread (`in_background`), never in a sync
//! command, which Tauri runs on the window's own thread.
//!
//! A script is never opened with its default verb: for a `.cmd`, `.ps1`, `.vbs` or `.reg`, that runs or imports it.

use std::io;
use std::path::{Path, PathBuf};

/// Runs `open` on a blocking thread and waits for it there, so neither the window nor the async runtime's threads wait
/// on Windows' shell. `failed` turns a panic in `open` into the command's error.
pub async fn in_background<T: Send + 'static, E: Send + 'static>(
    open: impl FnOnce() -> Result<T, E> + Send + 'static,
    failed: impl FnOnce(String) -> E,
) -> Result<T, E> {
    tauri::async_runtime::spawn_blocking(open)
        .await
        .unwrap_or_else(|error| Err(failed(error.to_string())))
}

/// Shows the file in its folder, selected: in the default folder app, or in File Explorer when it can't
/// (`folder_app::show`). Fails before opening anything if the file is gone.
pub fn show_in_folder(file: &Path) -> io::Result<()> {
    check_exists(file)?;
    #[cfg(windows)]
    {
        let file = shell_path(file);
        let folder = file.parent().unwrap_or(&file).to_path_buf();
        if let Err(reason) = folder_app::show(&folder, &file) {
            eprintln!(
                "Showing {} in File Explorer: the default folder app {reason}",
                file.display()
            );
            explorer(&select_argument(&file))?;
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        tauri_plugin_opener::reveal_item_in_dir(file).map_err(io::Error::other)
    }
}

/// Opens the file in an editor, never running it: with its type's `edit` verb when it has one (Windows names the
/// editor), else in Notepad.
pub fn edit_file(file: &Path) -> io::Result<()> {
    check_exists(file)?;
    #[cfg(windows)]
    {
        let file = shell_path(file);
        match editor::edit(&file) {
            Ok(()) => Ok(()),
            Err(reason) => {
                eprintln!("Opening {} in Notepad: {reason}", file.display());
                notepad(&file)
            }
        }
    }
    #[cfg(not(windows))]
    {
        tauri_plugin_opener::open_path(file, None::<&str>).map_err(io::Error::other)
    }
}

fn check_exists(path: &Path) -> io::Result<()> {
    if path.exists() {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("{} isn't there anymore", path.display()),
        ))
    }
}

/// The Windows folder, where File Explorer and Notepad are.
#[cfg(windows)]
fn windows_folder() -> PathBuf {
    std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
}

/// Starts File Explorer with `argument`, without waiting: it hands the window to the running Explorer and exits, with 1
/// even when it worked, so its exit code says nothing.
#[cfg(windows)]
fn explorer(argument: &str) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    Command::new(windows_folder().join("explorer.exe"))
        // Explorer reads its command line itself: the path is quoted once, and Windows paths can't hold a quote.
        .raw_arg(argument)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

/// Starts Notepad with the file, without waiting.
#[cfg(windows)]
fn notepad(file: &Path) -> io::Result<()> {
    use std::process::{Command, Stdio};

    Command::new(windows_folder().join("System32").join("notepad.exe"))
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

/// The path as Windows' shell reads it: without the `\\?\` prefix of a verbatim path, which File Explorer doesn't take.
/// `\\?\C:\…` becomes `C:\…` and `\\?\UNC\server\share\…` becomes `\\server\share\…`; a relative path is made whole.
#[cfg(windows)]
fn shell_path(path: &Path) -> PathBuf {
    use std::path::{Component, Prefix};

    let mut components = path.components();
    if let Some(Component::Prefix(prefix)) = components.next() {
        let root = match prefix.kind() {
            Prefix::VerbatimDisk(drive) => Some(format!(r"{}:\", char::from(drive))),
            Prefix::VerbatimUNC(server, share) => Some(format!(
                r"\\{}\{}\",
                server.to_string_lossy(),
                share.to_string_lossy()
            )),
            _ => None,
        };
        if let Some(root) = root {
            // What follows the prefix starts at the root (`\Users\…`), which joins after the drive or the share.
            return Path::new(&root).join(components.as_path());
        }
    }
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Explorer's argument for opening the folder holding `file` with `file` selected. Quoted, so a space or a comma
/// (Explorer's separator) stays part of it.
#[cfg(windows)]
fn select_argument(file: &Path) -> String {
    format!("/select,\"{}\"", file.display())
}

/// Whether a verb can run: a COM handler (`delegate`) takes it with or without a program, else its `program` must be
/// there. Without either, the shell would show "Application not found".
#[cfg(windows)]
fn verb_can_run(program: Option<&Path>, delegate: bool, exists: impl Fn(&Path) -> bool) -> bool {
    delegate || program.is_some_and(exists)
}

/// COM on this thread, single-threaded as the shell's calls ask, ended when dropped. A thread already in another
/// apartment keeps it (`RPC_E_CHANGED_MODE`), and the calls still work there.
#[cfg(windows)]
struct Com {
    started: bool,
}

#[cfg(windows)]
impl Com {
    fn start() -> Self {
        use windows::Win32::System::Com::{
            COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx,
        };
        // SAFETY: paired with `CoUninitialize` in `drop` when it succeeded, on the same thread.
        let result =
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        Self {
            started: result.is_ok(),
        }
    }
}

#[cfg(windows)]
impl Drop for Com {
    fn drop(&mut self) {
        if self.started {
            // SAFETY: this thread's `CoInitializeEx` succeeded (S_OK or S_FALSE, each needing its own call).
            unsafe { windows::Win32::System::Com::CoUninitialize() }
        }
    }
}

/// What the shell associates with a path, read in ways that show nothing.
#[cfg(windows)]
mod associations {
    use std::path::Path;

    use windows::Win32::UI::Shell::{
        ASSOCF_NONE, ASSOCSTR, BHID_AssociationArray, IQueryAssociations, IShellItem,
        SHCreateItemFromParsingName,
    };
    use windows::core::{HSTRING, PCWSTR, PWSTR};

    /// The associations the shell uses for `path`: its type's, or a folder's.
    pub fn of(path: &Path) -> Result<IQueryAssociations, String> {
        let path = HSTRING::from(path.as_os_str());
        let asked = |error: windows::core::Error| format!("couldn't be asked about it ({error})");
        // SAFETY: plain COM calls, on a thread whose COM the caller started.
        unsafe {
            let item: IShellItem = SHCreateItemFromParsingName(&path, None).map_err(asked)?;
            item.BindToHandler(None, &BHID_AssociationArray)
                .map_err(asked)
        }
    }

    /// One of a verb's values, as text: `verb` names it, or none for the default verb.
    pub fn value(
        associations: &IQueryAssociations,
        value: ASSOCSTR,
        verb: Option<&HSTRING>,
    ) -> windows::core::Result<String> {
        let verb = verb.map_or(PCWSTR::null(), |verb| PCWSTR(verb.as_ptr()));
        let mut length = 0u32;
        // SAFETY: the first call only gives the length, the second writes at most that many characters into `text`.
        unsafe {
            associations.GetString(ASSOCF_NONE, value, verb, None, &mut length)?;
            let mut text = vec![0u16; length as usize];
            associations.GetString(
                ASSOCF_NONE,
                value,
                verb,
                Some(PWSTR(text.as_mut_ptr())),
                &mut length,
            )?;
            let end = text
                .iter()
                .position(|&unit| unit == 0)
                .unwrap_or(text.len());
            Ok(String::from_utf16_lossy(&text[..end]))
        }
    }
}

/// A file's `edit` verb: the editor Windows names for its type (PowerShell ISE for a `.ps1`, Notepad for a `.cmd` or a
/// `.reg`).
#[cfg(windows)]
mod editor {
    use std::path::Path;

    use windows::Win32::UI::Shell::{
        ASSOCSTR_DELEGATEEXECUTE, ASSOCSTR_EXECUTABLE, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC,
        SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR, w};

    use super::{Com, associations, verb_can_run};

    /// Opens the file with its `edit` verb. Checked first, so that a type without one fails here rather than ever
    /// reaching another verb; `SEE_MASK_FLAG_NO_UI` makes a missing editor fail instead of showing "Application not
    /// found".
    pub fn edit(file: &Path) -> Result<(), String> {
        let _com = Com::start();
        let verb = HSTRING::from("edit");
        let found = associations::of(file)?;
        let program = associations::value(&found, ASSOCSTR_EXECUTABLE, Some(&verb));
        let delegate = associations::value(&found, ASSOCSTR_DELEGATEEXECUTE, Some(&verb)).is_ok();
        if !verb_can_run(
            program.as_deref().ok().map(Path::new),
            delegate,
            Path::is_file,
        ) {
            return Err("its type has no editor".into());
        }
        let path = HSTRING::from(file.as_os_str());
        let mut request = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
            lpVerb: w!("edit"),
            lpFile: PCWSTR(path.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        // SAFETY: `request` is a whole SHELLEXECUTEINFOW whose strings outlive the call.
        unsafe { ShellExecuteExW(&mut request) }
            .map_err(|error| format!("its editor didn't open ({error})"))
    }
}

/// Windows' default folder app: what a folder's default verb runs (File Explorer, unless another file manager took
/// over), asked only in ways that can't show "Application not found" when that program is gone.
#[cfg(windows)]
mod folder_app {
    use std::path::Path;

    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::{
        ASSOCSTR_DELEGATEEXECUTE, ASSOCSTR_EXECUTABLE, ILCreateFromPathW, ILFree,
        SHOpenFolderAndSelectItems,
    };
    use windows::core::HSTRING;

    use super::{Com, associations, verb_can_run};

    /// Opens the folder in the default folder app with the file selected. `SHOpenFolderAndSelectItems` shows
    /// "Application not found" itself when the default verb's program is gone, with no way to stop it, so the verb is
    /// checked first (`can_open`).
    pub fn show(folder: &Path, file: &Path) -> Result<(), String> {
        let _com = Com::start();
        can_open(folder)?;
        let folder_id = ItemId::of(folder)?;
        let file_id = ItemId::of(file)?;
        let selected = [file_id.0.cast_const()];
        // SAFETY: both IDs were made by the shell and are freed only once the call has returned.
        unsafe { SHOpenFolderAndSelectItems(folder_id.0, Some(&selected), 0) }
            .map_err(|error| format!("didn't show the file ({error})"))
    }

    /// Whether the folder's default verb can run (`super::verb_can_run`). When the verb's program is gone, the shell
    /// names none: asking for it answers `CO_E_APPNOTFOUND`, though the verb's command still names it.
    fn can_open(folder: &Path) -> Result<(), String> {
        let found = associations::of(folder)?;
        let program = associations::value(&found, ASSOCSTR_EXECUTABLE, None);
        let delegate = associations::value(&found, ASSOCSTR_DELEGATEEXECUTE, None).is_ok();
        if verb_can_run(
            program.as_deref().ok().map(Path::new),
            delegate,
            Path::is_file,
        ) {
            return Ok(());
        }
        Err(match program {
            Ok(program) => format!("is gone ({program})"),
            Err(error) => format!("is gone ({error})"),
        })
    }

    /// The shell's ID for a path, freed when dropped.
    struct ItemId(*mut ITEMIDLIST);

    impl ItemId {
        fn of(path: &Path) -> Result<Self, String> {
            // SAFETY: the path is a whole string for the call; the ID it gives is freed in `drop`.
            let id = unsafe { ILCreateFromPathW(&HSTRING::from(path.as_os_str())) };
            if id.is_null() {
                Err(format!("couldn't find {}", path.display()))
            } else {
                Ok(Self(id))
            }
        }
    }

    impl Drop for ItemId {
        fn drop(&mut self) {
            // SAFETY: made by ILCreateFromPathW and freed once.
            unsafe { ILFree(Some(self.0.cast_const())) }
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn quotes_a_path_with_spaces_and_commas_once() {
        assert_eq!(
            select_argument(Path::new(r"C:\Coding\Game Mods\Fix, Again\Build.ps1")),
            r#"/select,"C:\Coding\Game Mods\Fix, Again\Build.ps1""#
        );
    }

    #[test]
    fn drops_the_prefix_of_a_verbatim_path() {
        assert_eq!(
            shell_path(Path::new(r"\\?\C:\Coding\Check.cmd")),
            PathBuf::from(r"C:\Coding\Check.cmd")
        );
        assert_eq!(
            shell_path(Path::new(r"\\?\UNC\server\share\Check.cmd")),
            PathBuf::from(r"\\server\share\Check.cmd")
        );
        assert_eq!(
            shell_path(Path::new(r"C:\Coding\Check.cmd")),
            PathBuf::from(r"C:\Coding\Check.cmd")
        );
    }

    #[test]
    fn a_verb_runs_with_its_program_or_a_com_handler() {
        let explorer = Path::new(r"C:\WINDOWS\Explorer.exe");
        let gone = Path::new(r"C:\Program Files\GPSoftware\Directory Opus\dopusrt.exe");
        let there = |path: &Path| path == explorer;
        assert!(verb_can_run(Some(explorer), true, there));
        assert!(verb_can_run(Some(explorer), false, there));
        assert!(verb_can_run(None, true, there));
        assert!(!verb_can_run(None, false, there));
        assert!(!verb_can_run(Some(gone), false, there));
    }

    /// A batch file has an `edit` verb on Windows as it ships (Notepad); asks only, opens nothing.
    #[test]
    fn a_batch_file_has_an_editor() {
        let folder = std::env::temp_dir().join("shirei-shell-test");
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("Check.cmd");
        std::fs::write(&file, "rem Checks.\r\n").unwrap();
        let _com = Com::start();
        let found = associations::of(&file).unwrap();
        let program = associations::value(
            &found,
            windows::Win32::UI::Shell::ASSOCSTR_EXECUTABLE,
            Some(&windows::core::HSTRING::from("edit")),
        );
        assert!(program.is_ok(), "{program:?}");
    }
}
