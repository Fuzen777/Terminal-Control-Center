//! Reading a `.reg` file's text (already decoded with `text::decode`) into the operations an import performs.

use encoding_rs::WINDOWS_1252;
use serde::{Deserialize, Serialize};

use super::{KeyPath, Value, kind, utf16_bytes};

/// What an import does, line by line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Operation {
    /// `[Key]` with no value after it: the key exists. A key followed by values counts through its values.
    Key { key: KeyPath },
    /// `[-Key]`: the key is deleted, with everything under it.
    DeleteKey { key: KeyPath },
    /// `"Name"=…`, or `@=…` for the key's default value, whose name is empty.
    SetValue {
        key: KeyPath,
        name: String,
        value: Value,
    },
    /// `"Name"=-`.
    DeleteValue { key: KeyPath, name: String },
}

impl Operation {
    pub fn key(&self) -> &KeyPath {
        match self {
            Operation::Key { key }
            | Operation::DeleteKey { key }
            | Operation::SetValue { key, .. }
            | Operation::DeleteValue { key, .. } => key,
        }
    }

    /// The value it names; none for a key.
    pub fn value_name(&self) -> Option<&str> {
        match self {
            Operation::SetValue { name, .. } | Operation::DeleteValue { name, .. } => Some(name),
            Operation::Key { .. } | Operation::DeleteKey { .. } => None,
        }
    }
}

/// A registry file, as an import reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegFile {
    pub operations: Vec<Operation>,
    /// Every key a `[Key]` line opens, in order, which the import creates when missing (with the keys above it).
    pub written_keys: Vec<KeyPath>,
}

impl RegFile {
    /// Whether it touches any hive but `HKEY_CURRENT_USER`, which only an administrator may write.
    pub fn needs_elevation(&self) -> bool {
        self.operations
            .iter()
            .map(Operation::key)
            .chain(&self.written_keys)
            .any(|key| key.hive != super::Hive::CurrentUser)
    }
}

/// Why a file isn't a registry file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the file doesn't start with Windows Registry Editor Version 5.00 or REGEDIT4")]
pub struct NotARegistryFile;

/// The header's version: in `REGEDIT4` files, the strings in `hex(…)` data are ANSI rather than UTF-16.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Version {
    Four,
    Five,
}

/// The operations in `text`. Lines it can't read are left out, as an import would refuse them anyway.
pub fn parse(text: &str) -> Result<RegFile, NotARegistryFile> {
    let mut lines = text.lines().map(|line| line.trim_end_matches('\r'));
    let header = lines
        .by_ref()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .ok_or(NotARegistryFile)?;
    let version = if header.eq_ignore_ascii_case("Windows Registry Editor Version 5.00") {
        Version::Five
    } else if header.eq_ignore_ascii_case("REGEDIT4") {
        Version::Four
    } else {
        return Err(NotARegistryFile);
    };

    let mut file = RegFile::default();
    // The key the next values go in, and whether a value came under it yet; none after `[-Key]` or a key that
    // couldn't be read, whose values an import ignores.
    let mut current: Option<(KeyPath, bool)> = None;
    let close = |current: &mut Option<(KeyPath, bool)>, file: &mut RegFile| {
        if let Some((key, false)) = current.take() {
            file.operations.push(Operation::Key { key });
        }
    };

    let mut lines = lines.peekable();
    while let Some(line) = lines.next() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(inside) = line.strip_prefix('[') {
            close(&mut current, &mut file);
            let inside = inside.rfind(']').map_or(inside, |end| &inside[..end]);
            if let Some(deleted) = inside.strip_prefix('-') {
                if let Some(key) = KeyPath::parse(deleted) {
                    file.operations.push(Operation::DeleteKey { key });
                }
            } else if let Some(key) = KeyPath::parse(inside) {
                file.written_keys.push(key.clone());
                current = Some((key, false));
            }
            continue;
        }
        let Some((key, has_values)) = current.as_mut() else {
            continue;
        };
        let Some((name, data)) = value_name(line) else {
            continue;
        };
        let mut data = data.trim_start().to_owned();
        // `hex` data goes on over the lines after one that ends in a backslash.
        if data
            .get(..3)
            .is_some_and(|start| start.eq_ignore_ascii_case("hex"))
        {
            data = without_comment(&data).to_owned();
            while data.trim_end().ends_with('\\') {
                let trimmed = data.trim_end();
                data.truncate(trimmed.len() - 1);
                match lines.next() {
                    Some(next) => data.push_str(without_comment(next.trim())),
                    None => break,
                }
            }
        }
        let operation = match value_data(&data, version) {
            Some(Data::Deleted) => Operation::DeleteValue {
                key: key.clone(),
                name,
            },
            Some(Data::Value(value)) => Operation::SetValue {
                key: key.clone(),
                name,
                value,
            },
            None => continue,
        };
        *has_values = true;
        file.operations.push(operation);
    }
    close(&mut current, &mut file);
    Ok(file)
}

