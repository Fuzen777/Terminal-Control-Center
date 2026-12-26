//! What the registry held, before an import, everywhere the file writes: the snapshot an undo puts back.

use std::collections::HashSet;
use std::io;

use serde::{Deserialize, Serialize};

use super::view::{RegistryView, Subtree};
use super::{KeyPath, Operation, RegFile, Value};

/// A value as it was before the import; none when it didn't exist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueBefore {
    pub key: KeyPath,
    pub name: String,
    pub before: Option<Value>,
}

/// A key the import deletes, as it was; none when it didn't exist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyBefore {
    pub key: KeyPath,
    pub before: Option<Subtree>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    /// What the file wrote, as it was read when the snapshot was taken: an undo compares the registry with it.
    pub operations: Vec<Operation>,
    /// The keys the import creates: for each key it writes that was missing, the highest missing one above it (or
    /// itself), since an import creates every key on the way.
    pub created_keys: Vec<KeyPath>,
    pub values: Vec<ValueBefore>,
    pub deleted_keys: Vec<KeyBefore>,
}

/// Reads what `file` is about to change.
pub fn take(file: &RegFile, view: &dyn RegistryView) -> io::Result<Snapshot> {
    let mut created_keys: Vec<KeyPath> = Vec::new();
    let written = file.written_keys.iter().chain(
        file.operations
            .iter()
            .filter(|operation| !matches!(operation, Operation::DeleteKey { .. }))
            .map(Operation::key),
    );
    let mut seen = HashSet::new();
    for key in written {
        if !seen.insert(key.clone()) {
            continue;
        }
        // From the hive down, the first key missing is the one the import creates.
        let mut highest_missing = None;
        for ancestor in key.with_ancestors().into_iter().rev() {
            if !view.key_exists(&ancestor)? {
                highest_missing = Some(ancestor);
                break;
            }
        }
        if let Some(missing) = highest_missing
            && !created_keys
                .iter()
                .any(|created| missing.is_within(created))
        {
            created_keys.retain(|created| !created.is_within(&missing));
            created_keys.push(missing);
        }
    }

    let mut values: Vec<ValueBefore> = Vec::new();
    let mut deleted_keys = Vec::new();
    for operation in &file.operations {
        match operation {
            Operation::SetValue { key, name, .. } | Operation::DeleteValue { key, name } => {
                let known = values
                    .iter()
                    .any(|value| value.key == *key && value.name.eq_ignore_ascii_case(name));
                if !known {
                    values.push(ValueBefore {
                        key: key.clone(),
                        name: name.clone(),
                        before: view.value(key, name)?,
                    });
                }
            }
            Operation::DeleteKey { key } => deleted_keys.push(KeyBefore {
                key: key.clone(),
                before: view.subtree(key)?,
            }),
            Operation::Key { .. } => {}
        }
    }
    Ok(Snapshot {
        operations: file.operations.clone(),
        created_keys,
        values,
        deleted_keys,
    })
}

/// Whether the registry now differs from the snapshot anywhere it recorded: whether the import changed anything.
pub fn changed(snapshot: &Snapshot, view: &dyn RegistryView) -> io::Result<bool> {
    for key in &snapshot.created_keys {
        if view.key_exists(key)? {
            return Ok(true);
        }
    }
    for value in &snapshot.values {
        if view.value(&value.key, &value.name)? != value.before {
            return Ok(true);
        }
    }
    for deleted in &snapshot.deleted_keys {
        if view.subtree(&deleted.key)? != deleted.before {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::parse::parse;
    use crate::registry::view::FakeRegistry;
    use crate::registry::{Hive, Value};

    fn user(path: &str) -> KeyPath {
        KeyPath::new(Hive::CurrentUser, path)
    }

    #[test]
    fn records_what_the_file_is_about_to_change() {
        let registry = FakeRegistry::default();
        registry.set(&user(r"Software\App"), "Kept", Value::dword(1));
        registry.set(&user(r"Software\App\Old"), "Inner", Value::string("x"));
        let file = parse(
            "Windows Registry Editor Version 5.00\n[HKEY_CURRENT_USER\\Software\\App]\n\"Kept\"=dword:00000002\n\"New\"=\"n\"\n[HKEY_CURRENT_USER\\Software\\App\\Made\\Deep]\n\"V\"=\"v\"\n[-HKEY_CURRENT_USER\\Software\\App\\Old]\n",
        )
        .unwrap();
        let snapshot = take(&file, &registry).unwrap();
        assert_eq!(snapshot.created_keys, [user(r"Software\App\Made")]);
        assert_eq!(
            snapshot.values,
            [
                ValueBefore {
                    key: user(r"Software\App"),
                    name: "Kept".into(),
                    before: Some(Value::dword(1)),
                },
                ValueBefore {
                    key: user(r"Software\App"),
                    name: "New".into(),
                    before: None,
                },
                ValueBefore {
                    key: user(r"Software\App\Made\Deep"),
                    name: "V".into(),
                    before: None,
                },
            ]
        );
        assert_eq!(
            snapshot.deleted_keys[0].before,
            Some(Subtree {
                values: vec![("Inner".into(), Value::string("x"))],
                keys: Vec::new(),
            })
        );
        assert!(!changed(&snapshot, &registry).unwrap());
        registry.import(&file);
        assert!(changed(&snapshot, &registry).unwrap());
    }

    #[test]
    fn an_import_that_changes_nothing_is_seen_as_such() {
        let registry = FakeRegistry::default();
        let file = parse(
            "Windows Registry Editor Version 5.00\n[HKEY_CURRENT_USER\\Software\\App]\n\"A\"=\"1\"\n",
        )
        .unwrap();
        registry.import(&file);
        let snapshot = take(&file, &registry).unwrap();
        registry.import(&file);
        assert!(!changed(&snapshot, &registry).unwrap());
    }
}
