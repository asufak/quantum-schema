//! `quantumschema method`: the method served to an assistant, and the
//! sign-off a person makes (`docs/method-server.md`).

use clap::Subcommand;
use qs_method::{Signing, Work, DOCUMENTS};
use serde_json::{Map, Value};
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Subcommand)]
pub enum MethodCommand {
    /// Serve the method over the Model Context Protocol on standard input
    /// and output. The assessment is kept in the output directory;
    /// starting again there continues it.
    Serve {
        /// Root of the system to assess. It is read, never built or run.
        path: PathBuf,
        /// Where the assessment and the documents are kept. Must be
        /// outside the system.
        #[arg(long, default_value = "quantumschema-method")]
        out: PathBuf,
    },
    /// Make one call and exit: for an agent that has a shell and no
    /// protocol client. A refusal goes to standard error with exit code 1.
    Call {
        /// Root of the system to assess. It is read, never built or run.
        path: PathBuf,
        #[arg(long, default_value = "quantumschema-method")]
        out: PathBuf,
        /// The tool; or `tools` to list them, or `instructions` for what
        /// a protocol client is told when it connects.
        tool: String,
        /// The tool's arguments as a JSON object. Default: none.
        arguments: Option<String>,
    },
    /// Sign a stage. For a person, in a terminal: it asks for your name.
    Sign {
        /// Root of the system assessed.
        path: PathBuf,
        #[arg(long, default_value = "quantumschema-method")]
        out: PathBuf,
        /// The stage, 1 to 10.
        #[arg(long)]
        stage: u8,
        /// The role you sign in: system_owner, assessor, implementer or
        /// reviewer.
        #[arg(long)]
        role: String,
        /// The use, for a stage signed use by use.
        #[arg(long = "use")]
        use_id: Option<String>,
        /// The rollout step, R0 to R8, for stages 8 and 9.
        #[arg(long)]
        step: Option<String>,
    },
}

/// Arguments given on the command line as a JSON object.
pub fn json_arguments(given: Option<&str>) -> Result<Map<String, Value>, String> {
    match given.map(serde_json::from_str) {
        None => Ok(Map::new()),
        Some(Ok(Value::Object(arguments))) => Ok(arguments),
        Some(Ok(other)) => Err(format!("the arguments must be a JSON object; got {other}")),
        Some(Err(e)) => Err(format!("the arguments are not JSON: {e}")),
    }
}

fn open(path: &Path, out: &Path) -> Result<Work, String> {
    crate::refuse_inside(path, out)?;
    Work::open(path, Some(out))
}

fn failed(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::from(2)
}

/// Asks the person for their name and records the sign-off.
fn signed(
    work: &mut Work,
    stage: u8,
    role: &str,
    use_id: Option<&str>,
    step: Option<&str>,
) -> Result<String, String> {
    if !std::io::stdin().is_terminal() {
        return Err("a stage is signed by a person in a terminal. An assistant does not sign, and does not run this for someone".to_string());
    }
    qs_method::write_artefacts(work, &Map::new())?;
    if let (Some((name, _)), Some(out)) = (DOCUMENTS.iter().find(|(_, s)| *s == stage), work.out())
    {
        println!(
            "You are about to sign what is in {}.",
            out.join(name).display()
        );
    }
    println!("A signature says that you have read it and accept it in the role {role}.");
    print!("Type your name to sign, or press Enter to stop: ");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut name = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut name)
        .map_err(|e| e.to_string())?;
    if name.trim().is_empty() {
        return Err("nothing was signed".to_string());
    }
    // Something may have been recorded while the person was reading.
    let before = work.state.counter;
    work.refresh()?;
    if work.state.counter != before {
        return Err("something was recorded while you were reading; nothing was signed. Run the command again and read the new document".to_string());
    }
    let said = qs_method::sign(
        work,
        &Signing {
            stage,
            use_id,
            rollout_step: step,
            role,
            name: name.trim(),
            on: &qs_method::today(),
        },
    )?;
    work.save()?;
    qs_method::write_artefacts(work, &Map::new())?;
    Ok(said)
}

pub fn method(command: MethodCommand) -> ExitCode {
    match command {
        MethodCommand::Serve { path, out } => match open(&path, &out) {
            Ok(work) => {
                // Standard output carries the protocol and nothing else.
                let server = qs_mcp::Server::on(Box::new(work));
                match server.serve(std::io::stdin().lock(), std::io::stdout().lock()) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => failed(&e.to_string()),
                }
            }
            Err(message) => failed(&message),
        },
        MethodCommand::Call {
            path,
            out,
            tool,
            arguments,
        } => {
            if tool == "instructions" {
                println!("{}", qs_method::INSTRUCTIONS);
                return ExitCode::SUCCESS;
            }
            let (work, arguments) = match (open(&path, &out), json_arguments(arguments.as_deref()))
            {
                (Ok(work), Ok(arguments)) => (work, arguments),
                (Err(message), _) | (_, Err(message)) => return failed(&message),
            };
            match qs_mcp::Server::on(Box::new(work)).call_once(&tool, &arguments) {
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
        MethodCommand::Sign {
            path,
            out,
            stage,
            role,
            use_id,
            step,
        } => {
            let said = open(&path, &out).and_then(|mut work| {
                signed(&mut work, stage, &role, use_id.as_deref(), step.as_deref())
            });
            match said {
                Ok(said) => {
                    println!("{said}");
                    ExitCode::SUCCESS
                }
                Err(message) => {
                    eprintln!("not signed: {message}");
                    ExitCode::from(1)
                }
            }
        }
    }
}
