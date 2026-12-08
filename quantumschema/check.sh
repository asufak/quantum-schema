#!/bin/sh
# Runs every quality gate. Use before each commit and in continuous integration.
set -e
cd "$(dirname "$0")"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
