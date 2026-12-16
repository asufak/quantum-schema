# QuantumSchema

Engine for PQ-Trace (`../docs/PQ-Trace-v0.4.md`). Plan: `../docs/engine-implementation-plan.md`.

State: version 0.1, with the first step of tracing on `main` (see `CHANGELOG.md`, Unreleased). The engine lists and hashes every file, inventories the Rust packages that perform cryptography, finds the limits that are visible in one place, ties keys and signatures to the fields that hold them, computes what the target algorithm's keys and signatures do to them, and writes the PQ-Trace documents.

| It finds | Recorded as |
|---|---|
| Parses into library types that accept exactly one size | Site tied to the library's use, with a fixed-size constraint from the known-types table |
| `unwrap()` or `expect()` directly on such a parse | Incidental finding |
| Length checks equal to a classical size | Lead, never a finding |
| Constants and defaults named as size limits | Container site with an upper bound |
| The same settings in configuration files, commented defaults included | A second bound on the same site |
| Key columns in primary keys, unique constraints and indexes | Site, with the default index-entry limit on PostgreSQL and MySQL |
| Other indexed columns that could hold a key, where the database limits index entries | Stop: passed over, with the limit the entry would have to meet |
| Keys in URL query strings | Site, with the commonly cited URL limits |
| Fields a library parse reads, and fields compared with one of those through direct calls | Site at the field, saying how it was reached |
| Where such a field is bound to a database query, logged or formatted | Site, with what the value went through on the way |

| From those it computes | Recorded as |
|---|---|
| The size of the target's object at each site, against each limit | Finding with before, after, margin and the arithmetic in words, per target |
| Two different values for one limit | Contradictory finding |
| A limit whose contents were not traced | Stop |
| An indexed column a traced key is written to, whatever its name | Site with the index's limit; a finding as for a column found by name |
| A list of keys tied to the limit that bounds it | Conditional finding (I4): cost of an entry before and after, and how many fit. The chain from the limit to the list is written out, with what was taken on trust |
| A traced list of keys whose bound is not known | Stop with the entry cost and how many fit under each byte limit found. Not a finding: nothing says the limit applies |

What to know before relying on a report:

