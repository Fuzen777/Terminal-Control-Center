//! Custom script, folder, and virtual folder icons: specs, smart keyword matching, Windows `desktop.ini` and
//! project icon auto-detection, managed disk cache, and Win32 icon extraction.

pub mod cache;
pub mod detect;
pub mod model;
pub mod smart;
pub mod windows_extract;

pub use cache::{IconCache, MAX_ICON_BYTES};
pub use detect::{
    detect_desktop_ini_icon, detect_project_file_icon, parse_desktop_ini, resolve_root_folder_icons,
};
pub use model::{
    FolderIcon, IconColor, IconError, IconSource, IconSpec, ResolvedIcon, format_stored_icon,
    is_safe_asset_id, is_supported_image_extension, mime_type_for_extension, parse_stored_icon,
};
pub use smart::{smart_action_icon, smart_folder_icon};
