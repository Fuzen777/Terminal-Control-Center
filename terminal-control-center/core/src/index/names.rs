//! Where an entry sits: its project, and the folders between the project and its file, as the list shows them
//! (`Game Mods › Enshrouded › My Mods › Grimoire › Build`).

use crate::roots::ALL_PROJECT_DEPTH;

/// From a path relative to its root (forward slashes), the project (its first `project_depth` folders, fewer when the
/// file is shallower) and the folders between the project and the file. Left out of those: a last folder named
/// `Scripts`, and a folder that only repeats the project's name (`Kotodama/kotodama`), compared lower-cased with
/// spaces as hyphens. At `ALL_PROJECT_DEPTH`, every folder is the project's (`every_folder`).
pub fn place(path: &str, project_depth: u8) -> (Vec<String>, Vec<String>) {
    let mut folders: Vec<&str> = path.split('/').collect();
    folders.pop();
    if project_depth >= ALL_PROJECT_DEPTH {
        return (every_folder(&folders), Vec::new());
    }
    let project_length = folders.len().min(usize::from(project_depth));
    let (project, between) = folders.split_at(project_length);
    let mut between: Vec<&str> = between.to_vec();
    if between
        .last()
        .is_some_and(|folder| folder.eq_ignore_ascii_case("scripts"))
    {
        between.pop();
    }
    if let Some(project_name) = project.last().map(|name| comparable(name)) {
        between.retain(|folder| comparable(folder) != project_name);
    }
    let owned = |folders: &[&str]| folders.iter().map(|&folder| folder.to_owned()).collect();
    (owned(project), owned(&between))
}

/// Project Depth All: every folder is a level of the project, leaving out one that repeats the folder above it
/// (`Terminal Control Center/terminal-control-center`) and a last `Scripts` folder, as the subfolders do.
fn every_folder(folders: &[&str]) -> Vec<String> {
    let mut project: Vec<&str> = Vec::new();
    for &folder in folders {
        if !project
            .last()
            .is_some_and(|&above| comparable(above) == comparable(folder))
        {
            project.push(folder);
        }
    }
    if project
        .last()
        .is_some_and(|folder| folder.eq_ignore_ascii_case("scripts"))
    {
        project.pop();
    }
    project.into_iter().map(str::to_owned).collect()
}

fn comparable(folder: &str) -> String {
    folder.to_lowercase().replace(' ', "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(path: &str, depth: u8) -> (Vec<String>, Vec<String>) {
        place(path, depth)
    }

    #[test]
    fn leaves_out_a_scripts_folder_and_one_that_repeats_the_project() {
        assert_eq!(
            shown("Apps/Kotodama/kotodama/scripts/release.ps1", 2),
            (vec!["Apps".into(), "Kotodama".into()], vec![])
        );
        assert_eq!(
            shown(
                "Apps/Terminal Control Center/terminal-control-center/package.json",
                2
            ),
            (
                vec!["Apps".into(), "Terminal Control Center".into()],
                vec![]
            )
        );
    }

    #[test]
    fn keeps_the_folders_between_the_project_and_the_file() {
        assert_eq!(
            shown("Game Mods/Enshrouded/My Mods/Grimoire/Scripts/Build.ps1", 2),
            (
                vec!["Game Mods".into(), "Enshrouded".into()],
                vec!["My Mods".into(), "Grimoire".into()]
            )
        );
    }

    #[test]
    fn all_makes_every_folder_a_level_of_the_project() {
        assert_eq!(
            shown(
                "Game Mods/Enshrouded/My Mods/Grimoire/Scripts/Build.ps1",
                ALL_PROJECT_DEPTH
            ),
            (
                vec![
                    "Game Mods".into(),
                    "Enshrouded".into(),
                    "My Mods".into(),
                    "Grimoire".into()
                ],
                vec![]
            )
        );
        assert_eq!(
            shown(
                "Apps/Terminal Control Center/terminal-control-center/core/build.rs",
                ALL_PROJECT_DEPTH
            )
            .0,
            vec!["Apps", "Terminal Control Center", "core"]
        );
        assert_eq!(shown("Check.cmd", ALL_PROJECT_DEPTH), (vec![], vec![]));
    }

    #[test]
    fn only_a_last_scripts_folder_is_left_out() {
        assert_eq!(
            shown("Apps/A/Scripts/tools/x.ps1", 2).1,
            vec!["Scripts".to_owned(), "tools".to_owned()]
        );
    }

    #[test]
    fn a_shallow_file_has_a_shorter_project() {
        assert_eq!(shown("Apps/Check.cmd", 2), (vec!["Apps".into()], vec![]));
        assert_eq!(shown("Check.cmd", 2), (vec![], vec![]));
        assert_eq!(
            shown("Apps/A/Check.cmd", 0),
            (vec![], vec!["Apps".into(), "A".into()])
        );
    }
}
