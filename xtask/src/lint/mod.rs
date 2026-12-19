mod architecture;
mod editorconfig_checker;
mod git_diff;
mod step;
mod zizmor;

use std::fs;
use std::io::ErrorKind;
use std::process::ExitCode;

use step::Step;

const STEPS: &[Step] = &[
    git_diff::STEP,
    editorconfig_checker::STEP,
    zizmor::STEP,
    architecture::STEP,
];

pub(super) fn run() -> ExitCode {
    if fs::symlink_metadata(".git").is_err_and(|e| e.kind() == ErrorKind::NotFound) {
        eprintln!("error: current folder is not a repository root (no `.git` found)");
        return ExitCode::FAILURE;
    }
    if !check_tools() {
        return ExitCode::FAILURE;
    }
    let mut exit_code = 0;
    for step in STEPS {
        let step_exit_code = run_step(step);
        if step_exit_code != 0 {
            exit_code = step_exit_code;
        }
    }
    ExitCode::from(exit_code)
}

fn check_tools() -> bool {
    let missing_tools: Vec<_> = STEPS
        .iter()
        .filter_map(|step| step.tool)
        .filter(|tool| !which::which(tool).is_ok_and(|path| path.is_file()))
        .collect();
    for tool in &missing_tools {
        eprintln!("error: {tool} is not installed");
    }
    missing_tools.is_empty()
}

fn run_step(step: &Step) -> u8 {
    let outcome = (step.run)();
    if !outcome.logs.is_empty() {
        print_logs(step.name, &outcome.logs);
    }
    let mark = if outcome.exit_code == 0 { '✓' } else { '✗' };
    println!("{mark} {}", step.name);
    outcome.exit_code
}

fn print_logs(step_name: &str, logs: &str) {
    println!("── {step_name}");
    for line in logs.lines() {
        let indent = if line.is_empty() { "" } else { "    " };
        println!("{indent}{line}");
    }
}
