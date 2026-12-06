//! Whether the registry already shows what a file writes.

use std::io;

use serde::Serialize;
use ts_rs::TS;

use super::view::RegistryView;
use super::{Operation, RegFile};

/// A registry file's status, as its row and its details show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RegistryStatus {
    /// The registry shows everything the file writes.
    Applied,
    /// It shows none of it.
    NotApplied,
    /// Some of it.
    Partly,
    /// The file writes nothing (a template that is all comments): it can't be applied.
    NothingToApply,
}

/// Whether the registry already shows the result of `operation`: a value with the same type and data, a key that
/// exists, or, for a deletion, a value or key that is missing.
pub fn is_applied(operation: &Operation, view: &dyn RegistryView) -> io::Result<bool> {
    Ok(match operation {
        Operation::Key { key } => view.key_exists(key)?,
        Operation::DeleteKey { key } => !view.key_exists(key)?,
        Operation::SetValue { key, name, value } => view
            .value(key, name)?
            .is_some_and(|current| current.same_as(value)),
        Operation::DeleteValue { key, name } => view.value(key, name)?.is_none(),
    })
}

pub fn status(file: &RegFile, view: &dyn RegistryView) -> io::Result<RegistryStatus> {
    if file.operations.is_empty() {
        return Ok(RegistryStatus::NothingToApply);
    }
    let mut applied = 0;
    for operation in &file.operations {
        if is_applied(operation, view)? {
            applied += 1;
        }
    }
    Ok(match applied {
        0 => RegistryStatus::NotApplied,
        all if all == file.operations.len() => RegistryStatus::Applied,
        _ => RegistryStatus::Partly,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::parse::parse;
    use crate::registry::view::FakeRegistry;
    use crate::registry::{Hive, KeyPath, Value};

    const ENABLE: &str = "Windows Registry Editor Version 5.00\r\n\r\n[HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Services\\BthA2dp\\Parameters]\r\n\r\n\"BluetoothAacEnable\"=dword:00000001\r\n";
    const DISABLE: &str = "Windows Registry Editor Version 5.00\r\n\r\n[HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Services\\BthA2dp\\Parameters]\r\n\r\n\"BluetoothAacEnable\"=dword:00000000\r\n";

    #[test]
    fn opposite_files_show_opposite_statuses() {
        let registry = FakeRegistry::default();
        let parameters = KeyPath::new(
            Hive::LocalMachine,
            r"SYSTEM\CurrentControlSet\Services\BthA2dp\Parameters",
        );
        registry.set(&parameters, "BluetoothAacEnable", Value::dword(0));
        let enable = parse(ENABLE).unwrap();
        let disable = parse(DISABLE).unwrap();
        assert_eq!(
            status(&enable, &registry).unwrap(),
            RegistryStatus::NotApplied
        );
        assert_eq!(
            status(&disable, &registry).unwrap(),
            RegistryStatus::Applied
        );
        registry.import(&enable);
        assert_eq!(status(&enable, &registry).unwrap(), RegistryStatus::Applied);
        assert_eq!(
            status(&disable, &registry).unwrap(),
            RegistryStatus::NotApplied
        );
    }

    #[test]
    fn counts_each_line() {
        let registry = FakeRegistry::default();
        let file = parse(
            "Windows Registry Editor Version 5.00\n[HKEY_CURRENT_USER\\T]\n\"A\"=\"1\"\n\"B\"=-\n[HKEY_CURRENT_USER\\T\\Empty]\n[-HKEY_CURRENT_USER\\T\\Gone]\n",
        )
        .unwrap();
        let key = KeyPath::new(Hive::CurrentUser, "T");
        registry.set(&key, "B", Value::string("there"));
        registry.create_key(&key.child("Gone"));
        assert_eq!(
            status(&file, &registry).unwrap(),
            RegistryStatus::NotApplied
        );
        registry.set(&key, "A", Value::string("1"));
        assert_eq!(status(&file, &registry).unwrap(), RegistryStatus::Partly);
        registry.import(&file);
        assert_eq!(status(&file, &registry).unwrap(), RegistryStatus::Applied);
    }

    #[test]
    fn a_file_of_comments_has_nothing_to_apply() {
        let file = parse("Windows Registry Editor Version 5.00\r\n; Nothing yet.\r\n").unwrap();
        assert_eq!(
            status(&file, &FakeRegistry::default()).unwrap(),
            RegistryStatus::NothingToApply
        );
    }
}
