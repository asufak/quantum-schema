# Grading: the engine on rauthy

| | |
|---|---|
| Answer sheet | `rauthy.md`, 18 entries |
| Engine | as merged at the end of sprint 8; the record graded is that sprint's last run, unchanged |
| Rules | `README.md` in this directory |

## Two things that make this grading less fair than the one for Svix

- **The engine was run on this system before the sheet existed**, and sprint 8 was spent fixing what that run showed. The sheet's reader saw neither the engine nor its output nor the sprint's account, but the engine had seen the system.
- **The one entry found was found by a detector written for it.** The token length limit (G-1) was read by hand in sprint 8 and the detector was built then. With the engine as it stood before that sprint the result is 0 of 17, and the only finding is the false alarm below.

The reader did read the grading rules in this directory, which it was not asked to. They say nothing about the engine.

## Result

| | All entries | Size entries |
|---|---|---|
| On the sheet | 18 | |
| Not an impact (G-8: a fixed-size parse that holds, in its own branch) | 1 | |
| Counted | 17 | 12 |
| Found | **1** (G-1) | **1** |
| Partly found | 1 (G-9) | 0 |
| Missed | 15 | 11 |

| Findings in the record | 3 |
|---|---|
| Duplicates (F-3 repeats F-2 for the same limit from the configuration file) | 1 |
| Distinct findings | 2 |
| Match an entry | 1 (F-2, G-1) |
| False alarms | **1** (F-1) |

No entry was struck. All 153 cited lines exist at the commit; the locations of G-1, G-6, G-9 and G-15 and the write to `jwks.signature` were opened and say what the sheet says.

## The entries

| Entry | What it is | Size | Grade | Why |
|---|---|---|---|---|
| G-1 | Every token must fit `token_len_limit`, 8,192 characters | yes | **Found** | F-2, same line and limit. The sheet leaves 3,688 characters for claims with ML-DSA-65, after a 90-character header; the finding leaves 3,778 and says it counts the signature and separators only. The difference is the header |
| G-2 | Bearer token in the `Authorization` header | yes | Missed | No limit in the code; the limit is a server's or proxy's (#109) |
| G-3 | `id_token_hint` in the logout URL: over 2,000 characters with any ML-DSA | yes | Missed | The URL detector knows a key written into a query string, not a token read from one (#109) |
| G-4 | DPoP header with a public key and a signature: at 8 KB with ML-DSA-65 | yes | Missed | #108, #109 |
| G-5 | The published key set grows about 4.5 KB per key generation | yes | Missed | No limit, so no finding (#111) |
| G-6 | `jwks.jwk` holds the private key; already fits | yes | Missed | Not indexed, not named for a key (#111) |
| G-7 | Exact ML-DSA lengths are checked; already handled | yes | Missed | The engine looks for classical sizes in length checks, not post-quantum ones |
| G-8 | Ed25519 parsed at fixed sizes, in its own branch | | Not an impact | |
| G-9 | A refresh token's stored id is the last 49 characters of its signature | no | Partly found | A stop at the primary key of `refresh_tokens` says the column could hold a key or signature and was not traced. The record does not say that it does |
| G-10 | Refresh tokens are always Ed25519 | no | Missed | #110 |
| G-11 | Token exchange carries two tokens in one form | yes | Missed | #109 |
| G-12 | Logout tokens sent to relying parties grow about tenfold | yes | Missed | #108, #111 |
| G-13 | Logout tokens received have no length check | yes | Missed | The sprint 8 rule needs a length check; here there is none (#109) |
| G-14 | An ML-DSA key in standard form is not read from a remote key set | no | Missed | Not a thing the engine looks for |
| G-15 | SSH keys: request limit 8,192, type name at most 40 | yes | Missed | The limit is a validator attribute (#112) |
| G-16 | Passkeys: storage unbounded, algorithm support in the library | yes | Missed | #111 |
| G-17 | Self-signed certificates use the library's default key | no | Missed | Not looked for |
| G-18 | ML-DSA-87 can be verified but not issued | no | Missed | #110 |

## The false alarm

F-1 says a signature meets the index limit at `jwks.signature`, size not computed. The sheet lists that column among those whose name misleads: it holds the algorithm's name, at most 9 characters, written at `src/data/src/entity/jwk.rs:77` (#94). The finding is unresolved and not a claimed break; it still names an object that is not there.

## Stops

113 stops. One is at a place on the sheet (G-9). Six more are at columns the sheet lists as holding no key (`jwks.kid`, `passkeys.credential_id`, `ssh_auth_keys_used.used_key_hash`, `issued_tokens.jti`, `refresh_tokens.access_token_jti` and its twin): true as stops, since the engine did not trace them, and each one a line a reader has to rule out by hand.
