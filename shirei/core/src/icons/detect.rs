//! Automatic folder/project icon detection: Windows `desktop.ini`, common project icon files, and smart keywords.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::RootConfig;
use crate::icons::cache::{IconCache, relative_within_root};
use crate::icons::model::{
    FolderIcon, IconSource, IconSpec, ResolvedIcon, is_supported_image_extension,
    resolve_custom_icon,
};
use crate::icons::smart::smart_folder_icon;
use crate::index::Entry;
use crate::roots::Root;
use crate::text::decode;

/// Candidate project icon paths checked inside a folder (and in a direct same-name subfolder like `Shirei/shirei`).
const PROJECT_ICON_CANDIDATES: &[&str] = &[
    "folder-icon.svg",
    "folder-icon.png",
    "folder-icon.ico",
    "src-tauri/icons/source.svg",
    "src-tauri/icons/128x128.png",
    "src-tauri/icons/icon.ico",
    "icons/icon.svg",
    "icons/icon.png",
    "icons/icon.ico",
    "public/icon.svg",
    "public/favicon.svg",
    "public/favicon.ico",
    "icon.svg",
    "icon.png",
    "app.ico",
    "favicon.svg",
    "favicon.ico",
    "logo.svg",
    "logo.png",
];

/// Parses `[.ShellClassInfo]` in a Windows `desktop.ini` file for `IconResource` or legacy `IconFile` + `IconIndex`.
pub fn parse_desktop_ini(contents: &str) -> Option<(String, i32)> {
    let mut in_shell_section = false;
    let mut icon_resource: Option<(String, i32)> = None;
    let mut icon_file: Option<String> = None;
    let mut icon_index: i32 = 0;

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let section = line[1..line.len() - 1].trim();
            in_shell_section = section.eq_ignore_ascii_case(".ShellClassInfo");
            continue;
        }
        if !in_shell_section {
            continue;
        }
        let Some((key, raw_value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = raw_value.trim();
        if value.is_empty() {
            continue;
        }
        if key.eq_ignore_ascii_case("IconResource") {
            let (path, idx) = split_icon_resource(value);
            if !path.is_empty() {
                icon_resource = Some((path, idx));
            }
        } else if key.eq_ignore_ascii_case("IconFile") {
            icon_file = Some(strip_quotes(value).to_owned());
        } else if key.eq_ignore_ascii_case("IconIndex")
            && let Ok(parsed) = value.parse::<i32>()
        {
            icon_index = parsed;
        }
    }

    icon_resource.or_else(|| icon_file.map(|path| (path, icon_index)))
}

fn split_icon_resource(value: &str) -> (String, i32) {
    if let Some((path, idx_str)) = value.rsplit_once(',')
        && let Ok(idx) = idx_str.trim().parse::<i32>()
    {
        return (strip_quotes(path.trim()).to_owned(), idx);
    }
    (strip_quotes(value).to_owned(), 0)
}

fn strip_quotes(text: &str) -> &str {
    text.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(text)
}

