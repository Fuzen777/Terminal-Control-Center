//! `settings.json` in the data folder: what the user chose, kept across launches.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::appearance::AppearanceSettings;
use crate::atomic_file::write_atomically;
use crate::background::BackgroundSettings;
use crate::providers::ProviderId;
use crate::roots::Root;
use crate::sync::lock;
use crate::virtual_folders::VirtualFolder;

/// What running an entry does when it already has a live terminal tab (Settings → Runs).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AlreadyRunningAction {
    #[default]
    Ask,
    FocusExisting,
    StopAndRestart,
    RunInNewTab,
}

/// Settings → Runs, kept in `settings.json`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct RunsSettings {
    pub already_running: AlreadyRunningAction,
}

fn default_true() -> bool {
    true
}

/// Settings → About: What's New dialog state, kept in `settings.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct WhatsNewSettings {
    pub seen_version: Option<String>,
    #[serde(default = "default_true")]
    pub auto_open: bool,
}

impl Default for WhatsNewSettings {
    fn default() -> Self {
        Self {
            seen_version: None,
            auto_open: true,
        }
    }
}

/// How background run alerts are delivered on Windows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DesktopNotificationMode {
    #[default]
    Custom,
    Native,
    Off,
}

/// Screen corner for the custom stacking toast overlay.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum NotificationCorner {
    #[default]
    Br,
    Tr,
    Bl,
    Tl,
}

/// Settings → Notifications, kept in `settings.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct NotificationSettings {
    pub desktop_mode: DesktopNotificationMode,
    pub corner: NotificationCorner,
    #[serde(default = "default_true")]
    pub show_countdown: bool,
    pub sound: bool,
    #[serde(default = "default_true")]
    pub keep_history: bool,
    #[serde(default = "default_true")]
    pub notify_succeeded: bool,
    #[serde(default = "default_true")]
    pub notify_failed: bool,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            desktop_mode: DesktopNotificationMode::Custom,
            corner: NotificationCorner::Br,
            show_countdown: true,
            sound: false,
            keep_history: true,
            notify_succeeded: true,
            notify_failed: true,
        }
    }
}

/// Everything stored in `settings.json`. Missing fields take their defaults and unknown ones are ignored, so a file
/// from an older or newer version still opens.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// The folders searched for entries, in the order they were added.
    pub roots: Vec<Root>,
    /// User-defined groups of entries across roots, with manual entries and optional glob rules.
    pub virtual_folders: Vec<VirtualFolder>,
    pub sources: Sources,
    pub runs: RunsSettings,
    pub background: BackgroundSettings,
    pub appearance: AppearanceSettings,
    pub whats_new: WhatsNewSettings,
    pub notifications: NotificationSettings,
}

/// Which script types are on (Settings → Sources). A type the file doesn't name takes its default, so a type added
/// in a later version starts as it should, and one this version doesn't know is left out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "BTreeMap<String, bool>")]
pub struct Sources(BTreeMap<ProviderId, bool>);

impl From<BTreeMap<String, bool>> for Sources {
    fn from(stored: BTreeMap<String, bool>) -> Self {
        let known = stored.into_iter().filter_map(|(key, enabled)| {
            let provider = ProviderId::ALL
                .into_iter()
                .find(|provider| provider.key() == key)?;
            Some((provider, enabled))
        });
        Self(known.collect())
    }
}

/// A type and whether it is on, as Settings → Sources lists it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SourceSetting {
    pub provider: ProviderId,
    pub enabled: bool,
}

impl Sources {
    /// Every type, in Settings' order, with whether it is on.
    pub fn list(&self) -> Vec<SourceSetting> {
        ProviderId::ALL
            .into_iter()
            .map(|provider| SourceSetting {
                provider,
                enabled: self.enabled(provider),
            })
            .collect()
    }

    pub fn enabled(&self, provider: ProviderId) -> bool {
        self.0
            .get(&provider)
            .copied()
            .unwrap_or_else(|| provider.on_by_default())
    }

    pub fn set(&mut self, provider: ProviderId, enabled: bool) {
        self.0.insert(provider, enabled);
    }

