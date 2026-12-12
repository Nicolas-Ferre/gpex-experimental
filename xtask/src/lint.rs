mod editorconfig_checker;
mod git_diff;
mod step;
mod zizmor;

use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::ExitCode;

use step::Step;

const TOOLS: &[&str] = &["editorconfig-checker", "zizmor"];

pub(super) fn run() -> ExitCode {
    if !check_tools() {
        return ExitCode::FAILURE;
    }
    let steps = match steps() {
        Ok(steps) => steps,
        Err(exit_code) => return exit_code,
    };
    let mut exit_code = 0;
    for step in steps {
        let step_exit_code = run_step(step);
        if step_exit_code != 0 {
            exit_code = step_exit_code;
        }
    }
    ExitCode::from(exit_code)
}

fn check_tools() -> bool {
    let missing_tools: Vec<_> = TOOLS.iter().filter(|tool| !is_installed(tool)).collect();
    for tool in &missing_tools {
        eprintln!("error: {tool} is not installed");
    }
    missing_tools.is_empty()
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

fn steps() -> Result<[Step; 3], ExitCode> {
    Ok([
        git_diff::step()?,
        editorconfig_checker::step(),
        zizmor::step(),
    ])
}

fn run_step(step: Step) -> u8 {
    let outcome = step::run(step.command);
    if !outcome.logs.is_empty() {
        println!("── {}", step.name);
        for line in outcome.logs.split('\n') {
            if line.is_empty() {
                println!();
            } else {
                println!("    {line}");
            }
        }
    }
    let mark = if outcome.exit_code == 0 { '✓' } else { '✗' };
    println!("{mark} {}", step.name);
    outcome.exit_code
}
