//! Each root's config, read from its file and written back to it. A file that doesn't parse is never overwritten: the
//! last good config stays in use, the error is reported, and writes are refused until the file parses again.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use toml_edit::DocumentMut;
use ts_rs::TS;

use super::edit::EditError;
use super::model::RootConfig;
use crate::atomic_file::write_atomically;
use crate::roots::{ConfigLocation, Root, RootId};
use crate::sync::lock;

/// A root's config file that doesn't parse, as the list's status message shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ConfigError {
    pub root: RootId,
    #[ts(type = "string")]
    pub path: PathBuf,
    /// Counted from 1.
    pub line: Option<u32>,
    pub message: String,
}

/// Why a change to a root's config wasn't saved. The UI words each kind.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum ConfigWriteError {
    /// The file doesn't parse; it is left as it is.
    #[error("{path} doesn't parse: {message}")]
    Broken {
        #[ts(type = "string")]
        path: PathBuf,
        line: Option<u32>,
        message: String,
    },
    #[error("{name} is already taken")]
    NameTaken { name: String },
    #[error("{name} isn't in the config")]
    Missing { name: String },
    #[error("the name is empty")]
    EmptyName,
    #[error("the command is empty")]
    EmptyCommand,
    #[error("no such root")]
    UnknownRoot,
    #[error("the entry is no longer there")]
    UnknownEntry,
    /// Moving the config, both places already have one: the user picks which to keep.
    #[error("both the root and the app have a config")]
    BothExist,
    #[error("{detail}")]
    NotSaved { detail: String },
}

impl From<EditError> for ConfigWriteError {
    fn from(error: EditError) -> Self {
        match error {
            EditError::NameTaken(name) => ConfigWriteError::NameTaken { name },
            EditError::Missing(name) => ConfigWriteError::Missing { name },
            EditError::EmptyName => ConfigWriteError::EmptyName,
            EditError::EmptyCommand => ConfigWriteError::EmptyCommand,
        }
    }
}

fn not_saved(error: io::Error) -> ConfigWriteError {
    ConfigWriteError::NotSaved {
        detail: error.to_string(),
    }
}

/// Told when a config file starts or stops failing to parse.
pub trait ConfigListener: Send + Sync {
    fn errors_changed(&self);
}

#[derive(Default)]
struct Loaded {
    /// The last config that parsed.
    config: RootConfig,
    error: Option<ConfigError>,
}

pub struct ConfigStore {
    /// Where the configs of roots that keep theirs in the app are: `<data folder>\roots`.
    app_folder: PathBuf,
    loaded: Mutex<HashMap<RootId, Loaded>>,
    /// One write at a time, so two changes never read the same file and both write it.
    writing: Mutex<()>,
    listener: Arc<dyn ConfigListener>,
}

/// The file name of a root's config inside the root.
pub const CONFIG_FILE_NAME: &str = ".shirei.toml";
/// Legacy config file name from before the Shirei rebrand, still read as a fallback.
pub const LEGACY_CONFIG_FILE_NAME: &str = ".tcc.toml";

/// Whether `file_name` is a root's config file (current or legacy).
pub fn is_root_config_file(file_name: &str) -> bool {
    file_name == CONFIG_FILE_NAME || file_name == LEGACY_CONFIG_FILE_NAME
}

/// The 1-based line of `offset` in `text`.
fn line_of(text: &str, offset: usize) -> u32 {
    let before = text.get(..offset).unwrap_or(text);
    u32::try_from(before.matches('\n').count() + 1).unwrap_or(u32::MAX)
}

/// The file as a document to edit and as a config, or where and why it doesn't parse.
fn parse(text: &str) -> Result<(DocumentMut, RootConfig), (Option<u32>, String)> {
    let document: DocumentMut = text.parse().map_err(|error: toml_edit::TomlError| {
        let line = error.span().map(|span| line_of(text, span.start));
        (line, error.message().to_owned())
    })?;
    let config = toml::from_str(text).map_err(|error: toml::de::Error| {
        let line = error.span().map(|span| line_of(text, span.start));
        (line, error.message().to_owned())
    })?;
    Ok((document, config))
}

/// The file's text; empty when there is no file.
fn read(path: &Path) -> io::Result<String> {
    match fs::read(path) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error),
    }
}

/// `path` with `.bak` after its name: where the config not kept goes when both places had one.
fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".bak");
    path.with_file_name(name)
}

/// Moves a file, copying it when the two places are on different drives.
fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    fs::copy(from, to)?;
    fs::remove_file(from)
}

