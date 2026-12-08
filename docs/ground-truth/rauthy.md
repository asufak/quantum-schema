# Answer sheet: rauthy

| | |
|---|---|
| System | rauthy, an OpenID Connect identity provider in Rust (workspace version 0.38.2, `Cargo.toml:7`) |
| Commit | `c653a2932c8bcb2e82a76dd03960b9ae2ac03214` |
| Copy read | `pilots/rauthy/target` |
| Date | 2026-12-08 |
| Method | Written by reading the source by hand. Nothing was built, run, tested or installed. The engine's source and its output on this system were not read. The only other document used was `docs/PQ-Trace-v0.4.md` (section 5, Annexes A to C). |
| Scope | The Rust workspace (`src/*`, root `Cargo.toml`, `Cargo.lock`), `migrations/` (both `postgres/` and `hiqlite/`), `config.toml`. |
| Out of scope | `frontend/`, `book/`, `docs/`, `rauthy-client/`, test code under `src/bin/tests/`, and the source of third-party crates (none of it is in the tree). |

**Targets (FIPS 204, as given in the task and Annex C, which is itself marked unverified).** ML-DSA-44: public key 1,312 bytes, signature 2,420. ML-DSA-65: 1,952 and 3,309. ML-DSA-87: 2,592 and 4,627.

**Encodings used below.** Base64url without padding is `ceil(4n/3)` characters.

| Object | Bytes | Base64url characters |
|---|---|---|
| Ed25519 public key / signature | 32 / 64 | 43 / 86 |
| RSA-2048 / 3072 / 4096 signature or modulus | 256 / 384 / 512 | 342 / 512 / 683 |
| ML-DSA-44 public key / signature | 1,312 / 2,420 | 1,750 / 3,227 |
| ML-DSA-65 public key / signature | 1,952 / 3,309 | 2,603 / 4,412 |
| ML-DSA-87 public key / signature | 2,592 / 4,627 | 3,456 / 6,170 |

**JWT framing in this system** (`src/jwt/src/token.rs:54-68`). The header is `{"alg":"…","kid":"<24 chars>","typ":"…"}`, which is `52 + len(alg) + len(typ)` bytes. For `at+jwt` that is 63 bytes (84 characters) with `EdDSA` or `RS*`, and 67 bytes (90 characters) with `ML-DSA-*`. For `JWT` it is 60 bytes (80 characters) and 64 bytes (86 characters). A token is `header + 1 + claims + 1 + signature` characters. Where a claims size is needed and the code does not fix one, the sheet uses 400 characters for an access token (the figure the system itself uses at `src/data/src/rauthy_config.rs:60-62`) and says so.

## What was read

| Read fully | `src/data/src/entity/jwk.rs`, `src/data/src/entity/jwk_token_validation.rs`, `src/jwt/src/token.rs`, `src/data/src/migration/bootstrap/jwks.rs`, `src/data/src/api_cookie.rs`, `src/common/src/regex.rs`; `src/data/src/entity/dpop_proof.rs` lines 1-372 (the rest is tests) |
|---|---|
| Read in the parts cited | `src/service/src/token_set.rs`, `src/service/src/oidc/{validation,logout,bcl_logout_token,token_info,helpers}.rs`, `src/service/src/oidc/grant_types/token_exchange.rs`, `src/api/src/oidc.rs`, `src/api/src/pam.rs`, `src/api/src/users.rs`, `src/api_types/src/{oidc,pam}.rs`, `src/data/src/entity/{auth_providers,ca_self_signed,forward_auth,clients}.rs`, `src/data/src/entity/pam/authorized_keys.rs`, `src/data/src/entity/webauthn/passkey.rs`, `src/data/src/entity/well_known.rs`, `src/data/src/rauthy_config.rs`, `src/common/src/{utils,constants}.rs`, `src/bin/src/{server,tls}.rs`, `config.toml` lines 225-285; migrations `postgres/V1`, `V18`, `V19`, `V30` and `hiqlite/1` (tables cited), `12`, `23`, `24`, `35` |
| Searched by pattern only | The rest of `src/` (332 `.rs` files, about 118,000 lines), the rest of both migration sets, the rest of `config.toml`, `Cargo.lock` (versions of a few crates) |
| Not read | `src/wasm-modules`, `src/notify`, `src/schedulers` (one grep hit only), `src/ldap` (grep hits only), `src/data/src/fido_mds` beyond the header comment of `raw.rs`, `src/data/src/entity/atproto.rs` beyond grep hits, `templates/`, the other `*.toml` files in the root |

All paths below are relative to the root of the rauthy repository.

## 1. Cryptographic uses

QV = quantum-vulnerable.

