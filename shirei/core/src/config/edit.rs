//! Changes to a `.shirei.toml` as a `toml_edit` document, so that everything else in the file stays as written: its
//! comments, its order and its layout. Each change touches only its own key; a key set back to its default goes, and so
//! does a table it leaves empty.

use serde::Deserialize;
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, Value, value};
use ts_rs::TS;

use super::model::{ArgumentPreset, RunMode};
use crate::icons::IconColor;

/// A config file as a document the changes below work on.
pub use toml_edit::DocumentMut as Document;

/// One of an entry's settings, as the details panel changes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
#[ts(export)]
pub enum EntrySetting {
    Name(Option<String>),
    Description(Option<String>),
    Favorite(bool),
    Hidden(bool),
    Folder(Option<String>),
    Mode(RunMode),
    Interpreter(Option<String>),
    Confirm(bool),
    Ongoing(bool),
}

/// A custom command as New Command… and Edit Command… fill it in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CommandDraft {
    pub name: String,
    pub run: String,
    /// Relative to the root, or absolute; empty is the root.
    pub folder: String,
    pub description: String,
}

/// Why a change couldn't be made to the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    /// Another entry or command already has the name.
    NameTaken(String),
    /// The entry or command isn't in the file.
    Missing(String),
    EmptyName,
    EmptyCommand,
}

/// Where an entry's settings are: `entries` for a file's entry, `commands` for a custom command, `folders` for a
/// folder/project icon override.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Entries,
    Commands,
    Folders,
}

impl Section {
    fn key(self) -> &'static str {
        match self {
            Section::Entries => "entries",
            Section::Commands => "commands",
            Section::Folders => "folders",
        }
    }
}

/// The table at `key` in `parent`, made one when it isn't. Under an inline table it is inline too; `implicit` leaves out
/// a header that would hold nothing but other tables (`[entries]`).
fn subtable<'a>(parent: &'a mut Item, key: &str, implicit: bool) -> &'a mut Item {
    let inline = parent.is_inline_table();
    let table = parent.as_table_like_mut().expect("callers pass tables");
    if !table.get(key).is_some_and(Item::is_table_like) {
        let made = if inline {
            Item::Value(Value::InlineTable(InlineTable::new()))
        } else {
            let mut made = Table::new();
            made.set_implicit(implicit);
            Item::Table(made)
        };
        table.insert(key, made);
    }
    table.get_mut(key).expect("inserted above")
}

/// The settings table of `name` in `section`, made when missing.
fn settings_table<'a>(document: &'a mut DocumentMut, section: Section, name: &str) -> &'a mut Item {
    let parent = subtable(document.as_item_mut(), section.key(), true);
    subtable(parent, name, false)
}

fn set_or_remove(table: &mut Item, key: &str, new: Option<Value>) {
    let table = table.as_table_like_mut().expect("a settings table");
    match new {
        Some(new) => {
            // Keeps the comment after the old value, and its spacing.
            if let Some(Item::Value(old)) = table.get_mut(key) {
                let decor = old.decor().clone();
                *old = new;
                *old.decor_mut() = decor;
            } else {
                table.insert(key, Item::Value(new));
            }
        }
        None => {
            table.remove(key);
        }
    }
}

fn text_value(text: Option<String>) -> Option<Value> {
    text.map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
        .map(Value::from)
}

/// Removes the settings of `name` when empty, then `section` when empty.
fn prune(document: &mut DocumentMut, section: Section, name: &str) {
    let Some(parent) = document
        .get_mut(section.key())
        .and_then(Item::as_table_like_mut)
    else {
        return;
    };
    if parent
        .get(name)
        .and_then(Item::as_table_like)
        .is_some_and(|table| table.is_empty())
    {
        parent.remove(name);
    }
    if parent.is_empty() {
        document.remove(section.key());
    }
}

