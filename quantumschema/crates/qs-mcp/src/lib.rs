//! Serves one record to an assistant over the Model Context Protocol.
//!
//! The transport is the protocol's stdio form: one JSON-RPC 2.0 message
//! per line on standard input, one per line on standard output. The layer
//! is written here, on `serde_json` alone: the server answers a handful of
//! methods, and a dependency would bring a runtime and a licence to check
//! for no gain.
//!
//! Started on a record that already exists, the server reads it: it
//! examines nothing, writes nothing, and never touches the system the
//! record is about. Started on a [`Workbench`], it also offers that
//! workbench's tools, through which an assistant carries out an
//! assessment step by step (`docs/assisted-assessment.md`).

mod rpc;
pub use rpc::*;

mod server;
mod tools;
pub use server::*;