| # | Library | Algorithm | Purpose | Called at | QV |
|---|---|---|---|---|---|
| U-1 | aws-lc-rs | RSA PKCS#1 v1.5, 2048/3072/4096 bit (`RS256`/`RS384`/`RS512`) | Generate token signing keys | `src/data/src/entity/jwk.rs:294`, `:306`, `:318`, `:1149-1152`; `src/data/src/migration/bootstrap/jwks.rs:20-22` | Yes |
| U-2 | aws-lc-rs | RSA PKCS#1 v1.5 | Sign access, ID, logout and ID-JAG tokens | `src/data/src/entity/jwk.rs:903-905`, `:1175-1184`; reached from `src/jwt/src/token.rs:66` | Yes |
| U-3 | aws-lc-rs | RSA PKCS#1 v1.5 | Verify own tokens | `src/data/src/entity/jwk.rs:942-951` | Yes |
| U-4 | aws-lc-rs | RSA PKCS#1 v1.5 | Verify tokens against a remote or client-supplied JWK | `src/data/src/entity/jwk_token_validation.rs:21-32` | Yes |
| U-5 | ed25519-compact | Ed25519 (`EdDSA`, `Ed25519`) | Generate signing key | `src/data/src/entity/jwk.rs:330`; `src/data/src/migration/bootstrap/jwks.rs:61` | Yes |
| U-6 | ed25519-compact | Ed25519 | Sign tokens; the only algorithm for refresh tokens (G-10) | `src/data/src/entity/jwk.rs:907-911`; `src/service/src/token_set.rs:605-606` | Yes |
| U-7 | ed25519-compact | Ed25519 | Verify own tokens; verify against remote or client JWK | `src/data/src/entity/jwk.rs:953-959`; `src/data/src/entity/jwk_token_validation.rs:34-41` | Yes |
| U-8 | ml-dsa 0.1.2 | ML-DSA-44, ML-DSA-65 | Generate signing keys (seed only), behind `access.pqc_signatures_enabled`, default `false` | `src/data/src/entity/jwk.rs:345-357`, `:1159-1173`; `src/data/src/migration/bootstrap/jwks.rs:77-94`; `src/data/src/rauthy_config.rs:58`; `config.toml:285` | No |
| U-9 | ml-dsa | ML-DSA-44, ML-DSA-65 | Sign tokens | `src/data/src/entity/jwk.rs:913-915`, `:1213-1229`, `:1257-1269` | No |
| U-10 | ml-dsa | ML-DSA-44, -65, -87 | Verify own tokens and tokens against remote or client JWK (87 is verify-only) | `src/data/src/entity/jwk.rs:961-966`, `:1246-1253`, `:1280-1294`; `src/data/src/entity/jwk_token_validation.rs:43-48` | No |
| U-11 | (U-4, U-7, U-10) | Algorithm chosen by the client | Verify a DPoP proof with the key carried in its own header | `src/data/src/entity/dpop_proof.rs:304-312` | Yes, unless the client uses ML-DSA |
| U-12 | (U-4, U-7, U-10) | Algorithm chosen by the upstream provider | Verify an upstream backchannel logout token with a key fetched from the provider's JWKS | `src/service/src/oidc/bcl_logout_token.rs:148-159`; fetch at `src/data/src/entity/jwk.rs:542-606` | Yes, unless the provider uses ML-DSA |
| U-13 | none | none | Upstream ID token: the claims are decoded, the signature is **not** verified | `src/data/src/entity/auth_providers.rs:1522-1536` | No signature handled; trust rests on TLS (U-18) |
| U-14 | webauthn-rs 0.6.2 | Whatever the library accepts (ES256 seen in the stored test passkeys, `src/data/src/entity/webauthn/passkey.rs:530`) | Passkey registration and authentication | `src/data/src/rauthy_config.rs:238`; `src/data/src/entity/webauthn/passkey.rs:67`, `:476-478` | Yes |
| U-15 | none | none | FIDO MDS blob: the JWT signature is deliberately not verified | `src/data/src/fido_mds/raw.rs:3-7` | No signature handled |
| U-16 | rcgen 0.14 (`Cargo.toml:121-124`) | Library default key type (`KeyPair::generate()`); the algorithm is not named in this code | Self-signed CA and end-entity TLS certificate | `src/data/src/entity/ca_self_signed.rs:74`, `:124`, `:137-138` | Yes |
| U-17 | rustls 0.23 with aws-lc-rs | TLS 1.2 / 1.3 server: key exchange and certificate signatures | HTTPS listener; LDAP listener | `src/bin/src/server.rs:367`, `:384`, `:467`, `:484`; `src/bin/src/tls.rs:52-66`; `src/ldap/src/lib.rs:61` | Yes (key exchange groups not determined, see section 4) |
| U-18 | rustls via tokio-postgres-rustls, reqwest, lettre | TLS client | Postgres, outgoing HTTP (JWKS fetch, backchannel logout, upstream providers), SMTP | `src/data/src/database.rs:193-230`; `src/data/src/entity/jwk.rs:550-554`; `src/service/src/oidc/logout.rs:394-397` | Yes |
| U-19 | none in rauthy | SSH public keys of any type whose name starts `ssh-`, `ecdsa-` or `sk-` | Stored and served as `authorized_keys`; rauthy never uses them cryptographically | `src/data/src/entity/pam/authorized_keys.rs:269-297`, `:243-266` | Yes (the keys are) |
| U-20 | cryptr (ChaCha20-Poly1305) | Symmetric AEAD | Encrypts stored private keys, client secrets, cookies | `src/data/src/entity/jwk.rs:295`; `src/data/src/api_cookie.rs:47-49`; `src/data/src/entity/forward_auth.rs:222-223` | No. Not size-affected |
| U-21 | hmac-sha256, aws-lc-rs digest, argon2 | SHA-256; Argon2 | JWK thumbprint, `ETag`, SSH key blacklist hash, MDS certificate hash; password hashing | `src/data/src/entity/jwk.rs:255`, `:661-662`; `src/data/src/entity/pam/authorized_keys.rs:236-239`; `src/data/src/fido_mds/raw.rs:120`; `src/common/src/password_hasher.rs` (file found by search, not read) | No. Output sizes do not change |