/// What an entry's settings are when its config doesn't say: a setting equal to one of these is removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Defaults {
    /// Confirm Before Running (`Entry::confirm_by_default`).
    pub confirm: bool,
    /// Ongoing Script (`Entry::ongoing_by_default`).
    pub ongoing: bool,
    /// Run Mode, its type's (`Entry::mode_by_default`).
    pub mode: RunMode,
}

/// Sets one setting of `name`, removing it when it equals its default.
pub fn set_entry_setting(
    document: &mut DocumentMut,
    section: Section,
    name: &str,
    setting: EntrySetting,
    defaults: Defaults,
) {
    let table = settings_table(document, section, name);
    let flag = |on: bool| on.then(|| Value::from(true));
    match setting {
        EntrySetting::Name(text) => set_or_remove(table, "name", text_value(text)),
        EntrySetting::Description(text) => set_or_remove(table, "description", text_value(text)),
        EntrySetting::Favorite(on) => set_or_remove(table, "favorite", flag(on)),
        EntrySetting::Hidden(on) => set_or_remove(table, "hidden", flag(on)),
        EntrySetting::Folder(text) => set_or_remove(table, "folder", text_value(text)),
        EntrySetting::Interpreter(text) => set_or_remove(table, "interpreter", text_value(text)),
        EntrySetting::Mode(mode) => {
            let written = match mode {
                RunMode::Terminal => "terminal",
                RunMode::Detached => "detached",
                RunMode::Elevated => "elevated",
            };
            set_or_remove(
                table,
                "mode",
                (mode != defaults.mode).then(|| Value::from(written)),
            );
        }
        EntrySetting::Confirm(on) => set_or_remove(
            table,
            "confirm",
            (on != defaults.confirm).then(|| Value::from(on)),
        ),
        EntrySetting::Ongoing(on) => set_or_remove(
            table,
            "ongoing",
            (on != defaults.ongoing).then(|| Value::from(on)),
        ),
    }
    prune(document, section, name);
}

fn presets_array(table: &mut Item) -> Option<&mut Array> {
    table
        .as_table_like_mut()?
        .get_mut("presets")?
        .as_array_mut()
}

/// Sets or clears an entry, command, or folder's custom icon and optional badge color, pruning empty tables.
pub fn set_icon(
    document: &mut DocumentMut,
    section: Section,
    name: &str,
    icon: Option<&str>,
    color: Option<IconColor>,
) {
    let table = settings_table(document, section, name);
    let icon_value = icon.and_then(|raw| text_value(Some(raw.to_owned())));
    let color_value = icon_value
        .is_some()
        .then_some(color)
        .flatten()
        .map(|c| Value::from(c.as_str()));
    set_or_remove(table, "icon", icon_value);
    set_or_remove(table, "iconColor", color_value);
    prune(document, section, name);
}

/// Adds `preset` to the entry's presets, or replaces the one with its name.
pub fn save_preset(document: &mut DocumentMut, name: &str, preset: &ArgumentPreset) {
    let table = settings_table(document, Section::Entries, name);
    let mut written = InlineTable::new();
    written.insert("name", Value::from(preset.name.trim()));
    written.insert("args", Value::from(preset.args.as_str()));
    if presets_array(table).is_none() {
        set_or_remove(table, "presets", Some(Value::Array(Array::new())));
    }
    let presets = presets_array(table).expect("made above");
    let existing = presets
        .iter()
        .position(|item| preset_name(item) == Some(preset.name.trim()));
    match existing {
        Some(position) => {
            presets.replace(position, written);
        }
        None => presets.push(written),
    }
}

fn preset_name(item: &Value) -> Option<&str> {
    item.as_inline_table()?.get("name")?.as_str()
}

pub fn remove_preset(document: &mut DocumentMut, name: &str, preset: &str) {
    let table = settings_table(document, Section::Entries, name);
    if let Some(presets) = presets_array(table) {
        presets.retain(|item| preset_name(item) != Some(preset));
        if presets.is_empty() {
            set_or_remove(table, "presets", None);
        }
    }
    prune(document, Section::Entries, name);
}

