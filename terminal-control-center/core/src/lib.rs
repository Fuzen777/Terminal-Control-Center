//! Terminal Control Center's logic, with no Tauri dependency: the roots, the index, the providers, the runner and the
//! settings live here, with their tests. The app crate (`src-tauri`) only exposes them to the UI as commands and events.
//!
//! Types the UI reads derive `ts_rs::TS` with `#[ts(export)]`: `cargo test` writes them to the UI's `src/bindings`.

pub mod app_info;
pub mod appearance;
mod atomic_file;
pub mod background;
pub mod config;
pub mod database;
mod describe;
pub mod history;
pub mod index;
pub mod launch;
pub mod providers;
pub mod registry;
pub mod roots;
pub mod runner;
pub mod settings;
mod sync;
mod text;
pub mod title_bar;
pub mod virtual_folders;
pub mod windows_build;
