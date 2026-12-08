use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

/// Traces cryptographic objects to the limits they meet, for migration to
/// post-quantum cryptography. Implements PQ-Trace v0.4. Reads only: it never
/// builds or runs the system it examines.
#[derive(Parser)]
#[command(name = "quantumschema", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Validate the record in an output directory.
    Check {
        /// Directory that holds record.json.
        dir: PathBuf,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check { dir } => match qs_cli::check_dir(&dir) {
            Ok(problems) if problems.is_empty() => {
                println!("valid");
                ExitCode::SUCCESS
            }
            Ok(problems) => {
                println!("invalid: {} problem(s)", problems.len());
                for problem in problems {
                    println!("  - {problem}");
                }
                ExitCode::from(1)
            }
            Err(message) => {
                eprintln!("error: {message}");
                ExitCode::from(2)
            }
        },
    }
}
