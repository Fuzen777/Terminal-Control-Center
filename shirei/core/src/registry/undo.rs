//! Undoing an import: the registry file that puts back what a snapshot recorded, and what changed since the import,
//! which the undo would overwrite.

use std::collections::HashSet;
use std::io;
use std::path::Path;

use serde::Serialize;
use ts_rs::TS;

use super::snapshot::Snapshot;
use super::status::is_applied;
use super::view::{RegistryView, Subtree};
use super::{Hive, KeyPath, Operation, Value, kind, utf16_bytes, utf16_text, utf16_units};

/// Something the import wrote that the registry no longer shows: undoing overwrites it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RegistryConflict {
    /// `HKEY_…\Path`.
    pub key: String,
    /// The value's name (empty for the default value); none when the import wrote the key itself.
    pub value: Option<String>,
    /// Whether the value, or the key, is there now.
    pub exists: bool,
    /// A value's data now, as a person reads it.
    pub data: Option<String>,
}

/// What the import wrote that has changed since.
pub fn conflicts(
    snapshot: &Snapshot,
    view: &dyn RegistryView,
) -> io::Result<Vec<RegistryConflict>> {
    let mut conflicts = Vec::new();
    for operation in &snapshot.operations {
        if is_applied(operation, view)? {
            continue;
        }
        let key = operation.key();
        let conflict = match operation.value_name() {
            Some(name) => {
                let current = view.value(key, name)?;
                RegistryConflict {
                    key: key.to_string(),
                    value: Some(name.to_owned()),
                    exists: current.is_some(),
                    data: current.map(|value| value.readable()),
                }
            }
            None => RegistryConflict {
                key: key.to_string(),
                value: None,
                exists: view.key_exists(key)?,
                data: None,
            },
        };
        conflicts.push(conflict);
    }
    Ok(conflicts)
}

/// Whether undoing touches any hive but `HKEY_CURRENT_USER`.
pub fn needs_elevation(snapshot: &Snapshot) -> bool {
    snapshot
        .operations
        .iter()
        .any(|operation| operation.key().hive != Hive::CurrentUser)
}

/// The registry file that undoes the import `snapshot` was taken before, as the registry is now: a value that existed
/// gets its old data back, one that didn't is deleted, a deleted key is restored whole, and a key the import created
/// is deleted when it holds nothing but what the import put there.
pub fn inverse(snapshot: &Snapshot, view: &dyn RegistryView) -> io::Result<String> {
    let mut blocks: Vec<String> = Vec::new();

    for deleted in &snapshot.deleted_keys {
        if let Some(before) = &deleted.before {
            restore(&deleted.key, before, &mut blocks);
        }
    }

    let mut removed_keys = Vec::new();
    for created in &snapshot.created_keys {
        if let Some(now) = view.subtree(created)?
            && holds_only_the_import(created, &now, snapshot)
        {
            removed_keys.push(created.clone());
        }
    }

    // Values, gathered by key, in the order the file wrote them.
    let mut keys: Vec<(KeyPath, Vec<String>)> = Vec::new();
    for value in &snapshot.values {
        if removed_keys
            .iter()
            .any(|removed| value.key.is_within(removed))
        {
            continue;
        }
        let line = match &value.before {
            Some(before) => value_line(&value.name, before),
            // Deleting a value from a missing key would create the key: there is nothing to delete then.
            None if view.value(&value.key, &value.name)?.is_some() => {
                format!("{}=-", value_name(&value.name))
            }
            None => continue,
        };
        match keys.iter_mut().find(|(key, _)| *key == value.key) {
            Some((_, lines)) => lines.push(line),
            None => keys.push((value.key.clone(), vec![line])),
        }
    }
    for (key, lines) in keys {
        blocks.push(format!("[{key}]\r\n{}", lines.join("\r\n")));
    }

    removed_keys.sort_by_key(|key| std::cmp::Reverse(key.depth()));
    for removed in removed_keys {
        blocks.push(format!("[-{removed}]"));
    }

    let mut text = String::from("Windows Registry Editor Version 5.00\r\n");
    for block in blocks {
        text.push_str("\r\n");
        text.push_str(&block);
        text.push_str("\r\n");
    }
    Ok(text)
}

