use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::unix;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::common;

/// Host `PATH` folders, without empty and relative entries.
pub fn host_folders() -> Vec<PathBuf> {
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|folder| folder.is_absolute())
        .collect()
}

pub fn join(folders: &[PathBuf]) -> Result<OsString, String> {
    env::join_paths(folders).map_err(|e| format!("PATH: {e}"))
}

pub fn contains_command(folder: &Path, name: &str) -> bool {
    fs::metadata(folder.join(name))
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

/// Replaces each folder containing one of `commands` by `<tmp>/path-<i>`, which holds symlinks to
/// its other executables.
pub fn without_commands(
    folders: &[PathBuf],
    commands: &[String],
    tmp: &Path,
) -> Result<OsString, String> {
    let mut filtered_folders = Vec::new();
    for (i, folder) in folders.iter().enumerate() {
        if commands.iter().any(|name| contains_command(folder, name)) {
            let filtered_folder = tmp.join(format!("path-{i}"));
            link_executables(folder, &filtered_folder, commands)?;
            filtered_folders.push(filtered_folder);
        } else {
            filtered_folders.push(folder.clone());
        }
    }
    join(&filtered_folders)
}

fn link_executables(folder: &Path, target: &Path, excluded: &[String]) -> Result<(), String> {
    fs::create_dir(target).map_err(common::path_error(target))?;
    for entry in fs::read_dir(folder).map_err(common::path_error(folder))? {
        let name = entry.map_err(common::path_error(folder))?.file_name();
        let Some(name) = name.to_str() else { continue };
        if contains_command(folder, name) && !excluded.iter().any(|excluded| excluded == name) {
            let link = target.join(name);
            unix::fs::symlink(folder.join(name), &link).map_err(common::path_error(&link))?;
        }
    }
    Ok(())
}