/// Writes a custom command; `original` is its name before an edit, none for a new one.
pub fn save_command(
    document: &mut DocumentMut,
    original: Option<&str>,
    draft: &CommandDraft,
) -> Result<(), EditError> {
    let name = draft.name.trim();
    if name.is_empty() {
        return Err(EditError::EmptyName);
    }
    if draft.run.trim().is_empty() {
        return Err(EditError::EmptyCommand);
    }
    if original != Some(name) {
        let taken = document
            .get("commands")
            .and_then(Item::as_table_like)
            .is_some_and(|commands| commands.contains_key(name));
        if taken {
            return Err(EditError::NameTaken(name.to_owned()));
        }
    }
    if let Some(original) = original.filter(|original| *original != name) {
        rename(document, Section::Commands, original, name)?;
    }
    let table = settings_table(document, Section::Commands, name);
    set_or_remove(table, "run", Some(Value::from(draft.run.trim())));
    set_or_remove(table, "folder", text_value(Some(draft.folder.clone())));
    set_or_remove(
        table,
        "description",
        text_value(Some(draft.description.clone())),
    );
    Ok(())
}

/// Removes an entry's settings, or a custom command.
pub fn remove(document: &mut DocumentMut, section: Section, name: &str) {
    if let Some(parent) = document
        .get_mut(section.key())
        .and_then(Item::as_table_like_mut)
    {
        parent.remove(name);
    }
    prune(document, section, name);
}

/// Moves the settings of `from` to `to`, keeping where they are in the file.
pub fn rename(
    document: &mut DocumentMut,
    section: Section,
    from: &str,
    to: &str,
) -> Result<(), EditError> {
    let parent = document
        .get_mut(section.key())
        .and_then(Item::as_table_like_mut)
        .ok_or_else(|| EditError::Missing(from.to_owned()))?;
    if parent.contains_key(to) {
        return Err(EditError::NameTaken(to.to_owned()));
    }
    let settings = parent
        .remove(from)
        .ok_or_else(|| EditError::Missing(from.to_owned()))?;
    parent.insert(to, settings);
    Ok(())
}

