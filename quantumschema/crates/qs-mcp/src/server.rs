//! The server: one record, and the methods it answers.

use crate::{parse_request, result_line, Request, RpcError, INVALID_PARAMS, METHOD_NOT_FOUND};
use qs_model::Record;
use serde_json::{json, Value};
use std::io::{BufRead, Write};

/// Versions of the protocol this server was written against, newest
/// first. The methods it answers are the same in all of them.
pub const PROTOCOL_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

pub struct Server {
    pub(crate) record: Record,
}

impl Server {
    pub fn new(record: Record) -> Server {
        Server { record }
    }

    /// The record this server answers from.
    pub fn record(&self) -> &Record {
        &self.record
    }

    /// The version to speak: the client's, if this server knows it, and
    /// otherwise this server's newest. The client then decides whether to
    /// go on.
    fn negotiate(requested: Option<&str>) -> &'static str {
        PROTOCOL_VERSIONS
            .iter()
            .find(|known| Some(**known) == requested)
            .copied()
            .unwrap_or(PROTOCOL_VERSIONS[0])
    }

    fn initialize(&self, params: &Value) -> Value {
        let requested = params.get("protocolVersion").and_then(Value::as_str);
        json!({
            "protocolVersion": Self::negotiate(requested),
            "capabilities": {},
            "serverInfo": {
                // The server itself, which may be newer than the tool
                // that wrote the record.
                "name": "quantumschema",
                "version": env!("CARGO_PKG_VERSION"),
            },
        })
    }

    fn answer(&self, request: &Request) -> Result<Value, (i64, String)> {
        match request.method.as_str() {
            "initialize" => {
                if !request.params.is_object() {
                    return Err((INVALID_PARAMS, "initialize takes an object".to_string()));
                }
                Ok(self.initialize(&request.params))
            }
            "ping" => Ok(json!({})),
            other => Err((METHOD_NOT_FOUND, format!("method not known: {other}"))),
        }
    }

    /// Answers one line. `None` for a notification, which gets no answer.
    pub fn handle_line(&self, line: &str) -> Option<String> {
        let request = match parse_request(line) {
            Ok(request) => request,
            Err(error) => return Some(error.to_line()),
        };
        // Notifications, known or not, are never answered.
        let id = request.id.clone()?;
        Some(match self.answer(&request) {
            Ok(result) => result_line(&id, result),
            Err((code, message)) => RpcError { id, code, message }.to_line(),
        })
    }

    /// Reads messages until the input ends. Blank lines are skipped.
    pub fn serve(&self, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
        for line in input.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            if let Some(answer) = self.handle_line(&line) {
                writeln!(output, "{answer}")?;
                output.flush()?;
            }
        }
        Ok(())
    }
}