/// Hex data up to a `;`, which starts a comment there.
fn without_comment(data: &str) -> &str {
    data.split(';').next().unwrap_or_default()
}

/// A value line's name (empty for `@`) and what follows its `=`.
fn value_name(line: &str) -> Option<(String, &str)> {
    if let Some(rest) = line.strip_prefix('@') {
        return Some((String::new(), rest.trim_start().strip_prefix('=')?));
    }
    let (name, rest) = quoted(line.strip_prefix('"')?)?;
    Some((name, rest.trim_start().strip_prefix('=')?))
}

/// The text of a quoted string whose opening quote is already read, with `\\` and `\"` unescaped, and what follows
/// its closing quote.
fn quoted(text: &str) -> Option<(String, &str)> {
    let mut unescaped = String::new();
    let mut characters = text.char_indices();
    while let Some((index, character)) = characters.next() {
        match character {
            '"' => return Some((unescaped, &text[index + 1..])),
            '\\' => match characters.next() {
                Some((_, escaped @ ('\\' | '"'))) => unescaped.push(escaped),
                Some((_, other)) => {
                    unescaped.push('\\');
                    unescaped.push(other);
                }
                None => unescaped.push('\\'),
            },
            other => unescaped.push(other),
        }
    }
    None
}

enum Data {
    Deleted,
    Value(Value),
}

/// What follows a value's `=`: `-`, a string, `dword:`, `hex:` or `hex(N):`.
fn value_data(data: &str, version: Version) -> Option<Data> {
    let data = data.trim();
    if data == "-" {
        return Some(Data::Deleted);
    }
    if let Some(rest) = data.strip_prefix('"') {
        let (text, _) = quoted(rest)?;
        return Some(Data::Value(Value::string(&text)));
    }
    let lower = data.to_ascii_lowercase();
    if let Some(number) = lower.strip_prefix("dword:") {
        let number = u32::from_str_radix(without_comment(number).trim(), 16).ok()?;
        return Some(Data::Value(Value::dword(number)));
    }
    let rest = lower.strip_prefix("hex")?;
    let (value_kind, bytes) = match rest.strip_prefix(':') {
        Some(bytes) => (kind::BINARY, bytes),
        None => {
            let (number, bytes) = rest.strip_prefix('(')?.split_once("):")?;
            (u32::from_str_radix(number.trim(), 16).ok()?, bytes)
        }
    };
    let bytes = hex_list(bytes)?;
    let is_text = matches!(
        value_kind,
        kind::STRING | kind::EXPANDABLE_STRING | kind::MULTI_STRING
    );
    let bytes = if version == Version::Four && is_text {
        // ANSI text in REGEDIT4 files: the registry keeps it in UTF-16.
        let text = WINDOWS_1252.decode_without_bom_handling(&bytes).0;
        utf16_bytes(&text, false)
    } else {
        bytes
    };
    Some(Data::Value(Value {
        kind: value_kind,
        data: bytes,
    }))
}

