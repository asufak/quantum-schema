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
- **List capacity.** A traced list of keys gets the cost of an entry and how many fit under each byte limit found, in a stop. It is not a finding, because which limit bounds the list is not traced. On the pilot system: an author entry is 67 characters today and 2,627 with ML-DSA-44, and 99 fit under 262,144 bytes, the figure of acceptance test A5.
- Parse sites record what they parse (`subject`). New optional field in the record schema.
- Not done, each recorded as an issue: p tags per event (A4) need the protocol's rule that a tag holds a key (#54); the limit that bounds a list (#55); the column a query parameter goes to (#56); query parameters passed without `.bind` (#57); results of functions, second steps of comparison, inline format captures (#58).
- **Self-test: 16 cases planted, 1 missed** (0.1: 12 planted, 5 missed). Read this with care: every case now found was fixed because the self-test showed it, so the figure says the engine handles those sixteen forms, not that it misses one form in sixteen in general. It is still self-graded. Cases written by someone else would be a fairer measure.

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
