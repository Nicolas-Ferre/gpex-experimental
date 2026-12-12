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

const TOOLS: &[&str] = &[editorconfig_checker::TOOL, zizmor::TOOL];
const STEPS: &[Step] = &[
    Step {
        name: "git-diff",
        run: git_diff::run,
    },
    Step {
        name: "editorconfig-checker",
        run: editorconfig_checker::run,
    },
    Step {
        name: "zizmor",
        run: zizmor::run,
    },
];

pub(super) fn run() -> ExitCode {
    if !check_tools() {
        return ExitCode::FAILURE;
    }
    let mut exit_code = 0;
    for step in STEPS {
        let step_exit_code = match run_step(step) {
            Ok(step_exit_code) => step_exit_code,
            Err(exit_code) => return exit_code,
        };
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

fn run_step(step: &Step) -> Result<u8, ExitCode> {
    let outcome = (step.run)()?;
    if !outcome.logs.is_empty() {
        print_logs(step.name, &outcome.logs);
    }
    let mark = if outcome.exit_code == 0 { '✓' } else { '✗' };
    println!("{mark} {}", step.name);
    Ok(outcome.exit_code)
}

fn print_logs(step_name: &str, logs: &str) {
    println!("── {step_name}");
    for line in logs.lines() {
        let indent = if line.is_empty() { "" } else { "    " };
        println!("{indent}{line}");
    }
}
