//! Smart keyword icon matching for script actions and folder / virtual folder names. Reuses
//! `index::configure::name_tokens` so word-boundary splitting matches ongoing-script detection.

use crate::icons::model::{IconColor, IconSource, IconSpec, ResolvedIcon};
use crate::index::configure::name_tokens;
use crate::providers::ProviderId;

fn smart(icon: &'static str, color: IconColor, keyword: &str) -> ResolvedIcon {
    ResolvedIcon {
        spec: IconSpec::Lucide {
            name: icon.to_owned(),
        },
        color: Some(color),
        source: IconSource::SmartKeyword,
        source_detail: Some(keyword.to_owned()),
    }
}

fn first_matching(
    tokens: &[String],
    rules: &[(&[&str], &'static str, IconColor)],
) -> Option<ResolvedIcon> {
    for (keywords, icon, color) in rules {
        if let Some(hit) = tokens
            .iter()
            .find(|token| keywords.contains(&token.as_str()))
        {
            return Some(smart(icon, *color, hit));
        }
    }
    None
}

const ACTION_RULES: &[(&[&str], &str, IconColor)] = &[
    (&["release", "deploy", "publish"], "rocket", IconColor::Rose),
    (
        &["uninstall", "delete", "remove", "clean", "prune"],
        "trash-2",
        IconColor::Rose,
    ),
    (
        &["portable", "pack", "package", "install", "bundle"],
        "package",
        IconColor::Blue,
    ),
    (
        &["test", "tests", "spec", "vitest", "pytest", "jest"],
        "flask-conical",
        IconColor::Teal,
    ),
    (
        &["lint", "fmt", "format", "style", "clippy", "eslint"],
        "sparkles",
        IconColor::Purple,
    ),
    (
        &["check", "verify", "validate"],
        "circle-check",
        IconColor::Green,
    ),
    (&["build", "compile", "make"], "hammer", IconColor::Blue),
    (
        &["dev", "serve", "server", "watch", "preview", "live"],
        "flame",
        IconColor::Amber,
    ),
    (
        &["backup", "archive", "extract", "zip", "unpack"],
        "archive",
        IconColor::Purple,
    ),
    (
        &["security", "telemetry", "shield", "privacy", "firewall"],
        "shield-check",
        IconColor::Teal,
    ),
    (
        &["fix", "repair", "patch", "setup", "config", "init"],
        "wrench",
        IconColor::Neutral,
    ),
];

const FOLDER_RULES: &[(&[&str], &str, IconColor)] = &[
    (
        &["game", "games", "mod", "mods"],
        "gamepad-2",
        IconColor::Amber,
    ),
    (&["app", "apps", "desktop"], "app-window", IconColor::Blue),
    (
        &["system", "windows", "os", "reg", "registry"],
        "shield-check",
        IconColor::Teal,
    ),
    (&["portable", "build", "builds"], "package", IconColor::Blue),
    (
        &["release", "releases", "deploy", "publish"],
        "rocket",
        IconColor::Rose,
    ),
    (
        &["daily", "maint", "maintenance", "clean"],
        "sparkles",
        IconColor::Purple,
    ),
    (
        &["backup", "backups", "archive", "archives"],
        "archive",
        IconColor::Purple,
    ),
    (
        &["media", "video", "audio", "image", "images", "photo"],
        "film",
        IconColor::Purple,
    ),
    (&["web", "site", "sites"], "globe", IconColor::Blue),
    (
        &["doc", "docs", "note", "notes", "wiki"],
        "book-open",
        IconColor::Teal,
    ),
    (
        &["tool", "tools", "util", "utils", "scripts", "script"],
        "wrench",
        IconColor::Neutral,
    ),
];

fn file_stem_of(path: &str) -> &str {
    let file_name = path.rsplit('/').next().unwrap_or(path);
    file_name
        .rsplit_once('.')
        .map_or(file_name, |(stem, _)| stem)
}

/// Picks a smart colored Lucide icon for an entry's action name, file stem, or command text.
pub fn smart_action_icon(
    provider: ProviderId,
    name: &str,
    path: &str,
    command_text: Option<&str>,
) -> Option<ResolvedIcon> {
    let mut tokens = name_tokens(name);
    if let Some(found) = first_matching(&tokens, ACTION_RULES) {
        return Some(found);
    }
    let stem = file_stem_of(path);
    if !stem.is_empty() {
        tokens = name_tokens(stem);
        if let Some(found) = first_matching(&tokens, ACTION_RULES) {
            return Some(found);
        }
    }
    if let Some(command) = command_text {
        tokens = name_tokens(command);
        if let Some(found) = first_matching(&tokens, ACTION_RULES) {
            return Some(found);
        }
    }
    if provider == ProviderId::Registry {
        return Some(smart("shield-check", IconColor::Teal, "registry"));
    }
    None
}

/// Picks a smart colored Lucide icon for a folder, project, or virtual folder name.
pub fn smart_folder_icon(name: &str) -> Option<ResolvedIcon> {
    let tokens = name_tokens(name);
    first_matching(&tokens, FOLDER_RULES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_common_script_actions() {
        let icon = smart_action_icon(
            ProviderId::Batch,
            "Build Portable",
            "Apps/Shirei/Build-Portable.cmd",
            None,
        )
        .unwrap();
        assert_eq!(
            icon.spec,
            IconSpec::Lucide {
                name: "package".into()
            }
        );
        assert_eq!(icon.color, Some(IconColor::Blue));

        let dev =
            smart_action_icon(ProviderId::Npm, "dev", "Apps/Shirei/package.json", None).unwrap();
        assert_eq!(
            dev.spec,
            IconSpec::Lucide {
                name: "flame".into()
            }
        );
        assert_eq!(dev.color, Some(IconColor::Amber));

        let rel = smart_action_icon(
            ProviderId::PowerShell,
            "Release",
            "Apps/Koto/release.ps1",
            None,
        )
        .unwrap();
        assert_eq!(
            rel.spec,
            IconSpec::Lucide {
                name: "rocket".into()
            }
        );
        assert_eq!(rel.color, Some(IconColor::Rose));

        let reg = smart_action_icon(ProviderId::Registry, "Dark Theme", "System/Theme.reg", None)
            .unwrap();
        assert_eq!(
            reg.spec,
            IconSpec::Lucide {
                name: "shield-check".into()
            }
        );

        assert_eq!(
            smart_action_icon(ProviderId::Batch, "Foobar", "Tools/foobar.cmd", None),
            None
        );
    }

    #[test]
    fn matches_folder_and_virtual_folder_names() {
        assert_eq!(
            smart_folder_icon("Game Mods").map(|i| i.spec),
            Some(IconSpec::Lucide {
                name: "gamepad-2".into()
            })
        );
        assert_eq!(
            smart_folder_icon("Portable Builds").map(|i| i.spec),
            Some(IconSpec::Lucide {
                name: "package".into()
            })
        );
        assert_eq!(
            smart_folder_icon("Daily Maintenance").map(|i| i.spec),
            Some(IconSpec::Lucide {
                name: "sparkles".into()
            })
        );
        assert_eq!(smart_folder_icon("MiscXYZ"), None);
    }
}
