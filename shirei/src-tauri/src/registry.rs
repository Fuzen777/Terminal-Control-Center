//! Registry files, exposed to the UI: the `registry-changed` event after an import or an undo, and
//! `elevated-run-ended` after a run in an administrator's window. Undo's commands are in `entries.rs`.

use std::sync::Arc;

use tauri::{AppHandle, Emitter};

use crate::background;
use shirei_core::background::RunEnding;
use shirei_core::launch::{WindowRunEnd, WindowRunListener};
use shirei_core::registry::apply::{RegistryChange, RegistryFiles, RegistryListener};

/// Sent with a `RegistryChange` once an import or an undo of a registry file ended.
const REGISTRY_CHANGED_EVENT: &str = "registry-changed";
/// Sent with the entry (or null) once a run in an administrator's window ended: the UI reads its history again.
const ELEVATED_RUN_ENDED_EVENT: &str = "elevated-run-ended";

/// The registry files' statuses, snapshots and undo files.
pub struct Registry(pub Arc<RegistryFiles>);

pub struct RegistryEvents(pub AppHandle);

impl RegistryListener for RegistryEvents {
    fn changed(&self, change: &RegistryChange) {
        // Best effort: a UI that isn't listening reads the statuses again with the entries.
        let _ = self.0.emit(REGISTRY_CHANGED_EVENT, change);
    }
}

pub struct WindowRunEvents(pub AppHandle);

impl WindowRunListener for WindowRunEvents {
    fn ended(&self, end: &WindowRunEnd) {
        let _ = self.0.emit(ELEVATED_RUN_ENDED_EVENT, &end.entry);
        background::run_ended(
            &self.0,
            None,
            &end.title,
            RunEnding::of(end.state, end.exit_code, end.duration_ms),
        );
    }
}
