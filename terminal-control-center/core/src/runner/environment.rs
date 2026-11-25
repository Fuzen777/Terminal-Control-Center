//! The environment a run starts with: the user's as Windows would give a program started now, not the one the app
//! inherited when it started. A PATH changed after sign-in (a tool just installed) is then seen without restarting the
//! app.

use std::ffi::OsString;

/// The user's current environment variables, read fresh from the registry through Windows; the app's own environment
/// when that fails.
#[cfg(windows)]
pub fn fresh_environment() -> Vec<(OsString, OsString)> {
    read_environment_block().unwrap_or_else(|| std::env::vars_os().collect())
}

#[cfg(not(windows))]
pub fn fresh_environment() -> Vec<(OsString, OsString)> {
    std::env::vars_os().collect()
}

#[cfg(windows)]
fn read_environment_block() -> Option<Vec<(OsString, OsString)>> {
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    use std::ptr;

    use windows_sys::Win32::Security::TOKEN_QUERY;
    use windows_sys::Win32::System::Environment::{
        CreateEnvironmentBlock, DestroyEnvironmentBlock,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    let mut token_handle = ptr::null_mut();
    // SAFETY: the current-process pseudo handle needs no closing; `token_handle` receives a new handle on success.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token_handle) } == 0 {
        return None;
    }
    // SAFETY: a new handle that nothing else owns; closed when this drops.
    let token = unsafe { OwnedHandle::from_raw_handle(token_handle) };

    let mut block: *mut core::ffi::c_void = ptr::null_mut();
    // SAFETY: `block` receives a block Windows allocates, freed below with `DestroyEnvironmentBlock`. Not inheriting
    // leaves the app's own environment out: only the system's and the user's variables.
    if unsafe { CreateEnvironmentBlock(&mut block, token_handle, 0) } == 0 {
        return None;
    }
    drop(token);

    let mut variables = Vec::new();
    let mut cursor = block.cast::<u16>().cast_const();
    loop {
        // SAFETY: the block is a run of NUL-terminated UTF-16 strings ending with an empty one, so every read stays
        // within it until the empty string ends the loop.
        let length = unsafe { (0..).take_while(|&offset| *cursor.add(offset) != 0).count() };
        if length == 0 {
            break;
        }
        // SAFETY: `length` units were just read from `cursor`.
        let entry = unsafe { std::slice::from_raw_parts(cursor, length) };
        if let Some(variable) = split_variable(entry) {
            variables.push(variable);
        }
        // SAFETY: past this entry's NUL, still inside the block (at worst at the final empty string).
        cursor = unsafe { cursor.add(length + 1) };
    }
    // SAFETY: `block` came from `CreateEnvironmentBlock` and is freed once.
    unsafe { DestroyEnvironmentBlock(block) };
    Some(variables)
}

/// Splits `NAME=value`. The name may itself start with `=` (cmd's per-drive folders, `=C:=C:\`), so the separator is
/// the first `=` after the first character.
#[cfg(windows)]
fn split_variable(entry: &[u16]) -> Option<(OsString, OsString)> {
    use std::os::windows::ffi::OsStringExt;

    let equals = u16::from(b'=');
    let separator = entry.iter().skip(1).position(|&unit| unit == equals)? + 1;
    Some((
        OsString::from_wide(&entry[..separator]),
        OsString::from_wide(&entry[separator + 1..]),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_variable(variables: &[(OsString, OsString)], name: &str) -> bool {
        variables
            .iter()
            .any(|(variable, value)| variable.eq_ignore_ascii_case(name) && !value.is_empty())
    }

    #[test]
    fn fresh_environment_has_path_and_system_root() {
        let variables = fresh_environment();
        assert!(has_variable(&variables, "Path"));
        assert!(has_variable(&variables, "SystemRoot"));
    }

    #[cfg(windows)]
    #[test]
    fn a_name_starting_with_equals_keeps_it() {
        let entry: Vec<u16> = "=C:=C:\\Users".encode_utf16().collect();
        let (name, value) = split_variable(&entry).expect("has a separator");
        assert_eq!(name, "=C:");
        assert_eq!(value, "C:\\Users");
    }
}
