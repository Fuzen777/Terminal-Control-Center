//! Managed disk cache for custom images and extracted Windows app/folder icons under `<data_folder>/icons`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use sha2::{Digest, Sha256};

use crate::atomic_file::write_atomically;
use crate::icons::model::{
    IconError, IconSpec, is_safe_asset_id, is_supported_image_extension, mime_type_for_extension,
};
use crate::icons::windows_extract::extract_icon_png;
use crate::roots::Root;

/// Maximum accepted size for a custom icon image file (2 MB).
pub const MAX_ICON_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct IconCache {
    dir: PathBuf,
}

impl IconCache {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Imports an image file using the hybrid policy: paths inside `root` stay portable and relative; external files
    /// are copied into the managed icon cache keyed by SHA-256 content hash.
    pub fn import_image(&self, source: &Path, root: Option<&Root>) -> Result<IconSpec, IconError> {
        let ext = source
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .filter(|e| is_supported_image_extension(e))
            .ok_or(IconError::UnsupportedFormat)?;

        let metadata = fs::metadata(source).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                IconError::NotFound
            } else {
                IconError::Io {
                    detail: error.to_string(),
                }
            }
        })?;
        if metadata.len() > MAX_ICON_BYTES {
            return Err(IconError::TooLarge {
                max_bytes: MAX_ICON_BYTES as u32,
            });
        }

        if let Some(root) = root
            && let Some(relative) = relative_within_root(source, &root.path)
        {
            return Ok(IconSpec::File {
                root: root.id.clone(),
                path: relative,
            });
        }

        let bytes = fs::read(source).map_err(|error| IconError::Io {
            detail: error.to_string(),
        })?;
        let id = format!("{}.{ext}", short_hash(&bytes));
        self.write_asset(&id, &bytes)?;
        Ok(IconSpec::Asset { id })
    }

    /// Extracts an icon from an executable, shortcut, DLL, or `.ico` file into the managed cache. Results are keyed by
    /// source metadata so unchanged files are never re-extracted.
    pub fn extract_app_icon(&self, source: &Path, index: i32) -> Result<IconSpec, IconError> {
        let metadata = fs::metadata(source).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                IconError::NotFound
            } else {
                IconError::Io {
                    detail: error.to_string(),
                }
            }
        })?;

        let is_ico = source
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ico"));
        if is_ico && index == 0 && metadata.len() <= MAX_ICON_BYTES {
            return self.import_image(source, None);
        }

        let mtime = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let canonical = fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
        let cache_key = format!(
            "{}|{}|{}|{}",
            canonical.display(),
            mtime,
            metadata.len(),
            index
        );
        let id = format!("ext-{}.png", short_hash(cache_key.as_bytes()));
        if self.dir.join(&id).is_file() {
            return Ok(IconSpec::Asset { id });
        }

        let png = extract_icon_png(source, index)?;
        self.write_asset(&id, &png)?;
        Ok(IconSpec::Asset { id })
    }

    /// Lists all cached asset filenames (sorted) for the picker's quick-reuse strip.
    pub fn list_assets(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut ids: Vec<String> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                (entry.path().is_file() && is_safe_asset_id(&name)).then_some(name)
            })
            .collect();
        ids.sort();
        ids
    }

    /// Reads an asset strictly from inside the managed icon cache directory.
    pub fn read_asset(&self, id: &str) -> Option<(Vec<u8>, &'static str)> {
        if !is_safe_asset_id(id) {
            return None;
        }
        let ext = id.rsplit_once('.')?.1;
        let mime = mime_type_for_extension(ext)?;
        let path = self.dir.join(id);
        let canonical_dir = fs::canonicalize(&self.dir).ok()?;
        let canonical_file = fs::canonicalize(&path).ok()?;
        if !canonical_file.starts_with(&canonical_dir) {
            return None;
        }
        let bytes = fs::read(canonical_file).ok()?;
        Some((bytes, mime))
    }

    /// Reads a root-relative image file strictly confined inside `root.path`.
    pub fn read_root_file(root: &Root, rel_path: &str) -> Option<(Vec<u8>, &'static str)> {
        if !crate::icons::model::is_safe_relative_path(rel_path) {
            return None;
        }
        let ext = rel_path.rsplit_once('.')?.1;
        let mime = mime_type_for_extension(ext)?;
        let canonical_root = fs::canonicalize(&root.path).ok()?;
        let candidate = rel_path
            .split(['/', '\\'])
            .fold(root.path.clone(), |acc, part| acc.join(part));
        let canonical_file = fs::canonicalize(&candidate).ok()?;
        if !canonical_file.starts_with(&canonical_root) || !canonical_file.is_file() {
            return None;
        }
        let metadata = fs::metadata(&canonical_file).ok()?;
        if metadata.len() > MAX_ICON_BYTES {
            return None;
        }
        let bytes = fs::read(canonical_file).ok()?;
        Some((bytes, mime))
    }

    fn write_asset(&self, id: &str, bytes: &[u8]) -> Result<(), IconError> {
        let path = self.dir.join(id);
        if path.is_file() {
            return Ok(());
        }
        write_atomically(&path, bytes).map_err(|error| IconError::Io {
            detail: error.to_string(),
        })
    }
}

