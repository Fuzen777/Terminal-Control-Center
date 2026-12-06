//! Reading the registry: `LiveRegistry` reads Windows' own, `FakeRegistry` (tests) keeps one in memory and imports
//! files into it as `reg import` would.

use std::io;

use serde::{Deserialize, Serialize};

use super::{KeyPath, Value};

/// A key's values and its subkeys, all the way down: what a deleted key held.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subtree {
    /// Name (empty for the default value) and value.
    pub values: Vec<(String, Value)>,
    /// Name and what it holds.
    pub keys: Vec<(String, Subtree)>,
}

pub trait RegistryView: Send + Sync {
    /// The value `name` of `key` (empty for its default value); none when the value or the key is missing.
    fn value(&self, key: &KeyPath, name: &str) -> io::Result<Option<Value>>;
    fn key_exists(&self, key: &KeyPath) -> io::Result<bool>;
    /// Everything under `key`; none when it is missing.
    fn subtree(&self, key: &KeyPath) -> io::Result<Option<Subtree>>;
}

/// Windows' registry. `HKEY_CLASSES_ROOT` is read through itself: the merged view of the machine's and the user's
/// classes, which an import writes through too.
pub struct LiveRegistry;

#[cfg(windows)]
mod live {
    use std::io;
    use std::ptr;

    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_CONFIG, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
        HKEY_USERS, KEY_READ, RegCloseKey, RegEnumKeyExW, RegEnumValueW, RegOpenKeyExW,
        RegQueryValueExW,
    };

    use super::{RegistryView, Subtree};
    use crate::registry::{Hive, KeyPath, Value};

    /// The longest name a key or a value can have, in UTF-16 units, with its NUL.
    const LONGEST_NAME: usize = 16_384;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    fn hive_handle(hive: Hive) -> HKEY {
        match hive {
            Hive::LocalMachine => HKEY_LOCAL_MACHINE,
            Hive::CurrentUser => HKEY_CURRENT_USER,
            Hive::ClassesRoot => HKEY_CLASSES_ROOT,
            Hive::Users => HKEY_USERS,
            Hive::CurrentConfig => HKEY_CURRENT_CONFIG,
        }
    }

    /// An open key, closed when dropped.
    struct OpenKey(HKEY);

    impl Drop for OpenKey {
        fn drop(&mut self) {
            // SAFETY: the handle came from RegOpenKeyExW and is closed once.
            unsafe { RegCloseKey(self.0) };
        }
    }

    fn failure(code: u32) -> io::Error {
        io::Error::from_raw_os_error(code as i32)
    }

    /// `key` opened for reading; none when it's missing.
    fn open(key: &KeyPath) -> io::Result<Option<OpenKey>> {
        let path = wide(&key.path);
        let mut handle: HKEY = ptr::null_mut();
        // SAFETY: `path` is NUL-terminated and outlives the call; `handle` receives the key.
        let code = unsafe {
            RegOpenKeyExW(
                hive_handle(key.hive),
                path.as_ptr(),
                0,
                KEY_READ,
                &mut handle,
            )
        };
        match code {
            ERROR_SUCCESS => Ok(Some(OpenKey(handle))),
            ERROR_FILE_NOT_FOUND => Ok(None),
            code => Err(failure(code)),
        }
    }

    /// The value `name` of an open key; none when it's missing.
    fn query(key: &OpenKey, name: &str) -> io::Result<Option<Value>> {
        let name = wide(name);
        let mut buffer = vec![0u8; 256];
        loop {
            let mut kind = 0u32;
            let mut size = buffer.len() as u32;
            // SAFETY: `buffer` holds `size` bytes and `name` is NUL-terminated; both outlive the call.
            let code = unsafe {
                RegQueryValueExW(
                    key.0,
                    name.as_ptr(),
                    ptr::null(),
                    &mut kind,
                    buffer.as_mut_ptr(),
                    &mut size,
                )
            };
            match code {
                ERROR_SUCCESS => {
                    buffer.truncate(size as usize);
                    return Ok(Some(Value { kind, data: buffer }));
                }
                ERROR_MORE_DATA => buffer.resize(size as usize, 0),
                ERROR_FILE_NOT_FOUND => return Ok(None),
                code => return Err(failure(code)),
            }
        }
    }

    /// The names an enumeration gives, one index after the other, until it says there are no more.
    fn names(mut next: impl FnMut(u32, &mut [u16], &mut u32) -> u32) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        let mut buffer = vec![0u16; LONGEST_NAME];
        for index in 0.. {
            let mut length = buffer.len() as u32;
            match next(index, &mut buffer, &mut length) {
                ERROR_SUCCESS => names.push(String::from_utf16_lossy(&buffer[..length as usize])),
                // ERROR_NO_MORE_ITEMS.
                259 => break,
                code => return Err(failure(code)),
            }
        }
        Ok(names)
    }

    fn read_subtree(key: &KeyPath, open_key: &OpenKey) -> io::Result<Subtree> {
        let value_names = names(|index, buffer, length| {
            // SAFETY: `buffer` holds `length` units; the other outputs aren't asked for.
            unsafe {
                RegEnumValueW(
                    open_key.0,
                    index,
                    buffer.as_mut_ptr(),
                    length,
                    ptr::null(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            }
        })?;
        let key_names = names(|index, buffer, length| {
            // SAFETY: as above.
            unsafe {
                RegEnumKeyExW(
                    open_key.0,
                    index,
                    buffer.as_mut_ptr(),
                    length,
                    ptr::null(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            }
        })?;
        let mut subtree = Subtree::default();
        for name in value_names {
            if let Some(value) = query(open_key, &name)? {
                subtree.values.push((name, value));
            }
        }
        for name in key_names {
            let child = key.child(&name);
            if let Some(opened) = open(&child)? {
                subtree.keys.push((name, read_subtree(&child, &opened)?));
            }
        }
        Ok(subtree)
    }

    impl RegistryView for super::LiveRegistry {
        fn value(&self, key: &KeyPath, name: &str) -> io::Result<Option<Value>> {
            match open(key)? {
                Some(opened) => query(&opened, name),
                None => Ok(None),
            }
        }

        fn key_exists(&self, key: &KeyPath) -> io::Result<bool> {
            Ok(open(key)?.is_some())
        }

        fn subtree(&self, key: &KeyPath) -> io::Result<Option<Subtree>> {
            match open(key)? {
                Some(opened) => read_subtree(key, &opened).map(Some),
                None => Ok(None),
            }
        }
    }

    /// Deletes `HKEY_CURRENT_USER\<path>` with everything under it, if it's there: for live tests, which use only
    /// their own key.
    #[cfg(test)]
    pub fn delete_user_key(path: &str) {
        use windows_sys::Win32::System::Registry::RegDeleteTreeW;
        let path = wide(path);
        // SAFETY: `path` is NUL-terminated and outlives the call.
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, path.as_ptr()) };
    }
}

#[cfg(all(windows, test))]
pub use live::delete_user_key;

#[cfg(not(windows))]
impl RegistryView for LiveRegistry {
    fn value(&self, _key: &KeyPath, _name: &str) -> io::Result<Option<Value>> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn key_exists(&self, _key: &KeyPath) -> io::Result<bool> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn subtree(&self, _key: &KeyPath) -> io::Result<Option<Subtree>> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// A key of the fake registry, with its values.
#[cfg(test)]
type FakeKey = (KeyPath, Vec<(String, Value)>);

/// A registry in memory, for tests: it imports files as `reg import` would.
#[cfg(test)]
#[derive(Default)]
pub struct FakeRegistry {
    keys: std::sync::Mutex<Vec<FakeKey>>,
}

#[cfg(test)]
impl FakeRegistry {
    fn keys(&self) -> std::sync::MutexGuard<'_, Vec<FakeKey>> {
        crate::sync::lock(&self.keys)
    }

    /// Creates `key` and the keys above it.
    pub fn create_key(&self, key: &KeyPath) {
        let mut keys = self.keys();
        for ancestor in key.with_ancestors().into_iter().rev() {
            if !keys.iter().any(|(existing, _)| *existing == ancestor) {
                keys.push((ancestor, Vec::new()));
            }
        }
    }

    pub fn set(&self, key: &KeyPath, name: &str, value: Value) {
        self.create_key(key);
        let mut keys = self.keys();
        let Some((_, values)) = keys.iter_mut().find(|(existing, _)| existing == key) else {
            return;
        };
        match values
            .iter_mut()
            .find(|(existing, _)| existing.eq_ignore_ascii_case(name))
        {
            Some((_, current)) => *current = value,
            None => values.push((name.to_owned(), value)),
        }
    }

    pub fn delete_value(&self, key: &KeyPath, name: &str) {
        if let Some((_, values)) = self.keys().iter_mut().find(|(existing, _)| existing == key) {
            values.retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
        }
    }

    pub fn delete_key(&self, key: &KeyPath) {
        self.keys().retain(|(existing, _)| !existing.is_within(key));
    }

    /// Does what importing `file` would.
    pub fn import(&self, file: &super::RegFile) {
        use super::Operation;
        for key in &file.written_keys {
            if !file
                .operations
                .iter()
                .any(|operation| matches!(operation, Operation::DeleteKey { key: deleted } if deleted == key))
            {
                self.create_key(key);
            }
        }
        for operation in &file.operations {
            match operation {
                Operation::Key { key } => self.create_key(key),
                Operation::DeleteKey { key } => self.delete_key(key),
                Operation::SetValue { key, name, value } => self.set(key, name, value.clone()),
                Operation::DeleteValue { key, name } => self.delete_value(key, name),
            }
        }
    }

    fn subtree_of(keys: &[FakeKey], key: &KeyPath) -> Subtree {
        Subtree {
            values: keys
                .iter()
                .find(|(existing, _)| existing == key)
                .map(|(_, values)| values.clone())
                .unwrap_or_default(),
            keys: keys
                .iter()
                .filter(|(existing, _)| existing.parent().as_ref() == Some(key))
                .map(|(child, _)| {
                    let name = child
                        .path
                        .rsplit('\\')
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    (name, Self::subtree_of(keys, child))
                })
                .collect(),
        }
    }
}

#[cfg(test)]
impl RegistryView for FakeRegistry {
    fn value(&self, key: &KeyPath, name: &str) -> io::Result<Option<Value>> {
        Ok(self
            .keys()
            .iter()
            .find(|(existing, _)| existing == key)
            .and_then(|(_, values)| {
                values
                    .iter()
                    .find(|(existing, _)| existing.eq_ignore_ascii_case(name))
                    .map(|(_, value)| value.clone())
            }))
    }

    fn key_exists(&self, key: &KeyPath) -> io::Result<bool> {
        Ok(key.path.is_empty() || self.keys().iter().any(|(existing, _)| existing == key))
    }

    fn subtree(&self, key: &KeyPath) -> io::Result<Option<Subtree>> {
        if !self.key_exists(key)? {
            return Ok(None);
        }
        Ok(Some(Self::subtree_of(&self.keys(), key)))
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::registry::Hive;

    #[test]
    fn reads_a_key_every_windows_has() {
        let key = KeyPath::new(
            Hive::LocalMachine,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        );
        assert!(LiveRegistry.key_exists(&key).unwrap());
        let build = LiveRegistry
            .value(&key, "CurrentBuildNumber")
            .unwrap()
            .unwrap();
        assert_eq!(build.kind, crate::registry::kind::STRING);
        assert!(
            LiveRegistry
                .value(&key, "NoSuchValueHere")
                .unwrap()
                .is_none()
        );
        assert!(
            !LiveRegistry
                .key_exists(&key.child("NoSuchKeyHere"))
                .unwrap()
        );
    }
}
