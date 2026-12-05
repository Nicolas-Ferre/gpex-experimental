use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::{common, path_var};

pub const FILE_NAME: &str = "case.json";

/// Run configuration of a case, from its optional `case.json` file.
pub struct CaseConfig {
    path: PathBuf,
    file: ConfigFile,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ConfigFile {
    env: BTreeMap<String, String>,
    unavailable_commands: Vec<String>,
}

impl CaseConfig {
    pub fn load(case_folder: &Path, host_folders: &[PathBuf]) -> Result<Self, String> {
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

    pub fn unavailable_commands(&self) -> &[String] {
        &self.file.unavailable_commands
    }

    /// Adds the case environment variables to `command`.
    ///
    /// Variables already set on `command` by the harness are reserved.
    pub fn add_env(&self, command: &mut Command) -> Result<(), String> {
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
