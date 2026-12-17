# QuantumSchema engine — implementation plan

Draft 2, 8 December 2026. Replaces draft 1. Status: sprint 0 complete except the LICENSE file; no engine code exists.
Implements pqtrace v0.4 (`docs/pqtrace-v0.4.md`).

## 1. Goal

A tool that takes a codebase and a target algorithm and reports, for every place a key, signature or key share travels, the limit at that place, the size before and after, the margin, and what it could not determine. It automates the mechanical parts of pqtrace stages 2, 3 and 6 and writes the coverage statement. It decides nothing and changes no code.

**Version 0.1 is done when** it runs on nostr-rs-relay at `dbf922f` and passes the acceptance tests in section 8.

## 2. Scope of version 0.1

| In | Out (later) |
|---|---|
| Rust codebases | Other languages |
| Inventory from `Cargo.toml` and `Cargo.lock` | Binaries, network observation |
| Direct limits: fixed-size library types, length checks, numeric constants, configuration defaults, SQL column and index definitions | Following values through arbitrary function calls (milestone 6) |
| Impact classes I1 capacity, I2 length representation, I3 encoding, I4 transport, I13 multiplicity | I5–I12, I14: reported as "deferred: not checked by the engine" |
| Targets from the built-in size table (pqtrace Annex C) | Custom algorithms |
| JSON record, Markdown documents | CycloneDX, SARIF, MCP (milestone 7) |

## 3. What the user sees

### 3.1 Commands

```
quantumschema assess <path> --target ml-dsa-44 [--also ml-dsa-65,ml-dsa-87] [--out <dir>]
quantumschema render <dir>            re-render documents after decisions are edited
quantumschema check  <dir>            verify the record: totals add up, schema valid
quantumschema selftest <path>         planted controls: measure the engine's miss rate on this codebase
```

### 3.2 Files written

```
<out>/
  record.json            everything the engine found; the single source for all documents
  decisions.toml         blanks for a person to fill; never overwritten once it exists
  01-scope.md
  02-inventory.md
  03-flow-map.md
  04-05-priority-and-disposition.md     rendered from decisions.toml; blank until filled
  06-impact-report.md                   includes the coverage statement
```

- `record.json` is produced only by the engine. Same input and engine version give a byte-identical file.
- `decisions.toml` holds what pqtrace reserves for people: boundary notes, protection lifetime X, migration time Y, class, disposition, target, review dates, sign-offs, and checks of Provisional findings (who read the lines, when, agreed or not).
- `render` merges the two. A human check recorded in `decisions.toml` is what moves a finding from Provisional to Established; the engine never does that itself.

## 4. How the engine maps to pqtrace v0.4

| pqtrace rule | Engine behaviour |
|---|---|
| Text and meaning graded separately (4.1 rule 6) | "This file has this text at this line" is E1 with a content hash. "This is a signature parse" is a located E3 assertion |
| Status (4.2) | Engine findings are **Provisional** at best. **Conditional** when a limit or size comes from a default table. **Contradictory** when two sources give different values. **Unresolved** where it stopped. Never Established |
| Stop reasons (stage 3) | Every place the engine cannot continue becomes a `Stop` with one of the eight reasons |
| Coverage that adds up (4.4) | File ledger: read in full, read in part, searched only, skipped with reason, not examined. The run fails if totals do not match |
| Built or not built (stage 2) | Each crypto package: which dependency brings it in; whether its feature is enabled |
| Collections and embedding (stage 3) | Sites carry a multiplicity and a bounded-by (count or bytes); embedded objects carry the enclosing format |
| Deferred classes (stage 6) | Classes the engine does not check are listed as deferred, with the reason |
| Planted controls (4.7) | `selftest` plants marked cases in a temporary copy and reports the miss rate; recorded as self-graded |
| Incidental findings (stage 6) | `unwrap()` or `expect()` directly on a parse of external input is listed separately |
| Static only (8) | Every report's first line says "from static sources only" |

## 5. Design

### 5.1 Pipeline

```
manifest + lock file ─► inventory ─┐
source files ─► parse ─► sites ────┼─► constraints ─► arithmetic ─► findings ─► record.json ─► documents
SQL in migrations ─► schema ───────┤                                   ▲                          ▲
config defaults ───────────────────┘        size table + default limits┘            decisions.toml┘
every file ─► ledger ─────────────────────────────────────────────────► coverage statement
```

