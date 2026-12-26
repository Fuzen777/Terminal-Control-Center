//! Custom icon commands and the sandboxed `shirei-icon` URI scheme handler serving managed cache assets and
//! root-confined project image files to `<img>` tags.

use std::path::PathBuf;
use std::sync::Arc;

use shirei_core::config::ConfigWriteError;
use shirei_core::config::edit::{self, Section};
use shirei_core::icons::{IconCache, IconColor, IconError, IconSpec};
use shirei_core::index::EntryKey;
use shirei_core::roots::RootId;
use shirei_core::virtual_folders::{
    self, ResolvedVirtualFolder, VirtualFolderError, VirtualFolderId,
};
use tauri::http::{Response, StatusCode, header};
use tauri::{AppHandle, Manager, State};

use crate::config::{change_root, settings_of};
use crate::library::Library;

/// Managed icon cache shared with `Index` and the `shirei-icon` protocol handler.
#[derive(Clone)]
pub struct Icons(pub Arc<IconCache>);

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
        {
            out.push((high << 4) | low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn not_found() -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header(header::CONTENT_TYPE, "text/plain")
        .body(Vec::new())
        .expect("static HTTP response")
}

/// Serves `shirei-icon://localhost/asset/<id>` from the managed icon cache and
/// `shirei-icon://localhost/root/<rootId>/<relPath>` strictly confined inside that enabled root.
pub fn handle_protocol(app: &AppHandle, uri_path: &str) -> Response<Vec<u8>> {
    let trimmed = uri_path.trim_start_matches('/');
    let Some((kind, rest)) = trimmed.split_once('/') else {
        return not_found();
    };
    let loaded = match kind {
        "asset" => {
            let id = percent_decode(rest);
            app.try_state::<Icons>()
                .and_then(|icons| icons.0.read_asset(&id))
        }
        "root" => {
            let Some((root_id, rel_encoded)) = rest.split_once('/') else {
                return not_found();
            };
            let root_id = RootId(percent_decode(root_id));
            let rel_path = percent_decode(rel_encoded);
            app.try_state::<Library>().and_then(|library| {
                let root = library.root(&root_id).ok()?;
                root.enabled
                    .then(|| IconCache::read_root_file(&root, &rel_path))
                    .flatten()
            })
        }
        _ => None,
    };

    let Some((bytes, mime)) = loaded else {
        return not_found();
    };
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "public, max-age=3600")
        .body(bytes)
        .expect("valid HTTP response")
}

#[tauri::command]
pub async fn set_entry_icon(
    library: State<'_, Library>,
    entry: EntryKey,
    icon: Option<String>,
    icon_color: Option<IconColor>,
) -> Result<(), ConfigWriteError> {
    let (_, section, name) = settings_of(&library, &entry)?;
    change_root(&library, &entry.root, |document| {
        edit::set_icon(document, section, &name, icon.as_deref(), icon_color);
        Ok(())
    })
}

#[tauri::command]
pub async fn set_folder_icon(
    library: State<'_, Library>,
    root: RootId,
    folders: Vec<String>,
    icon: Option<String>,
    icon_color: Option<IconColor>,
) -> Result<(), ConfigWriteError> {
    let key = if folders.is_empty() {
        ".".to_owned()
    } else {
        folders.join("/")
    };
    change_root(&library, &root, |document| {
        edit::set_icon(
            document,
            Section::Folders,
            &key,
            icon.as_deref(),
            icon_color,
        );
        Ok(())
    })
}

#[tauri::command]
pub fn set_virtual_folder_icon(
    library: State<'_, Library>,
    id: VirtualFolderId,
    icon: Option<String>,
    icon_color: Option<IconColor>,
) -> Result<ResolvedVirtualFolder, VirtualFolderError> {
    let folder =
        virtual_folders::set_virtual_folder_icon(&library.settings, &id, icon, icon_color)?;
    let entries = library.index.snapshot().entries;
    Ok(virtual_folders::resolve_virtual_folder(&folder, &entries))
}

#[tauri::command]
pub async fn import_icon_image(
    icons: State<'_, Icons>,
    library: State<'_, Library>,
    source: PathBuf,
    root: Option<RootId>,
) -> Result<IconSpec, IconError> {
    let cache = icons.0.clone();
    let target_root = root.and_then(|id| library.root(&id).ok());
    tauri::async_runtime::spawn_blocking(move || cache.import_image(&source, target_root.as_ref()))
        .await
        .map_err(|error| IconError::Io {
            detail: error.to_string(),
        })?
}

#[tauri::command]
pub async fn extract_app_icon(
    icons: State<'_, Icons>,
    source: PathBuf,
    index: Option<i32>,
) -> Result<IconSpec, IconError> {
    let cache = icons.0.clone();
    let icon_index = index.unwrap_or(0);
    tauri::async_runtime::spawn_blocking(move || cache.extract_app_icon(&source, icon_index))
        .await
        .map_err(|error| IconError::Io {
            detail: error.to_string(),
        })?
}

#[tauri::command]
pub fn list_cached_icons(icons: State<'_, Icons>) -> Vec<String> {
    icons.0.list_assets()
}
