use std::ffi::OsStr;
use std::fmt::Write;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Command, ExitStatus};

pub(super) struct Step {
    pub(super) name: &'static str,
    pub(super) tool: Option<&'static str>,
    pub(super) run: fn() -> Outcome,
}

pub(super) struct Outcome {
    pub(super) logs: String,
    pub(super) exit_code: u8,
}

pub(super) fn run<'a>(tool: &str, args: impl IntoIterator<Item = &'a OsStr>) -> Outcome {
    run_after(tool, args, Vec::new())
}

/// `logs` are the step logs written before running `tool`.
pub(super) fn run_after<'a>(
    tool: &str,
    args: impl IntoIterator<Item = &'a OsStr>,
    mut logs: Vec<u8>,
) -> Outcome {
    let mut command = command(tool);
    command.args(args);
    let result = run_with_logs(command, &mut logs);
    outcome(tool, &logs, result)
}

/// Unlike `Command::new`, also finds `PATHEXT` programs (e.g. `*.cmd`) on Windows.
/// On Windows, `which` accepts any symlink, even to a folder or a missing target.
pub(super) fn resolve(tool: &str) -> Option<PathBuf> {
    which::which_all(tool).ok()?.find(|path| path.is_file())
}

pub(super) fn command(tool: &str) -> Command {
    Command::new(resolve(tool).unwrap_or_else(|| tool.into()))
}

pub(super) fn outcome(tool: &str, logs: &[u8], result: io::Result<ExitStatus>) -> Outcome {
    let result = result.map_err(|e| e.to_string()).and_then(|status| {
        status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .ok_or_else(|| status.to_string())
    });
    let mut logs = String::from_utf8_lossy(logs)
        .trim_end_matches(['\n', '\r'])
        .to_owned();
    let exit_code = result.unwrap_or_else(|error| {
        if !logs.is_empty() {
            logs.push('\n');
        }
        let _ = write!(logs, "error: {tool}: {error}");
        1
    });
    Outcome { logs, exit_code }
}

/// stdout and stderr share one pipe to keep their write order in the logs.
fn run_with_logs(mut command: Command, logs: &mut Vec<u8>) -> io::Result<ExitStatus> {
    let (mut reader, writer) = io::pipe()?;
    command.stdout(writer.try_clone()?).stderr(writer);
    let mut child = command.spawn()?;
    // `command` holds pipe writers: reading would not end when the child exits.
    drop(command);
    let read = reader.read_to_end(logs);
    // Closed before waiting, so that a child still writing after a read error cannot block.
    drop(reader);
    let status = child.wait()?;
    read?;
    Ok(status)
}
