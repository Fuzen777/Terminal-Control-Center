//! Virtual folders, exposed to the UI: commands to list, create, update, rename and delete virtual folders, and to
//! toggle manual entry membership.

use shirei_core::index::EntryKey;
use shirei_core::virtual_folders::{
    self, ResolvedVirtualFolder, VirtualFolderDraft, VirtualFolderError, VirtualFolderId,
};
use tauri::State;

use crate::library::Library;

#[tauri::command]
pub fn list_virtual_folders(library: State<'_, Library>) -> Vec<ResolvedVirtualFolder> {
    let entries = library.index.snapshot().entries;
    let folders = library.settings.get().virtual_folders;
    virtual_folders::resolve_virtual_folders(&folders, &entries)
}

#[tauri::command]
pub fn create_virtual_folder(
    library: State<'_, Library>,
    draft: VirtualFolderDraft,
) -> Result<ResolvedVirtualFolder, VirtualFolderError> {
    let folder = virtual_folders::create_virtual_folder(&library.settings, draft)?;
    let entries = library.index.snapshot().entries;
    Ok(virtual_folders::resolve_virtual_folder(&folder, &entries))
}

#[tauri::command]
pub fn update_virtual_folder(
    library: State<'_, Library>,
    id: VirtualFolderId,
    draft: VirtualFolderDraft,
) -> Result<ResolvedVirtualFolder, VirtualFolderError> {
    let folder = virtual_folders::update_virtual_folder(&library.settings, &id, draft)?;
    let entries = library.index.snapshot().entries;
    Ok(virtual_folders::resolve_virtual_folder(&folder, &entries))
}

#[tauri::command]
pub fn rename_virtual_folder(
    library: State<'_, Library>,
    id: VirtualFolderId,
    name: String,
) -> Result<ResolvedVirtualFolder, VirtualFolderError> {
    let folder = virtual_folders::rename_virtual_folder(&library.settings, &id, &name)?;
    let entries = library.index.snapshot().entries;
    Ok(virtual_folders::resolve_virtual_folder(&folder, &entries))
}

#[tauri::command]
pub fn delete_virtual_folder(
    library: State<'_, Library>,
    id: VirtualFolderId,
) -> Result<(), VirtualFolderError> {
    virtual_folders::delete_virtual_folder(&library.settings, &id)
}

#[tauri::command]
pub fn set_virtual_folder_entry(
    library: State<'_, Library>,
    id: VirtualFolderId,
    entry: EntryKey,
    member: bool,
) -> Result<ResolvedVirtualFolder, VirtualFolderError> {
    let folder = virtual_folders::set_virtual_folder_entry(&library.settings, &id, entry, member)?;
    let entries = library.index.snapshot().entries;
    Ok(virtual_folders::resolve_virtual_folder(&folder, &entries))
}
