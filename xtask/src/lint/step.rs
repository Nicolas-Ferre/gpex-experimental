use std::ffi::OsStr;
use std::fmt::Write;
use std::io::{self, Read};
use std::process::{Command, ExitCode, ExitStatus};

pub(super) struct Step {
    pub(super) name: &'static str,
    /// `Err` stops the lint run, until `git-diff` reports diff base failures as step logs.
    pub(super) run: fn() -> Result<Outcome, ExitCode>,
}

pub(super) fn command<'a>(program: &str, args: impl IntoIterator<Item = &'a OsStr>) -> Command {
    let mut command = Command::new(program);
    command.args(args);
    command
}

pub(super) struct Outcome {
    pub(super) logs: String,
    pub(super) exit_code: u8,
}

pub(super) fn run(command: Command) -> Outcome {
    let tool = command.get_program().to_string_lossy().into_owned();
    let mut bytes = Vec::new();
    let result = run_with_logs(command, &mut bytes)
        .map_err(|e| e.to_string())
        .and_then(|status| {
            status
                .code()
                .and_then(|code| u8::try_from(code).ok())
                .ok_or_else(|| status.to_string())
        });
    let mut logs = String::from_utf8_lossy(&bytes)
        .trim_end_matches('\n')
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
