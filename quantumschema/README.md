# QuantumSchema

Engine for PQ-Trace (`../docs/PQ-Trace-v0.4.md`). Plan: `../docs/engine-implementation-plan.md`.

State: sprint 2 done. The engine lists and hashes every file, inventories the Rust packages that perform cryptography, and records the limits that are visible in one place:

| It finds | Recorded as |
|---|---|
| Parses into library types that accept exactly one size | Site tied to the library's use, with a fixed-size constraint from the known-types table |
| `unwrap()` or `expect()` directly on such a parse | Incidental finding |
| Length checks equal to a classical size | Lead, never a finding |
| Constants and defaults named as size limits | Container site with an upper bound |
| The same settings in configuration files, commented defaults included | A second bound on the same site |
| Key columns in primary keys, unique constraints and indexes | Site, with the default index-entry limit on PostgreSQL and MySQL |
| Keys in URL query strings | Site, with the commonly cited URL limits |

It computes no sizes and produces no findings yet; that is sprint 3. It traces nothing: what is found by a name says so in the record.

It reads files only. It never builds or runs the system it examines, and never calls Cargo or git.

## Use

```
cargo build --release
./target/release/quantumschema assess <path-to-system> --target ML-DSA-44 --also ML-DSA-65,ML-DSA-87 --out <dir-outside-the-system>
./target/release/quantumschema check <dir>
```

`assess` writes `<dir>/record.json`. `check` exits 0 if the record is well-formed and adds up, 1 if not, 2 if it cannot be read.

## Layout

| Crate | What |
|---|---|
| `qs-model` | The record types and `validate`. There is no Established status: the engine cannot emit one |
| `qs-data` | Built-in tables as TOML under `crates/qs-data/tables/`. **Every row is unverified** |
| `qs-ledger` | File walk, hashes, git revision, the ledger |
| `qs-inventory` | `Cargo.toml` and `Cargo.lock` readers; parents; built, not built or unknown |
| `qs-rust` | Parses Rust source: references, calls, length checks, constants, string literals, test code |
| `qs-schema` | Reads `CREATE TABLE` and `CREATE INDEX`, and integer settings in configuration files |
| `qs-cli` | The `quantumschema` command |

Before committing: `./check.sh` (format, lint with warnings as errors, tests).

`tests/fixtures/limits/` is a made-up system with one planted case per detector (`PLANT:`) and near-misses that must not be reported (`NEAR:`).

The acceptance tests in `crates/qs-cli/tests/relay.rs` read a checkout of the pilot system under `../pilots/nostr-rs-relay/target` if one is present, and are skipped otherwise.

## Formats

| Path | What |
|---|---|
| `spec/record.schema.json` | Format of `record.json`, the engine's single output |
| `spec/decisions.example.toml` | Layout of the file a person fills in |
| `spec/templates/` | The five PQ-Trace documents as templates |
| `spec/example/` | A worked example: three relay findings as a record, and one document rendered by hand |
| `spec/tools/validate.py` | Stand-in validator until the engine's `check` command exists |
| `spec/tools/build_example.py` | How the example record was produced |
| `tests/relay/expected.toml` | Acceptance tests for version 0.1 as data |

Check the example:

```
python3 -I spec/tools/validate.py spec/record.schema.json spec/example/record.json
```
