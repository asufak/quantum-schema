# Second grading: the engine on the Svix server, after the tracing was rebuilt

| | |
|---|---|
| Answer sheet | `svix.md`, 16 entries, unchanged since sprint 9 |
| Engine | branch `sprint-10/sources-and-sinks` at its last commit before this document |
| Run | 2026-12-08, `assess server/ --name svix-server`, targets ML-DSA-44, 65 and 87, as in the first grading |
| Rules | `README.md` in this directory, unchanged |
| First grading | `svix-grading.md`: 0 of 16 |

## This is not a blind result

The rebuild was designed with this system's signing code open, its tests are shaped like that code, and eight faults were found and fixed by running the engine on this system and on rauthy during the sprint. G-1 and G-4 are the entries it was aimed at. The figure below says the rebuild does what it was built to do here. It does not say how the engine does on a system it has not seen: that is what the held-out sheet is for.

## Result

| | All entries | Size entries | First grading |
|---|---|---|---|
| Counted | 16 | 9 | 16 / 9 |
| Found | **2** (G-1, G-4) | **2** | 0 |
| Partly found | 1 (G-5) | 1 | 0 |
| Missed | 13 | 6 | 16 / 9 |
| Findings in the record | 3 | | 0 |
| False alarms | 0 | | 0 |
| Duplicates | 0 | | |

The self-test on the same run: 26 planted, 2 missed. No planted case exercises the new tracing.

## The entries that changed

| Entry | Grade | What the record has |
|---|---|---|
| G-1 Signatures in one outbound header, 8 KB at receivers | **Found** | F-2 and F-3, at `worker.rs:222` and `:226`, the two lines where the header is set under its two names. The signature is followed from the signing call at `core/types/mod.rs:830` through Base64, the format macro and the join, across three functions. Limit: the 8,192-byte default, said to be another party's. Entries that fit: 92 today, 2 with ML-DSA-44, 1 with ML-DSA-65, 1 with ML-DSA-87. The sheet: breaks at 3 keys, at 2 and at 2 |
| G-4 The key is held in a fixed-size library type | **Found** | F-1 at `core/cryptography.rs:25`: private key, exactly 64 bytes, against 2,560 / 4,032 / 4,896. The sheet has the same figures. The row was read in the library's source at both locked versions; the sheet's reader had not read the library |
| G-5 `endpoint.key` holds the private key | Partly found | Two stops at lines the entry names for the byte layout (`core/types/mod.rs:769`, `core/cryptography.rs:78`) say a private key was followed there and no further. Nothing about the column |

### Where the figures for G-1 differ

The sheet counts 92 characters per signature today: a four-character tag `v1a,` and 88 of Base64. The finding counts 89: the Base64 and the one comma written in the format string. The tag itself is a value chosen when the system runs, and the finding says that only text written in the code is counted and that fewer fit than it computes. The number that fits is the same either way for every target. By the rules this is a difference the finding states.

The finding does not say how many signatures there can be. The sheet does (eleven, from `MAX_OLD_KEYS`). The engine reports capacity, not the worst case.

## Entries still missed, by cause

| Cause | Entries |
|---|---|
| The value is followed into a call or a field the engine has no rule for: a database write, a cache, a JSON body | G-5 (partly), G-7, G-8, G-10 |
| A token made by a library the sources table has no row for (`jwt-simple`) | G-13 |
| No detector for a closed list of algorithms (#110) | G-2, G-3, G-12 |
| A length written in a pattern or a declared column type (#112) | G-6, G-9 |
| Lifecycle, configuration and dependencies | G-11, G-14, G-15, G-16 |

## Stops

20 stops, 12 in the first grading. Ten are places where a followed key or signature was lost; two of them are at a place on the sheet (G-5).

At least two of the ten are on paths the Ed25519 key does not take. `EndpointSecretInternal.key` holds either kind of key; the engine follows a value placed in a field to every read of that field, so it reports the private key as reaching the HMAC call at `core/types/mod.rs:825` and the symmetric variant at `:800`. Each stop says that every value of the type is taken to carry the object. They are stops and claim no impact, but a reader has to rule them out.