### 5.2 Workspace layout

```
quantumschema/
  Cargo.toml             workspace
  LICENSE                MIT
  crates/
    qs-model/      data types, JSON schema, record validation; no analysis logic
    qs-data/       TOML data: post-quantum sizes, classical sizes, encodings, default limits, known crypto packages and their fixed-size types
    qs-ledger/     walks the boundary, hashes files, tracks what was read
    qs-inventory/  manifest and lock-file reader; dependency parents; enabled features; call sites
    qs-rust/       Rust source reader: crypto type parses, length checks, constants, unwrap-on-parse, string and URL formats
    qs-schema/     SQL reader: tables, column types, indexes, keys, unique constraints
    qs-calc/       encodings, multiplicity, index-entry size, margins, status
    qs-report/     record writer; Markdown templates; decisions merge
    qs-cli/        the `quantumschema` command
  tests/
    relay/         acceptance tests against the pilot (expected values in a data file)
    planted/       planted-control cases
    fixtures/      small synthetic Rust and SQL samples for unit tests
```

### 5.3 Core data types

| Type | Holds |
|---|---|
| `Use` | Operation, side, algorithm, package and version, built or not, location, negotiated or not |
| `Object` | What travels: public key, signature, key share, ciphertext |
| `Site` | File, line, content hash, what happens there (parse, store, index, embed, queue), encoding, multiplicity, bounded by count or bytes |
| `Constraint` | Operator (exactly, at most), value, unit, fixed or upper bound, source (code, schema, config, default table), evidence class |
| `Finding` | One site and one constraint: size before, size after, margin, impact class, status, lines to read or assumptions, who fixes |
| `Incidental` | Location and description of a defect unrelated to migration |
| `Stop` | Where tracing ended and which stop reason applies |
| `Ledger` | Every file in the boundary and how it was examined |
| `Record` | All of the above, plus tool version, data-table versions, revision, target |

### 5.4 Rules the engine must obey

1. **No silent gaps.** Every file is in the ledger, and the totals add up or the run fails.
2. **No guessing.** Where it cannot determine a fact it emits a `Stop`, not a finding.
3. **Recalled limits are labelled.** A limit or size from a data table makes the finding Conditional and names the table row.
4. **Contradictions are kept.** Two sources giving different values produce a Contradictory finding with both.
5. **Deterministic.** Same input and version, byte-identical `record.json`.
6. **Reads only.** It never executes or builds the target, and writes only inside `--out`.
7. **Never Established.** Only a person's recorded check can do that.

### 5.5 Dependencies and licence

Project licence MIT. All engine code is written from scratch. Third-party crates are dependencies only, never copied in. Each is checked before adoption: MIT or dual MIT/Apache-2.0; no AGPL, GPL or unlicensed.

| Need | Choice | Note |
|---|---|---|
| Rust parsing | `syn` | Licence to confirm at adoption. Revisit tree-sitter when a second language is added |
| TOML | `toml` | Licence to confirm |
| SQL | Hand-written reader for `CREATE TABLE`, `CREATE INDEX`, `ALTER TABLE ADD` | Avoids an Apache-only dependency and covers what migrations contain. Default unless the owner prefers a library |
| CLI, JSON, hashing | `clap`, `serde`, `serde_json`, `sha2` | Licences to confirm |

### 5.6 Tracing from sources to sinks (decided 2026-12-08, replaces the tracing of sprints 4 to 8)

Sprint 9 measured the engine on systems it was not built against and found none of the impacts on the answer sheets (`measurement-sprint-9.md`). The tracing built so far has one starting point, a parse into a fixed-size library type, and reports only where a limit is found. The owner chose to rebuild it. This section is the design; code follows it.

**The question the engine answers.** For each cryptographic object the system makes or receives: where does it go, in what encoding, how many at once, and what bounds it there? A place with a limit gives a margin. A place without one gives a growth figure. Both are findings. A place the engine cannot reach is a stop.

**Sources.** A source is a call that produces an object:

| Kind | Example | Comes from |
|---|---|---|
| Made | a signing call; a key generation | sources table, per package |
| Parsed | a parse into a fixed-size library type | known-types table (as today) |
| Received | a field of a protocol message; a token read from a header | protocol table (as today) |

A source row names the package, the function or method, the object and, where the algorithm fixes it, the size today. A function is matched by its path through the file's imports. A method is matched only when the value it is called on is known, from a declared type, to come from the same package; the site says how the match was made. Types are not inferred beyond declarations.

