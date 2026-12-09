use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(bin_name = "cargo xtask", about = "GPEx development tasks")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the linters
    Lint,
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Lint => {
            eprintln!("error: not implemented");
            ExitCode::FAILURE
        }
    }
}
