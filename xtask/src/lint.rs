mod step;

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::iter;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

const TOOLS: &[&str] = &["editorconfig-checker", "zizmor"];

pub(super) fn run() -> ExitCode {
    if !are_tools_installed() {
        return ExitCode::FAILURE;
    }
    let diff_base = match diff_base() {
        Ok(diff_base) => diff_base,
        Err(exit_code) => return exit_code,
    };
    let mut exit_code = 0;
    for step in steps(&diff_base) {
        let step_exit_code = run_step(step);
        if step_exit_code != 0 {
            exit_code = step_exit_code;
        }
    }
    ExitCode::from(exit_code)
}

fn are_tools_installed() -> bool {
    let missing_tools: Vec<_> = TOOLS.iter().filter(|tool| !is_installed(tool)).collect();
    for tool in &missing_tools {
        eprintln!("error: {tool} is not installed");
    }
    missing_tools.is_empty()
}

fn steps(diff_base: &OsStr) -> [Command; 3] {
    [
        command(
            "git",
            [OsStr::new("diff"), diff_base, OsStr::new("--check")],
        ),
        command("editorconfig-checker", []),
        command(
            "zizmor",
            ["--quiet", "--persona=auditor", "--strict-collection", "."].map(OsStr::new),
        ),
    ]
}

/// Prints the step logs and result, then returns its exit code.
fn run_step(step: Command) -> u8 {
    let command_line = command_line(&step);
    let outcome = step::run(step);
    if !outcome.logs.is_empty() {
        println!("-----\n{}\n-----", outcome.logs);
    }
    let mark = if outcome.exit_code == 0 { '✓' } else { '✗' };
    println!("{mark} {command_line}");
    outcome.exit_code
}

fn is_installed(tool: &str) -> bool {
    env::var_os("PATH").is_some_and(|path| {
        env::split_paths(&path).any(|folder| is_executable_file(&folder.join(tool)))
    })
}

fn is_executable_file(path: &Path) -> bool {
    fs::metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

fn diff_base() -> Result<OsString, ExitCode> {
    if let Some(base_ref) = env::var_os("BASE_REF").filter(|base_ref| !base_ref.is_empty()) {
        return Ok(base_ref);
    }
    let output = Command::new("git")
        .args(["merge-base", "HEAD", "origin/main"])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| {
            eprintln!("error: git: {e}");
            ExitCode::FAILURE
        })?;
    if !output.status.success() {
        let exit_code = output
            .status
            .code()
            .and_then(|code| u8::try_from(code).ok());
        return Err(exit_code.map_or(ExitCode::FAILURE, ExitCode::from));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim_end().into())
}

fn command<'a>(program: &str, args: impl IntoIterator<Item = &'a OsStr>) -> Command {
    let mut command = Command::new(program);
    command.args(args);
    command
}

fn command_line(command: &Command) -> String {
    iter::once(command.get_program())
        .chain(command.get_args())
        .map(OsStr::to_string_lossy)
        .collect::<Vec<_>>()
        .join(" ")
}