Client secrets, API keys, SCIM bearer tokens, PAM tokens, device codes, session ids, CSRF tokens and magic links are random strings or symmetric secrets (for example `src/data/src/entity/pam/tokens.rs:62`, `src/data/src/entity/dpop_proof.rs:36`). They are not size-affected and are listed in section 4 where a limit could be mistaken for a key limit.

## 2. Impacts

Each entry says whether it is a **size impact**. Entries marked "not a size impact" record a place where the migration causes trouble for another reason, or a fixed size that holds.

### G-1 Every token rauthy validates must fit `access.token_len_limit`, 8,192 characters

- **Class:** I1 Capacity (application limit), I3 Encoding (the unit is characters of the encoded token).
- **Location:** check at `src/jwt/src/token.rs:127`. Reached from `src/service/src/oidc/token_info.rs:20` and `:129`, `src/service/src/oidc/userinfo.rs:23`, `src/service/src/oidc/validation.rs:86` (refresh), `src/service/src/oidc/token_revocation.rs:59` and `:68`, `src/service/src/oidc/grant_types/token_exchange.rs:406` and `:525`, `src/service/src/oidc/logout.rs:60` (`id_token_hint`), `src/api/src/users.rs:988`.
- **Object:** signed token (access, ID, refresh) issued by rauthy itself. The key is looked up locally by `kid` (`src/jwt/src/token.rs:178`), so tokens of other issuers never reach this check.
- **Constraint:** `token_len_limit`, default 8,192: `src/data/src/rauthy_config.rs:64`, `:383`, `:1869-1870`, field at `:5106`; shipped value `config.toml:250`.
- **Sizes** (access token, `at+jwt`, 400 characters of claims): EdDSA `84+1+400+1+86 = 572`; RS256 `84+402+342 = 828`; RS384 `998`; RS512 `84+402+683 = 1,169`. ML-DSA-44 `90+402+3,227 = 3,719`. ML-DSA-65 `90+402+4,412 = 4,904`. ML-DSA-87 `90+402+6,170 = 6,662` (never issued, G-18).
- **Room left for claims:** ML-DSA-44 `8,192−92−3,227 = 4,873` characters (3,654 bytes of JSON). ML-DSA-65 `8,192−92−4,412 = 3,688` characters (2,766 bytes). ML-DSA-87 `1,930` characters. Today with RS512: `8,192−86−683 = 7,423`.
- **Related sizing rule:** `ACT_CHAIN_MAX = 32` at `src/service/src/oidc/grant_types/token_exchange.rs:22-25` is justified as "32 of them stay below half of the default `access.token_len_limit`" at about 55 characters each (1,760). With ML-DSA-65 the token is `4,904+1,760 = 6,664`: it fits with 1,528 to spare, but the signature alone is already more than half the limit, so the stated reasoning no longer describes the margin.
- **Verdict:** already handled for ML-DSA-44 and -65 at the default (margin 4,473 and 3,288 characters for a 400-character token). Breaks for a deployment that sets `TOKEN_LEN_LIMIT` below about 3,700 (44) or 4,900 (65), and for tokens whose claims exceed the room above.
- **Confidence:** high. The limit, its default and the comparison were read; the 400-character claims figure is the system's own estimate, not measured.

### G-2 Bearer token in the `Authorization` request header

- **Class:** I4 Transport limits.
- **Location:** `src/service/src/oidc/helpers.rs:17-39`; `src/service/src/oidc/token_info.rs:120-128`; `src/service/src/oidc/token_revocation.rs:21`.
- **Object:** signed access token.
- **Constraint:** none in rauthy's code beyond G-1. No header size setting was found in `src/bin/src/server.rs` (searched for `max_header`, `FormConfig`, `PayloadConfig`). The bound is that of the HTTP library and of intermediaries: Annex A, about 8 KB per header. The shipped configuration itself warns of this at `config.toml:242-246`.
- **Sizes:** value is `"Bearer "` (7) plus the token. Today 579 (EdDSA) to 1,176 (RS512). ML-DSA-44 `7+3,719 = 3,726`. ML-DSA-65 `7+4,904 = 4,911`. ML-DSA-87 not issued.
- **Verdict:** fits an 8,192-byte header with margin 4,466 (44) and 3,281 (65) for a 400-character token; exceeds it once claims pass about 3,680 characters with ML-DSA-65, which is the same point as G-1.
- **Confidence:** medium. The limit is outside the system and is an Annex A default.

### G-3 `id_token_hint` carried in the URL of `GET /oidc/logout`