/// Returns a forward-slash relative path if `source` lies strictly inside `root_path`.
pub(crate) fn relative_within_root(source: &Path, root_path: &Path) -> Option<String> {
    let canonical_root = fs::canonicalize(root_path).ok()?;
    let canonical_source = fs::canonicalize(source).ok()?;
    let rel = canonical_source.strip_prefix(&canonical_root).ok()?;
    let parts: Option<Vec<&str>> = rel
        .components()
        .map(|part| part.as_os_str().to_str())
        .collect();
    let joined = parts?.join("/");
    (!joined.is_empty()).then_some(joined)
}

fn short_hash(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(16);
    for byte in &digest[..8] {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roots::{ConfigLocation, RootId};

    fn test_root(dir: &Path) -> Root {
        Root {
            id: RootId("r1".into()),
            path: dir.to_path_buf(),
            name: "Root".into(),
            enabled: true,
            project_depth: 2,
            config_location: ConfigLocation::InRoot,
        }
    }

    #[test]
    fn imports_in_root_as_relative_and_external_as_asset() {
        let root_dir = tempfile::tempdir().unwrap();
        let ext_dir = tempfile::tempdir().unwrap();
        let cache_dir = tempfile::tempdir().unwrap();
        let root = test_root(root_dir.path());
        let cache = IconCache::new(cache_dir.path().to_path_buf());

        let inside = root_dir.path().join("Apps/Demo/icon.svg");
        fs::create_dir_all(inside.parent().unwrap()).unwrap();
        fs::write(&inside, b"<svg/>").unwrap();
        assert_eq!(
            cache.import_image(&inside, Some(&root)).unwrap(),
            IconSpec::File {
                root: root.id.clone(),
                path: "Apps/Demo/icon.svg".into(),
            }
        );

        let outside = ext_dir.path().join("logo.png");
        fs::write(&outside, b"png-data").unwrap();
        let asset = cache.import_image(&outside, Some(&root)).unwrap();
        let IconSpec::Asset { id } = asset else {
            panic!("expected cached asset");
        };
        assert_eq!(
            cache.read_asset(&id).unwrap(),
            (b"png-data".to_vec(), "image/png")
        );
        assert_eq!(cache.list_assets(), vec![id]);
    }

    #[test]
    fn rejects_traversal_and_oversized_images() {
        let root_dir = tempfile::tempdir().unwrap();
        let cache_dir = tempfile::tempdir().unwrap();
        let root = test_root(root_dir.path());
        let cache = IconCache::new(cache_dir.path().to_path_buf());

        assert!(IconCache::read_root_file(&root, "../secret.png").is_none());
        assert!(cache.read_asset("../secret.png").is_none());

        let big = root_dir.path().join("huge.png");
        fs::write(&big, vec![0u8; (MAX_ICON_BYTES + 1) as usize]).unwrap();
        assert_eq!(
            cache.import_image(&big, Some(&root)),
            Err(IconError::TooLarge {
                max_bytes: MAX_ICON_BYTES as u32
            })
        );
    }
}
