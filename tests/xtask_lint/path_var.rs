use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{self as unix_fs, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::common;

pub(crate) fn absolute_host_folders() -> Vec<PathBuf> {
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|folder| folder.is_absolute())
        .collect()
}

pub(crate) fn join(folders: &[PathBuf]) -> Result<OsString, String> {
    env::join_paths(folders).map_err(|e| format!("PATH: {e}"))
}

pub(crate) fn contains_command(folder: &Path, name: impl AsRef<Path>) -> bool {
    fs::metadata(folder.join(name))
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

pub(crate) fn without_commands(
    folders: &[PathBuf],
    commands: &[String],
    tmp: &Path,
) -> Result<OsString, String> {
    let mut filtered_folders = Vec::new();
    for (i, folder) in folders.iter().enumerate() {
        let folder = if commands.iter().any(|name| contains_command(folder, name)) {
            let filtered_folder = tmp.join(format!("path-{i}"));
            link_executables(folder, &filtered_folder, commands)?;
            filtered_folder
        } else {
            folder.clone()
        };
        filtered_folders.push(folder);
    }
    join(&filtered_folders)
}

pub(super) fn with_non_executable_files(
    path_var: OsString,
    names: &[String],
    tmp: &Path,
) -> Result<OsString, String> {
    if names.is_empty() {
        return Ok(path_var);
    }
    let folder = tmp.join("non-executable");
    fs::create_dir(&folder).map_err(common::path_error(&folder))?;
    for name in names {
        let file = folder.join(name);
        fs::write(&file, "").map_err(common::path_error(&file))?;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644))
            .map_err(common::path_error(&file))?;
    }
    let mut folders = vec![folder];
    folders.extend(env::split_paths(&path_var));
    join(&folders)
}

fn link_executables(folder: &Path, target: &Path, excluded: &[String]) -> Result<(), String> {
    fs::create_dir(target).map_err(common::path_error(target))?;
    for entry in fs::read_dir(folder).map_err(common::path_error(folder))? {
        let name = entry.map_err(common::path_error(folder))?.file_name();
        if contains_command(folder, &name)
            && !excluded.iter().any(|command| name == command.as_str())
        {
            let link = target.join(&name);
            unix_fs::symlink(folder.join(&name), &link).map_err(common::path_error(&link))?;
        }
    }
    Ok(())
}
