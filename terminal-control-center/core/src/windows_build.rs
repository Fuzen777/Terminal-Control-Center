//! Windows' build number, from the registry: `GetVersionEx` answers 6.2 to an app whose manifest names no later
//! Windows, which Tauri's doesn't.

/// Windows' build number, such as 26100, or 0 when it can't be read.
#[cfg(windows)]
pub fn windows_build() -> u32 {
    use std::ptr;

    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};

    let key = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let name = wide("CurrentBuildNumber");
    let mut buffer = [0u16; 32];
    let mut size = size_of_val(&buffer) as u32;
    // SAFETY: the key and name are NUL-terminated, and `size` is the buffer's size in bytes.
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
    if status != ERROR_SUCCESS {
        return 0;
    }
    let length = (size as usize / 2).min(buffer.len());
    parse_build(&String::from_utf16_lossy(&buffer[..length]))
}

#[cfg(not(windows))]
pub fn windows_build() -> u32 {
    0
}

/// The registry's text as a number, without its trailing NULs; 0 if it isn't one.
fn parse_build(text: &str) -> u32 {
    text.trim_end_matches('\0').trim().parse().unwrap_or(0)
}

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_registrys_text() {
        assert_eq!(parse_build("26100\0"), 26100);
        assert_eq!(parse_build(" 19045 "), 19045);
        assert_eq!(parse_build(""), 0);
        assert_eq!(parse_build("abc"), 0);
    }

    #[cfg(windows)]
    #[test]
    fn reads_this_pcs_build() {
        assert!(windows_build() >= 10240, "{}", windows_build());
    }
}
