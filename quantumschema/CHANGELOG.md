# Changelog

## Unreleased

- **The method is now called pqtrace** (it was PQ-Trace). Documents, records and conformance levels carry the new name. Assessments and records made under the old name still open.
- **The method server was tested on three unseen systems and did not pass** (`docs/fair-test/RESULTS.md`): it found 42 of 45 breaks with no wrong claim, and the same assistant without it found 44.
- **Method server, after its first run on a real system.** The impact report lists the limits that break, each with the findings under it, so that one buffer met by three objects is not read as three problems.
- A private key is also worked out as its seed (32 bytes for ML-DSA, 64 for ML-KEM), beside the finding on the expanded form.
- A challenge that changed a finding must name the corrected one, which then holds in its place. A finding that did not survive its challenge is withdrawn. Work saved with such a challenge is told what is missing.
- The status gives at most three questions for the person at a time. A question about the planning horizon is answered by the reduced path, and one asked for every use closes when each has its answer.
- **The method served to an assistant.** `quantumschema method serve <system> --out <directory>` serves all ten stages of PQ-Trace over the Model Context Protocol, for a system in any language and without the engine's detectors. Twelve tools: where the assessment stands, the guide to a stage, reading, recording, sizes, completing a stage, writing the ten documents. Specification: `docs/method-server.md`.
- Each use carries its own stage. A stage is completed only when its checkable exit criteria hold; planning waits for a person's stages, and nothing is executed on an unsigned stage.
- A person's decision is refused unless a person is named; the assistant records a question instead. `quantumschema method sign` is run by a person in a terminal. No tool signs.
- Size findings are computed from a recorded step and limit. On an assumed target or a default limit they are Conditional.
- A file changed since the assessment began is neither served nor cited. This holds for `assist` as well.
- Run by hand on a made-up Python service (`docs/worked-run-sprint-13.md`, `examples/token-service`). Not measured (#156).
- **An assessment carried out by an assistant and checked by the engine.** `quantumschema assist <system> --target <algorithm> --out <directory>` serves a session over the Model Context Protocol. The engine's own pass runs first. The assistant then reads the system through the server and states uses, sites, routes, limits and stops; the engine checks each against the code, supplies every post-quantum size and does the arithmetic. Protocol: `docs/assisted-assessment.md`.
- A stated fact must cite lines the server showed in the session and quote text that is on them, or it is refused. The engine hashes the lines itself.
- Four steps (inventory, sources, trace, limits), each with obligations: every direct dependency the package table does not know is classified, every use has a site or a stop, every source is followed somewhere or stopped, every place reached has a limit or the statement that none was found. `finish` refuses while anything is owed.
- The ledger says read in full, read in part with the lines, or searched, from what the server showed.
- Accepted calls are kept in `journal.jsonl`. A session continues from it, and the same journal on the same revision gives the same record.
- `quantumschema call` makes one call and exits, for an agent with a shell and no protocol client.
- Record: `origin` on evidence and stops (the engine or an assistant), `sites[].route` (the site an object comes from and the lines between), `assisted`. All optional; earlier records read unchanged. A finding lists the lines of the route among the lines to read. Every document of an assisted record says so under its title.
- Not measured. On a system already seen, driven by hand, the session produced one finding where the engine alone had none (`docs/worked-run-sprint-12.md`). Whether an assistant using it finds what a reader finds is to be measured on an unseen system (#156).
- Not done: side paths (#152); marking an engine stop as answered (#153); withdrawing a fact (#154); telling test-only dependencies apart (#149).
- **Tracing rebuilt from sources to sinks.** A table of library calls that make a key or a signature (`sources.toml`; first rows `ed25519-compact`, read at 2.6.0 and 2.6.1). A value-flow graph for every function. Each made or parsed object is followed forward through encoders, format macros, closures, buffers written through an argument, fields, and the system's own functions, to a header, a query parameter or a log line.
- A header is measured against the common 8,192-byte default, and the finding says the limit is another party's. An object that reaches a place nothing bounds is a finding about growth (class I7).
- Where the follower has no rule the value is a stop that names the call and gives the steps that led there.
- New optional field `sites[].today`: the object's size at a site, from the call that makes it.
- Known-type rows for `ed25519-compact`. A parse whose type came in by `use library::*` is found.
- Graded again on the two systems of sprint 9, which are no longer unseen: 3 of 33 entries found (was 1), 4 partly found (was 1), no new false alarm. Account in `docs/measurement-sprint-10.md`.
- Not done: the older detectors still run beside the follower and were not moved onto the graph. Calls are resolved by name and number of arguments; types are used only where written. No sink yet for a serialised struct, a database call through a macro, or a cache. The self-test has no case for the follower.
- **Measured against answer sheets** (`docs/ground-truth/`, report in `docs/measurement-sprint-9.md`). On a system the engine had never been run on, with a sheet written beforehand by a reader that had not seen the engine: **0 of 16 impacts found**, no false alarm. On the second system, after a sprint of fixes for it: 1 of 17 found, 1 false alarm in 2 findings. The self-test on the same runs reports 2 of 17 planted cases missed; it does not measure what the engine misses on a real system.
- A system that is one directory of a repository is pinned to the repository's commit, and the record names the directory (new optional field `system.directory`).
- The size of a pool, a queue or a batch is no longer recorded as a limit in bytes.
- **`quantumschema export cyclonedx|sarif <dir>`** writes the record as CycloneDX 1.6 (packages, what they provide, keys and signatures with their sites) and as SARIF 2.1.0 (findings and stops as results). An export holds less than the record, never more. Both validate against the published schemas for the example and the pilot system, checked with `spec/tools/check_export.py`. SARIF's kind and level are set from status and margin by a table in the read-me.
- Not done: one asset per algorithm in CycloneDX; the inventory names what a package provides as one entry (#84). Whether a code host displays the SARIF results that are not failures has not been tried.
- **`quantumschema mcp <dir>`** serves a record to an assistant over the Model Context Protocol: seven read-only tools (summary, coverage, findings, one finding explained, stops, sites, inventory). It reads the record and nothing else, and does not run an assessment. Text the record quotes from the examined system is marked as data in the session's instructions and on every result.
- **Table rows verified against their sources**, each with the place it was read: the seven `secp256k1` rows at 0.21.3, the three ML-DSA size rows (FIPS 204, Table 2), the PostgreSQL b-tree index-entry limit and layout (17.0 source), the RFC 9110 URL figure, and the `sqlx` 0.8.6 feature gates for MySQL and PostgreSQL. Read by the assistant that wrote the engine, not by a second person.
- A known-type row is verified per crate version. A constraint is verified only when the system locks one of the versions read.
- Fixed-size parse findings that rest only on verified rows are now **provisional**. On the pilot system: 4 provisional, 4 conditional, 3 contradictory.
- Corrected: the index-entry finding said the value is not compressed in the index. PostgreSQL does try to compress large index values; the entry is counted uncompressed and the finding says so.
- The RFC 9110 figure of 8,000 octets is a floor implementations are asked to support, not a ceiling; the row is no longer marked hard.
- **Indexed columns that could hold a key but are not named as one are stops**, where the database limits index entries. The tag value index of acceptance test A7, passed over in silence by 0.1, is now reported that way. On the pilot system: 17 stops, was 7.
- Found now: a fixed-size parse through a type alias; size limits in YAML files; a length compared with a constant of the same file; a key joined to a URL that ends with its query parameter.
- **Tracing, first step.** A field is tied to a key or signature when a library parse reads it, or when it is compared with such a field, in one function or through direct calls between the system's own functions. Patterns that name a type and methods that hand out a field are followed. Each such field is a site that says how it was reached.
- A traced field is followed to where it is bound to a database query, logged or formatted. Which column a query parameter goes to is not worked out.
- **List capacity.** A traced list of keys gets the cost of an entry and how many fit under each byte limit found, in a stop. Where no limit is tied to the list it stays a stop (see capacity findings below). On the pilot system: an author entry is 67 characters today and 2,627 with ML-DSA-44, and 99 fit under 262,144 bytes, the figure of acceptance test A5.
- Parse sites record what they parse (`subject`). New optional field in the record schema.
- **Protocol table.** A struct with the fields of a protocol message gets the lists the protocol says it holds. First rows: the Nostr event and its p tag, read in NIP-01 and NIP-02 at a named commit. The engine does not read this from the code; the site says it comes from the table.
- **A size limit is tied to the list inside the message it bounds**, in two ways. Where the system checks the length itself: from the limit's definition, through the calls that pass it, to the comparison, to the type the same text is parsed into, down to the list. Where the system hands the limit to a library: through a new **library-limits table** (first row: tungstenite `WebSocketConfig.max_message_size`, read in the 0.17.3 source), applied only when the lock file holds the crate. Each constraint carries the chain in words (`basis`, new optional field) and says what was taken on trust.
- **Capacity findings (I4).** A tied list is a finding: cost of an entry before and after, and how many fit, after the single keys and signatures of the same message are taken off. Always conditional. On the pilot system acceptance tests **A4 and A5 are now findings**: 96 p tags per event at the code's limit and 46 at the documented one; 99 authors per request. 17 findings (4 provisional, 10 conditional, 3 contradictory), 15 stops.
- Code inside macros such as `tokio::select!` is read when following values. The detectors still skip it (#64).
- A tied list whose entry size is not known is a stop, not silence.
- The record names the versions of the protocol and library-limits tables.
- **A value is followed to the column it is written to.** The query's text says which column each bound value goes to: an INSERT with a column list, or a comparison with `=`; values bound with `.bind` or passed in a `params!` list; the text as a literal or held in a local. A traced key written to a column that is in an index, a primary key or a unique constraint makes the column a site whatever its name, in place of the stop that said it was passed over.
- **Entries of a list are followed** through `for x in list` and `x[1]`, and the protocol table says what stands there: the value of a p tag is a key; the value of an a tag is `<kind>:<key>:<d>`, counted at its shortest. A key inside a longer value is counted with the rest of the value in a PostgreSQL index entry.
- **A document known by its URL.** The NIP-05 names document, read as untyped JSON, is recognised by the path of its URL (protocol table, read in NIP-05). A limit defined inside the function that requests it is tied to its entries; that the limit is applied to the body is taken on trust and said.
- `ALTER TABLE … ADD` of a column, a primary key or a unique constraint is read. An index over several columns is still counted for one column, with that stated (#71).
- Detectors read the blocks of code inside macros such as `tokio::select!`. Names written inside a format string (`{name}`) are uses of the value.
- On the pilot system acceptance tests **A7 and A9 are now findings**: an a tag's value in the index on `tag.value` is 2,640 bytes at its shortest with ML-DSA-44, 64 under the limit, and over it with ML-DSA-65; 398 names fit under the NIP-05 cap. The SQLite code is followed too. 79 sites, 24 findings (4 provisional, 17 conditional, 3 contradictory), 13 stops.
- The code does not look at which tag it is storing and the engine does not evaluate conditions around a use: sites made from a tag's value say that whether that kind of value reaches the line was not checked.
- Not done, each recorded as an issue: results of functions, a second comparison step, types of locals (#58, and `event.delegated_by` in #24); an index entry of several columns (#71); a document's limit defined outside the function that fetches it (#73).
- **Second system.** The engine was run on rauthy, an OpenID Connect provider it was not built against. The account, with what it still does not do there, is in `docs/pilot-2-rauthy.md`. First run: one finding, a false lead. What follows in this list up to the self-test came from that run.
- **A length limit on a signed token is tied to the signature inside it.** A function that compares a value's length with a limit and splits the same value on `.` handles a JWS in compact form, if a name there says so (protocol table, read in RFC 7515). The finding counts the signature in base64url and the two separators; what is left is the room for header and claims. Always conditional. New encoding `base64url`. The size today in a size row can be `null`, not known: a record written by this version may not read in a tool that expects a number there.
- **Cargo workspaces.** Member manifests are found from the workspace's patterns and read; inherited dependencies are resolved. All members are taken to be built, and the coverage note says so.
- The system is named after its root package, or by `--name`; it was named after its directory.
- A limit whose name states a unit (`upload_limit_mb`) is counted in bytes, and the finding says which reading was taken.
- Where the system has no library parse for a protocol's keys, the size today comes from the protocol table and the finding says so.
- `CREATE TABLE … AS SELECT` is no longer reported as a definition that could not be read.
- Thirteen package rows added. The coverage statement now says the package table is a closed list: a cryptographic package outside it is not seen and leaves no trace.
- In the flow map, four or more stops for one reason in one file are one row that gives every id. The record still holds each stop.
- Not done: a column named for a key that holds something else (#94); packages reached only through other packages stay "built: unknown"; no hand-made ground truth exists for the second system, so no share of impacts found can be given for it.
- **Self-test: 26 cases planted, 2 missed** (0.1: 12 planted, 5 missed). Read this with care: most cases now found were fixed because the self-test showed them, so the figure says the engine handles those forms, not that it misses two forms in twenty-six in general. On the second system, before any fix, 6 of 16 were missed. It is still self-graded. Cases written by someone else would be a fairer measure (#41).

## 0.1.0 (2026-12-08)

First version that produces a report. Implements PQ-Trace 0.4 for Rust systems, from static sources only.

### What it does

- **Ledger.** Lists and hashes every file inside the boundary. The counts add up: in scope = read in full + read in part + searched + skipped + not examined.
- **Inventory.** Reads `Cargo.toml` and `Cargo.lock`. Lists each package that performs cryptography with the dependency that brings it in and whether it is built, not built or unknown.
- **Sites and constraints.** Fixed-size parses into known library types; size limits in constants, defaults and configuration files; key columns in primary keys, unique constraints and indexes; keys in URL query strings. Length checks equal to a classical size are leads, never findings. Test code is ignored.
- **Findings.** For each site and constraint, the size of the target's object before and after, the margin, and the arithmetic in words, for the main target and each further one. PostgreSQL index entries and URLs are computed with their overhead. Two values for one limit are a contradictory finding. A limit whose contents were not traced is a stop.
- **Documents.** The five PQ-Trace documents, written from `record.json` and `decisions.toml`. `render` writes them again after a person has filled in the decisions.
- **Self-test.** Plants twelve cases in a copy of the system and records the miss rate, marked self-graded, in the coverage statement.
- **Commands.** `assess`, `render`, `check`, `selftest`.

### What it does not do

- **It establishes nothing.** That status appears only after a named person's check, recorded in `decisions.toml`.
- **It traces nothing.** An object is not followed from where it is parsed to where it is stored, sent or embedded. Capacity under a limit (how many keys fit) is not computed.
- **No table row is verified** against its primary source. Every computed finding is therefore conditional and says what it rests on.
- Impact classes other than I1, I3 and I4 are deferred to the assessor.
- Rust only. One manifest and lock file at the root.

### On the pilot system (nostr-rs-relay at `dbf922f`)

- 57 files: 2 read in full, 35 searched, 20 not examined.
- 36 cryptographic packages: 5 built, 3 not built, 28 unknown.
- 11 findings: 8 conditional, 3 contradictory. 7 stops. 1 incidental finding.
- Self-test: 5 of 12 planted cases missed.
- Acceptance tests A1 to A16: A1, A2, A3, A6, A8 and A10 to A16 pass with the expected values. A4, A5 and the capacity part of A9 are reported as stops. A7 is not reported at all.

The expected values came from two AI assessors reading the code. The relay has not been built or run, so none of this is confirmed by ground truth.