impl ConfigStore {
    pub fn new(data_folder: &Path, listener: Arc<dyn ConfigListener>) -> Self {
        Self {
            app_folder: data_folder.join("roots"),
            loaded: Mutex::new(HashMap::new()),
            writing: Mutex::new(()),
            listener,
        }
    }

    /// The folder of the configs kept in the app.
    pub fn app_folder(&self) -> &Path {
        &self.app_folder
    }

    fn path_at(&self, root: &Root, location: ConfigLocation) -> PathBuf {
        match location {
            ConfigLocation::InRoot => root.path.join(CONFIG_FILE_NAME),
            ConfigLocation::InApp => self.app_folder.join(format!("{}.toml", root.id.0)),
        }
    }

    /// Where the root's config is written.
    pub fn path(&self, root: &Root) -> PathBuf {
        self.path_at(root, root.config_location)
    }

    /// Where the root's config is read from: `.shirei.toml` if present, else legacy `.tcc.toml` if present, else `.shirei.toml`.
    fn read_path(&self, root: &Root) -> PathBuf {
        match root.config_location {
            ConfigLocation::InApp => self.path_at(root, ConfigLocation::InApp),
            ConfigLocation::InRoot => {
                let primary = root.path.join(CONFIG_FILE_NAME);
                if primary.is_file() {
                    return primary;
                }
                let legacy = root.path.join(LEGACY_CONFIG_FILE_NAME);
                if legacy.is_file() {
                    return legacy;
                }
                primary
            }
        }
    }

    /// The config as last read; empty for a root never read.
    pub fn current(&self, root: &RootId) -> RootConfig {
        lock(&self.loaded)
            .get(root)
            .map(|loaded| loaded.config.clone())
            .unwrap_or_default()
    }

    /// Every config that doesn't parse now.
    pub fn errors(&self) -> Vec<ConfigError> {
        let mut errors: Vec<ConfigError> = lock(&self.loaded)
            .values()
            .filter_map(|loaded| loaded.error.clone())
            .collect();
        errors.sort_by(|a, b| a.root.cmp(&b.root));
        errors
    }

    fn set_error(&self, root: &RootId, error: Option<ConfigError>) {
        let changed = {
            let mut loaded = lock(&self.loaded);
            let entry = loaded.entry(root.clone()).or_default();
            let changed = entry.error != error;
            entry.error = error;
            changed
        };
        if changed {
            self.listener.errors_changed();
        }
    }

    fn keep(&self, root: &RootId, config: RootConfig) {
        lock(&self.loaded).entry(root.clone()).or_default().config = config;
        self.set_error(root, None);
    }

    fn broken(
        &self,
        root: &Root,
        path: &Path,
        line: Option<u32>,
        message: String,
    ) -> ConfigWriteError {
        self.set_error(
            &root.id,
            Some(ConfigError {
                root: root.id.clone(),
                path: path.to_path_buf(),
                line,
                message: message.clone(),
            }),
        );
        ConfigWriteError::Broken {
            path: path.to_path_buf(),
            line,
            message,
        }
    }

    /// Reads the root's config again. A file that doesn't parse leaves the last good config in use.
    pub fn reload(&self, root: &Root) -> RootConfig {
        let path = self.read_path(root);
        let parsed = read(&path)
            .map_err(|error| (None, error.to_string()))
            .and_then(|text| parse(&text));
        match parsed {
            Ok((_, config)) => self.keep(&root.id, config),
            Err((line, message)) => {
                self.broken(root, &path, line, message);
            }
        }
        self.current(&root.id)
    }

    /// Forgets a root that was removed.
    pub fn forget(&self, root: &RootId) {
        let had_error = lock(&self.loaded)
            .remove(root)
            .is_some_and(|loaded| loaded.error.is_some());
        if had_error {
            self.listener.errors_changed();
        }
    }

    /// Reads the file again, makes `change` to it, and writes it, unless the file doesn't parse. Returns what `change`
    /// returned and the config now.
    pub fn edit<R>(
        &self,
        root: &Root,
        change: impl FnOnce(&mut DocumentMut) -> Result<R, EditError>,
    ) -> Result<(R, RootConfig), ConfigWriteError> {
        let _one_at_a_time = lock(&self.writing);
        let read_path = self.read_path(root);
        let write_path = self.path(root);
        let text = read(&read_path).map_err(not_saved)?;
        let (mut document, _) =
            parse(&text).map_err(|(line, message)| self.broken(root, &read_path, line, message))?;
        let result = change(&mut document)?;
        let written = document.to_string();
        let (_, config) = parse(&written)
            .map_err(|(_, message)| ConfigWriteError::NotSaved { detail: message })?;
        if written != text {
            if written.trim().is_empty() {
                let shadows_legacy = root.config_location == ConfigLocation::InRoot
                    && root.path.join(LEGACY_CONFIG_FILE_NAME).is_file();
                if shadows_legacy {
                    // Keep an empty `.shirei.toml` so the untouched legacy `.tcc.toml` doesn't re-apply.
                    write_atomically(&write_path, b"").map_err(not_saved)?;
                } else {
                    // Nothing left in it: the file goes rather than stay empty.
                    match fs::remove_file(&write_path) {
                        Err(error) if error.kind() != io::ErrorKind::NotFound => {
                            return Err(not_saved(error));
                        }
                        _ => {}
                    }
                }
            } else {
                write_atomically(&write_path, written.as_bytes()).map_err(not_saved)?;
            }
        }
        self.keep(&root.id, config.clone());
        Ok((result, config))
    }