- **Class:** I4 Transport limits.
- **Location:** `src/api/src/oidc.rs:984-987`; parameter at `src/api_types/src/oidc.rs:381-382` (character class only, no length); validated at `src/service/src/oidc/logout.rs:59-61`.
- **Object:** signed ID token in a query string.
- **Constraint:** none in rauthy's code beyond G-1. Annex A: URL about 2,000 to 8,000 bytes depending on server, also limited by logs. The same request may carry `state` of up to 2,048 characters (`src/api_types/src/oidc.rs:387-388`) and a redirect URI.
- **Sizes** (assuming 800 characters of ID token claims; not fixed by the code): EdDSA `80+802+86 = 968`; RS512 `80+802+683 = 1,565`. ML-DSA-44 `86+802+3,227 = 4,115`. ML-DSA-65 `86+802+4,412 = 5,300`. ML-DSA-87 not issued.
- **Verdict:** every classical algorithm stays under 2,000; ML-DSA-44 and -65 both exceed 2,000 and stay under 8,000 (margin 2,700 for ML-DSA-65 before `state` and the redirect URI are added). Breaks wherever a client, proxy or log limits URLs near the lower figure. The `POST` form of the same endpoint (`src/api/src/oidc.rs:1036-1038`) avoids the URL.
- **Confidence:** medium. The site is certain; the limit is external and the claims size is assumed.

### G-4 DPoP proof header carries the client's public key and a signature

- **Class:** I4 Transport limits; I13 (two large objects in one header).
- **Location:** header read at `src/data/src/entity/dpop_proof.rs:235-245`; parsed at `:173-214`; key shape checked at `:304-305` (`src/data/src/entity/jwk.rs:739-763` accepts `AKP`); signature verified at `:310-312`.
- **Object:** client public key (JWK inside the JWS header) and signature, both in the `DPoP` request header.
- **Constraint:** none in rauthy's code. `RE_TOKEN_68` has no length bound (`src/common/src/regex.rs:121-122`) and G-1's check is not on this path. Annex A: about 8 KB per header.
- **Sizes:** JWS header JSON is about 83 bytes plus the key (`{"typ":"dpop+jwt","alg":"…","jwk":{"kty":"AKP","alg":"…","pub":"…"}}`); claims assumed 160 bytes (214 characters). Today with Ed25519: about `158+1+214+1+86 = 460`; with RSA-2048 about 1,110. ML-DSA-44: header `83+1,750 = 1,833` bytes → 2,444 characters; total `2,444+1+214+1+3,227 = 5,887`. ML-DSA-65: `83+2,603 = 2,686` bytes → 3,582; total `3,582+216+4,412 = 8,210`. ML-DSA-87: `83+3,456 = 3,539` → 4,719; total `4,719+216+6,170 = 11,105`.
- **Verdict:** ML-DSA-44 fits 8,192 with margin about 2,300. ML-DSA-65 is at the limit (over by about 18 with the assumed claims; the `htu` and nonce lengths decide). ML-DSA-87 breaks. Before any of that, a standard `AKP` key is not read at all (G-14), so today an ML-DSA DPoP proof fails for a different reason.
- **Confidence:** medium. Structure read; claims size assumed; the HTTP library's own header limit was not read.

### G-5 The published key set (`/oidc/certs`) and its cache entries grow by about 4.5 KB per key generation

- **Class:** I7 Performance and resources; I13 Framing (crosses one packet and, with several generations, the initial flight); I1 for the cache entry.
- **Location:** built at `src/data/src/entity/jwk.rs:140-170` (all rows of `jwks`, no limit) and `:239-258`; public key encoded at `:519-530`; cached at `:166` and `:196`; served at `src/api/src/oidc.rs:614-690`.
- **Object:** public keys, as a JSON body and as cache entries.
- **Constraint:** none in code. Annex A: 1,460 bytes per TCP segment, about 14.6 KB initial flight; cache item limit of hiqlite not read.
- **Sizes** (JSON, about 86 to 139 bytes of framing per key): today one generation is RS256 433 + RS384 603 + RS512 774 + Ed25519 139 ≈ 1,950 bytes. With the switch on, add ML-DSA-44 `86+1,750 = 1,836` and ML-DSA-65 `86+2,603 = 2,689`: about 6,475 bytes per generation, 3.3 times today. ML-DSA-87 is never generated. Three generations: about 5.9 KB today, about 19.4 KB with ML-DSA (above 14.6 KB before compression; Base64 of key material compresses poorly).
- **Verdict:** fits (no hard limit). Already handled in part: pre-compressed bodies, `ETag` with `304`, and `skip_akp` defaulting to on while the switch is off (`src/api/src/oidc.rs:620-629`, `:664-678`).
- **Confidence:** medium. Sizes are computed from the struct at `src/api_types/src/oidc.rs:658-677`, not measured; how many generations are kept was not read (`src/schedulers`).

### G-6 Stored private signing keys (`jwks.jwk`)

- **Class:** I1 Capacity; I6 State and lifecycle.
- **Location:** written at `src/data/src/entity/jwk.rs:76-110`; columns `migrations/postgres/V1__init_schema.sql:38-47` (`jwk bytea`) and `migrations/hiqlite/1_init_schema.sql:158-167` (`jwk BLOB`); index on `(signature, created_at)` only (`V1__init_schema.sql:49-50`, `1_init_schema.sql:169-170`).
- **Object:** private key, encrypted.
- **Constraint:** none; unbounded column types, not indexed, primary key is the random 24-character `kid` (`src/data/src/entity/jwk.rs:297`).
- **Sizes:** RSA is stored as PKCS#8 DER (`:1149-1152`), on the order of 1.2 KB / 1.8 KB / 2.4 KB for 2048/3072/4096 (not computed exactly). Ed25519 as DER (`:331`). ML-DSA as the 32-byte seed for every parameter set (`:1159-1173`, `:1202-1211`), not the expanded key of 2,560 / 4,032 / 4,896 bytes. Encryption overhead of cryptr not read.
- **Verdict:** already handled; the ML-DSA row is smaller than any RSA row.
- **Confidence:** high for the column and the seed; the exact stored length is not determined.

