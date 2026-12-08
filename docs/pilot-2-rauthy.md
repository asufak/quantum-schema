# Second system: rauthy

Sprint 8, 2026-12-08. The engine was built against one system, a Nostr relay. This is an account of what it did on a system it was not built against, what was changed because of it, and what it still does not do there.

## The system

[rauthy](https://github.com/sebadob/rauthy), an OpenID Connect identity provider written in Rust, at commit `c653a2932c8bcb2e82a76dd03960b9ae2ac03214` (Apache-2.0). A Cargo workspace of 14 members with a Svelte front end: 1,213 files in scope.

The source was read. It was not built or run, and nothing from it is in this repository.

It was chosen because it differs from the relay where the engine has assumptions: a workspace and not one package; signed tokens and not signed events; a database schema of 30 migrations; and post-quantum signatures already in the code (ML-DSA, off by default, `access.pqc_signatures_enabled`).

## What was not done

- **No ground truth was made by hand.** For the relay, nine acceptance tests were written from a manual reading before the engine existed. For rauthy there is none. So this account can say what the engine found and what it was seen to miss; it cannot give the share of impacts it found.
- 738 of 1,213 files have no reader: the front end (280 Svelte, 112 TypeScript and 63 JavaScript files), documents and images. Cryptography in the browser, WebAuthn above all, was not examined.
- The self-test figures below are self-graded, as on the relay.

## First run, with the engine as it stood after sprint 7

| | Result |
|---|---|
| System name | `target`, the name of the directory |
| Files | 2 read in full, 459 searched, 752 not examined |
| Uses | 46 packages; all 46 "built: unknown" |
| Findings | 1, unresolved |
| Stops | 124: 104 indexed columns passed over, 10 SQL statements "could not be read", 10 limits with unknown contents |
| Self-test | 16 planted, 6 missed (2 missed on the relay) |

The one finding was wrong in substance: the column `jwks.signature` was taken for a signature by its name. It holds the name of the signing algorithm.

Nothing was reported about the system's central object, the signed token, although the limit on its length was found as a bare limit.

## What the run showed, and what was done

| Found on rauthy | Issue | Done in sprint 8 |
|---|---|---|
| Both pilot systems are called `target` | #89 | The name comes from the root package; `--name` sets it; a workspace root without a package says where its name came from |
| A workspace: no package is known to be built | #88 | Member manifests are found from the workspace's patterns, read and marked read; dependencies inherited from the workspace are resolved. A pattern the reader does not know is a stop |
| `upload_limit_mb = 10` recorded as 10 bytes | #90 | A limit whose name states a unit is counted in bytes, and the finding says which reading was taken |
| Self-test cases found on the relay were missed here | #91 | The cause was not name collisions, as first thought: the size of a key today came only from a library parse in the system, and rauthy has none for the planted protocol. The protocol table now gives the size where the system does not, and the finding says so |
| `CREATE TABLE … AS SELECT` in tests reported as unreadable | #92 | Recognised as a table made from a query: nothing to read, nothing left unread |
| Ten cryptographic packages had no row and left no trace | #95 | Thirteen rows added. The coverage statement now says that the package table is a closed list and that a package outside it is not seen |
| The token length limit was not tied to the token | #93 | See below |
| 104 stops bury the others | #96 | In the flow map, four or more stops for one reason in one file are one row with every id. The record is unchanged |
| `jwks.signature` holds an algorithm name | #94 | Not done |

## The token length limit

rauthy refuses a token longer than `access.token_len_limit` (8,192 characters by default) before it takes it apart (`src/jwt/src/token.rs`, lines 127 and 139). Nothing at the check says that a signature is inside the value. The form does: a JSON Web Signature in compact form is header, payload and signature, each base64url without padding, joined by two dots (RFC 7515, sections 2 and 7.1, read at the source).

The engine now ties the two when one function compares a value's length with a limit and splits the same value on `.`, and a name there says the value is a token. Host names are split on dots too, so the name is required.

| Target | Signature | In base64url | With two separators | Left under 8,192 |
|---|---|---|---|---|
| ML-DSA-44 | 2,420 bytes | 3,227 characters | 3,229 | 4,963 |
| ML-DSA-65 | 3,309 bytes | 4,412 characters | 4,414 | 3,778 |
| ML-DSA-87 | 4,627 bytes | 6,170 characters | 6,172 | 2,020 |

The finding is conditional. It counts the signature and the separators only: what is left is the room for the header and the claims, and whether they fit is not computed. The size today is given as not known, because the algorithm that signs a token is chosen when the system runs.

One figure can be checked against the system itself. A comment in rauthy's source (`src/data/src/rauthy_config.rs`, line 60) gives "a 4412 character signature" for ML-DSA-65. The engine's figure is the same, reached without reading that comment.

The same limit appears twice in the record, once from the code's default and once from `config.toml`, so there are two findings with the same arithmetic.

## Second run, at the end of sprint 8

| | First run | Second run |
|---|---|---|
| System name | `target` | `rauthy`, given with `--name`: the workspace root has no package to take it from |
| Files read in full | 2 | 16 |
| Files not examined | 752 | 738 |
| Packages recognised | 46 | 56 |
| Packages known to be built | 0 | 10 |
| Findings | 1 unresolved | 1 unresolved, 2 conditional (the token limit) |
| Stops | 124 | 113 |
| Rows in the flow map's stop table | 124 | 31 |
| Self-test | 16 planted, 6 missed | 17 planted, 2 missed |

The two cases still missed are the two missed on the relay (#24, #73).

## What the engine still does not do on this system

- **46 of 56 packages are "built: unknown".** They are reached only through other packages, and the lock file does not show whether such a dependency is optional. The feature-gate table has rows for one package's children only.
- **All workspace members are taken to be built.** Which members a given binary links is not worked out. The coverage note says so.
- **The unresolved finding on `jwks.signature` is a false lead** (#94). Settling it needs the write to that column to be traced to an algorithm name, which is not done.
- **Keys at rest are not found.** `jwks.jwk` is a `bytea` column that holds the stored key, an ML-DSA one among them when enabled. It is not indexed and its name is not one the engine knows. Storage growth (class I3 of the method) has no detector.
- **104 indexed columns are still stops.** Grouping changed how they are shown, not how many there are. None declares a maximum length, so none can be settled from the schema; settling them needs the writes to each column to be traced, and on this system the engine traced none.
- **Nine other limits are bare limits**: what they bound was not traced. Among them is the constant that holds the token limit's default, a second name for the limit that was tied.
- **The token limit is tied only where the check names its limit.** A limit handed in as a parameter is a stop. On rauthy the check names it.
- **Nothing was found about the JWKS document, token signing, WebAuthn, TLS or the encrypted cookies.** The engine has no detector for a published key set, and its tracing starts from a library parse into a fixed-size type, of which this system has none.

## What this says about the engine

On the system it was built against, the engine reports 24 findings. On the first system it was not built against, it reported one finding, and that one was a false lead. After a sprint of fixes it reports the one impact that was looked for and confirmed by hand, the token limit, and it is plainer about what it did not examine.

That is the honest size of the claim: the engine's detectors cover the forms its author has seen. Each new system so far has needed new rows and new forms. The self-test does not measure this, since its cases are written by the same author after the detectors.
