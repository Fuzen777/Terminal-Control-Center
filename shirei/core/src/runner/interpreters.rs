//! Finding the programs runs start, on the PATH as it is now (`environment`), so a run fails with the name of what to
//! install rather than with Windows' own error. Bash is Git Bash, never WSL's `System32\bash.exe`.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// The program a run named that isn't installed: its name as the run gives it (`py`, `bash`, `AutoHotkey`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingProgram(pub String);

/// The name Git Bash is asked for by.
pub const BASH: &str = "bash";

/// `program` as a path to start: itself when it is a path that exists, else found on `path_variable` (the run's
/// `Path`), as Windows would with `PATHEXT`. `bash` is Git Bash (`git_bash`).
pub fn resolve(
    program: &Path,
    path_variable: Option<&OsStr>,
    folder: &Path,
) -> Result<PathBuf, MissingProgram> {
    let missing = || MissingProgram(program.to_string_lossy().into_owned());
    if program.as_os_str().eq_ignore_ascii_case(BASH) {
        let git = which::which_in("git", path_variable, folder).ok();
        return git_bash(install_path_of_git(), git, |path| path.is_file()).ok_or_else(missing);
    }
    if program.is_absolute() {
        return program
            .is_file()
            .then(|| program.to_path_buf())
            .ok_or_else(missing);
    }
    which::which_in(program, path_variable, folder).map_err(|_| missing())
}

/// The `Path` variable of an environment, whatever its case.
pub fn path_variable(environment: &[(OsString, OsString)]) -> Option<&OsStr> {
    environment
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("Path"))
        .map(|(_, value)| value.as_os_str())
}

/// Git Bash's `bash.exe`: under Git for Windows' `install_path` (from the registry), else in the `bin` folder beside
/// the one holding `git` (`Git\cmd\git.exe` → `Git\bin\bash.exe`). Each place counts only when `exists` says so.
pub fn git_bash(
    install_path: Option<PathBuf>,
    git: Option<PathBuf>,
    exists: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let from_registry = install_path.map(|folder| folder.join("bin").join("bash.exe"));
    let beside_git = git
        .as_deref()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(|folder| folder.join("bin").join("bash.exe"));
    [from_registry, beside_git]
        .into_iter()
        .flatten()
        .find(|path| exists(path))
}

/// `InstallPath` under `HKLM\SOFTWARE\GitForWindows`, where Git for Windows' installer records itself.
#[cfg(windows)]
fn install_path_of_git() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use std::ptr;

    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};

    let key: Vec<u16> = "SOFTWARE\\GitForWindows\0".encode_utf16().collect();
    let name: Vec<u16> = "InstallPath\0".encode_utf16().collect();
    let mut buffer = vec![0u16; 1024];
    let mut size = u32::try_from(buffer.len() * 2).unwrap_or(u32::MAX);
    // SAFETY: both names are NUL-terminated; `size` is the buffer's size in bytes, and Windows writes no more.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status != 0 {
        return None;
    }
    let length = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    let path = PathBuf::from(OsString::from_wide(&buffer[..length]));
    (!path.as_os_str().is_empty()).then_some(path)
}

#[cfg(not(windows))]
fn install_path_of_git() -> Option<PathBuf> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exists_only(present: &'static [&'static str]) -> impl Fn(&Path) -> bool {
        move |path| present.iter().any(|present| Path::new(present) == path)
    }

    #[test]
    fn git_bash_comes_from_the_registry_first() {
        let found = git_bash(
            Some(r"C:\Program Files\Git".into()),
            Some(r"D:\Tools\Git\cmd\git.exe".into()),
            exists_only(&[
                r"C:\Program Files\Git\bin\bash.exe",
                r"D:\Tools\Git\bin\bash.exe",
            ]),
        );
        assert_eq!(
            found.as_deref(),
            Some(Path::new(r"C:\Program Files\Git\bin\bash.exe"))
        );
    }

    #[test]
    fn git_bash_is_found_beside_git_without_the_registry() {
        let found = git_bash(
            None,
            Some(r"D:\Tools\Git\cmd\git.exe".into()),
            exists_only(&[r"D:\Tools\Git\bin\bash.exe"]),
        );
        assert_eq!(
            found.as_deref(),
            Some(Path::new(r"D:\Tools\Git\bin\bash.exe"))
        );
    }

    #[test]
    fn no_git_bash_is_never_wsl() {
        let found = git_bash(
            Some(r"C:\Gone\Git".into()),
            None,
            exists_only(&[r"C:\Windows\System32\bash.exe"]),
        );
        assert_eq!(found, None);
    }

    #[test]
    fn a_missing_program_is_named() {
        let folder = tempfile::tempdir().unwrap();
        let empty_path = OsString::from(folder.path());
        assert_eq!(
            resolve(Path::new("no-such-tool"), Some(&empty_path), folder.path()),
            Err(MissingProgram("no-such-tool".into()))
        );
    }

    #[test]
    fn finds_a_program_on_the_given_path_with_its_extension() {
        let folder = tempfile::tempdir().unwrap();
        let tool = folder.path().join("tool.exe");
        std::fs::write(&tool, b"").unwrap();
        let path = OsString::from(folder.path());
        assert_eq!(
            resolve(Path::new("tool"), Some(&path), folder.path()),
            Ok(tool.clone())
        );
        assert_eq!(resolve(&tool, None, folder.path()), Ok(tool));
    }

    #[test]
    fn reads_path_whatever_its_case() {
        let environment = vec![(OsString::from("PATH"), OsString::from(r"C:\bin"))];
        assert_eq!(path_variable(&environment), Some(OsStr::new(r"C:\bin")));
    }
}
