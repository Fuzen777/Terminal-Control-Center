//! Registry files (`.reg`): what they write (`parse`), whether the registry already shows it (`status`), what was there
//! before an import (`snapshot`, kept by `store`), and the file that puts it back (`undo`). `apply` ties them to runs.
//!
//! The registry is read through `view::RegistryView`, which tests replace with an in-memory fake.

pub mod apply;
pub mod parse;
pub mod snapshot;
pub mod status;
pub mod store;
pub mod undo;
pub mod view;

use std::fmt;
use std::hash::{Hash, Hasher};

use serde::{Deserialize, Serialize};

pub use parse::{Operation, RegFile};
pub use status::RegistryStatus;

/// The registry's top-level keys, as `.reg` files name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Hive {
    LocalMachine,
    CurrentUser,
    ClassesRoot,
    Users,
    CurrentConfig,
}

impl Hive {
    pub const ALL: [Hive; 5] = [
        Hive::LocalMachine,
        Hive::CurrentUser,
        Hive::ClassesRoot,
        Hive::Users,
        Hive::CurrentConfig,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Hive::LocalMachine => "HKEY_LOCAL_MACHINE",
            Hive::CurrentUser => "HKEY_CURRENT_USER",
            Hive::ClassesRoot => "HKEY_CLASSES_ROOT",
            Hive::Users => "HKEY_USERS",
            Hive::CurrentConfig => "HKEY_CURRENT_CONFIG",
        }
    }

    fn short_name(self) -> &'static str {
        match self {
            Hive::LocalMachine => "HKLM",
            Hive::CurrentUser => "HKCU",
            Hive::ClassesRoot => "HKCR",
            Hive::Users => "HKU",
            Hive::CurrentConfig => "HKCC",
        }
    }

    /// The hive a file names, in full or by its short name, whatever its case.
    pub fn from_name(name: &str) -> Option<Hive> {
        Hive::ALL.into_iter().find(|hive| {
            name.eq_ignore_ascii_case(hive.name()) || name.eq_ignore_ascii_case(hive.short_name())
        })
    }
}

/// A key: its hive and its path under it, without leading or trailing backslashes (empty for the hive itself). Two
/// paths that differ only in case are the same key, as in the registry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPath {
    pub hive: Hive,
    pub path: String,
}

impl KeyPath {
    /// `HKEY_…\Path\To\Key`, as a file writes it; none when the hive isn't one.
    pub fn parse(text: &str) -> Option<KeyPath> {
        let text = text.trim().trim_matches('\\');
        let (hive, path) = text.split_once('\\').unwrap_or((text, ""));
        Some(KeyPath {
            hive: Hive::from_name(hive.trim())?,
            path: path.trim_matches('\\').to_owned(),
        })
    }

    pub fn new(hive: Hive, path: &str) -> KeyPath {
        KeyPath {
            hive,
            path: path.trim_matches('\\').to_owned(),
        }
    }

    /// The subkey `name` of this key.
    pub fn child(&self, name: &str) -> KeyPath {
        if self.path.is_empty() {
            return KeyPath::new(self.hive, name);
        }
        KeyPath::new(self.hive, &format!("{}\\{name}", self.path))
    }

    /// The key holding this one; none for a hive.
    pub fn parent(&self) -> Option<KeyPath> {
        if self.path.is_empty() {
            return None;
        }
        let parent = self.path.rsplit_once('\\').map_or("", |(parent, _)| parent);
        Some(KeyPath::new(self.hive, parent))
    }

    /// This key, then each key holding it, up to the hive's first level.
    pub fn with_ancestors(&self) -> Vec<KeyPath> {
        let mut keys = Vec::new();
        let mut current = Some(self.clone());
        while let Some(key) = current.filter(|key| !key.path.is_empty()) {
            current = key.parent();
            keys.push(key);
        }
        keys
    }

    /// Whether this key is `ancestor` or under it.
    pub fn is_within(&self, ancestor: &KeyPath) -> bool {
        if self.hive != ancestor.hive {
            return false;
        }
        let own = self.path.to_lowercase();
        let other = ancestor.path.to_lowercase();
        other.is_empty() || own == other || own.starts_with(&format!("{other}\\"))
    }

    /// How many keys deep it is under its hive.
    pub fn depth(&self) -> usize {
        if self.path.is_empty() {
            0
        } else {
            self.path.split('\\').count()
        }
    }
}

impl PartialEq for KeyPath {
    fn eq(&self, other: &Self) -> bool {
        self.hive == other.hive && self.path.to_lowercase() == other.path.to_lowercase()
    }
}

impl Eq for KeyPath {}

impl Hash for KeyPath {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hive.hash(state);
        self.path.to_lowercase().hash(state);
    }
}

impl fmt::Display for KeyPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            return formatter.write_str(self.hive.name());
        }
        write!(formatter, "{}\\{}", self.hive.name(), self.path)
    }
}

/// The registry's value types that `.reg` files name.
pub mod kind {
    pub const NONE: u32 = 0;
    pub const STRING: u32 = 1;
    pub const EXPANDABLE_STRING: u32 = 2;
    pub const BINARY: u32 = 3;
    pub const DWORD: u32 = 4;
    pub const MULTI_STRING: u32 = 7;
    pub const QWORD: u32 = 11;
}