### G-7 Exact lengths are assumed for ML-DSA public keys, seeds and signatures

- **Class:** I2 / I3 (fixed size assumed).
- **Location:** `src/data/src/entity/jwk.rs:1077-1084` (1,312 / 1,952 / 2,592) checked at `:756-762`; seed must be 32 bytes at `:1204-1210`; typed conversions at `:1286-1291`.
- **Object:** public key, private seed, signature.
- **Constraint:** the lengths themselves.
- **Verdict:** already handled; the three public-key lengths equal the targets. A key stored in expanded form, or any other algorithm under `kty: AKP`, is rejected here by design.
- **Confidence:** high.

### G-8 Ed25519 parsing takes fixed 32-byte keys and 64-byte signatures

- **Class:** I1 (fixed-size type). Not a size impact as wired.
- **Location:** `src/data/src/entity/jwk_token_validation.rs:36-37`; `src/data/src/entity/jwk.rs:955`.
- **Object:** public key and signature.
- **Verdict:** fits. These calls are reached only inside the `EdDSA | Ed25519` match arm; ML-DSA has its own arm (`jwk_token_validation.rs:43-48`, `jwk.rs:961-966`). The signature buffer is a growable `Vec` (`jwk.rs:939`).
- **Confidence:** high.

### G-9 The stored id of a refresh token is the last 49 characters of its signature

- **Class:** I5 Interface shape (the code relies on a property of the signature bytes); I1 for the key column.
- **Location:** `src/service/src/token_set.rs:609-611`; constant `src/common/src/constants.rs:160`; looked up at `src/service/src/oidc/validation.rs:106-113` and `src/service/src/oidc/token_revocation.rs:91-99`. Primary keys `refresh_tokens.id` (`migrations/postgres/V1__init_schema.sql:232-236`, `migrations/hiqlite/1_init_schema.sql:307-311`) and `refresh_tokens_devices.id` (`V1__init_schema.sql:392-396`).
- **Object:** signature (its tail), used as a unique database key.
- **Constraint:** the 49 characters must be unique per token.
- **Sizes:** the id stays 49 characters with any algorithm, so no column or index limit is involved. Today the token is signed with Ed25519 (G-10): 49 of the 86 signature characters, about 36.75 of the 64 signature bytes, which is all of the 32-byte `S` half and part of `R`. With ML-DSA the signature is 3,227 / 4,412 / 6,170 characters and the last 36.75 bytes fall wholly inside the final hint section of the signature (84 / 61 / 83 bytes for ML-DSA-44 / 65 / 87), which is a list of small indices, zero padding and running counts, not uniformly random bytes.
- **Verdict:** fits in size; the uniqueness assumption is **unknown / at risk** if refresh tokens are ever signed with ML-DSA. Not reachable today because of G-10.
- **Confidence:** medium. The slicing was read. The layout of an ML-DSA signature is from general knowledge of FIPS 204 and was not checked against the standard; no collision probability was computed.

### G-10 Refresh tokens are always signed with Ed25519 (not a size impact)

- **Class:** I5 Interface shape; I8 Negotiation.
- **Location:** `src/service/src/token_set.rs:605-606` uses `JwkKeyPairAlg::default()`, which is `EdDSA` (`src/data/src/entity/jwk.rs:1004-1005`).
- **Object:** signed refresh token.
- **Verdict:** the optional ML-DSA signing does not cover this path; a client set to `ML-DSA-65` still receives an Ed25519-signed refresh token. If it were changed, the token would be about `86+1+350+1+4,412 ≈ 4,850` characters (claims size assumed), which passes G-1 and brings G-9 into play.
- **Confidence:** high.

### G-11 Token exchange carries two signed tokens in one form body

- **Class:** I4 Transport limits; I13 (count of objects per transaction).
- **Location:** `src/api_types/src/oidc.rs:482-483` (`subject_token`) and `:496-497` (`actor_token`), character class only; validated at `src/service/src/oidc/grant_types/token_exchange.rs:406` and `:525`.
- **Object:** two signed tokens in a URL-encoded request body.
- **Constraint:** each token by G-1. The body as a whole by the HTTP library's default form limit: no `FormConfig` or `PayloadConfig` is set anywhere in `src/` (searched). The default value was not read.
- **Sizes:** today two RS512 tokens `2 × 1,169 = 2,338`. ML-DSA-44 `2 × 3,719 = 7,438`. ML-DSA-65 `2 × 4,904 = 9,808`. At the per-token limit, `2 × 8,192 = 16,384` before the other fields.
- **Verdict:** unknown. If the library default is 16 KiB (a figure from memory, not from this source), typical ML-DSA-65 requests fit with about 6.5 KB to spare and two tokens at the G-1 limit do not.
- **Confidence:** low for the verdict, high for the site.

