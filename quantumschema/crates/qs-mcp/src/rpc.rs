//! JSON-RPC 2.0: reading a request and writing an answer.

use serde_json::{json, Value};

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;

/// One message from the client.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// Absent for a notification, which gets no answer.
    pub id: Option<Value>,
    pub method: String,
    pub params: Value,
}

/// An error to send back, with the id of the request if it could be read.
#[derive(Debug, Clone, PartialEq)]
pub struct RpcError {
    pub id: Value,
    pub code: i64,
    pub message: String,
}

impl RpcError {
    pub fn to_line(&self) -> String {
        json!({
            "jsonrpc": "2.0",
            "id": self.id,
            "error": { "code": self.code, "message": self.message },
        })
        .to_string()
    }
}

/// The answer to a request, as one line.
pub fn result_line(id: &Value, result: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

/// Reads one line as a request or a notification.
pub fn parse_request(line: &str) -> Result<Request, RpcError> {
    let value: Value = serde_json::from_str(line).map_err(|e| RpcError {
        id: Value::Null,
        code: PARSE_ERROR,
        message: format!("not JSON: {e}"),
    })?;
    let invalid = |id: Value, message: &str| RpcError {
        id,
        code: INVALID_REQUEST,
        message: message.to_string(),
    };
    let Value::Object(object) = &value else {
        // Batches were dropped from the protocol; one message per line.
        return Err(invalid(Value::Null, "a message must be one JSON object"));
    };
    let id = match object.get("id") {
        None => None,
        Some(id @ (Value::String(_) | Value::Number(_))) => Some(id.clone()),
        Some(_) => return Err(invalid(Value::Null, "id must be a string or a number")),
    };
    let known = id.clone().unwrap_or(Value::Null);
    if object.get("jsonrpc") != Some(&json!("2.0")) {
        return Err(invalid(known, "jsonrpc must be \"2.0\""));
    }
    let Some(Value::String(method)) = object.get("method") else {
        return Err(invalid(known, "method must be a string"));
    };
    let params = match object.get("params") {
        None => json!({}),
        Some(params @ (Value::Object(_) | Value::Array(_))) => params.clone(),
        Some(_) => return Err(invalid(known, "params must be an object or an array")),
    };
    Ok(Request {
        id,
        method: method.clone(),
        params,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_and_a_notification() {
        let request = parse_request(r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#).unwrap();
        assert_eq!(request.id, Some(json!(7)));
        assert_eq!(request.method, "ping");
        assert_eq!(request.params, json!({}));
        let note =
            parse_request(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
        assert_eq!(note.id, None);
    }

    #[test]
    fn what_is_not_a_request() {
        let code = |line: &str| parse_request(line).unwrap_err().code;
        assert_eq!(code("{not json"), PARSE_ERROR);
        assert_eq!(code("[]"), INVALID_REQUEST);
        assert_eq!(code(r#"{"id":1,"method":"ping"}"#), INVALID_REQUEST);
        assert_eq!(code(r#"{"jsonrpc":"2.0","id":1}"#), INVALID_REQUEST);
        assert_eq!(
            code(r#"{"jsonrpc":"2.0","id":{},"method":"ping"}"#),
            INVALID_REQUEST
        );
        assert_eq!(
            code(r#"{"jsonrpc":"2.0","id":1,"method":"x","params":3}"#),
            INVALID_REQUEST
        );
    }

    #[test]
    fn an_error_keeps_the_id_it_could_read() {
        let error = parse_request(r#"{"jsonrpc":"1.0","id":"a","method":"ping"}"#).unwrap_err();
        assert_eq!(error.id, json!("a"));
        let line: Value = serde_json::from_str(&error.to_line()).unwrap();
        assert_eq!(line["error"]["code"], INVALID_REQUEST);
        assert_eq!(line["id"], "a");
        assert!(line.get("result").is_none());
    }

    #[test]
    fn an_answer_is_one_line() {
        let line = result_line(&json!(3), json!({"text": "two\nlines"}));
        assert!(!line.contains('\n'));
        let back: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(
            back,
            json!({"jsonrpc": "2.0", "id": 3, "result": {"text": "two\nlines"}})
        );
    }
}