/// Replaces the root's ignore globs; none removes the key.
pub fn set_ignore(document: &mut DocumentMut, globs: &[String]) {
    let globs: Vec<&str> = globs
        .iter()
        .map(|glob| glob.trim())
        .filter(|glob| !glob.is_empty())
        .collect();
    if globs.is_empty() {
        document.remove("ignore");
    } else {
        let array: Array = globs.into_iter().collect();
        match document.get_mut("ignore") {
            Some(Item::Value(old)) => {
                let decor = old.decor().clone();
                *old = Value::Array(array);
                *old.decor_mut() = decor;
            }
            _ => {
                document.insert("ignore", value(array));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(text: &str, change: impl FnOnce(&mut DocumentMut)) -> String {
        let mut document: DocumentMut = text.parse().unwrap();
        change(&mut document);
        document.to_string()
    }

    const CHECK: &str = "Apps/Tsundoku/Scripts/Check.cmd";

    #[test]
    fn a_new_setting_adds_its_entry_alone() {
        let before = "# Mine.\nignore = [\"Old/**\"]\n";
        let after = edit(before, |document| {
            set_entry_setting(
                document,
                Section::Entries,
                CHECK,
                EntrySetting::Favorite(true),
                Defaults {
                    confirm: false,
                    ..Defaults::default()
                },
            )
        });
        assert_eq!(
            after,
            "# Mine.\nignore = [\"Old/**\"]\n\n[entries.\"Apps/Tsundoku/Scripts/Check.cmd\"]\nfavorite = true\n"
        );
    }

    #[test]
    fn keeps_comments_and_order() {
        let before = "\
# The workspace's scripts.
[entries.\"B.cmd\"]
name = \"Bee\" # renamed
hidden = true

# Releases.
[entries.\"A.cmd\"]
confirm = true
";
        let after = edit(before, |document| {
            set_entry_setting(
                document,
                Section::Entries,
                "B.cmd",
                EntrySetting::Name(Some("Bea".into())),
                Defaults {
                    confirm: false,
                    ..Defaults::default()
                },
            );
            set_entry_setting(
                document,
                Section::Entries,
                "A.cmd",
                EntrySetting::Favorite(true),
                Defaults {
                    confirm: false,
                    ..Defaults::default()
                },
            );
        });
        assert_eq!(
            after,
            "\
# The workspace's scripts.
[entries.\"B.cmd\"]
name = \"Bea\" # renamed
hidden = true

# Releases.
[entries.\"A.cmd\"]
confirm = true
favorite = true
"
        );
    }

    #[test]
    fn a_default_removes_its_key_then_its_empty_table() {
        let before = "ignore = []\n\n[entries.\"A.cmd\"]\nfavorite = true\nhidden = true\n";
        let after = edit(before, |document| {
            set_entry_setting(
                document,
                Section::Entries,
                "A.cmd",
                EntrySetting::Favorite(false),
                Defaults {
                    confirm: false,
                    ..Defaults::default()
                },
            )
        });
        assert_eq!(after, "ignore = []\n\n[entries.\"A.cmd\"]\nhidden = true\n");
        let after = edit(&after, |document| {
            set_entry_setting(
                document,
                Section::Entries,
                "A.cmd",
                EntrySetting::Hidden(false),
                Defaults {
                    confirm: false,
                    ..Defaults::default()
                },
            )
        });
        assert_eq!(after, "ignore = []\n");
    }

    #[test]
    fn confirm_is_written_only_against_its_default() {
        let after = edit("", |document| {
            set_entry_setting(
                document,
                Section::Entries,
                "Deploy.cmd",
                EntrySetting::Confirm(true),
                Defaults {
                    confirm: true,
                    ..Defaults::default()
                },
            )
        });
        assert_eq!(after, "");
        let after = edit("", |document| {
            set_entry_setting(
                document,
                Section::Entries,
                "Deploy.cmd",
                EntrySetting::Confirm(false),
                Defaults {
                    confirm: true,
                    ..Defaults::default()
                },
            )
        });
        assert_eq!(after, "[entries.\"Deploy.cmd\"]\nconfirm = false\n");
    }

    #[test]
    fn ongoing_is_written_only_against_its_default() {
        let after = edit("", |document| {
            set_entry_setting(
                document,
                Section::Entries,
                "dev.cmd",
                EntrySetting::Ongoing(true),
                Defaults {
                    ongoing: true,
                    ..Defaults::default()
                },
            )
        });
        assert_eq!(after, "");
        let after = edit("", |document| {
            set_entry_setting(
                document,
                Section::Entries,
                "dev.cmd",
                EntrySetting::Ongoing(false),
                Defaults {
                    ongoing: true,
                    ..Defaults::default()
                },
            )
        });
        assert_eq!(after, "[entries.\"dev.cmd\"]\nongoing = false\n");
    }

    #[test]
    fn mode_is_written_only_against_its_types_default() {
        let detached_by_default = Defaults {
            mode: RunMode::Detached,
            ..Defaults::default()
        };
        let set_mode = |text: &str, mode: RunMode, defaults: Defaults| {
            edit(text, |document| {
                set_entry_setting(
                    document,
                    Section::Entries,
                    "tray.vbs",
                    EntrySetting::Mode(mode),
                    defaults,
                )
            })
        };
        let terminal = set_mode("", RunMode::Terminal, detached_by_default);
        assert_eq!(terminal, "[entries.\"tray.vbs\"]\nmode = \"terminal\"\n");
        assert_eq!(
            set_mode(&terminal, RunMode::Detached, detached_by_default),
            ""
        );
        assert_eq!(
            set_mode("", RunMode::Detached, Defaults::default()),
            "[entries.\"tray.vbs\"]\nmode = \"detached\"\n"
        );
        assert_eq!(set_mode("", RunMode::Terminal, Defaults::default()), "");
    }

    #[test]
    fn presets_are_added_replaced_and_removed() {
        let preset = |name: &str, args: &str| ArgumentPreset {
            name: name.into(),
            args: args.into(),
        };
        let after = edit("", |document| {
            save_preset(document, "R.ps1", &preset("Dry Run", "-DryRun"));
            save_preset(document, "R.ps1", &preset("Tag", "-Tag x"));
            save_preset(document, "R.ps1", &preset("Dry Run", "-WhatIf"));
        });
        assert_eq!(
            after,
            "[entries.\"R.ps1\"]\npresets = [{ name = \"Dry Run\", args = \"-WhatIf\" }, { name = \"Tag\", args = \"-Tag x\" }]\n"
        );
        let after = edit(&after, |document| {
            remove_preset(document, "R.ps1", "Dry Run");
            remove_preset(document, "R.ps1", "Tag");
        });
        assert_eq!(after, "");
    }

    #[test]
    fn commands_are_saved_renamed_and_removed() {
        let draft = |name: &str| CommandDraft {
            name: name.into(),
            run: "git pull".into(),
            folder: ".".into(),
            description: String::new(),
        };
        let after = edit("", |document| {
            save_command(document, None, &draft("Pull")).unwrap()
        });
        assert_eq!(
            after,
            "[commands.Pull]\nrun = \"git pull\"\nfolder = \".\"\n"
        );
        let after = edit(&after, |document| {
            set_entry_setting(
                document,
                Section::Commands,
                "Pull",
                EntrySetting::Favorite(true),
                Defaults {
                    confirm: false,
                    ..Defaults::default()
                },
            );
            save_command(document, Some("Pull"), &draft("Pull Workspace")).unwrap();
        });
        assert_eq!(
            after,
            "[commands.\"Pull Workspace\"]\nrun = \"git pull\"\nfolder = \".\"\nfavorite = true\n"
        );
        let mut document: DocumentMut = after.parse().unwrap();
        assert_eq!(
            save_command(&mut document, None, &draft("Pull Workspace")),
            Err(EditError::NameTaken("Pull Workspace".into()))
        );
        remove(&mut document, Section::Commands, "Pull Workspace");
        assert_eq!(document.to_string(), "");
    }

    #[test]
    fn relinking_keeps_the_settings_in_place() {
        let before =
            "[entries.\"Old.cmd\"]\nfavorite = true\n\n[entries.\"B.cmd\"]\nhidden = true\n";
        let after = edit(before, |document| {
            rename(document, Section::Entries, "Old.cmd", "New.cmd").unwrap()
        });
        assert_eq!(
            after,
            "[entries.\"New.cmd\"]\nfavorite = true\n\n[entries.\"B.cmd\"]\nhidden = true\n"
        );
    }

    #[test]
    fn ignore_globs_are_replaced_and_removed() {
        let after = edit("# Top.\nx = 1\n", |document| {
            set_ignore(document, &[" a/** ".into(), String::new()])
        });
        assert_eq!(after, "# Top.\nx = 1\nignore = [\"a/**\"]\n");
        let after = edit(&after, |document| set_ignore(document, &[]));
        assert_eq!(after, "# Top.\nx = 1\n");
    }

    #[test]
    fn sets_and_prunes_icons_across_sections() {
        let after = edit("", |document| {
            set_icon(
                document,
                Section::Folders,
                "Apps/Shirei",
                Some("lucide:rocket"),
                Some(IconColor::Blue),
            )
        });
        assert_eq!(
            after,
            "[folders.\"Apps/Shirei\"]\nicon = \"lucide:rocket\"\niconColor = \"blue\"\n"
        );
        let cleared = edit(&after, |document| {
            set_icon(document, Section::Folders, "Apps/Shirei", None, None)
        });
        assert_eq!(cleared, "");
    }
}