- **No finding is established.** The engine cannot emit that status. A document shows it only after a named person read the lines and agreed, in `decisions.toml`.
- **A finding is provisional only when nothing is assumed.** That needs every table row it uses to be verified against its source: the library row for the exact version the system locks, the size row against the standard. Rows verified so far: `secp256k1` 0.21.3, ML-DSA (FIPS 204), the PostgreSQL index-entry limit (17.0 source), the RFC 9110 URL figure, two `sqlx` 0.8.6 feature gates. They were read by the assistant that wrote the engine, not by a second person. Everything else is conditional and lists what it rests on.
- **A list is tied to a limit in two forms only.** Where the system compares the length of a text with the limit and parses the same text into a type that holds the list; and where the system hands the limit to a library setting the library-limits table has a row for. That a list holds keys can also come from the protocol table (a Nostr event's p tags), which is knowledge of the protocol, not something read in the code.
- **A column is tied to a key only where code writes one to it** with a query whose text the engine can read: a plain INSERT with a column list, as a literal or in a local, bound with `.bind` or a `params!` list. A prepared statement, a query built in pieces and a placeholder inside an expression are not followed.
- **A document's limit is tied by where it is defined**, not by tracing the comparison: inside the function that requests the document. That it applies to the body is taken on trust.
- **It traces one step.** From a library parse to the field it reads, from that field to a field it is compared with, and to the places the same function text binds it to a query, logs it or formats it. It does not follow a value into the column it is stored in, through the result of a function, or through a variable whose type is not written. A key that reaches a limit by a route it does not follow is not found. The absence of a finding is not the absence of an impact.
- **It measures its own miss rate** on each system by planting sixteen cases in a copy. On the pilot system it misses one. Version 0.1 planted twelve and missed five; every case fixed since was fixed because the self-test showed it. The cases were written by the authors of the detectors, so the figure is marked self-graded and says little about forms nobody planted.
- Impact classes I1, I3 and I4 are checked at the sites found. The other eleven are deferred to the assessor.

It reads files only. It never builds or runs the system it examines, and never calls Cargo or git. The self-test copies the system's files to a temporary directory, reads the copy, and removes it.

## Use

```
cargo build --release
./target/release/quantumschema assess <path-to-system> --target ML-DSA-44 --also ML-DSA-65,ML-DSA-87 --out <dir-outside-the-system>
./target/release/quantumschema render <dir>
./target/release/quantumschema check <dir>
./target/release/quantumschema selftest <path-to-system> --target ML-DSA-44
./target/release/quantumschema mcp <dir>
./target/release/quantumschema export cyclonedx|sarif <dir>
```

`assess` writes into `<dir>`:

| File | What |
|---|---|
| `record.json` | Everything the run found. The single source of the documents |
| `decisions.toml` | Everything the method reserves for people, blank. Written once, never overwritten |
| `01-scope.md` to `06-impact-report.md` | The five PQ-Trace documents |

Fill in `decisions.toml`, then run `render` to write the documents again. `render` refuses decisions made about another revision, or about a use, finding or assumption the record does not have.

The system is named after the package in its root `Cargo.toml`; `--name <name>` sets it, and is needed for a workspace whose root has no package. In a workspace the members' manifests are read and all members are taken to be built.

`check` exits 0 if the record is well-formed and adds up, 1 if not, 2 if it cannot be read. `selftest` prints which planted cases were found; `assess` runs it too unless `--no-selftest` is given.

## Use from an assistant

`quantumschema mcp <dir>` serves the record in `<dir>` over the Model Context Protocol, on standard input and output. An assistant that speaks the protocol can then answer questions about the assessment from the record itself.

```
{ "mcpServers": { "quantumschema": { "command": "/path/to/quantumschema", "args": ["mcp", "/path/to/dir"] } } }
```

| Tool | Gives |
|---|---|
| `record_summary` | System, revision, target, versions, counts |
| `coverage` | Files read and not read, asset sources, blind spots, miss rate, completeness |
| `list_findings` | One line per finding; filter by status, impact class, file |
| `explain_finding` | One finding with its arithmetic, assumptions, lines to read, site, constraints, and the stops in the same file |
| `list_stops` | Where the engine could not continue; filter by reason, file |
| `list_sites` | Where objects and limits are; filter by file, object, action |
| `inventory` | Uses of cryptography and the packages behind them |

What the server does and does not do:

- It reads `record.json` once, when it starts, and refuses a record that does not validate. It reads nothing else, writes nothing, and never touches the examined system. It does not run an assessment; that stays a command a person runs.
- Every tool is declared read-only. An argument a tool does not know is refused, and a list that was cut says how many entries were left out.
- **A record quotes the system it describes**: paths, names, code, SQL. Such text could be written to look like an instruction to the assistant. The server says that it is data, in the instructions it gives when a session starts and in a notice on every result. That lowers the risk and does not remove it: treat an assistant's account of a record from a system you do not trust as you would treat the system.
- The transport is written here on `serde_json`: one JSON-RPC message per line, no batches. Protocol versions 2024-11-05, 2025-03-26 and 2025-06-18 are answered as asked; a client that asks for another is offered the newest of these.

## The method, followed by an assistant

`quantumschema method serve <system> --out <directory>` serves PQ-Trace itself: all ten stages, on a system in any language. The assistant asks what the current stage requires, reads the system through the server, records what it finds, and cannot move a use on until the stage's exit criteria hold. It does not use the engine's detectors. Specification: `docs/method-server.md`.

With Claude Code:

```
claude mcp add pq-trace -- /path/to/quantumschema method serve /path/to/system --out /path/to/output
```

Other clients:

```
{ "mcpServers": { "pq-trace": { "command": "/path/to/quantumschema", "args": ["method", "serve", "/path/to/system", "--out", "/path/to/output"] } } }
```

Then ask the assistant to assess the system by the method. `examples/token-service` is a small made-up system to try it on.

- The server serves the files, checks that each cited line says what is quoted, supplies every post-quantum size and does the sums. It finds nothing by itself: what the assistant does not look for is not found.
- **Decisions are yours.** The planning horizon, priorities, dispositions and accepted risks are refused unless a person is named. The assistant records a question and asks you. It can still write down a name you did not give; every decision in the documents says "as told to the assistant", so check them.
- **You sign, in your own terminal:** `quantumschema method sign <system> --out <directory> --stage 1 --role system_owner`. No tool signs. Until stages 1 to 6 are signed the documents say "Draft".
- `quantumschema method call <system> --out <directory> <tool> '<json>'` makes one call, for an agent with a shell.
- The assessment is kept in `assessment.json` and continues where it stopped. It is of the files as they were: if they change, start in a new directory.

How well an assistant does with it has not been measured.

## Exports

```
./target/release/quantumschema export cyclonedx <dir>     # writes <dir>/quantumschema.cdx.json
./target/release/quantumschema export sarif <dir>         # writes <dir>/quantumschema.sarif
```

`--out <file>` names another file. An export holds less than the record, never more: a field of the format the record has no value for is left out.

**CycloneDX 1.6.** Each package of the inventory as a library; what each provides as a cryptographic asset, with the lines it was read at; keys and signatures as related cryptographic material, with each site as an occurrence. Not written, because the record does not hold them: serial number, timestamp, package URL, licence, hashes, dependency edges between packages. An inventory entry that covers several algorithms ("ECDSA, Schnorr, ECDH") is one asset under that name (#84). Limits, findings and stops stay in the record; the document's metadata counts them.

**SARIF 2.1.0.** One result per finding at its site, one rule per impact class, and one result per stop under the rule `PQT-STOP`, so that whoever reads the results also sees where the engine did not look. SARIF asks for a kind and a level; the record has a status, which says how well a finding is supported and not how severe it is. They are set by this table, and the status is in every result's message and properties:

| The finding | kind | level |
|---|---|---|
| The target breaks the limit, provisional | `fail` | `error` |
| The target breaks the limit, conditional | `fail` | `warning` |
| The target fits; a further target given with `--also` breaks it | `fail` | `note` |
| A capacity: fewer items fit and no limit is broken | `review` | `none` |
| Contradictory | `review` | `none` |
| Unresolved | `open` | `none` |
| Every target computed fits, or no impact found | `pass` | `none` |
| A stop | `review` | `none` |

A viewer that shows only failures hides the capacity findings, the contradictions and the stops. They are in the file; whether a given code host displays them has not been tried.

Both exports were checked against the schemas their maintainers publish, with `spec/tools/check_export.py`, for the example record and for the pilot system. The schemas are not in the repository; see Formats.

## Layout

| Crate | What |
|---|---|
| `qs-model` | The record types and `validate`. There is no Established status: the engine cannot emit one |
| `qs-data` | Built-in tables as TOML under `crates/qs-data/tables/`. Each row says whether it is verified, for which version, and where it was read |
| `qs-ledger` | File walk, hashes, git revision, the ledger |
| `qs-inventory` | `Cargo.toml` and `Cargo.lock` readers; parents; built, not built or unknown |
| `qs-rust` | Parses Rust source: references, calls, length checks, constants, string literals, test code, struct fields, and where values come from inside a function |
| `qs-schema` | Reads `CREATE TABLE` and `CREATE INDEX`, and integer settings in configuration files |
| `qs-calc` | Stage 6 arithmetic: sizes, margins, index entries, URLs, list capacity, findings |
| `qs-report` | The five documents, from the record and `decisions.toml` |
| `qs-mcp` | Serves a record to an assistant: JSON-RPC over standard input and output, and the tools |
| `qs-method` | PQ-Trace as a table, the state of one assessment, stage gating, sign-off, the ten documents, and the tools that serve them |
| `qs-export` | CycloneDX 1.6 and SARIF 2.1.0, written from the record |
| `qs-cli` | The `quantumschema` command: `assess`, `render`, `check`, `selftest`, `mcp`, `assist`, `call`, `method`, `export` |

Before committing: `./check.sh` (format, lint with warnings as errors, tests).

`tests/fixtures/limits/` is a made-up system with one planted case per detector (`PLANT:`) and near-misses that must not be reported (`NEAR:`).

The acceptance tests in `crates/qs-cli/tests/relay.rs` read a checkout of the pilot system under `../pilots/nostr-rs-relay/target` if one is present, and are skipped otherwise.

## Formats

| Path | What |
|---|---|
| `spec/record.schema.json` | Format of `record.json`, the engine's single output |
| `spec/decisions.example.toml` | Layout of `decisions.toml`, filled in for illustration |
| `spec/templates/` | The five PQ-Trace documents as templates: the specification `qs-report` follows |
| `spec/example/` | A worked example: three relay findings as a record, and one document rendered by hand |
| `spec/tools/validate.py` | Independent validator of a record against the schema |
| `spec/tools/build_example.py` | How the example record was produced |
| `spec/tools/check_export.py` | Checks an export against a published JSON Schema (CycloneDX `bom-1.6.schema.json` with the two files it refers to; SARIF `sarif-schema-2.1.0.json`). Fetch the schema yourself; it does not check formats such as `uri` |
| `tests/relay/expected.toml` | Acceptance tests for version 0.1 as data |

Check the example:

```
python3 -I spec/tools/validate.py spec/record.schema.json spec/example/record.json
```
