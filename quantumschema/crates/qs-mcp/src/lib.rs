//! Serves one record to an assistant over the Model Context Protocol.
//!
//! The transport is the protocol's stdio form: one JSON-RPC 2.0 message
//! per line on standard input, one per line on standard output. The layer
//! is written here, on `serde_json` alone: the server answers a handful of
//! methods, and a dependency would bring a runtime and a licence to check
//! for no gain.
//!
//! The server reads a record that already exists. It examines nothing,
//! writes nothing, and never touches the system the record is about.

mod rpc;
pub use rpc::*;

mod server;
mod tools;
pub use server::*;