### G-12 Backchannel logout tokens sent to relying parties grow from about 0.5 KB to about 4.8 KB

- **Class:** I9 Interoperability; I4.
- **Location:** signed with the client's `id_token_alg` at `src/service/src/oidc/logout.rs:262-266` and `:336-337`, built at `src/service/src/oidc/bcl_logout_token.rs:76-102`, sent as a form body at `src/service/src/oidc/logout.rs:394-397`.
- **Object:** signed logout token, outgoing.
- **Constraint:** whatever the relying party accepts; none in rauthy.
- **Sizes** (claims assumed 330 characters): EdDSA `80+332+86 = 498`; RS512 `1,095`. ML-DSA-44 `86+332+3,227 = 3,645`. ML-DSA-65 `86+332+4,412 = 4,830`. ML-DSA-87 not issued.
- **Verdict:** unknown (depends on the receiver). No limit inside the system.
- **Confidence:** medium.

### G-13 Logout tokens received from upstream providers have no length check

- **Class:** I4; I1.
- **Location:** `src/service/src/oidc/bcl_logout_token.rs:107-162`, parsing at `:169-200`; field at `src/api_types/src/oidc.rs:393-394`; handler `src/api/src/oidc.rs:1036-1044`.
- **Object:** signed token of another issuer, which may be ML-DSA-87 (verify-only, `src/data/src/entity/jwk.rs:1250`).
- **Constraint:** G-1's limit is not applied on this path. The only bound is the form body limit of the HTTP library (not read, see G-11).
- **Sizes:** ML-DSA-44 about 3,650; ML-DSA-65 about 4,830; ML-DSA-87 `86+332+6,170 = 6,588`.
- **Verdict:** fits as far as the code shows; in practice blocked earlier by G-14.
- **Confidence:** medium.

### G-14 An ML-DSA public key in standard JWK form is not read from a remote key set or a DPoP header (not a size impact)

- **Class:** I9 Interoperability.
- **Location:** the struct that incoming keys are deserialized into, `src/data/src/entity/jwk.rs:410-420`, names the field `pub_key` with no rename; the outgoing struct renames it to `pub` (`src/api_types/src/oidc.rs:675-676`). Incoming uses: `src/data/src/entity/jwk.rs:558` (remote JWKS), `src/data/src/entity/dpop_proof.rs:132` and `:183` (DPoP header).
- **Object:** public key.
- **Constraint:** the JSON member name.
- **Verdict:** breaks, as read: a key published as `{"kty":"AKP","alg":"ML-DSA-65","pub":"…"}` leaves `pub_key` empty, and `validate_self` then fails at `src/data/src/entity/jwk.rs:756` ("No 'pub' in JwkKeyPublicKey"). The same struct is stored in the cache with a non-self-describing format (`:408-409`), which may be why it has no rename.
- **Confidence:** medium. Read from the derive attributes; not run. A search for `rename = "pub"` and `alias = "pub"` in `src/` found only the outgoing struct.

### G-15 SSH public keys: request limit 8,192 characters, key type name at most 40

- **Class:** I1 Capacity; I9.
- **Location:** `src/api_types/src/pam.rs:185-189` (`length(max = 8192)`); `src/data/src/entity/pam/authorized_keys.rs:278-294` (type prefix and `typ.len() > 40`, data at least 48 characters); stored at `:73-88` in `ssh_auth_keys.typ`, `.data`, `.comment` (`migrations/postgres/V18__ssh_auth_keys.sql:9-11` `VARCHAR`; `migrations/hiqlite/23_ssh_auth_keys.sql:9-11` `TEXT`); `data` is not indexed.
- **Object:** public key, as one `authorized_keys` line.
- **Constraint:** the whole line, including type and comment, at most 8,192 characters.
- **Sizes:** today `ssh-ed25519` blob 51 bytes → 68 characters; RSA-4096 blob about 535 bytes → 716. For ML-DSA, assuming the usual framing of two length-prefixed strings and a 12-character type name (no such key type is fixed in this code): 44: `4+12+4+1,312 = 1,332` bytes → 1,776 characters; 65: 1,972 → 2,632; 87: 2,612 → 3,484.
- **Verdict:** fits with margin (ML-DSA-87: `8,192 − (12+1+3,484) = 4,695` left for the comment). A type name not starting with `ssh-`, `ecdsa-` or `sk-`, or longer than 40, is rejected. The capacity hint of 80 bytes per key at `authorized_keys.rs:250` is not a limit.
- **Confidence:** medium. The limit is certain; the ML-DSA wire format is assumed.

### G-16 Passkeys: storage is unbounded; algorithm support lies in the library

- **Class:** I1 (fits); I5 / I9 / I14 (unknown).
- **Location:** stored as JSON text at `src/data/src/entity/webauthn/passkey.rs:67` in `passkeys.passkey` (`migrations/postgres/V1__init_schema.sql:298` `varchar`; `migrations/hiqlite/1_init_schema.sql:282` `TEXT`), not indexed. Request bodies at `src/api_types/src/users.rs:383` and `:414`.
- **Object:** credential public key (inside the stored JSON); signature and attestation (in the request body only).
- **Constraint:** none on the stored key. The unique index is on `credential_id` (`V1__init_schema.sql:307-308`; `1_init_schema.sql:291-292`), which holds the credential id, not a key (section 3).
- **Sizes:** today a P-256 key is two 43-character coordinates. An ML-DSA key would be 1,750 / 2,603 / 3,456 characters in that JSON, if the library encodes it the same way.
- **Verdict:** storage fits. Whether webauthn-rs 0.6.2 accepts an ML-DSA credential, and the size limit on the JSON request body (no `JsonConfig` set in `src/`), are unknown.
- **Confidence:** high for storage; low for the rest (library not read).

