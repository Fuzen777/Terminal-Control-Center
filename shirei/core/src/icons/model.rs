//! Icon data types shared with the UI via `ts-rs`, plus `.shirei.toml` / `settings.json` serialization helpers.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::roots::RootId;

/// The seven semantic icon badge colors mapped to tokens in `src/index.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum IconColor {
    Blue,
    Teal,
    Green,
    Amber,
    Rose,
    Purple,
    Neutral,
}

impl IconColor {
    pub const ALL: [IconColor; 7] = [
        IconColor::Blue,
        IconColor::Teal,
        IconColor::Green,
        IconColor::Amber,
        IconColor::Rose,
        IconColor::Purple,
        IconColor::Neutral,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            IconColor::Blue => "blue",
            IconColor::Teal => "teal",
            IconColor::Green => "green",
            IconColor::Amber => "amber",
            IconColor::Rose => "rose",
            IconColor::Purple => "purple",
            IconColor::Neutral => "neutral",
        }
    }
}

/// What visual an icon renders: a curated Lucide icon, an emoji, a root-relative image file, or a managed cache asset.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum IconSpec {
    Lucide { name: String },
    Emoji { value: String },
    File { root: RootId, path: String },
    Asset { id: String },
}

/// Where a resolved icon came from, in priority order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum IconSource {
    Custom,
    DesktopIni,
    ProjectFile,
    SmartKeyword,
    ProviderDefault,
}

/// An icon ready for the UI to render, along with its provenance label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResolvedIcon {
    pub spec: IconSpec,
    pub color: Option<IconColor>,
    pub source: IconSource,
    pub source_detail: Option<String>,
}

/// A resolved icon for a root, category, or project folder inside an enabled root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FolderIcon {
    pub root: RootId,
    pub folders: Vec<String>,
    pub icon: ResolvedIcon,
}

/// Errors returned when importing or extracting a custom icon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum IconError {
    UnsupportedFormat,
    TooLarge { max_bytes: u32 },
    NotFound,
    NoIconInFile,
    OutsideRoot,
    Io { detail: String },
}

const IMAGE_EXTENSIONS: [&str; 6] = ["png", "svg", "ico", "webp", "jpg", "jpeg"];

pub fn is_supported_image_extension(ext: &str) -> bool {
    let lower = ext.to_ascii_lowercase();
    IMAGE_EXTENSIONS.contains(&lower.as_str())
}

pub fn mime_type_for_extension(ext: &str) -> Option<&'static str> {
    match ext.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "svg" => Some("image/svg+xml"),
        "ico" => Some("image/x-icon"),
        "webp" => Some("image/webp"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        _ => None,
    }
}

/// Checks that an asset id is a safe single filename with a supported image extension (no slashes or traversal).
pub fn is_safe_asset_id(id: &str) -> bool {
    if id.is_empty()
        || id.contains('/')
        || id.contains('\\')
        || id.contains("..")
        || id.contains(':')
        || id.starts_with('.')
    {
        return false;
    }
    id.rsplit_once('.')
        .is_some_and(|(stem, ext)| !stem.is_empty() && is_supported_image_extension(ext))
}

/// Checks that a stored root-relative path cannot traverse outside its root.
pub fn is_safe_relative_path(path: &str) -> bool {
    let trimmed = path.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || trimmed.contains(':')
    {
        return false;
    }
    !trimmed
        .split(['/', '\\'])
        .any(|segment| segment.is_empty() || segment == "." || segment == "..")
}

/// Parses a stored `<scheme>:<value>` string from `.shirei.toml` or `settings.json`.
/// `root` is required to decode `file:<root-relative-path>` specs.
pub fn parse_stored_icon(raw: &str, root: Option<&RootId>) -> Option<IconSpec> {
    let (scheme, value) = raw.trim().split_once(':')?;
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    match scheme {
        "lucide" => {
            if value
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
            {
                Some(IconSpec::Lucide {
                    name: value.to_owned(),
                })
            } else {
                None
            }
        }
        "emoji" => Some(IconSpec::Emoji {
            value: value.to_owned(),
        }),
        "file" => {
            let root_id = root?;
            let normalized = value.replace('\\', "/");
            if is_safe_relative_path(&normalized) {
                let ext = normalized.rsplit_once('.').map(|(_, ext)| ext)?;
                if is_supported_image_extension(ext) {
                    return Some(IconSpec::File {
                        root: root_id.clone(),
                        path: normalized,
                    });
                }
            }
            None
        }
        "asset" => {
            if is_safe_asset_id(value) {
                Some(IconSpec::Asset {
                    id: value.to_owned(),
                })
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Serializes an `IconSpec` into the human-editable `<scheme>:<value>` format.
pub fn format_stored_icon(spec: &IconSpec) -> String {
    match spec {
        IconSpec::Lucide { name } => format!("lucide:{name}"),
        IconSpec::Emoji { value } => format!("emoji:{value}"),
        IconSpec::File { path, .. } => format!("file:{}", path.replace('\\', "/")),
        IconSpec::Asset { id } => format!("asset:{id}"),
    }
}

/// Builds a `ResolvedIcon` from optional stored config fields.
pub fn resolve_custom_icon(
    raw_icon: Option<&str>,
    color: Option<IconColor>,
    root: Option<&RootId>,
) -> Option<ResolvedIcon> {
    let spec = parse_stored_icon(raw_icon?, root)?;
    Some(ResolvedIcon {
        spec,
        color,
        source: IconSource::Custom,
        source_detail: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_stored_icon_specs() {
        let root = RootId("abcd1234".into());
        for (raw, expected) in [
            (
                "lucide:rocket",
                IconSpec::Lucide {
                    name: "rocket".into(),
                },
            ),
            (
                "emoji:📦",
                IconSpec::Emoji {
                    value: "📦".into()
                },
            ),
            (
                "file:Apps/Shirei/icon.svg",
                IconSpec::File {
                    root: root.clone(),
                    path: "Apps/Shirei/icon.svg".into(),
                },
            ),
            (
                "asset:0123456789abcdef.png",
                IconSpec::Asset {
                    id: "0123456789abcdef.png".into(),
                },
            ),
        ] {
            let parsed = parse_stored_icon(raw, Some(&root)).expect(raw);
            assert_eq!(parsed, expected);
            assert_eq!(format_stored_icon(&parsed), raw);
        }
    }

    #[test]
    fn rejects_unsafe_or_invalid_specs() {
        let root = RootId("abcd1234".into());
        assert_eq!(parse_stored_icon("lucide:BadName", Some(&root)), None);
        assert_eq!(parse_stored_icon("file:../secret.png", Some(&root)), None);
        assert_eq!(
            parse_stored_icon("file:C:/Windows/a.ico", Some(&root)),
            None
        );
        assert_eq!(
            parse_stored_icon("file:Apps/Shirei/icon.exe", Some(&root)),
            None
        );
        assert_eq!(parse_stored_icon("file:Apps/Shirei/icon.png", None), None);
        assert_eq!(parse_stored_icon("asset:../x.png", Some(&root)), None);
        assert_eq!(parse_stored_icon("asset:sub/x.png", Some(&root)), None);
        assert_eq!(parse_stored_icon("asset:x.txt", Some(&root)), None);
        assert_eq!(
            parse_stored_icon("http://example.com/a.png", Some(&root)),
            None
        );
    }
}