/// A value's type and data as the registry stores them: strings in UTF-16, numbers little-endian.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Value {
    pub kind: u32,
    #[serde(with = "hex_bytes")]
    pub data: Vec<u8>,
}

impl Value {
    /// A string value: its text in UTF-16, ended by a NUL.
    pub fn string(text: &str) -> Value {
        Value {
            kind: kind::STRING,
            data: utf16_bytes(text, true),
        }
    }

    pub fn dword(number: u32) -> Value {
        Value {
            kind: kind::DWORD,
            data: number.to_le_bytes().to_vec(),
        }
    }

    fn is_text(&self) -> bool {
        matches!(
            self.kind,
            kind::STRING | kind::EXPANDABLE_STRING | kind::MULTI_STRING
        )
    }

    /// Whether `other` holds the same: the same type and data, leaving out the NULs a string ends with, which
    /// programs write in different numbers.
    pub fn same_as(&self, other: &Value) -> bool {
        if self.kind != other.kind {
            return false;
        }
        if !self.is_text() {
            return self.data == other.data;
        }
        without_trailing_nuls(&self.data) == without_trailing_nuls(&other.data)
    }

    /// The data as a person reads it: a string's text, a number in hex and decimal, else the bytes in hex.
    pub fn readable(&self) -> String {
        match self.kind {
            kind::STRING | kind::EXPANDABLE_STRING if self.data.len().is_multiple_of(2) => {
                utf16_text(without_trailing_nuls(&self.data))
            }
            kind::MULTI_STRING if self.data.len().is_multiple_of(2) => {
                utf16_text(without_trailing_nuls(&self.data)).replace('\0', " · ")
            }
            kind::DWORD if self.data.len() == 4 => {
                let number = u32::from_le_bytes(self.data[..4].try_into().unwrap_or_default());
                format!("0x{number:08x} ({number})")
            }
            kind::QWORD if self.data.len() == 8 => {
                let number = u64::from_le_bytes(self.data[..8].try_into().unwrap_or_default());
                format!("0x{number:016x} ({number})")
            }
            _ => self
                .data
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<Vec<_>>()
                .join(" "),
        }
    }
}

/// `bytes` without the UTF-16 NULs at their end.
fn without_trailing_nuls(bytes: &[u8]) -> &[u8] {
    let mut end = bytes.len() - bytes.len() % 2;
    while end >= 2 && bytes[end - 2] == 0 && bytes[end - 1] == 0 {
        end -= 2;
    }
    &bytes[..end]
}

/// `text` in UTF-16, little-endian, with a NUL after it when `terminated`.
pub(crate) fn utf16_bytes(text: &str, terminated: bool) -> Vec<u8> {
    text.encode_utf16()
        .chain(terminated.then_some(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// UTF-16 bytes, little-endian, as their units; an odd last byte is left out.
pub(crate) fn utf16_units(bytes: &[u8]) -> Vec<u16> {
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect()
}

/// UTF-16 bytes, little-endian, as text.
pub(crate) fn utf16_text(bytes: &[u8]) -> String {
    String::from_utf16_lossy(&utf16_units(bytes))
}

/// Bytes as a hex string in JSON, so a snapshot stays compact.
mod hex_bytes {
    use serde::{Deserialize, Deserializer, Serializer, de};

    pub fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        let text: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        serializer.serialize_str(&text)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let text = String::deserialize(deserializer)?;
        if text.len() % 2 != 0 {
            return Err(de::Error::custom("odd hex length"));
        }
        (0..text.len())
            .step_by(2)
            .map(|start| {
                text.get(start..start + 2)
                    .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                    .ok_or_else(|| de::Error::custom("not hex"))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_keys_whatever_their_case_or_hive_name() {
        let key = KeyPath::parse(r"HKEY_CURRENT_USER\Software\Test\").unwrap();
        assert_eq!(key, KeyPath::parse(r"hkcu\SOFTWARE\test").unwrap());
        assert_eq!(key.to_string(), r"HKEY_CURRENT_USER\Software\Test");
        assert_eq!(KeyPath::parse(r"HKEY_NOWHERE\Software"), None);
        assert_eq!(key.depth(), 2);
        assert!(key.child("Inner").is_within(&key));
        assert!(
            !KeyPath::parse(r"HKCU\Software\Tester")
                .unwrap()
                .is_within(&key)
        );
        assert_eq!(
            key.child("A").with_ancestors(),
            [
                KeyPath::parse(r"HKCU\Software\Test\A").unwrap(),
                key.clone(),
                KeyPath::parse(r"HKCU\Software").unwrap()
            ]
        );
    }

    #[test]
    fn compares_strings_without_their_trailing_nuls() {
        let one = Value::string("text");
        let mut two = one.clone();
        two.data.extend([0, 0]);
        assert!(one.same_as(&two));
        assert!(!one.same_as(&Value::string("other")));
        assert!(!Value::dword(1).same_as(&Value::dword(0)));
        assert_eq!(Value::dword(42).readable(), "0x0000002a (42)");
        assert_eq!(one.readable(), "text");
    }

    #[test]
    fn keeps_values_as_hex_in_json() {
        let json = serde_json::to_string(&Value::dword(1)).unwrap();
        assert_eq!(json, r#"{"kind":4,"data":"01000000"}"#);
        assert_eq!(
            serde_json::from_str::<Value>(&json).unwrap(),
            Value::dword(1)
        );
    }
}
