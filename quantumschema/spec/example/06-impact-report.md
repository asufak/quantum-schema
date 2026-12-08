# Stage 6 — Impact report: nostr-rs-relay

Revision `dbf922f5c13b44e96b8509e111a96db37784b9e1` · PQ-Trace 0.4 · hand-written example 0 · **from static sources only**

Target ML-DSA-44; also ML-DSA-65, ML-DSA-87. Sizes from table `annex-c-unverified-2026-12-08`.

This page was rendered by hand from `record.json` using `templates/06-impact-report.md`, to show the format. It covers three findings and is not an assessment.

## Findings

| ID | Use | Class | Location | Object, encoding | Constraint | Target | Before | After | Margin | Status | Who fixes |
|---|---|---|---|---|---|---|---|---|---|---|---|
| F-1 | U-1 | I1 | `src/event.rs:360` | signature, hex | exactly 128 characters | ML-DSA-44 | 128 | 4,840 | −4,712 | conditional | own system |
| F-1 | U-1 | I1 | `src/event.rs:360` | signature, hex | exactly 128 characters | ML-DSA-65 | 128 | 6,618 | −6,490 | conditional | own system |
| F-1 | U-1 | I1 | `src/event.rs:360` | signature, hex | exactly 128 characters | ML-DSA-87 | 128 | 9,254 | −9,126 | conditional | own system |
| F-2 | U-1 | I13 | `src/config.rs:328-330` | public key, hex, in a list | at most 262,144 bytes | ML-DSA-44 | 3,586 items | 96 items | 96 fit | contradictory | own system |
| F-2 | U-1 | I13 | `config.toml:135` | public key, hex, in a list | at most 131,072 bytes | ML-DSA-44 | 1,790 items | 46 items | 46 fit | contradictory | own system |
| F-2 | U-1 | I13 | `src/config.rs:328-330` | public key, hex, in a list | at most 262,144 bytes | ML-DSA-65 | 3,586 items | 64 items | 64 fit | contradictory | own system |
| F-2 | U-1 | I13 | `config.toml:135` | public key, hex, in a list | at most 131,072 bytes | ML-DSA-65 | 1,790 items | 30 items | 30 fit | contradictory | own system |
| F-2 | U-1 | I13 | `src/config.rs:328-330` | public key, hex, in a list | at most 262,144 bytes | ML-DSA-87 | 3,586 items | 47 items | 47 fit | contradictory | own system |
| F-2 | U-1 | I13 | `config.toml:135` | public key, hex, in a list | at most 131,072 bytes | ML-DSA-87 | 1,790 items | 22 items | 22 fit | contradictory | own system |
| F-3 | U-1 | I1 | `src/repo/postgres_migration.rs:293-298` | public key, hex, in a primary key | at most 2,704 bytes | ML-DSA-44 | 80 | 2,640 | +64 | conditional | own system |
| F-3 | U-1 | I1 | `src/repo/postgres_migration.rs:293-298` | public key, hex, in a primary key | at most 2,704 bytes | ML-DSA-65 | 80 | 3,920 | −1,216 | conditional | own system |
| F-3 | U-1 | I1 | `src/repo/postgres_migration.rs:293-298` | public key, hex, in a primary key | at most 2,704 bytes | ML-DSA-87 | 80 | 5,200 | −2,496 | conditional | own system |

### Detail

**F-1** — The event signature is parsed into a fixed-size library type; a longer signature is rejected.
Arithmetic: Hex doubles the bytes. ML-DSA-44 signature 2,420 bytes × 2 = 4,840 characters. Limit exactly 128. Margin 128 − 4,840 = −4,712.
Rests on: the known-types row for `secp256k1` `schnorr::Signature::from_str` (exactly 64 bytes) is not verified against the library at version 0.21.3; post-quantum sizes come from an Annex C row not yet verified against FIPS 204.

**F-2** — The default message size limit in code disagrees with the sample configuration; under either, a list of public keys holds far fewer entries.
Arithmetic: Event = 160 framing + key hex + signature hex + N × (9 + key hex) − 1 characters. ML-DSA-44: 7,624 + N × 2,633 − 1 ≤ 262,144 gives N = 96; ≤ 131,072 gives N = 46. Today: 352 + N × 73 − 1 gives 3,586 and 1,790.
Both sides: 262,144 at `src/config.rs:328-330`; 131,072 at `config.toml:135`.

**F-3** — The account table's primary key is the public key as hex text; the index entry approaches or exceeds the database's limit.
Arithmetic: Index entry = 8 header + length prefix (1 up to 126 bytes, else 4) + hex characters, rounded up to a multiple of 8. ML-DSA-44: 8 + 4 + 2,624 = 2,636 → 2,640. Limit 2,704. Margin +64. ML-DSA-65: 3,920, margin −1,216.
Rests on: the default-limits row for the PostgreSQL index entry is not verified; overhead and alignment are recalled; the key text is assumed not compressed; Annex C sizes unverified.

## Incidental findings

| ID | Location | Description |
|---|---|---|
| X-1 | `src/delegation.rs:116` | `unwrap()` directly on a signature parse of external input: a malformed value panics instead of being rejected |

## Impact classes

| Class | State | Reason |
|---|---|---|
| I1, I2, I3, I4, I13 | checked | For the three example findings only |
| I5–I12, I14 | deferred | Not checked by the engine; for the assessor |

## Coverage statement

| Item | Value |
|---|---|
| Revision | `dbf922f5c13b44e96b8509e111a96db37784b9e1` |
| Method | PQ-Trace 0.4 |
| Observed sources examined | None: static only |
| Files | 57 in scope = 0 read in full + 7 in part + 0 searched + 0 skipped + 50 not examined |
| Findings | 0 established · 0 provisional · 2 conditional · 0 unresolved · 1 contradictory · 0 no impact found |
| Incidental findings | 1 |
| Stops | 1 |
| Leads | 1 (`src/repo/sqlite.rs:208`, 64 characters) |
| Tool, version, miss rate | hand-written example 0; not measured |
| Completeness | Not an assessment: an example of the format |

Sign-off (reviewer): not yet signed
