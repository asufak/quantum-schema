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
    /// Examine a system and write record.json.
    Assess {
        /// Root of the system to examine. It is read, never built or run.
        path: PathBuf,
        /// Target algorithm, for example ML-DSA-44.
        #[arg(long)]
        target: String,
        /// Further targets to compute sizes for, comma-separated.
        #[arg(long, value_delimiter = ',')]
        also: Vec<String>,
        /// Where to write the output. Must be outside the system.
        #[arg(long, default_value = "quantumschema-out")]
        out: PathBuf,
        /// What to call the system in the record and the documents.
        /// Default: the package named in its root Cargo.toml, or else
        /// the name of its directory.
        #[arg(long)]
        name: Option<String>,
        /// Skip the self-test. The coverage statement then says that no
        /// miss rate was measured.
        #[arg(long)]
        no_selftest: bool,
    },
    /// Plant known cases in a copy of the system and report which of them
    /// are found. The system is only read; the copy is removed afterwards.
    Selftest {
        /// Root of the system to examine. It is read, never built or run.
        path: PathBuf,
        /// Target algorithm, for example ML-DSA-44.
        #[arg(long)]
        target: String,
    },
    /// Write the documents again from record.json and decisions.toml.
    Render {
        /// Directory that holds record.json and decisions.toml.
        dir: PathBuf,
    },
    /// Validate the record in an output directory.
    Check {
        /// Directory that holds record.json.
        dir: PathBuf,
    },
    /// Write the record in a format other tools read. An export holds
    /// less than the record, never more.
    Export {
        #[arg(value_enum)]
        format: qs_cli::ExportFormat,
        /// Directory that holds record.json.
        dir: PathBuf,
        /// File to write. Default: the format's own file in the directory.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Start an assessment that an assistant carries out step by step,
    /// and serve it over the Model Context Protocol on standard input
    /// and output. The engine's own pass runs first; the assistant then
    /// reads the system through this server and states facts, each
    /// checked against the code. Accepted calls are kept in journal.jsonl
    /// in the output directory; starting again there continues the work.
    Assist {
        /// Root of the system to examine. It is read, never built or run.
        path: PathBuf,
        /// Target algorithm, for example ML-DSA-44.
        #[arg(long)]
        target: String,
        /// Further targets to compute sizes for, comma-separated.
        #[arg(long, value_delimiter = ',')]
        also: Vec<String>,
        /// Where the journal, the record and the documents are written.
        /// Must be outside the system.
        #[arg(long, default_value = "quantumschema-out")]
        out: PathBuf,
        /// What to call the system in the record and the documents.
        #[arg(long)]
        name: Option<String>,
    },
    /// Make one call to an assessment and exit: for an agent that has a
    /// shell and no Model Context Protocol client. The assessment is the
    /// one whose journal is in the output directory, or a new one. Prints
    /// the answer as JSON; a refusal goes to standard error with exit
    /// code 1. `quantumschema call <path> --target T --out DIR tools`
    /// lists the tools.
    Call {
        /// Root of the system to examine. It is read, never built or run.
        path: PathBuf,
        #[arg(long)]
        target: String,
        #[arg(long, value_delimiter = ',')]
        also: Vec<String>,
        #[arg(long, default_value = "quantumschema-out")]
        out: PathBuf,
        #[arg(long)]
        name: Option<String>,
        /// The tool to call, or `tools` to list them.
        tool: String,
        /// The tool's arguments as a JSON object. Default: none.
        arguments: Option<String>,
    },
    /// Serve the record in an output directory to an assistant, over the
    /// Model Context Protocol on standard input and output. Reads the
    /// record once when it starts; examines nothing and writes nothing.
    Mcp {
        /// Directory that holds record.json.
        dir: PathBuf,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Assess {
            path,
            target,
            also,
            out,
            name,
            no_selftest,
        } => {
            let result = qs_cli::resolve_target(&target, &also)
                .and_then(|target| {
                    let mut record = qs_cli::assess_named(&path, target.clone(), name.as_deref())?;
                    if !no_selftest {
                        let test = qs_cli::selftest(&path, &record, target)?;
                        qs_cli::record_selftest(&mut record, &test);
                    }
                    Ok(record)
                })
                .and_then(|record| {
                    let problems = qs_model::validate(&record);
                    if problems.is_empty() {
                        Ok(record)
                    } else {
                        Err(format!(
                            "the engine produced an invalid record: {problems:?}"
                        ))
                    }
                })
                .and_then(|record| qs_cli::write_record(&record, &path, &out).map(|()| record));
            match result {
                Ok(record) => {
                    let t = record.ledger.totals;
                    println!(
                        "{} at {}: {} files in scope = {} read in full + {} in part + {} searched + {} skipped + {} not examined",
                        record.system.name, record.system.revision, t.in_scope, t.read_full,
                        t.read_part, t.searched, t.skipped, t.not_examined
                    );
                    println!("wrote {}", out.join(qs_cli::RECORD_FILE).display());
                    render(&out)
                }
                Err(message) => {
                    eprintln!("error: {message}");
                    ExitCode::from(2)
                }
            }
        }
        Command::Render { dir } => render(&dir),
        Command::Selftest { path, target } => {
            let result = qs_cli::resolve_target(&target, &[]).and_then(|target| {
                let record = qs_cli::assess(&path, target.clone())?;
                qs_cli::selftest(&path, &record, target)
            });
            match result {
                Ok(test) => {
                    for r in &test.results {
                        let mark = if r.found { "found " } else { "MISSED" };
                        println!("{mark}  {}  ({})", r.what, r.location);
                    }
                    for reason in &test.not_planted {
                        println!("not planted: {reason}");
                    }
                    let rate = test.miss_rate();
                    println!(
                        "{} of {} planted cases missed. Self-graded: the cases were written by the authors of the detectors.",
                        rate.missed, rate.planted
                    );
                    ExitCode::SUCCESS
                }
                Err(message) => {
                    eprintln!("error: {message}");
                    ExitCode::from(2)
                }
            }
        }
        Command::Export { format, dir, out } => {
            match qs_cli::export_dir(&dir, format, out.as_deref()) {
                Ok(path) => {
                    println!("wrote {}", path.display());
                    ExitCode::SUCCESS
                }
                Err(message) => {
                    eprintln!("error: {message}");
                    ExitCode::from(2)
                }
            }
        }
        Command::Assist {
            path,
            target,
            also,
            out,
            name,
        } => {
            let session = qs_cli::resolve_target(&target, &also)
                .and_then(|target| qs_cli::Session::resume(&path, target, name.as_deref(), &out));
            match session {
                Ok(session) => {
                    // Standard output carries the protocol and nothing else.
                    let server = qs_mcp::Server::on(Box::new(session));
                    match server.serve(std::io::stdin().lock(), std::io::stdout().lock()) {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("error: {e}");
                            ExitCode::from(2)
                        }
                    }
                }
                Err(message) => {
                    eprintln!("error: {message}");
                    ExitCode::from(2)
                }
            }
        }
        Command::Call {
            path,
            target,
            also,
            out,
            name,
            tool,
            arguments,
        } => {
            let session = qs_cli::resolve_target(&target, &also)
                .and_then(|target| qs_cli::Session::resume(&path, target, name.as_deref(), &out));
            let arguments = match arguments.as_deref().map(serde_json::from_str) {
                None => Ok(serde_json::Map::new()),
                Some(Ok(serde_json::Value::Object(arguments))) => Ok(arguments),
                Some(Ok(other)) => Err(format!("the arguments must be a JSON object; got {other}")),
                Some(Err(e)) => Err(format!("the arguments are not JSON: {e}")),
            };
            match (session, arguments) {
                (Err(message), _) | (_, Err(message)) => {
                    eprintln!("error: {message}");
                    ExitCode::from(2)
                }
                (Ok(mut session), Ok(arguments)) => {
                    session.set_client("command line", "");
                    match qs_cli::call_once(session, &tool, &arguments) {
                        Ok(answer) => {
                            println!("{answer}");
                            ExitCode::SUCCESS
                        }
                        Err(refusal) => {
                            eprintln!("refused: {refusal}");
                            ExitCode::from(1)
                        }
                    }
                }
            }
        }
        Command::Mcp { dir } => match qs_cli::read_record(&dir) {
            Ok(record) => {
                // Standard output carries the protocol and nothing else.
                let server = qs_mcp::Server::new(record);
                let stdin = std::io::stdin();
                match server.serve(stdin.lock(), std::io::stdout().lock()) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("error: {e}");
                        ExitCode::from(2)
                    }
                }
            }
            Err(message) => {
                eprintln!("error: {message}");
                ExitCode::from(2)
            }
        },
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

/// Writes the documents and says what was written.
fn render(dir: &std::path::Path) -> ExitCode {
    match qs_cli::render_dir(dir) {
        Ok(rendered) => {
            if rendered.created_decisions {
                println!(
                    "wrote {} with nothing decided: fill it in, then run `quantumschema render {}`",
                    dir.join(qs_cli::DECISIONS_FILE).display(),
                    dir.display()
                );
            }
            println!(
                "wrote {} documents in {}",
                rendered.documents.len(),
                dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}
