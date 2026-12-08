# Changelog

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
