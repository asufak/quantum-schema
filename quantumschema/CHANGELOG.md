# Changelog

## Unreleased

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
- Not done, each recorded as an issue: the column a query parameter goes to (#56, A7); query parameters passed without `.bind` (#57); results of functions and a second comparison step (#58); names per response (A9, #63); a parse whose type only the function's return gives (#65).
- **Self-test: 20 cases planted, 2 missed** (0.1: 12 planted, 5 missed). Read this with care: most cases now found were fixed because the self-test showed them, so the figure says the engine handles those forms, not that it misses one form in ten in general. It is still self-graded. Cases written by someone else would be a fairer measure (#41).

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