### G-17 Self-signed TLS certificates are generated with the library's default key type

- **Class:** I5 / I14 (unknown); I13 for the handshake.
- **Location:** `src/data/src/entity/ca_self_signed.rs:137-138`, CA at `:65-75`, end entity at `:123-124`; stored in `config.data` (`:78-88`; `migrations/postgres/V1__init_schema.sql:52-58` `bytea`; `migrations/hiqlite/1_init_schema.sql:126-132` `BLOB`); written to disk at `src/bin/src/tls.rs:120-122`.
- **Object:** certificate, public key, signature, private key.
- **Constraint:** none on storage. On the wire, Annex A: about 14.6 KB initial flight.
- **Sizes:** not computed for today (the algorithm is not named in this code). A certificate with an ML-DSA key and signature carries at least `1,312+2,420 = 3,732`, `1,952+3,309 = 5,261` or `2,592+4,627 = 7,219` bytes before names and extensions; the served chain has two (`:126-127`).
- **Verdict:** unknown. Storage fits; whether rcgen can generate such a key, and the handshake size, were not determined.
- **Confidence:** low.

### G-18 ML-DSA-87 can be verified but never issued (not a size impact)

- **Class:** I5; I8.
- **Location:** `src/data/src/entity/jwk.rs:1165-1170` and `:1220-1223`; `src/data/src/entity/clients.rs:1171-1176`; `src/data/src/rauthy_config.rs:3577-3582`; published algorithms at `src/data/src/entity/well_known.rs:195-201`.
- **Verdict:** for every issuing entry above (G-1 to G-3, G-5, G-12) the ML-DSA-87 figure is hypothetical. ML-DSA-87 reaches the system only in G-4 and G-13.
- **Confidence:** high.

## 3. Limits looked at that do not bound a key, signature or signed token

| Where | What it is | Why it is not an impact |
|---|---|---|
| `jwks.signature` — `migrations/postgres/V1__init_schema.sql:44`, `migrations/hiqlite/1_init_schema.sql:164`; indexed at `V1:49-50`, `1_init_schema.sql:169-170` | Column named "signature" | Holds the algorithm name (`RS256` … `ML-DSA-87`, at most 9 characters), written at `src/data/src/entity/jwk.rs:77` |
| `jwks.kid` primary key — `V1__init_schema.sql:40-42` | Key id | Random 24 characters (`src/data/src/entity/jwk.rs:297`), not derived from the key |
| `passkeys.credential_id` unique index — `V1__init_schema.sql:299`, `:307-308`; `1_init_schema.sql:283`, `:291-292` | Credential id | Not a public key. Its length with post-quantum authenticators was not determined |
| `ssh_auth_keys_used.used_key_hash` primary key — `migrations/postgres/V18__ssh_auth_keys.sql:24-26`; `migrations/hiqlite/23_ssh_auth_keys.sql:24-26` | Name suggests a key | SHA-256 of type and key, Base64 (`src/data/src/entity/pam/authorized_keys.rs:236-239`); 44 characters for any key size |
| `fido_mds_certs.hash` primary key and `fido_mds_entry_certs.cert_hash` — `migrations/postgres/V30__fido_mds.sql:11-13`, `:35-40` | Certificate hash | SHA-256, 32 bytes (`src/data/src/fido_mds/raw.rs:120`). `cert_der` (`V30:14`) is unbounded and not indexed |
| `clients.secret`, `api_keys.secret`, `clients_dyn.registration_token`, `auth_providers.secret` — `V1__init_schema.sql:9`, `:107`, `:130`, `:150`; and `secret` / `bearer_token` columns in `hiqlite/10_scim.sql:24`, `18_pam.sql:22`, `26_global_meta_kv.sql:31`, `32_one_time_password.sql:10` | Symmetric secrets and opaque tokens, encrypted | Not public-key objects |
| `issued_tokens.jti`, `refresh_tokens.access_token_jti` — `migrations/postgres/V19__revoked_tokens.sql:3-5`, `:22-26` | Token ids | Random identifiers, not tokens |
| `sessions.csrf_token`, `magic_links.csrf_token`, `magic_links.cookie` — `V1__init_schema.sql:271`, `:209-210` | Random strings | Not signed |
| `clients.access_token_alg`, `clients.id_token_alg` — `V1__init_schema.sql:15-16` | Algorithm names | At most 9 characters |
| `cnf.jkt` in tokens — `src/data/src/entity/jwk.rs:609-664`, `src/service/src/token_set.rs:593-595` | JWK thumbprint | SHA-256, 43 characters for any key, including `AKP` |
| Cookies — `src/data/src/api_cookie.rs:46-57`, `src/data/src/entity/forward_auth.rs:37-51`, `:209-232` | Session id, CSRF token, small encrypted values | No cookie carries a signed token or a public key. Forward-auth response headers carry user id, roles, groups, email (`src/service/src/forward_auth.rs:168-172`) |
| `String::with_capacity(1024)` — `src/jwt/src/token.rs:52`; `Vec::with_capacity(256)` / `(512)` — `src/data/src/entity/dpop_proof.rs:310`, `src/service/src/oidc/validation.rs:81`, `src/service/src/oidc/logout.rs:57`, `src/service/src/oidc/token_info.rs:19` | Initial capacities | Growable; an ML-DSA token reallocates, nothing fails |
| `vec![0; key.public_modulus_len()]` — `src/data/src/entity/jwk.rs:1181` | RSA signature buffer | Sized from the key at run time, RSA arm only |
| `ALGS: [JwkKeyPairAlg; 7]`, `ENCODINGS`, `CERTS_SHAPES`, `Vec::with_capacity(6)` — `src/data/src/entity/jwk.rs:37-51`, `src/data/src/migration/bootstrap/jwks.rs:28` | Counts of algorithms and cache shapes | Not object sizes |
| `RE_BASE64` `{4}` on `BackchannelLogoutRequest.logout_token` — `src/common/src/regex.rs:16-17`, `src/api_types/src/oidc.rs:232-236` | Looks like a 4-character limit on a token | The struct is only serialized for sending (`src/service/src/oidc/logout.rs:396`); no call to its validation was found |
| `client_secret` `length(max = 256)` and `{64}` — `src/api_types/src/oidc.rs:404-405`, `src/api_types/src/clients.rs:293-294`; `host_secret` 64 — `src/api_types/src/pam.rs:105-106`; `SECRET_LEN_CLIENTS = 64` — `src/common/src/constants.rs:161` | Symmetric secrets | Annex B lists 64 as a possible signature size; these are not signatures |
| `device_code` max 256, `state` max 2,048, `PASSWORD_MAX_LEN = 1024`, `RE_CODE_CHALLENGE` `{43,128}`, `RE_MFA_CODE` / `RE_ALNUM_48` / `RE_ALNUM_64` — `src/api_types/src/oidc.rs:459-460`, `:387-388`; `src/common/src/constants.rs:98`; `src/common/src/regex.rs:5-8`, `:33-34`, `:58-59` | Codes, passwords, PKCE challenge (a hash) | Not keys or signatures |
| DPoP nonce 32 characters, PAM token 48 — `src/data/src/entity/dpop_proof.rs:36`, `src/data/src/entity/pam/tokens.rs:62` | Random strings | Not signed |
| `max_document_bytes = 65536` — `config.toml:1826-1832` | Ephemeral client document | Not traced; no key material was seen to depend on it (see section 4) |
| Picture upload limit — `src/api/src/users.rs:364`, `:901` | Image size | Unrelated |
| `wal_size`, pool sizes, rate limits — `config.toml:693-768`, `:927-933` | Database tuning | Unrelated |

