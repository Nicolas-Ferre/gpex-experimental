use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::{common, path_var};

pub(crate) const FILE_NAME: &str = "case.json";

pub(crate) struct CaseConfig {
    path: PathBuf,
    file: ConfigFile,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ConfigFile {
    env: BTreeMap<String, String>,
    /// Skips creating the `origin/main` ref on the base commit.
    no_origin_main: bool,
    unavailable_commands: Vec<String>,
}

impl CaseConfig {
    pub(crate) fn load(case_folder: &Path, host_folders: &[PathBuf]) -> Result<Self, String> {
        let path = case_folder.join(FILE_NAME);
        let file = match fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).map_err(common::path_error(&path))?,
            Err(e) if e.kind() == ErrorKind::NotFound => ConfigFile::default(),
            Err(e) => return Err(common::path_error(&path)(e)),
        };
        file.check(host_folders)
            .map_err(common::path_error(&path))?;
        Ok(Self { path, file })
    }

    pub(super) fn no_origin_main(&self) -> bool {
        self.file.no_origin_main
    }

    pub(crate) fn unavailable_commands(&self) -> &[String] {
        &self.file.unavailable_commands
    }

    /// Variables already set on `command` by the harness are reserved, so call it after setting them.
    pub(crate) fn add_env(&self, command: &mut Command) -> Result<(), String> {
        if let Some(name) = self
            .file
            .env
            .keys()
            .find(|name| command.get_envs().any(|(set, _)| set == name.as_str()))
        {
            return Err(common::path_error(&self.path)(format!(
                "reserved environment variable `{name}`"
            )));
        }
        command.envs(&self.file.env);
        Ok(())
    }
}

impl ConfigFile {
    fn check(&self, host_folders: &[PathBuf]) -> Result<(), String> {
        if let Some(name) = self
            .env
            .keys()
            .find(|name| name.is_empty() || name.contains(['=', '\0']))
        {
            return Err(format!("invalid environment variable name `{name}`"));
        }
        for name in &self.unavailable_commands {
            if matches!(name.as_str(), "" | "." | "..") || name.contains('/') {
                return Err(format!("invalid command name `{name}`"));
            }
            if !host_folders
                .iter()
                .any(|folder| path_var::contains_command(folder, name))
            {
                return Err(format!("command `{name}` to make unavailable not found"));
            }
        }
        Ok(())
    }
}