/// Writes `text` as Registry Editor writes a file: UTF-16 with a byte-order mark.
pub fn write_file(path: &Path, text: &str) -> io::Result<()> {
    let bytes: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain(utf16_bytes(text, false))
        .collect();
    crate::atomic_file::write_atomically(path, &bytes)
}

/// The `[key]` blocks that bring back `tree` at `key`, parents before children.
fn restore(key: &KeyPath, tree: &Subtree, blocks: &mut Vec<String>) {
    let mut block = format!("[{key}]");
    for (name, value) in &tree.values {
        block.push_str("\r\n");
        block.push_str(&value_line(name, value));
    }
    blocks.push(block);
    for (name, child) in &tree.keys {
        restore(&key.child(name), child, blocks);
    }
}

/// Whether `tree`, under the key the import created at `created`, holds only keys and values the import wrote.
fn holds_only_the_import(created: &KeyPath, tree: &Subtree, snapshot: &Snapshot) -> bool {
    let written: HashSet<KeyPath> = snapshot
        .operations
        .iter()
        .filter(|operation| !matches!(operation, Operation::DeleteKey { .. }))
        .flat_map(|operation| operation.key().with_ancestors())
        .collect();
    let set_values: HashSet<(KeyPath, String)> = snapshot
        .operations
        .iter()
        .filter_map(|operation| match operation {
            Operation::SetValue { key, name, .. } => Some((key.clone(), name.to_lowercase())),
            _ => None,
        })
        .collect();
    fn walk(
        key: &KeyPath,
        tree: &Subtree,
        written: &HashSet<KeyPath>,
        set_values: &HashSet<(KeyPath, String)>,
    ) -> bool {
        written.contains(key)
            && tree
                .values
                .iter()
                .all(|(name, _)| set_values.contains(&(key.clone(), name.to_lowercase())))
            && tree
                .keys
                .iter()
                .all(|(name, child)| walk(&key.child(name), child, written, set_values))
    }
    walk(created, tree, &written, &set_values)
}

/// `"Name"` with its backslashes and quotes escaped, or `@` for the default value.
fn value_name(name: &str) -> String {
    if name.is_empty() {
        return "@".to_owned();
    }
    format!("\"{}\"", escaped(name))
}

fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// A value's line, as Registry Editor exports it.
fn value_line(name: &str, value: &Value) -> String {
    format!("{}={}", value_name(name), value_data(value))
}

fn value_data(value: &Value) -> String {
    let hex = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    match value.kind {
        kind::STRING if plain_string(&value.data) => {
            let text = utf16_text(&value.data[..value.data.len() - 2]);
            format!("\"{}\"", escaped(&text))
        }
        kind::DWORD if value.data.len() == 4 => {
            let number =
                u32::from_le_bytes([value.data[0], value.data[1], value.data[2], value.data[3]]);
            format!("dword:{number:08x}")
        }
        kind::BINARY => format!("hex:{}", hex(&value.data)),
        other => format!("hex({other:x}):{}", hex(&value.data)),
    }
}

