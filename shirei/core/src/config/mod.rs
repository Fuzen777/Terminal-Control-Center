//! Each root's `.shirei.toml` (falling back to legacy `.tcc.toml` when reading): what it holds (`model`), how the app
//! changes it without disturbing the rest (`edit`), and where it is read from and written to (`store`).

pub mod edit;
pub mod model;
pub mod store;

pub use edit::{CommandDraft, EntrySetting};
pub use model::{
    ArgumentPreset, CommandSettings, EntrySettings, FolderSettings, RootConfig, RunMode, entry_key,
    split_entry_key,
};
pub use store::{
    CONFIG_FILE_NAME, ConfigError, ConfigListener, ConfigStore, ConfigWriteError,
    LEGACY_CONFIG_FILE_NAME, is_root_config_file,
};