    /// These sources with a root's `types` laid over them, by `ProviderId::key`. A key no type has is ignored.
    pub fn with_overrides(&self, overrides: &BTreeMap<String, bool>) -> Sources {
        let mut sources = self.clone();
        for (key, &enabled) in overrides {
            if let Some(provider) = ProviderId::ALL
                .into_iter()
                .find(|provider| provider.key() == key)
            {
                sources.set(provider, enabled);
            }
        }
        sources
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("couldn't read {path}: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("couldn't save {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
}

/// The settings in memory, saved to `settings.json` after every change.
#[derive(Debug)]
pub struct SettingsStore {
    path: PathBuf,
    current: Mutex<Settings>,
}

impl SettingsStore {
    /// Opens the settings file, or starts from the defaults when there is none yet. A file that can't be read as
    /// settings is renamed to `settings.invalid.json`, kept for a look, and the app starts from the defaults.
    pub fn open(path: PathBuf) -> Result<Self, SettingsError> {
        let settings = match fs::read(&path) {
            Ok(contents) => serde_json::from_slice(&contents).unwrap_or_else(|_| {
                let _ = fs::rename(&path, path.with_extension("invalid.json"));
                Settings::default()
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Settings::default(),
            Err(source) => return Err(SettingsError::Read { path, source }),
        };
        Ok(Self {
            path,
            current: Mutex::new(settings),
        })
    }

    pub fn get(&self) -> Settings {
        lock(&self.current).clone()
    }

    /// Changes the settings and saves them. If saving fails, the settings in memory stay as they were.
    pub fn update<R>(&self, change: impl FnOnce(&mut Settings) -> R) -> Result<R, SettingsError> {
        // The settings stay whole even after a panic here: `change` works on a copy.
        let mut current = lock(&self.current);
        let mut changed = current.clone();
        let result = change(&mut changed);
        let contents =
            serde_json::to_vec_pretty(&changed).expect("settings always serialize to JSON");
        write_atomically(&self.path, &contents).map_err(|source| SettingsError::Write {
            path: self.path.clone(),
            source,
        })?;
        *current = changed;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roots::{ConfigLocation, RootId};

    fn store_in(folder: &tempfile::TempDir) -> SettingsStore {
        SettingsStore::open(folder.path().join("settings.json")).unwrap()
    }

    #[test]
    fn starts_from_the_defaults_without_a_file() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(store_in(&folder).get(), Settings::default());
    }

    #[test]
    fn saved_settings_come_back() {
        let folder = tempfile::tempdir().unwrap();
        let store = store_in(&folder);
        store
            .update(|settings| {
                settings.roots.push(Root {
                    id: RootId("0123abcd".into()),
                    path: r"C:\Users\Fuzen\Coding".into(),
                    name: "Coding".into(),
                    enabled: true,
                    project_depth: 2,
                    config_location: ConfigLocation::InRoot,
                });
                settings.sources.set(ProviderId::Python, true);
            })
            .unwrap();
        assert_eq!(store_in(&folder).get(), store.get());
    }

    #[test]
    fn sources_start_with_the_usual_types_on() {
        let sources = Sources::default();
        let on: Vec<_> = ProviderId::ALL
            .into_iter()
            .filter(|&provider| sources.enabled(provider))
            .collect();
        assert_eq!(
            on,
            [
                ProviderId::PowerShell,
                ProviderId::Batch,
                ProviderId::Registry,
                ProviderId::VbScript,
                ProviderId::AutoHotkey,
                ProviderId::Npm,
                ProviderId::Custom
            ]
        );
    }

    #[test]
    fn ignores_unknown_fields_and_fills_missing_ones() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(
            folder.path().join("settings.json"),
            r#"{ "fromTheFuture": 1, "sources": { "npm": false, "typeFromTheFuture": true } }"#,
        )
        .unwrap();
        let settings = store_in(&folder).get();
        assert!(!settings.sources.enabled(ProviderId::Npm));
        assert!(settings.sources.enabled(ProviderId::Batch));
        assert!(settings.roots.is_empty());
    }

    #[test]
    fn sets_an_unreadable_file_aside() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("settings.json"), "not json").unwrap();
        assert_eq!(store_in(&folder).get(), Settings::default());
        assert_eq!(
            fs::read_to_string(folder.path().join("settings.invalid.json")).unwrap(),
            "not json"
        );
    }

    #[test]
    fn runs_settings_default_to_ask_and_round_trip() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("settings.json"), "{}").unwrap();
        let store = store_in(&folder);
        assert_eq!(store.get().runs.already_running, AlreadyRunningAction::Ask);
        for action in [
            AlreadyRunningAction::Ask,
            AlreadyRunningAction::FocusExisting,
            AlreadyRunningAction::StopAndRestart,
            AlreadyRunningAction::RunInNewTab,
        ] {
            store
                .update(|settings| settings.runs.already_running = action)
                .unwrap();
            assert_eq!(store_in(&folder).get().runs.already_running, action);
        }
    }

    #[test]
    fn virtual_folders_default_empty_and_round_trip() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("settings.json"), "{}").unwrap();
        let store = store_in(&folder);
        assert!(store.get().virtual_folders.is_empty());
        let saved = crate::virtual_folders::create_virtual_folder(
            &store,
            crate::virtual_folders::VirtualFolderDraft {
                name: "Portable".into(),
                rules: vec!["*Build-Portable*".into()],
            },
        )
        .unwrap();
        assert_eq!(store_in(&folder).get().virtual_folders, [saved]);
    }
}