/// `aa,bb,cc`: bytes in hex, split by commas, with spaces allowed around them.
fn hex_list(text: &str) -> Option<Vec<u8>> {
    text.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| u8::from_str_radix(part, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::Hive;

    fn key(text: &str) -> KeyPath {
        KeyPath::parse(text).unwrap()
    }

    /// A file from `tests/fixtures/registry`, decoded as the index decodes it.
    pub(crate) fn fixture(name: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/registry")
            .join(name);
        crate::text::decode(&std::fs::read(path).expect("the fixture exists"))
    }

    #[test]
    fn reads_every_kind_of_line() {
        // A version 5 file, in UTF-16 with a byte-order mark as Registry Editor writes it, with a continued `hex` line.
        let file = parse(&fixture("Every Line.reg")).unwrap();
        let test = key(r"HKEY_CURRENT_USER\Software\TerminalControlCenterTest");
        assert_eq!(
            file.operations,
            [
                Operation::SetValue {
                    key: test.clone(),
                    name: "Text".into(),
                    value: Value::string(r#"C:\Path "quoted""#),
                },
                Operation::SetValue {
                    key: test.clone(),
                    name: String::new(),
                    value: Value::string("Default"),
                },
                Operation::SetValue {
                    key: test.clone(),
                    name: "Number".into(),
                    value: Value::dword(42),
                },
                Operation::SetValue {
                    key: test.clone(),
                    name: "Bytes".into(),
                    value: Value {
                        kind: kind::BINARY,
                        data: vec![1, 2, 0xff],
                    },
                },
                Operation::SetValue {
                    key: test.clone(),
                    name: "Expandable".into(),
                    value: Value {
                        kind: kind::EXPANDABLE_STRING,
                        data: utf16_bytes("%TEMP%", true),
                    },
                },
                Operation::SetValue {
                    key: test.clone(),
                    name: "Lines".into(),
                    value: Value {
                        kind: kind::MULTI_STRING,
                        data: [utf16_bytes("a", true), utf16_bytes("b", true), vec![0, 0]].concat(),
                    },
                },
                Operation::SetValue {
                    key: test.clone(),
                    name: "Big".into(),
                    value: Value {
                        kind: kind::QWORD,
                        data: vec![1, 0, 0, 0, 0, 0, 0, 0],
                    },
                },
                Operation::SetValue {
                    key: test.clone(),
                    name: "Other".into(),
                    value: Value {
                        kind: 0x20,
                        data: vec![0xab],
                    },
                },
                Operation::DeleteValue {
                    key: test.clone(),
                    name: "Old".into(),
                },
                Operation::Key {
                    key: test.child("Empty"),
                },
                Operation::DeleteKey {
                    key: test.child("Gone"),
                },
            ]
        );
        assert_eq!(file.written_keys, [test.clone(), test.child("Empty")]);
        assert!(!file.needs_elevation());
    }

    #[test]
    fn reads_regedit4_strings_as_ansi() {
        let text = "REGEDIT4\r\n\r\n[HKEY_LOCAL_MACHINE\\Software\\Test]\r\n\"Path\"=hex(2):63,61,66,e9,00\r\n";
        let file = parse(text).unwrap();
        assert_eq!(
            file.operations,
            [Operation::SetValue {
                key: KeyPath::new(Hive::LocalMachine, r"Software\Test"),
                name: "Path".into(),
                value: Value {
                    kind: kind::EXPANDABLE_STRING,
                    data: utf16_bytes("café", true),
                },
            }]
        );
        assert!(file.needs_elevation());
    }

    #[test]
    fn reads_a_file_of_comments_as_nothing_to_do() {
        let file = parse(
            "Windows Registry Editor Version 5.00\r\n\r\n; Template:\r\n; [HKEY_CLASSES_ROOT\\.ext\\ShellNew]\r\n; \"NullFile\"=\"\"\r\n",
        )
        .unwrap();
        assert!(file.operations.is_empty());
    }

    #[test]
    fn refuses_a_file_without_the_header() {
        assert_eq!(
            parse("[HKEY_CURRENT_USER\\Test]\r\n"),
            Err(NotARegistryFile)
        );
        assert_eq!(parse(""), Err(NotARegistryFile));
    }

    #[test]
    fn ignores_values_of_a_deleted_or_unknown_key() {
        let file = parse(
            "Windows Registry Editor Version 5.00\n[-HKEY_CURRENT_USER\\A]\n\"x\"=\"y\"\n[HKEY_NOWHERE\\B]\n\"x\"=\"y\"\n",
        )
        .unwrap();
        assert_eq!(
            file.operations,
            [Operation::DeleteKey {
                key: KeyPath::new(Hive::CurrentUser, "A")
            }]
        );
    }
}