    /// Moves the root's config file to `to`. When both places have one, `keep` says which stays; the other is renamed
    /// with `.bak` after its name. Without `keep`, fails with `BothExist`.
    pub fn move_to(
        &self,
        root: &Root,
        to: ConfigLocation,
        keep: Option<ConfigLocation>,
    ) -> Result<(), ConfigWriteError> {
        let _one_at_a_time = lock(&self.writing);
        if root.config_location == to {
            return Ok(());
        }
        let from_path = self.read_path(root);
        let to_path = self.path_at(root, to);
        match (from_path.is_file(), to_path.is_file()) {
            (false, _) => Ok(()),
            (true, false) => move_file(&from_path, &to_path).map_err(not_saved),
            (true, true) => match keep {
                None => Err(ConfigWriteError::BothExist),
                Some(kept) if kept == to => {
                    fs::rename(&from_path, backup_path(&from_path)).map_err(not_saved)
                }
                Some(_) => {
                    fs::rename(&to_path, backup_path(&to_path)).map_err(not_saved)?;
                    move_file(&from_path, &to_path).map_err(not_saved)
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::config::edit::{Defaults, EntrySetting, Section, set_entry_setting};

    #[derive(Default)]
    struct Counting(AtomicUsize);

    impl ConfigListener for Counting {
        fn errors_changed(&self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn root(folder: &Path) -> Root {
        Root {
            id: RootId("0123abcd".into()),
            path: folder.join("Coding"),
            name: "Coding".into(),
            enabled: true,
            project_depth: 2,
            config_location: ConfigLocation::InRoot,
        }
    }

    fn favorite(document: &mut DocumentMut) -> Result<(), EditError> {
        set_entry_setting(
            document,
            Section::Entries,
            "A.cmd",
            EntrySetting::Favorite(true),
            Defaults {
                confirm: false,
                ..Defaults::default()
            },
        );
        Ok(())
    }

    #[test]
    fn a_missing_file_is_an_empty_config_and_a_write_makes_it() {
        let folder = tempfile::tempdir().unwrap();
        let root = root(folder.path());
        fs::create_dir_all(&root.path).unwrap();
        let store = ConfigStore::new(folder.path(), Arc::new(Counting::default()));
        assert_eq!(store.reload(&root), RootConfig::default());
        let ((), config) = store.edit(&root, favorite).unwrap();
        assert!(config.entries["A.cmd"].favorite);
        assert_eq!(
            fs::read_to_string(root.path.join(".shirei.toml")).unwrap(),
            "[entries.\"A.cmd\"]\nfavorite = true\n"
        );
    }

    #[test]
    fn a_broken_file_is_never_overwritten() {
        let folder = tempfile::tempdir().unwrap();
        let root = root(folder.path());
        fs::create_dir_all(&root.path).unwrap();
        let path = root.path.join(".shirei.toml");
        fs::write(&path, "[entries.\"A.cmd\"]\nname = \"Ay\"\n").unwrap();
        let listener = Arc::new(Counting::default());
        let store = ConfigStore::new(folder.path(), listener.clone());
        assert_eq!(
            store.reload(&root).entries["A.cmd"].name.as_deref(),
            Some("Ay")
        );

        let broken = "[entries.\"A.cmd\"]\nname = \"Ay\"\nfavorite = \n";
        fs::write(&path, broken).unwrap();
        let config = store.reload(&root);
        assert_eq!(
            config.entries["A.cmd"].name.as_deref(),
            Some("Ay"),
            "the last good config"
        );
        let errors = store.errors();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].line, Some(3));
        assert_eq!(listener.0.load(Ordering::Relaxed), 1);

        let refused = store.edit(&root, favorite);
        assert!(matches!(
            refused,
            Err(ConfigWriteError::Broken { line: Some(3), .. })
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), broken);

        fs::write(&path, "[entries.\"A.cmd\"]\nfavorite = false\n").unwrap();
        store.reload(&root);
        assert!(store.errors().is_empty());
        assert_eq!(listener.0.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn a_wrong_type_is_an_error_too() {
        let folder = tempfile::tempdir().unwrap();
        let root = root(folder.path());
        fs::create_dir_all(&root.path).unwrap();
        fs::write(root.path.join(".shirei.toml"), "ignore = \"not a list\"\n").unwrap();
        let store = ConfigStore::new(folder.path(), Arc::new(Counting::default()));
        store.reload(&root);
        assert_eq!(store.errors()[0].line, Some(1));
    }

    #[test]
    fn moving_asks_which_to_keep_when_both_exist() {
        let folder = tempfile::tempdir().unwrap();
        let mut root = root(folder.path());
        fs::create_dir_all(&root.path).unwrap();
        let store = ConfigStore::new(folder.path(), Arc::new(Counting::default()));
        let in_root = root.path.join(".shirei.toml");
        let in_app = folder.path().join("roots").join("0123abcd.toml");

        fs::write(&in_root, "# Root's.\n").unwrap();
        store.move_to(&root, ConfigLocation::InApp, None).unwrap();
        assert!(!in_root.exists());
        assert_eq!(fs::read_to_string(&in_app).unwrap(), "# Root's.\n");

        fs::write(&in_root, "# Root's again.\n").unwrap();
        root.config_location = ConfigLocation::InApp;
        assert_eq!(
            store.move_to(&root, ConfigLocation::InRoot, None),
            Err(ConfigWriteError::BothExist)
        );
        store
            .move_to(&root, ConfigLocation::InRoot, Some(ConfigLocation::InRoot))
            .unwrap();
        assert_eq!(fs::read_to_string(&in_root).unwrap(), "# Root's again.\n");
        assert_eq!(
            fs::read_to_string(folder.path().join("roots").join("0123abcd.toml.bak")).unwrap(),
            "# Root's.\n"
        );
    }

    #[test]
    fn falls_back_to_legacy_tcc_toml_and_prefers_shirei_toml() {
        let folder = tempfile::tempdir().unwrap();
        let root = root(folder.path());
        fs::create_dir_all(&root.path).unwrap();
        let legacy = root.path.join(".tcc.toml");
        let primary = root.path.join(".shirei.toml");
        fs::write(&legacy, "[entries.\"A.cmd\"]\nname = \"Legacy\"\n").unwrap();

        let store = ConfigStore::new(folder.path(), Arc::new(Counting::default()));
        assert_eq!(
            store.reload(&root).entries["A.cmd"].name.as_deref(),
            Some("Legacy")
        );

        fs::write(&primary, "[entries.\"A.cmd\"]\nname = \"Primary\"\n").unwrap();
        assert_eq!(
            store.reload(&root).entries["A.cmd"].name.as_deref(),
            Some("Primary")
        );
    }

    #[test]
    fn editing_legacy_config_promotes_to_shirei_toml_and_shadows_on_clear() {
        let folder = tempfile::tempdir().unwrap();
        let root = root(folder.path());
        fs::create_dir_all(&root.path).unwrap();
        let legacy = root.path.join(".tcc.toml");
        let primary = root.path.join(".shirei.toml");
        let original = "[entries.\"B.cmd\"]\nfavorite = true\n";
        fs::write(&legacy, original).unwrap();

        let store = ConfigStore::new(folder.path(), Arc::new(Counting::default()));
        let ((), config) = store.edit(&root, favorite).unwrap();
        assert!(config.entries["B.cmd"].favorite);
        assert!(config.entries["A.cmd"].favorite);
        assert_eq!(fs::read_to_string(&legacy).unwrap(), original);
        assert!(primary.is_file());

        let ((), cleared) = store
            .edit(&root, |document| {
                document.clear();
                Ok(())
            })
            .unwrap();
        assert!(cleared.entries.is_empty());
        assert_eq!(fs::read_to_string(&primary).unwrap(), "");
        assert!(store.reload(&root).entries.is_empty());
    }

    #[test]
    fn moving_in_app_moves_legacy_tcc_toml() {
        let folder = tempfile::tempdir().unwrap();
        let root = root(folder.path());
        fs::create_dir_all(&root.path).unwrap();
        let legacy = root.path.join(".tcc.toml");
        let in_app = folder.path().join("roots").join("0123abcd.toml");
        fs::write(&legacy, "# Legacy root.\n").unwrap();

        let store = ConfigStore::new(folder.path(), Arc::new(Counting::default()));
        store.move_to(&root, ConfigLocation::InApp, None).unwrap();
        assert!(!legacy.exists());
        assert_eq!(fs::read_to_string(&in_app).unwrap(), "# Legacy root.\n");
    }
}
