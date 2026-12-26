//! Typed text split into a program's arguments, as Windows splits a command line (`CommandLineToArgvW`): spaces
//! separate, double quotes group, a backslash escapes a quote.

/// The arguments in `text`. Empty or blank text gives none.
#[cfg(windows)]
pub fn split(text: &str) -> Vec<String> {
    use std::slice;

    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::UI::Shell::CommandLineToArgvW;

    if text.trim().is_empty() {
        // Windows answers an empty line with the app's own path.
        return Vec::new();
    }
    // The first token of a command line is the program's name, which Windows reads by other rules (no escapes), so a
    // stand-in goes first and is left out below.
    let line: Vec<u16> = format!("_ {text}").encode_utf16().chain([0]).collect();
    let mut count = 0;
    // SAFETY: `line` is NUL-terminated; the result is checked, then freed once with `LocalFree`.
    let list = unsafe { CommandLineToArgvW(line.as_ptr(), &mut count) };
    if list.is_null() {
        return text.split_whitespace().map(str::to_owned).collect();
    }
    let count = usize::try_from(count).unwrap_or(0);
    // SAFETY: Windows gives `count` pointers to NUL-terminated strings.
    let arguments = unsafe { slice::from_raw_parts(list, count) }
        .iter()
        .skip(1)
        .map(|&argument| {
            // SAFETY: each is a NUL-terminated string inside the list's allocation.
            let length = unsafe {
                (0..)
                    .take_while(|&offset| *argument.add(offset) != 0)
                    .count()
            };
            // SAFETY: `length` units were just read.
            String::from_utf16_lossy(unsafe { slice::from_raw_parts(argument, length) })
        })
        .collect();
    // SAFETY: the list was allocated by `CommandLineToArgvW`, as one block for `LocalFree`.
    unsafe { LocalFree(list.cast()) };
    arguments
}

#[cfg(not(windows))]
pub fn split(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

/// `arguments` as one command line that `split` reads back as the same list: each quoted when it holds a space or a
/// quote or is empty, with backslashes before a quote doubled. For `ShellExecuteW`, which takes one string.
pub fn join(arguments: &[std::ffi::OsString]) -> String {
    arguments
        .iter()
        .map(|argument| quote(&argument.to_string_lossy()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn quote(argument: &str) -> String {
    if !argument.is_empty()
        && !argument
            .chars()
            .any(|character| character.is_whitespace() || character == '"')
    {
        return argument.to_owned();
    }
    let mut quoted = String::from('"');
    let mut backslashes = 0;
    for character in argument.chars() {
        match character {
            '\\' => backslashes += 1,
            '"' => {
                quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
                quoted.push('"');
                backslashes = 0;
            }
            _ => {
                quoted.push_str(&"\\".repeat(backslashes));
                quoted.push(character);
                backslashes = 0;
            }
        }
    }
    // Backslashes before the closing quote are doubled, so they don't escape it.
    quoted.push_str(&"\\".repeat(backslashes * 2));
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joined_arguments_split_back_whole() {
        let arguments = [
            "plain",
            "two words",
            "",
            r#"say "hi""#,
            r"a\b",
            r"C:\My Folder\",
            r"a",
        ];
        let list: Vec<std::ffi::OsString> = arguments.iter().map(Into::into).collect();
        assert_eq!(split(&join(&list)), arguments);
    }

    #[test]
    fn quotes_group_and_spaces_separate() {
        assert_eq!(
            split(r#"-Tag "v1 final" -DryRun"#),
            ["-Tag", "v1 final", "-DryRun"]
        );
    }

    #[test]
    fn the_first_token_follows_the_same_rules() {
        assert_eq!(
            split(r#""C:\My Tools\a.exe" \"x\""#),
            [r"C:\My Tools\a.exe", r#""x""#]
        );
    }

    #[test]
    fn blank_text_has_no_arguments() {
        assert!(split("   ").is_empty());
    }
}