**The value-flow graph.** Built once per function from the syntax tree. Nodes are places a value can be: a local name, a parameter, a field of a named type, the result of a call, an argument position of a call, the function's result. Edges say the value at one place is the value at another, or is made from it by a named step. Closures are read as part of the function that holds them.

**Steps along the way**, each from a table and each changing what is known:

| Step | Effect |
|---|---|
| Same value (`clone`, `as_ref`, `?`, a borrow, a conversion between byte containers) | nothing |
| Encoder (hex, Base64, base64url, Base58, PEM) | the size is recomputed for the encoding |
| Formatted or joined into text | the object is now part of a longer value; the literal text around it is counted where it is written, and the finding says the rest is not |
| Collected or repeated (`map` over a list, a join with a separator) | a multiplicity: how many, and what bounds the number, if a bound is found |
| Placed in a struct field | every read of that field of that type carries it (by field, not by instance: stated as an assumption) |
| Passed to one of the system's own functions | continues in the callee's parameter |
| Returned | continues at every call of the function |

**Sinks.** Where the value leaves the code the engine reads:

| Sink | Recognised by | Limit set against it |
|---|---|---|
| HTTP header | an insert into a header map, a header on a request or response builder | the system's own, if any; else the Annex A default for a header, marked as another party's |
| URL | as today | the system's own; else the Annex A default |
| Query parameter, then column | as today (the query's text names the column) | the column's type, an index entry |
| Response or request body | a value serialised into a body | the system's own limit, if any |
| Log, cache, file, queue | a table of calls | none by default: growth |

**Stops.** The value is passed to a function the engine cannot read, a method is called on it that no table names, it enters a trait object or a generic, or a type would have to be inferred. The stop names the object, the place and the call. No guess is made about what happens beyond it.

**Findings.**

- At a sink or a holder with a limit: size before and after, margin, as today.
- At a sink with no limit: size before and after and the factor, status conditional, saying that nothing bounds it there. New.
- At a fixed-size holder: as today.

**What is kept.** The inventory, the limit finders, the size arithmetic, the protocol table, the SQL reader, the documents, the exports and the MCP server. The per-detector fact collection in `qs-rust/src/flow.rs` stays until each detector is moved onto the graph; nothing is removed before its replacement passes the same tests on the first system.

**What is not attempted in this design.** Closed lists of algorithms (#110) are a separate detector. Lifetimes, certificates and configuration are outside a size engine.

**How it is judged.** Svix and rauthy are graded again after each stage, knowing work is aimed at them. A fourth system, Radicle Heartwood, has an answer sheet written before the rebuild; the engine is not run on it until the owner asks.

**Order of work.**

1. Sources table; every source call is a site (#116, #117).
2. The value-flow graph (#118).
3. Forward following through locals, same-value steps, encoders and formatting, inside one function (#119).
4. Across the system's own functions: arguments and results (#119).
5. Sinks, with default limits for headers; findings without a limit (#120, #109, #111).
6. Struct fields; multiplicity.
7. The older detectors moved onto the graph.

### 5.7 A session with an assistant (decided 2026-12-08, built in sprint 12)

Three first runs on unseen systems found 0 of 16, 1 of 17 and 0 of 29 impacts. Each time the cause was a library without a table row or a code form without a rule. The owner chose to let an AI assistant do the reading and keep the engine for what it does reliably. The protocol is `assisted-assessment.md`; this is how the engine implements it.

| Part | Where | What it does |
|---|---|---|
| Gather and conclude | `qs-cli/src/assess.rs` | The engine's pass is kept as it was read. The record is made from it and from added facts, as often as needed |
| Session | `qs-cli/src/session/` | Holds what was gathered, what the assistant stated, and which lines were served. Every tool takes JSON and answers with JSON or a refusal that changes nothing |
| Reading | `session/reading.rs` | `list_files`, `read_file`, `search_text`. The ledger is marked from what was served |
| Citation | `session/citation.rs` | File in the ledger, lines served, quotation on them, at most 40 lines; the hash is computed here |
| Facts | `session/packages.rs`, `session/facts.rs` | Classifications, uses, sites with routes, limits, stops. Ids continue the engine's |
| Steps | `session/steps.rs` | What each of the four steps owes; `finish` refuses while anything is owed |
| Journal | `session/journal.rs` | Accepted calls in order; a session resumes by making them again |
| Server | `qs-mcp` (`Workbench`), `session/served.rs` | The session's tools listed before the seven reading tools, which answer from the record as it stands |

Rules kept from section 5.4: the engine never builds, runs or changes the examined system and fetches nothing; nothing is written inside it; no finding is established. Added: no post-quantum size and no sum is ever taken from the assistant.

## 6. Milestones and tasks

Each milestone ends with: tests passing, a short note of what was built and what was not, and the owner's review before the next starts.

### Milestone 0 — Method and formats (remaining: about half a day)

| Task | State |
|---|---|
| pqtrace v0.4 with the pilot's changes | Done, unreviewed |
| JSON schema for `record.json` | Done: `quantumschema/spec/record.schema.json` |
| Layout of `decisions.toml` | Done: `quantumschema/spec/decisions.example.toml` |
| Markdown template for each of the five documents | Done: `quantumschema/spec/templates/` |
| Acceptance-test expected values written as a data file | Done: `quantumschema/tests/relay/expected.toml` |
| Worked example | Done: `quantumschema/spec/example/`. Record validates; one document rendered by hand |
| git repository | Initialised, nothing committed |
| LICENSE file | Waiting for the copyright holder's name |

**Done when** the schema validates a hand-written record for three relay findings, and the templates render it.

### Milestone 1 — Skeleton (1–2 days)

1. Create the workspace, licence file, and continuous test command.
2. `qs-model`: types from 5.3 with serialisation; record validation.
3. `qs-data`: tables from pqtrace Annexes A, B, C as TOML, each row with a "verified" flag.
4. `qs-ledger`: walk a folder, respect an ignore list, hash each file, record the revision if it is a git checkout.
5. `qs-cli`: `assess` that writes a record containing only the ledger; `check`.

**Done when** `assess` on the relay lists 57 files, and `check` fails if one is removed from the record.

### Milestone 2 — Inventory (1–2 days)

1. Parse `Cargo.toml`: direct dependencies and enabled features.
2. Parse `Cargo.lock`: all packages, and for each crypto package its chain of parents.
3. Decide built, not built or unknown from features.
4. Find call sites of known crypto packages in source.
5. Emit `Use` entries, one per operation and side where the table of known packages says which side.

**Done when** acceptance tests A11, A12 pass and every public-key use both assessors listed appears.

### Milestone 3 — Direct limits (3–5 days)

1. Parses into fixed-size crypto types (`from_str`, `from_slice` and similar on known types), with the size from `qs-data`.
2. `unwrap()` or `expect()` directly on such a parse: incidental finding.
3. Length comparisons against literals; classify with Annex B, and report as a lead, not a finding, unless tied to a crypto object.
4. Numeric constants and defaults that name a size limit; evaluate simple constant expressions (`2 << 17`, `1024 * 1024`).
5. Configuration files: the same settings, for contradiction checks.
6. SQL: columns, types, primary keys, unique constraints and indexes from migration strings embedded in source.
7. Format strings and HTML that place a key in a URL, memo or composite value.

**Done when** sites and constraints for A1, A2, A3, A6, A8, A9 are in the record.

### Milestone 4 — Arithmetic and findings (1–2 days)

1. Encoded size of each object at each site, for the target and any `--also` targets.
2. Margins against fixed-size and upper-bound constraints.
3. Collection capacity: how many objects fit under a message limit, given a per-item overhead.
4. Database index-entry size with overhead and alignment, against the default limit.
5. Status per section 4; assumptions and lines-to-read filled in.
6. Markdown rendering; `decisions.toml` created with blanks; `render` merge.

**Done when** A4, A5 and the margins in A1, A6, A8, A9 match, and re-running gives an identical record.

### Milestone 5 — Pilot as test (2–3 days)

1. All acceptance tests automated against the relay.
2. `selftest`: planted controls, miss rate in the coverage statement.
3. Compare the engine's findings with both pilot reports: found by all, found by the engine only, missed by the engine. Record the result in the pilot folder.
4. Ground truth, if the owner permits building and running the relay (section 10, decision 4).
5. Tag version 0.1.

**Done when** section 8 passes, or each failing test is recorded as a stop moved to milestone 6.

### Later

| # | Milestone | Delivers | Estimate |
|---|---|---|---|
| 6 | Tracing | Follows an object across functions and files; links a tag, memo or URL field to the key inside it | 2–4 weeks, uncertain |
| 7 | Integration | MCP server; CycloneDX and SARIF output | 3–5 days |
| 8 | Breadth | Second system (rauthy): done 2026-12-08, see `pilot-2-rauthy.md` | 2–4 weeks each |
| 9 | Measurement | Answer sheets and gradings on two systems: done 2026-12-08, see `measurement-sprint-9.md` | |
| 10 | Tracing from sources to sinks | Sources table, value-flow graph, forward following, header, query and log sinks: done 2026-12-08, see `measurement-sprint-10.md`. Not done: moving the older detectors onto the graph; body, database and cache sinks | |
| 11 | Held-out grading | Done 2026-12-08: 0 of 29 found, see `ground-truth/heartwood-grading.md` | |
| 12 | To be decided | | |

## 7. Estimate

Version 0.1: about 1–2 weeks of working sessions, assuming I write the code and the owner reviews and runs it. Milestone 3 is the most likely to overrun within 0.1; milestone 6 overall.

## 8. Acceptance tests for version 0.1

Run against nostr-rs-relay at `dbf922f`, target ML-DSA-44. Expected values are those both pilot assessors agreed on.

| # | The engine must report | Expected |
|---|---|---|
| A1 | Fixed-size parse of signature and key | `src/event.rs:360`, `362`; margins −4,712 and −2,560 hex characters; Conditional while the known-types row for the library type is unverified, Provisional once a person has verified it |
| A2 | `unwrap()` on signature parse | `src/delegation.rs:116`, in the incidental list and as a finding |
| A3 | Default limit contradiction | `src/config.rs:328-330` gives 262,144; `config.toml` gives 131,072; Contradictory |
| A4 | Follow-list capacity | 96 and 46 entries |
| A5 | Authors per subscription request | 99 |
| A6 | PostgreSQL account key | Fits ML-DSA-44 narrowly; violated for ML-DSA-65 and 87; Conditional on the default index limit |
| A7 | PostgreSQL text tag index | Flagged at ML-DSA-44 |
| A8 | Public key in URL | 2,640 bytes; Conditional |
| A9 | NIP-05 response cap | `src/nip05.rs:227`; about 397 names |
| A10 | False lead handled | `len() == 64` at `src/repo/sqlite.rs:208` reported as a lead with no crypto object tied to it, not as a finding |
| A11 | RSA packages | Attributed to `sqlx-mysql`; not built |
| A12 | TLS stack | `rustls` 0.21.12 via `hyper-rustls`; `ring` only for the PostgreSQL connection |
| A13 | Ledger | 57 files, all accounted for |
| A14 | Deferred classes | I5–I12 and I14 listed as deferred |
| A15 | No Established findings | Zero, before any human check is recorded |
| A16 | Repeatable | Two runs give byte-identical `record.json` |

A4, A5, A7 and A9 need the engine to know which message or column a key sits in. Where that cannot be done without milestone 6, version 0.1 reports a stop and the test moves to milestone 6.

**Caution:** the expected values come from two AI readings, not from running the relay. If a ground-truth run contradicts one, the test changes.

## 9. Risks

| Risk | Response |
|---|---|
| Tracing proves much harder than pattern matching | Version 0.1 does not depend on it; stops are reported |
| The engine is tuned to one codebase | Planted controls; synthetic fixtures; a second system before any claim of generality |
| Default limits or sizes are wrong | Every such finding is Conditional and names its table row; tables carry a verified flag |
| Scope creep | Section 2 is the contract for 0.1 |
| Method changes after engine work starts | The vocabulary lives only in `qs-model` and `qs-data` |
| Provisional status proves unworkable (pqtrace O-12) | Status logic is one function in `qs-calc` |

## 10. Decisions needed from the owner

Work on milestone 0 can continue without these. Milestone 1 needs the first two.

1. **Go-ahead to write engine code** (milestone 1). The standing instruction has been methodology first.
2. **Copyright holder name** for the LICENSE file.
3. **Engine and command name.** Default if not decided: QuantumSchema, command `quantumschema`.
4. **Ground truth.** Permission to build and run the relay's code, and whether before or during milestone 5.
5. **SQL reader.** Default: hand-written. Alternative: an Apache-2.0-only library.

## 11. Tech stack

Licences are as I recall them and are confirmed when each crate is added (section 5.5).

| Layer | Choice | Why |
|---|---|---|
| Language | Rust, stable toolchain (1.100 is installed) | One static binary; strong parsing libraries; the first target language is Rust |
| Project layout | Cargo workspace, nine crates (section 5.2) | Keeps the method's vocabulary in two crates |
| Rust source parsing | `syn` with `proc-macro2` span locations | Full syntax tree with line numbers; no need to build the target |
| Folder walking | `walkdir` or `ignore` | Deterministic ordering, ignore lists |
| Manifest and lock file | `toml` + `serde` | Both files are TOML |
| SQL | Hand-written reader | Only table, index and constraint definitions are needed |
| Data tables | TOML files compiled into the binary | Sizes and limits are reviewable as plain text, versioned with the tool |
| Record | `serde_json`, sorted keys | Byte-identical output |
| Schema | JSON Schema file, validated in tests (`jsonschema`, development only) | Other tools can read the record |
| Hashing | `sha2` | Evidence records |
| Documents | Plain Rust formatting functions, no template engine | Fewer dependencies; output is simple tables |
| Command line | `clap` | Standard |
| Errors | `thiserror` in libraries, `anyhow` in the CLI | Standard |
| Tests | `cargo test`; `insta` snapshots for documents (development only) | Catches unintended output changes |
| Quality gates | `cargo fmt`, `cargo clippy`, `cargo deny` | `cargo deny` enforces the licence rule automatically |
| Version control | git, local repository to start | The project folder is not yet a repository |
| MCP | A small JSON-RPC layer over stdio, written in `qs-mcp` on `serde_json` | Decided at milestone 7: the server answers four methods; an SDK would bring a runtime and a licence to check |
| Exports | CycloneDX and SARIF written as JSON by hand in `qs-export` | Both are JSON formats; no library needed |
| Later: more languages | tree-sitter grammars | One parsing approach for many languages |

Not used: a database, a web server, a network connection, or any AI model inside the engine. The engine runs offline.

## 12. Sprints

One-week sprints. Each ends with a demo on the relay, tests passing, and the owner's review. Sprint 1 starts when decisions 1 and 2 in section 10 are made.

| Sprint | Goal | Work | Demo at the end |
|---|---|---|---|
| **0** (2–3 days) | Formats fixed | JSON schema; `decisions.toml` layout; five document templates; expected values as a data file; git repository; licence file | A hand-written record for three relay findings validates and renders |
| **1** (done 2026-12-08) | It runs and sees everything | Milestones 1 and 2: workspace, model, data tables, ledger, inventory, `assess` and `check` | `assess` on the relay: 57 files accounted for; inventory lists the crypto packages with parents and built status (tests A11, A12, A13) |
| **2** (done 2026-12-08) | It finds limits | Milestone 3: fixed-size parses, unwrap-on-parse, constants, configuration, SQL, embedded keys | Record contains the sites and constraints for A1, A2, A3, A6, A8, A9 |
| **3** (done 2026-12-08) | It produces the report | Milestones 4 and 5: arithmetic, statuses, documents, decisions merge, `selftest`, comparison with both pilot reports | Full report on the relay; acceptance results; measured miss rate. **Version 0.1** |
| **4** (done 2026-12-08) | It follows data, first step | Table rows verified against their sources. Milestone 6 begun: fields a parse reads; fields compared with them through direct calls; where such a field is bound to a query, logged or formatted; list capacity | A5: the authors list is traced without a hint and 99 is computed, reported in a stop because the limit that bounds it is not traced (#55). A7: its index is a stop, no longer silent. A4 cannot pass without the protocol's rule that a tag holds a key (#54): owner's decision. A9 not started |
| **5** (done 2026-12-08) | It ties limits to lists | Protocol table (owner's decision on #54); a limit followed from its definition to the check and down to the list (#55); library-limits table (#62); capacity findings (#60) | A4 and A5 are conditional findings: 96 and 46 p tags, 99 authors. Self-test 20 planted, 2 missed |
| **6** (done 2026-12-08) | It follows data to storage | Query parameter to column (#56) with `.bind` and `params!` (#57); entries of a list (#67); tag values in the protocol table (#68); ALTER TABLE (#71); a document known by its URL (#63); detectors inside macros (#64) | A7 and A9 are conditional findings: 2,640 bytes (64 to spare) for an a tag in the tag value index; 398 names under the NIP-05 cap. Self-test 25 planted, 2 missed. Open: results of functions (#58), an index entry of several columns (#71), #73 |
| **7** (done 2026-12-08) | It plugs in | Milestone 7: MCP server on a small JSON-RPC layer of its own, seven read-only tools (#75 to #79); CycloneDX 1.6 (#80) and SARIF 2.1.0 (#81), validated against the published schemas (#82) | An assistant calls the engine and explains a finding: done on 2026-12-08 on the pilot system's record. A separate assistant session with this server as its only tools made six calls (summary, coverage, findings and stops of one file, two findings explained) and gave the sizes, margins, status, assumptions and coverage as the record holds them. One run, one question; it showed that the lines to read are short of what a traced finding rests on (#86). Open: one asset per algorithm (#84) |
| **8** (done 2026-12-08) | It generalises, in part | Second system, rauthy (#87): workspace (#88), system name (#89), units in limit names (#90), sizes from the protocol table (#91), tables made from a query (#92), a token's length limit (#93), package rows (#95), grouped stops (#96) | Report on a system the engine was not built against: `pilot-2-rauthy.md`. First run 1 finding, a false lead; after the sprint the token limit is found, 3,778 characters to spare with ML-DSA-65. No hand-made ground truth for this system. Open: #94 |
| **9** (done 2026-12-08) | It is measured | Grading rules (#99); answer sheets for a third system, the Svix server (#100), and for rauthy (#101), by readers that had not seen the engine; gradings (#102, #103); report (#104). Two defects fixed (#105, #106) | `measurement-sprint-9.md`: 0 of 16 found on the system never seen, 1 of 17 on rauthy. Causes recorded as #107 to #112. The second language is set aside until the owner decides between rebuilding the tracing from sources and sinks and narrowing the claim |
| **10** (done 2026-12-08) | It follows what the system makes | Design (#115); sources table (#116) and source sites (#117); value-flow graph (#118); forward following (#119); header, query and log sinks, another party's default limit, growth with no limit (#120, #109, #111); known-type rows (#107); held-out sheet written first (#114) | Both sheets graded again (#121): 3 of 33 found, was 1; the two systems are no longer unseen |
| **11** (2026-12-08) | The held-out grading | Run once on the fourth system at the owner's request | 0 of 29 found, 1 partly: `ground-truth/heartwood-grading.md`. The follower never started: no table row for the system's library, and a path form the engine does not expand |
| **12** (done 2026-12-13) | An assistant carries out the method, the engine checks | Owner's decision after the held-out grading. Protocol first (#137, `assisted-assessment.md`); origin of a fact and route of a site in the record (#138, #139); gather and conclude apart (#140); a session with reading through the engine (#141), the rule of citation (#142), the inventory step (#143), sites, limits and stops (#144), obligations and finish (#145), a journal (#146); `assist` and `call` (#147) | A run by hand on Heartwood: one finding where the engine alone had none (`worked-run-sprint-12.md`). Not a measurement |
| **13** (done 2026-12-16) | An assistant follows the method itself | Owner's decision of 2026-12-16, in place of the measurement: a server for all ten stages, any language, no engine pass. Specification (#159, `method-server.md`); reading and citing shared (#160); the method as a table (#161); state and recording (#162); gating (#163); sizes (#164); documents (#165); protocol, command and sign-off (#166); a run by hand (#167) | `worked-run-sprint-13.md`: taken through stage 6 for one use of a made-up Python service. Not a measurement |
| **14** (done 2026-12-17) | What the first real run showed | An assistant assessed a small public C project with the server; its claims were spot-checked by reading, and the run is not a measurement. Four changes: a private key as its seed (#169), a challenge that changes or disproves a finding takes effect (#170), findings listed by the limit they break (#171), a few questions at a time (#172) | On the saved run, 16 findings are shown as 6 limits |
| **15** (done 2026-12-17) | It is measured | A fresh assistant on three unseen public systems, with and without the server, against sheets written apart and marked blind (#156). Rules first: `fair-test/README.md` | Not passed: 42 of 45 found, no wrong claim, no decision made for a person, but the same assistant without the server found 44: `fair-test/RESULTS.md` |
| **16+** | Decided by the owner | | |

Buffer: sprint 2 is the likeliest to spill into sprint 3. If it does, version 0.1 lands at the end of sprint 4 and the rest moves by a week.

Ground truth (building and running the relay) fits in sprint 3 if permitted; it is not on the critical path for 0.1.