## 4. Not determined

1. **HTTP library limits.** No header, form, JSON or payload limit is configured in `src/` (searched for `FormConfig`, `JsonConfig`, `PayloadConfig`, `max_header`). The defaults of actix-web 4.21.0 / actix-http 3.22.3 (`Cargo.lock:29-30`, `:199-200`) decide G-2, G-4, G-11, G-13 and G-16 and were not read.
2. **TLS key exchange.** No code selects key exchange groups. Whether rustls 0.23.48 with aws-lc-rs (`Cargo.lock:6229-6230`; `Cargo.toml:141-146` with default features off) offers a hybrid post-quantum group here depends on crate features that `Cargo.lock` does not record.
3. **rcgen default key type** (G-17) and whether rcgen or rustls here can handle ML-DSA certificates.
4. **webauthn-rs** (G-16): accepted credential algorithms, the stored encoding of a post-quantum key, and the size of the ceremony state kept in the cache. The files under `src/data/src/entity/webauthn/` other than `passkey.rs` were not read.
5. **hiqlite cache item limits** for the cached key set, key pairs and remote keys (`src/data/src/entity/jwk.rs:166`, `:196`, `:601-603`, `:856`, `:894`).
6. **cryptr overhead** on encrypted values, so the exact length of `jwks.jwk`.
7. **How many key generations are kept** in `jwks` (the cleanup in `src/schedulers` was not read), so the steady-state size in G-5.
8. **Real claim sizes.** The 400, 800, 330 and 160 figures are assumptions; custom attributes, roles and groups are deployment data.
9. **atproto** (`src/data/src/entity/atproto.rs`, atrium-oauth 0.2.0): the library may create and use its own client keys and DPoP proofs; only grep hits at lines 60-145 were seen.
10. **Ephemeral client documents** (`config.toml:1826-1832`): whether a fetched client document can carry keys was not traced.
11. **LDAP, SMTP and the hiqlite cluster transport**: seen only as TLS users in searches; their certificate and secret handling was not read.
12. **ML-DSA signature layout** used in G-9 and all Annex C sizes are from general knowledge, not checked against FIPS 204.
13. **`pg_query(sql, &[], 8)`** at `src/data/src/entity/jwk.rs:151`: the meaning of the `8` was not traced (it looks like an expected row count). If it were a hard cap on rows, it would bound the number of keys, not their size.