/// Whether string data can be written between quotes: UTF-16 that ends with one NUL and holds no other, as a string
/// line reads back.
fn plain_string(data: &[u8]) -> bool {
    if data.len() < 2 || !data.len().is_multiple_of(2) {
        return false;
    }
    let units = utf16_units(data);
    units.last() == Some(&0)
        && !units[..units.len() - 1].contains(&0)
        && String::from_utf16(&units[..units.len() - 1]).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::parse::parse;
    use crate::registry::snapshot::take;
    use crate::registry::view::FakeRegistry;

    fn user(path: &str) -> KeyPath {
        KeyPath::new(Hive::CurrentUser, path)
    }

    /// Takes the snapshot of `file`, imports it, then imports its inverse: the registry should be back as it was.
    fn round_trip(registry: &FakeRegistry, file: &str) -> String {
        let file = parse(file).unwrap();
        let snapshot = take(&file, registry).unwrap();
        registry.import(&file);
        let undo = inverse(&snapshot, registry).unwrap();
        registry.import(&parse(&undo).unwrap());
        undo
    }

    #[test]
    fn puts_back_values_and_deletes_new_ones() {
        let registry = FakeRegistry::default();
        let app = user(r"Software\App");
        registry.set(&app, "Kept", Value::dword(1));
        registry.set(&app, "Removed", Value::string(r#"a "quoted" \ path"#));
        let before = registry.subtree(&app).unwrap();
        let undo = round_trip(
            &registry,
            "Windows Registry Editor Version 5.00\n[HKEY_CURRENT_USER\\Software\\App]\n\"Kept\"=dword:00000002\n\"New\"=hex:01,02\n\"Removed\"=-\n",
        );
        assert_eq!(
            registry.subtree(&app).unwrap(),
            before,
            "undo file:\n{undo}"
        );
    }

    #[test]
    fn restores_a_deleted_subtree_whole() {
        let registry = FakeRegistry::default();
        let old = user(r"Software\App\Old");
        registry.set(&old, "", Value::string("default"));
        registry.set(&old.child("Inner"), "Deep", Value::dword(7));
        let before = registry.subtree(&old).unwrap();
        round_trip(
            &registry,
            "Windows Registry Editor Version 5.00\n[-HKEY_CURRENT_USER\\Software\\App\\Old]\n",
        );
        assert_eq!(registry.subtree(&old).unwrap(), before);
    }

    #[test]
    fn deletes_a_created_key_unless_it_gained_other_values() {
        let file = "Windows Registry Editor Version 5.00\n[HKEY_CURRENT_USER\\Software\\App\\Made\\Deep]\n\"V\"=\"v\"\n";
        let registry = FakeRegistry::default();
        registry.create_key(&user(r"Software\App"));
        round_trip(&registry, file);
        assert!(!registry.key_exists(&user(r"Software\App\Made")).unwrap());

        let registry = FakeRegistry::default();
        registry.create_key(&user(r"Software\App"));
        let parsed = parse(file).unwrap();
        let snapshot = take(&parsed, &registry).unwrap();
        registry.import(&parsed);
        registry.set(
            &user(r"Software\App\Made"),
            "Someone Else's",
            Value::dword(1),
        );
        registry.import(&parse(&inverse(&snapshot, &registry).unwrap()).unwrap());
        let deep = user(r"Software\App\Made\Deep");
        assert!(
            registry.key_exists(&deep).unwrap(),
            "kept, as it holds another value"
        );
        assert_eq!(registry.value(&deep, "V").unwrap(), None);
        assert_eq!(
            registry
                .value(&user(r"Software\App\Made"), "Someone Else's")
                .unwrap(),
            Some(Value::dword(1))
        );
    }

    #[test]
    fn lists_what_changed_since_the_import() {
        let registry = FakeRegistry::default();
        let file = parse(
            "Windows Registry Editor Version 5.00\n[HKEY_CURRENT_USER\\Software\\App]\n\"A\"=dword:00000001\n\"B\"=\"b\"\n",
        )
        .unwrap();
        let snapshot = take(&file, &registry).unwrap();
        registry.import(&file);
        assert!(conflicts(&snapshot, &registry).unwrap().is_empty());
        registry.set(&user(r"Software\App"), "A", Value::dword(5));
        registry.delete_value(&user(r"Software\App"), "B");
        assert_eq!(
            conflicts(&snapshot, &registry).unwrap(),
            [
                RegistryConflict {
                    key: r"HKEY_CURRENT_USER\Software\App".into(),
                    value: Some("A".into()),
                    exists: true,
                    data: Some("0x00000005 (5)".into()),
                },
                RegistryConflict {
                    key: r"HKEY_CURRENT_USER\Software\App".into(),
                    value: Some("B".into()),
                    exists: false,
                    data: None,
                },
            ]
        );
        assert!(!needs_elevation(&snapshot));
    }

    #[test]
    fn writes_utf16_with_a_byte_order_mark() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("undo").join("1.reg");
        write_file(&path, "Windows Registry Editor Version 5.00\r\n").unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[..4], [0xFF, 0xFE, b'W', 0]);
        assert!(parse(&crate::text::decode(&bytes)).is_ok());
    }
}
