# Second grading: the engine on rauthy, after the tracing was rebuilt

| | |
|---|---|
| Answer sheet | `rauthy.md`, 18 entries, unchanged since sprint 9 |
| Engine | branch `sprint-10/sources-and-sinks` at its last commit before this document |
| Run | 2026-12-08, `assess . --name rauthy`, targets ML-DSA-44, 65 and 87 |
| Rules | `README.md` in this directory, unchanged |
| First grading | `rauthy-grading.md`: 1 of 17, 1 partly |

## This is not a blind result

As for Svix: the engine was run on this system during the sprint and two of the eight faults fixed were found here (a buffer written through an argument, RSA keys taken for Ed25519 ones). No entry of this sheet was aimed at by name, but the token builder at `src/jwt/src/token.rs:46-71` was read and a test is shaped like it.

## Result

| | All entries | Size entries | First grading |
|---|---|---|---|
| Counted (G-8 is not an impact) | 17 | 12 | 17 / 12 |
| Found | **1** (G-1) | **1** | 1 |
| Partly found | 3 (G-5, G-9, G-12) | 2 | 1 (G-9) |
| Missed | 13 | 9 | 15 / 11 |

| Findings in the record | 8 |
|---|---|
| Outside the sheet's scope (`rauthy-client/`), not graded | 2 (F-1, F-2) |
| Duplicates (F-8 repeats F-7) | 1 |
| Distinct findings in scope | 5 |
| Match an entry | 1 (F-7, G-1) |
| True at the line, at an entry the sheet says is not an impact | 3 (F-3, F-4, F-5; G-8) |
| False alarms | **1** (F-6) |

Nothing new was found on this system. Three entries moved from missed to partly found, or are partly found on better grounds.

The self-test on the same run: 26 planted, 2 missed.

## The three findings at G-8

F-3, F-4 and F-5 say that an ML-DSA signature or public key does not fit the fixed-size Ed25519 type it is parsed into, at `src/data/src/entity/jwk.rs:955` and `src/data/src/entity/jwk_token_validation.rs:36-37`. They are new: the table rows for this library were added this sprint (#107). The figures are right and the object and the limit are at those lines, so by the rules they are not false alarms.

The sheet says they are not an impact: each parse is inside the branch for Ed25519, and ML-DSA has a branch of its own a few lines below. The engine does not see that. A reader taking the three findings at their word would count three breaks that are not there. Counted that way, four of the five distinct findings mislead. The rules have no grade for this case; both figures are given, and the gap is recorded as an issue.

## The entries that changed

| Entry | Grade | What the record has |
|---|---|---|
| G-5 The published key set grows with each key generation | Partly found | A site for the Ed25519 public key at `src/data/src/entity/jwk.rs:507`, inside the function the entry names. Three stops elsewhere in the file say where it was lost, one of them on being placed in `JWKSPublicKeyCerts.x` at `:794`. No finding, and nothing about the response or the cache |
| G-9 A refresh token's id is the tail of its signature | Partly found | A stop at `src/service/src/token_set.rs:611`, the line the entry names: a signature, followed from the signing call into the token, was lost at `String::from`. In the first grading the only trace was a stop at the column |
| G-12 Logout tokens sent to relying parties grow | Partly found | Stops at `src/service/src/oidc/bcl_logout_token.rs:76` and `src/service/src/oidc/logout.rs:396`: the signature was followed into the logout token and to the struct that is posted as a form, and lost there. No size is given |

## Entries still missed, by cause

| Cause | Entries |
|---|---|
| A token or key that arrives from outside is not a source: the engine follows what the system makes or parses with a library type, not what it receives (#108, in part) | G-2, G-3, G-4, G-11, G-13 |
| The value is followed into a struct that is serialised, a database call or a cache, for which there is no rule | G-5, G-9, G-12 (all partly), G-6, G-16 |
| Lengths the system already checks for post-quantum sizes | G-7 |
| No detector for a closed list of algorithms (#110) | G-10, G-18 |
| A limit in a validator attribute (#112) | G-15 |
| Not looked for | G-14, G-17 |

## The false alarm

F-6, `jwks.signature`, as in the first grading (#94).

## A fault found by this run and fixed before it was graded

The engine first recorded four calls of `public_key()` in `src/data/src/entity/jwk.rs` as making an Ed25519 public key. Two of them are RSA keys from another library that the same file imports. The rule that matched them is by name and import; it now refuses a value written as the result of another type's constructor. The two remaining sites, at `:507` and `:956`, are Ed25519. The matching is still by name where nothing better is written, and each such site says so.

## Stops

137 stops, 113 in the first grading. 24 are places where a followed object was lost. Three of those are at a place on the sheet (G-9, G-12).