/// Expands `%VAR%` environment placeholders using the current process environment.
pub fn expand_env_vars(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '%' {
            let mut name = String::new();
            let mut closed = false;
            for next in chars.by_ref() {
                if next == '%' {
                    closed = true;
                    break;
                }
                name.push(next);
            }
            if closed && !name.is_empty() {
                if let Ok(value) = std::env::var(&name) {
                    out.push_str(&value);
                } else {
                    out.push('%');
                    out.push_str(&name);
                    out.push('%');
                }
            } else {
                out.push('%');
                out.push_str(&name);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Reads a folder's hidden `desktop.ini` (if present) and resolves its icon into a root-relative file or cached asset.
pub fn detect_desktop_ini_icon(
    folder: &Path,
    root: &Root,
    cache: &IconCache,
) -> Option<ResolvedIcon> {
    let ini_path = folder.join("desktop.ini");
    let bytes = fs::read(&ini_path).ok()?;
    let contents = decode(&bytes);
    let (raw_target, index) = parse_desktop_ini(&contents)?;
    let expanded = expand_env_vars(&raw_target);
    let target = {
        let candidate = PathBuf::from(&expanded);
        if candidate.is_absolute() {
            candidate
        } else {
            folder.join(candidate)
        }
    };
    if !target.is_file() {
        return None;
    }

    let ext = target
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();

    let spec = if is_supported_image_extension(&ext) && (ext != "ico" || index == 0) {
        if let Some(rel) = relative_within_root(&target, &root.path) {
            IconSpec::File {
                root: root.id.clone(),
                path: rel,
            }
        } else {
            cache.import_image(&target, None).ok()?
        }
    } else {
        cache.extract_app_icon(&target, index).ok()?
    };

    Some(ResolvedIcon {
        spec,
        color: None,
        source: IconSource::DesktopIni,
        source_detail: Some("desktop.ini".into()),
    })
}

/// Checks `folder` (and a direct same-name child folder like `Shirei/shirei`) for common project icon files.
pub fn detect_project_file_icon(folder: &Path, root: &Root) -> Option<ResolvedIcon> {
    let mut bases = vec![folder.to_path_buf()];
    if let Some(folder_name) = folder.file_name().and_then(|n| n.to_str()) {
        let target_key = comparable(folder_name);
        if let Ok(read_dir) = fs::read_dir(folder) {
            for entry in read_dir.flatten() {
                if entry.path().is_dir()
                    && let Some(child_name) = entry.file_name().to_str()
                    && comparable(child_name) == target_key
                {
                    bases.push(entry.path());
                }
            }
        }
    }

    for base in bases {
        for rel_candidate in PROJECT_ICON_CANDIDATES {
            let candidate = rel_candidate
                .split('/')
                .fold(base.clone(), |acc, part| acc.join(part));
            if candidate.is_file()
                && let Some(root_rel) = relative_within_root(&candidate, &root.path)
            {
                let file_name = candidate
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(rel_candidate)
                    .to_owned();
                return Some(ResolvedIcon {
                    spec: IconSpec::File {
                        root: root.id.clone(),
                        path: root_rel,
                    },
                    color: None,
                    source: IconSource::ProjectFile,
                    source_detail: Some(file_name),
                });
            }
        }
    }
    None
}

fn comparable(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// Resolves icons for the root itself, every folder prefix in `entries`'s `project` vectors, and any `[folders]` key
/// in `config`. Follows the exact priority chain: Custom → `desktop.ini` → Project File → Smart Keyword.
pub fn resolve_root_folder_icons(
    root: &Root,
    entries: &[Entry],
    config: &RootConfig,
    cache: &IconCache,
) -> Vec<FolderIcon> {
    let mut paths: BTreeSet<Vec<String>> = BTreeSet::new();
    paths.insert(Vec::new());
    for entry in entries {
        for len in 1..=entry.project.len() {
            paths.insert(entry.project[..len].to_vec());
        }
    }
    for key in config.folders.keys() {
        let trimmed = key.trim().replace('\\', "/");
        if trimmed.is_empty() || trimmed == "." {
            paths.insert(Vec::new());
        } else {
            paths.insert(
                trimmed
                    .split('/')
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned)
                    .collect(),
            );
        }
    }

    let mut out = Vec::new();
    for folders in paths {
        let config_key = if folders.is_empty() {
            ".".to_owned()
        } else {
            folders.join("/")
        };
        let disk_folder = folders
            .iter()
            .fold(root.path.clone(), |acc, part| acc.join(part));

        let custom = config
            .folders
            .get(&config_key)
            .and_then(|s| resolve_custom_icon(s.icon.as_deref(), s.icon_color, Some(&root.id)));
        let resolved = custom
            .or_else(|| {
                disk_folder
                    .is_dir()
                    .then(|| detect_desktop_ini_icon(&disk_folder, root, cache))
                    .flatten()
            })
            .or_else(|| {
                disk_folder
                    .is_dir()
                    .then(|| detect_project_file_icon(&disk_folder, root))
                    .flatten()
            })
            .or_else(|| folders.last().and_then(|name| smart_folder_icon(name)));

        if let Some(icon) = resolved {
            out.push(FolderIcon {
                root: root.id.clone(),
                folders,
                icon,
            });
        }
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
            name: "Coding".into(),
            enabled: true,
            project_depth: 2,
            config_location: ConfigLocation::InRoot,
        }
    }

    #[test]
    fn parses_desktop_ini_variants() {
        let modern = "[.ShellClassInfo]\r\nIconResource=C:\\Icons\\app.dll,-101\r\n";
        assert_eq!(
            parse_desktop_ini(modern),
            Some((r"C:\Icons\app.dll".into(), -101))
        );

        let quoted = "[.shellclassinfo]\nIconResource=\"folder-icon.ico\",0\n";
        assert_eq!(
            parse_desktop_ini(quoted),
            Some(("folder-icon.ico".into(), 0))
        );

        let legacy =
            "[.ShellClassInfo]\nIconFile=%SystemRoot%\\System32\\shell32.dll\nIconIndex=3\n";
        assert_eq!(
            parse_desktop_ini(legacy),
            Some((r"%SystemRoot%\System32\shell32.dll".into(), 3))
        );

        assert_eq!(parse_desktop_ini("[Other]\nIconResource=a.ico,0\n"), None);
    }

    #[test]
    fn detects_utf16_desktop_ini_and_project_icons() {
        let root_dir = tempfile::tempdir().unwrap();
        let cache_dir = tempfile::tempdir().unwrap();
        let root = test_root(root_dir.path());
        let cache = IconCache::new(cache_dir.path().to_path_buf());

        let app_dir = root_dir.path().join("Apps/Shirei");
        let nested_icon = app_dir.join("shirei/src-tauri/icons/source.svg");
        fs::create_dir_all(nested_icon.parent().unwrap()).unwrap();
        fs::write(&nested_icon, b"<svg/>").unwrap();

        let detected = detect_project_file_icon(&app_dir, &root).unwrap();
        assert_eq!(detected.source, IconSource::ProjectFile);
        assert_eq!(
            detected.spec,
            IconSpec::File {
                root: root.id.clone(),
                path: "Apps/Shirei/shirei/src-tauri/icons/source.svg".into(),
            }
        );

        let ini_dir = root_dir.path().join("Custom");
        fs::create_dir_all(&ini_dir).unwrap();
        fs::write(ini_dir.join("my.ico"), b"ico-bytes").unwrap();
        let utf16_ini: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain(
                "[.ShellClassInfo]\r\nIconResource=my.ico,0\r\n"
                    .encode_utf16()
                    .flat_map(u16::to_le_bytes),
            )
            .collect();
        fs::write(ini_dir.join("desktop.ini"), utf16_ini).unwrap();

        let ini_icon = detect_desktop_ini_icon(&ini_dir, &root, &cache).unwrap();
        assert_eq!(ini_icon.source, IconSource::DesktopIni);
        assert_eq!(
            ini_icon.spec,
            IconSpec::File {
                root: root.id.clone(),
                path: "Custom/my.ico".into(),
            }
        );
    }
}
