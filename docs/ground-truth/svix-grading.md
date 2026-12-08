# Grading: the engine on the Svix server

| | |
|---|---|
| Answer sheet | `svix.md`, 16 entries, committed before the run |
| Engine | as merged at the end of sprint 8, with no change between the sheet and the run |
| Run | 2026-12-08, `assess server/ --name svix-server`, targets ML-DSA-44, 65 and 87 |
| Rules | `README.md` in this directory |

## Result

| | All entries | Size entries |
|---|---|---|
| Counted | 16 | 9 |
| Found | **0** | **0** |
| Partly found | 0 | 0 |
| Missed | 16 | 9 |
| Findings in the record | 0 | |
| False alarms | 0 | |

The engine reported no finding on this system. No entry was struck from the sheet: the locations of G-1, G-3, G-4, G-5, G-6, G-7 and G-9 were opened and say what the entries say, and all 119 cited lines exist at the commit. The other entries' locations were not all read by the grader; nothing depends on them, since no entry is graded as found.

The self-test on the same run reported 17 cases planted and 2 missed.

## What the record does hold

- **Inventory.** 51 packages; `ed25519-compact`, the package that signs webhooks, is listed and marked built. 41 are "built: unknown". A package in the inventory is not a place, by the rules.
- **11 limits found by name**, each a stop that says what it bounds was not traced. None is at a place the sheet counts as an impact. Three are on the sheet's list of limits that bound no key (`KEY_SIZE_MAX`, `HEADER_MAX_LENGTH`, `RESPONSE_MAX_SIZE`); the engine did not claim they do, so they are not false alarms.
- **Two of the eleven are not size limits at all**: `db_pool_max_size` and `redis_pool_max_size` are numbers of connections, recorded as 100 bytes.
- **The revision is not pinned.** The system is a directory inside a repository, and the engine looked for the repository only in that directory; the record names a hash of the file list in place of the commit.
- One stop for a statement in a test that could not be read, and one lead.

## Why each entry was missed

| Entry | What it is | Class | Size | Why the engine has nothing there |
|---|---|---|---|---|
| G-1 | Up to 11 signatures in one outbound header, no limit in the code, 8 KB at receivers | I4, I13 | yes | Signatures are followed only from a parse into a fixed-size library type. Here a signature is made, not parsed. No detector for a header, and none that sets a default limit of another party against an object |
| G-2 | Signature tag `v1`/`v1a` is a closed mapping | I9 | no | No detector for a closed list of algorithms |
| G-3 | Key-type enum, marker byte and prefixes are closed | I5 | no | The same |
| G-4 | The key is held in `ed25519_compact::KeyPair`, a fixed-size type | I1 | yes | **A missing table row.** The engine has this detector; the known-types table has no row for this package |
| G-5 | `endpoint.key` (`bytea`) holds the private key; fits | I1 | yes | The column is not indexed and not named for a key the engine knows. No finding is made for an object that fits where there is no limit |
| G-6 | The ORM declares the column `Binary(24)`; not enforced | I1 | yes | No reader for column types declared in code |
| G-7 | `endpoint.old_keys` (`jsonb`) holds up to ten old keys; fits | I1, I3 | yes | As G-5 |
| G-8 | A cache entry holds every key of an application; fits | I1, I7 | yes | No detector for a cache |
| G-9 | The API schema limits the secret to 100 characters by a pattern | I3 | yes | No reader for a length written inside a pattern, in code or in `openapi.json` |
| G-10 | The public key in a JSON response and on the command line; fits | I3, I4 | yes | As G-5: no limit, so no finding |
| G-11 | Existing endpoints keep their key type until rotated | I12 | no | Not a thing the engine looks for |
| G-12 | The token algorithms are a closed enumeration | I5, I14 | no | As G-2 |
| G-13 | A token in the `Authorization` header; fits 8 KB with margin | I4 | yes | The system does not check the token's length itself, so the rule added in sprint 8 does not apply. No default limit is set against a header |
| G-14 | The token key is PEM text in one configuration value | I5 | no | Not looked for |
| G-15 | Organisation tokens live ten years | I12 | no | Not looked for |
| G-16 | TLS depends on the image's OpenSSL | I14 | no | The packages are in the inventory; nothing is concluded from them |

## The misses by cause

| Cause | Entries | Count |
|---|---|---|
| Tracing has one starting point: a parse into a fixed-size library type. A signature that is made, or a key that is generated, starts nothing | G-1, G-5, G-7, G-8, G-10, G-13 | 6 |
| An object that fits, where no limit exists, is never reported: the engine reports limits, not growth | G-5, G-7, G-8, G-10 (also above) | 4 |
| No detector for a closed list of algorithms | G-2, G-3, G-12 | 3 |
| No default limit of another party is set against a header | G-1, G-13 (also above) | 2 |
| A table row is missing | G-4 | 1 |
| A length written in a pattern or a declared column type in code | G-6, G-9 | 2 |
| Lifecycle, configuration and dependencies: outside what the engine does | G-11, G-14, G-15, G-16 | 4 |

One miss in sixteen is a table row. The rest are things the engine has no means to see.
