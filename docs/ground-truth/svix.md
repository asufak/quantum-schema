# Ground truth: Svix webhooks server

| | |
|---|---|
| System | Svix webhooks server (Rust), `server/` directory of `svix-webhooks` |
| Commit | `09b0499f2156e1026d8f5ecd065e54e479526523` |
| Scope | `server/` only: source, migrations, configuration, `Cargo.toml`, `Cargo.lock`, `openapi.json`, `Dockerfile`. Client libraries in other directories are out of scope. |
| Date | 2026-12-08 |
| How written | By reading the source by hand (file reading and text search only). Nothing was built, run, tested or installed. Written before the automated tool was run on this system and without reading the tool, other pilots, or their documents. |
| Method vocabulary | Impact classes I1..I14 and default limits from `docs/PQ-Trace-v0.4.md` (section 5, Annex A, Annex C). |

**Thoroughness of the read.**

- Read in full: `server/svix-server/src/core/cryptography.rs`, `core/security.rs`, `core/message_app.rs`, `db/models/endpoint.rs`, `v1/endpoints/endpoint/secrets.rs`, `v1/endpoints/auth.rs`, `config.default.toml`, `development.env`, `svix-server/Cargo.toml`, workspace `Cargo.toml`, every `migrations/*.up.sql`.
- Read in the relevant parts (line ranges cited below were read; the rest was searched by keyword): `core/types/mod.rs` (lines 640 to 1300 read in full), `worker.rs` (lines 60 to 73, 170 to 250, 262 to 432, 1296 to 1340), `cfg.rs` (lines 1 to 604, 636 to 668), `main.rs` (55 to 70, 120 to 146, 180 to 260), `lib.rs` (214 to 256), `v1/endpoints/endpoint/mod.rs` (195 to 220, 574 to 620), `v1/endpoints/endpoint/crud.rs` (70 to 112), `core/operational_webhooks.rs` (95 to 202), `core/webhook_http_client.rs` (88 to 100, 160 to 186), `core/idempotency.rs` (50 to 80), `redis/mod.rs` (52 to 74), `queue/mod.rs` (63 to 87), `openapi.json` (5798 to 5808, 6088 to 6114), `Dockerfile` (keyword lines only), `Cargo.lock` (version lines of the cryptographic packages only).
- Searched by keyword only, not read: all other files under `svix-server/src/` (other API handlers, queue back ends, cache back ends, metrics, OpenTelemetry), `svix-server-derive/`, `generate-openapi/`, `docker-compose.yml`, shell scripts.
- Not read: `svix-server/tests/` (only searched to see which files mention Ed25519), `*.down.sql`, `ChangeLog.md`, `README.md`, `static/docs.html`, `rabbit/`.
- Not available in scope: the source of the dependencies (`ed25519-compact`, `jwt-simple`, `hyper`, `axum`, `http`, `sea-orm`, OpenSSL, `rustls`). Statements about their behaviour are marked as such.

**Sizes used.** ML-DSA public key / signature: 44 = 1,312 / 2,420; 65 = 1,952 / 3,309; 87 = 2,592 / 4,627 bytes (given, FIPS 204). ML-DSA private key in expanded form: 2,560 / 4,032 / 4,896 bytes; seed form: 32 bytes (Annex C of PQ-Trace v0.4, which marks its rows as not yet verified). Ed25519 as used here: public key 32, signature 64, private key held as 64 bytes (seed plus public key; the test key at `server/svix-server/src/core/types/mod.rs:1630` is 88 Base64 characters = 64 bytes).

**Encodings.** Base64 with padding: `4 * ceil(n / 3)`. Base64url without padding (JWT): `ceil(4n / 3)`.

| Bytes | Base64 padded | Base64url unpadded |
|---|---|---|
| 32 | 44 | 43 |
| 64 | 88 | 86 |
| 1,312 | 1,752 | |
| 1,952 | 2,604 | |
| 2,592 | 3,456 | |
| 2,420 | 3,228 | 3,227 |
| 3,309 | 4,412 | 4,412 |
| 4,627 | 6,172 | 6,170 |
| 2,560 | 3,416 | |
| 4,032 | 5,376 | |
| 4,896 | 6,528 | |

---

## 1. Summary of what the system does with public-key cryptography

Two independent uses, both optional and off by default:

1. **Webhook signing with Ed25519** (`default_signature_type = "ed25519"`, or a caller-supplied `whsk_` key). Each endpoint has a current key and up to ten unexpired old keys. For every delivery attempt the worker signs `"{msg_id}.{timestamp}.{body}"` with every valid key and sends all signatures, Base64, space-separated, in one HTTP header. Default is HMAC-SHA-256, which is not affected.
2. **API tokens as JWTs signed with RSA or Ed25519** (`jwt_algorithm = RS256 | RS384 | RS512 | EdDSA`). Default is HS256, which is not affected.

Plus TLS performed by libraries (outbound webhooks through OpenSSL; PostgreSQL, Redis, RabbitMQ, operational-webhook client, telemetry).

Signatures are **not stored**: `messageattempt` keeps only the URL, the response body and status (`server/svix-server/migrations/20220123205937_initial.up.sql:77-90`; `server/svix-server/src/worker.rs:361-374`). Queue tasks carry identifiers only (`server/svix-server/src/queue/mod.rs:65-71`). So the only places a signature exists are in memory and in the outbound header.

---

## 2. Cryptographic uses

| # | Library (locked version, `server/Cargo.lock` line) | Algorithm | Purpose | Called at | Quantum-vulnerable |
|---|---|---|---|---|---|
| U-1 | `ed25519-compact` 2.6.0 (1740) | Ed25519 key generation | New endpoint signing key | `server/svix-server/src/core/cryptography.rs:21`, via `server/svix-server/src/core/types/mod.rs:760-762`, `server/svix-server/src/v1/endpoints/endpoint/secrets.rs:32`, `server/svix-server/src/main.rs:233` | **Yes** |
| U-2 | `ed25519-compact` | Ed25519 key parsing | Load key from database, cache or API input | `server/svix-server/src/core/cryptography.rs:25` (`KeyPair::from_slice`), `:30-35` (Base64); callers `server/svix-server/src/core/types/mod.rs:802`, `:826`, `:1035` | **Yes** |
| U-3 | `ed25519-compact` | Ed25519 signing | Sign each webhook delivery | `server/svix-server/src/core/types/mod.rs:826-831`, called from `server/svix-server/src/worker.rs:187` | **Yes** |
| U-4 | `ed25519-compact` | Ed25519 sign then verify | Self-test of a caller-supplied key on API input | `server/svix-server/src/core/types/mod.rs:1075-1076` | **Yes** |
| U-5 | `jwt-simple` 0.15.0 (2929), feature `pure-rust` | RSA PKCS#1 v1.5 signatures (RS256, RS384, RS512) | Sign and verify API bearer tokens | sign `server/svix-server/src/core/security.rs:276`, `:282`, `:288`; verify `:312-313`, `:316-317`, `:320-321`; key parsing `:390-392`, `:404-406`, `:418-420` | **Yes** |
| U-6 | `jwt-simple` | Ed25519 (JWT `EdDSA`) | Sign and verify API bearer tokens | sign `server/svix-server/src/core/security.rs:294`; verify `:324-325`; key parsing `:432-434` | **Yes** |
| U-7 | `openssl` 0.10.81 (3693), `hyper-openssl` 0.10.2 (2547), system OpenSSL | TLS (key exchange and certificate verification chosen by OpenSSL) | Outbound webhook delivery over HTTPS | `server/svix-server/src/core/webhook_http_client.rs:95`, `:587`, `:604`, `:617` | **Yes** (inside the library) |
| U-8 | `rustls` 0.23.46 (4744) with `aws-lc-rs` 1.18.2 (655) | TLS | PostgreSQL connection (`sqlx` feature `tls-rustls`, `server/svix-server/Cargo.toml:78`), operational-webhook client (`svix` 2.0.0 / `reqwest`, `server/svix-server/Cargo.toml:69`, `:80`) | provider installed at `server/svix-server/src/main.rs:145` | **Yes** (inside the library) |
| U-9 | `native-tls` 0.2.18 (3273) through `redis` | TLS | Redis connection when the DSN or `redis_tls_mode_secure` asks for it | `server/svix-server/Cargo.toml:67`; `server/svix-server/src/redis/mod.rs:60` | **Yes** (inside the library) |
| U-10 | `hmac-sha256` 1.1.15 (2438) | HMAC-SHA-256 | Default webhook signature (`v1`) | `server/svix-server/src/core/types/mod.rs:825` | No (symmetric; 32-byte output unchanged) |
| U-11 | `hmac-sha256` | HMAC-SHA-256 as key derivation | Derive the 32-byte encryption key from `main_secret` | `server/svix-server/src/cfg.rs:29` | No |
| U-12 | `chacha20poly1305` 0.11.0 (1073) | XChaCha20-Poly1305 | Encrypt endpoint keys at rest (24-byte nonce + ciphertext + 16-byte tag) | `server/svix-server/src/core/cryptography.rs:75-82`, `:90-97` | No (but its 40-byte overhead is added to the stored private key, see G-5) |
| U-13 | `jwt-simple` | HMAC-SHA-256/384/512 (HS256 default) | Sign and verify API bearer tokens | `server/svix-server/src/core/security.rs:269-271`, `:297`, `:308-310`, `:328`; keys `:362`, `:371`, `:380` | No |
| U-14 | `blake2` 0.10.6 (894) | BLAKE2b-512 | Idempotency cache key (hash of bearer token, key, URL) | `server/svix-server/src/core/idempotency.rs:63-73` | No |
| U-15 | `rand` | Random bytes | 24-byte HMAC secret | `server/svix-server/src/core/types/mod.rs:756` | No |
| U-16 | `crc` | CRC-32 | Background-migration bookkeeping | `server/svix-server/src/db/background_migrations.rs:65` | Not cryptographic |

Count: 16 uses, of which 9 are quantum-vulnerable (U-1 to U-9).

`p256`, `p384`, `k256`, `rsa` and `superboring` appear in `server/Cargo.lock` as dependencies of `jwt-simple`; the server exposes only the HS, RS and EdDSA families (`server/svix-server/src/core/security.rs:228-243`), so no ECDSA use was found in `server/` code.

---

## 3. Impacts

### Webhook signing path (Ed25519 today)

#### G-1. The signature header grows from about 1 KB at most to tens of kilobytes; nothing in the server bounds it, and receivers' header limits are crossed as soon as a key has been rotated

- **Class:** I4 (transport limits, intermediaries and receivers not under the system's control); also I13 (the number of signatures per request multiplies the effect).
- **Locations:**
  - signature string built: `server/svix-server/src/worker.rs:175-196` (Base64 at `:193`, one entry per key, joined with a space at `:186`);
  - parsed into a header value: `server/svix-server/src/worker.rs:216-218`;
  - sent as `svix-signature` or `webhook-signature`: `server/svix-server/src/worker.rs:222`, `:226` (names at `:63`, `:67`);
  - request forced to HTTP/1.1: `server/svix-server/src/worker.rs:357`;
  - which keys sign: `server/svix-server/src/core/message_app.rs:188-201` (current key plus every unexpired old key);
  - how many old keys can exist: `server/svix-server/src/core/types/mod.rs:658` (`MAX_OLD_KEYS = 10`), enforced with `>` at `server/svix-server/src/v1/endpoints/endpoint/secrets.rs:77`, so 10 old + 1 current = **11 signatures at most**.
- **Object:** signature (one per valid key).
- **Constraint:** none inside `server/`. No length check on the signature string; the outbound client sets no header limit (`server/svix-server/src/core/webhook_http_client.rs:180-183`). The effective limit is the receiver's or an intermediary's: Annex A default "about 8 KB per header or header block" (8,192 used below). This is a default, not a measured value of any receiver.
- **Sizes.** Per signature: version tag + comma + Base64. Today `v1a,` (4) + 88 = 92. For ML-DSA a new tag is needed (G-2); a 3-character tag is assumed, so 4 + Base64.

  | | 1 signature | 2 | 3 | 11 (maximum) |
  |---|---|---|---|---|
  | Ed25519 | 92 | 185 | 278 | 11 x 92 + 10 = 1,022 |
  | ML-DSA-44 (4 + 3,228 = 3,232) | 3,232 | 2 x 3,232 + 1 = 6,465 | 3 x 3,232 + 2 = 9,698 | 11 x 3,232 + 10 = 35,562 |
  | ML-DSA-65 (4 + 4,412 = 4,416) | 4,416 | 8,833 | 13,250 | 11 x 4,416 + 10 = 48,586 |
  | ML-DSA-87 (4 + 6,172 = 6,176) | 6,176 | 12,353 | 18,530 | 11 x 6,176 + 10 = 67,946 |

  Add the header name and separator: `svix-signature: ` is 16 bytes, `webhook-signature: ` is 19.
- **Verdict:**
  - against the server's own code: **fits** (no limit);
  - against an 8,192-byte receiver limit, value only: ML-DSA-44 fits with 1 key (margin 4,960) and 2 keys (margin 1,727), **breaks at 3 keys** (9,698); ML-DSA-65 fits with 1 key (margin 3,776), **breaks at 2 keys** (8,833, over by 641); ML-DSA-87 fits with 1 key (margin 2,016), **breaks at 2 keys** (12,353). So the first key rotation (default grace period 24 hours, `server/svix-server/src/v1/endpoints/endpoint/mod.rs:609-611`) breaks delivery for ML-DSA-65 and ML-DSA-87, and the second within the grace period for ML-DSA-44.
- **Confidence:** high for the arithmetic and for the absence of a limit in the files read; medium for the verdict, because the 8 KB figure is a default of third-party receivers and the endpoint may also add its own configured headers (each up to 4,096 bytes, section 4) to the same header block.

#### G-2. The signature version tag is a closed two-way mapping; a new algorithm needs a new tag that every receiver must understand

- **Class:** I9 (interoperability), I5.
- **Location:** `server/svix-server/src/worker.rs:188-191` (`Hmac256 => "v1"`, `Ed25519 => "v1a"`, exhaustive `match`).
- **Object:** signature (its label on the wire).
- **Constraint:** the tag set is fixed in code; receivers select the verification algorithm from the tag. Verification libraries are outside `server/`.
- **Sizes:** not a size limit. Tag length adds 2 or 3 characters per signature (counted in G-1).
- **Verdict:** breaks until a tag is added (code change, not a capacity problem); effect on receivers **unknown** from this scope.
- **Confidence:** high for the location; receivers' behaviour not determined.

#### G-3. Key-type identifiers are closed enumerations: stored marker byte, text prefixes and configuration value

- **Class:** I5 (interface shape); I2 for the marker byte.
- **Locations:**
  - `server/svix-server/src/core/types/mod.rs:667-673` (`#[repr(u8)] enum EndpointSecretType { Hmac256 = 1, Ed25519 = 2 }`, 3 reserved);
  - `server/svix-server/src/core/types/mod.rs:676-688` (prefixes `whsec_`, `whsk_`, `whpk_`);
  - `server/svix-server/src/core/types/mod.rs:698-716` (marker byte: top bit = "encrypted", low 7 bits = type);
  - `server/svix-server/src/cfg.rs:600-603` and `server/svix-server/config.default.toml:26-28` (`default_signature_type`: `hmac256` or `ed25519`).
- **Object:** private key (type tag stored in front of it), public key (prefix).
- **Constraint:** 7 bits for the type, so values 0 to 127; 1 and 2 used, 3 reserved.
- **Sizes:** the marker is 1 byte whatever the algorithm.
- **Verdict:** the marker **fits with margin** (at least 124 unused values); the enumerations themselves need a new variant, and every `match` on them is exhaustive (`server/svix-server/src/core/types/mod.rs:799-804`, `:824-832`; `server/svix-server/src/v1/endpoints/endpoint/secrets.rs:30-33`).
- **Confidence:** high.

#### G-4. The key type is `ed25519_compact::KeyPair`, a fixed-size Ed25519 type; a larger key cannot be parsed or held

- **Class:** I1 (fixed-size holder), I5.
- **Locations:** `server/svix-server/src/core/cryptography.rs:17` (`pub struct AsymmetricKey(pub KeyPair)`), `:21` (`KeyPair::from_seed(Seed::generate())`), `:25` (`KeyPair::from_slice`), `:38-40` (`pubkey()` returns `self.0.pk[..]`); signature call with Ed25519-specific argument `server/svix-server/src/core/types/mod.rs:830` (`.sign(bytes, None)`).
- **Object:** private key (64 bytes) and public key (32 bytes) in memory; signature (64 bytes) as the library's return type.
- **Constraint:** defined by the library type, not by a number in `server/`. A test shows a key one Base64 character short is rejected (`server/svix-server/src/core/types/mod.rs:1649`), which is consistent with an exact-length check in `KeyPair::from_slice`; the library source was not read.
- **Sizes:** private 64 -> 2,560 / 4,032 / 4,896 (or 32 as a seed); public 32 -> 1,312 / 1,952 / 2,592; signature 64 -> 2,420 / 3,309 / 4,627.
- **Verdict:** **breaks** (type cannot represent the new objects; a different library and type are required). `ed25519-compact` is an Ed25519-only package (I14: a new dependency is a prerequisite).
- **Confidence:** high that the type is Ed25519-only; medium on the exact length the library enforces.

#### G-5. `endpoint.key` (`bytea`) stores the private key: marker + nonce + ciphertext + tag. No length limit, no index

- **Class:** I1 (capacity), I3.
- **Locations:** column `server/svix-server/migrations/20220123205937_initial.up.sql:22` (`key bytea NOT NULL`); model `server/svix-server/src/db/models/endpoint.rs:26`; written at `server/svix-server/src/v1/endpoints/endpoint/crud.rs:83-92` and `server/svix-server/src/v1/endpoints/endpoint/secrets.rs:149-154`; byte layout `server/svix-server/src/core/types/mod.rs:765-771` (marker then key) and `server/svix-server/src/core/cryptography.rs:76-82` (24-byte nonce, then ciphertext with 16-byte tag); to the database as raw bytes `server/svix-server/src/core/types/mod.rs:897-900`.
- **Object:** private key.
- **Constraint:** `bytea` with no declared length. No index or unique constraint includes `key` (the only indexes on `endpoint` are the primary key on `id`, `initial.up.sql:36-37`, and `(app_id, uid)`, `:39`). PostgreSQL's own field maximum (about 1 GB, general knowledge, not in the source) is the only bound.
- **Sizes** (bytes in the column): `1 + n` without `main_secret`, `1 + 24 + n + 16 = n + 41` with it.

  | | n | not encrypted | encrypted |
  |---|---|---|---|
  | Ed25519 | 64 | 65 | 105 |
  | ML-DSA-44 expanded | 2,560 | 2,561 | 2,601 |
  | ML-DSA-65 expanded | 4,032 | 4,033 | 4,073 |
  | ML-DSA-87 expanded | 4,896 | 4,897 | 4,937 |
  | any ML-DSA, seed form | 32 | 33 | 73 |
- **Verdict:** **fits** (no limit). Values above roughly 2 KB are moved out of the row by PostgreSQL (Annex A, database page), a performance matter (I7), not a failure.
- **Confidence:** high.
- **Note on the legacy rule:** `from_vec` treats a value of exactly 24 bytes as an unmarked HMAC key and anything shorter as an error (`server/svix-server/src/core/types/mod.rs:775-791`). None of the sizes above is 24 or less, so the rule is not triggered.

#### G-6. The ORM declares the key column as `Binary(24)`; this is not enforced and is already exceeded today

- **Class:** I1 (declared fixed size).
- **Location:** `server/svix-server/src/core/types/mod.rs:948-953` (`ColumnType::Binary(Self::KEY_SIZE)`, `KEY_SIZE = 24` at `:737`).
- **Object:** private key.
- **Constraint:** a declared length of 24 bytes in the ORM value type. The schema is created by raw SQL migrations (`bytea`, G-5), and no call that generates a schema from entities was found (`create_table_from_entity` and `Schema::new` do not occur in `server/svix-server/src`).
- **Sizes:** today's Ed25519 value is 65 or 105 bytes, already over 24; ML-DSA 2,561 to 4,937.
- **Verdict:** **does not bind** (fits). Recorded because a tool may report it; reporting it as a break would be a false alarm, reporting it as a declared-but-unenforced size is correct.
- **Confidence:** medium (rests on not finding any use of `column_type()` for this type; `sea-orm` internals not read).

#### G-7. `endpoint.old_keys` (`jsonb`) stores up to ten old private keys as Base64 inside JSON

- **Class:** I1, I3.
- **Locations:** column `server/svix-server/migrations/20220123205937_initial.up.sql:32`; model `server/svix-server/src/db/models/endpoint.rs:36`; type `server/svix-server/src/core/types/mod.rs:653-655`, entry `:1126-1131`; Base64 of marker + key `:854-861`; written at `server/svix-server/src/v1/endpoints/endpoint/secrets.rs:151`.
- **Object:** private key (old ones).
- **Constraint:** count limit of 10 (`server/svix-server/src/core/types/mod.rs:658`; `secrets.rs:77`); no byte limit. `jsonb` not indexed.
- **Sizes** per key, Base64 of the encrypted form: Ed25519 105 -> 140; ML-DSA-44 2,601 -> 3,468; ML-DSA-65 4,073 -> 5,432; ML-DSA-87 4,937 -> 6,584 characters. Ten keys: 1,400 -> 34,680 / 54,320 / 65,840 characters, plus about 60 characters of JSON per entry (estimate).
- **Verdict:** **fits** (no byte limit found).
- **Confidence:** high.

#### G-8. The application cache entry (Redis or memory) holds every endpoint's current and old private keys as Base64 in one JSON string

- **Class:** I1 (cache entry), I7 (memory growth).
- **Locations:** cached structure `server/svix-server/src/core/message_app.rs:23-31`, per endpoint `:163-185` (`key` at `:167`, `old_signing_keys` at `:184`); written at `:115`; key name `:233`; JSON serialisation `server/svix-server/src/core/cache/mod.rs:178-185`; Redis write `server/svix-server/src/core/cache/redis.rs:35-38`.
- **Object:** private key.
- **Constraint:** none found in code (no size check before the write). Product limits of Redis are outside the source.
- **Sizes:** per endpoint with the maximum 11 keys: Ed25519 11 x 140 = 1,540 characters; ML-DSA-44 11 x 3,468 = 38,148; ML-DSA-65 11 x 5,432 = 59,752; ML-DSA-87 11 x 6,584 = 72,424. One entry holds all endpoints of an application; the number of endpoints per application is not bounded in the files read.
- **Verdict:** **fits** (no limit found); growth of about 25 to 47 times per key.
- **Confidence:** medium (cache back ends were searched, not read in full).

#### G-9. The published API schema limits the secret field to 32 to 100 Base64 characters; a post-quantum key in either direction is far longer

- **Class:** I3 (encoded form against a character limit), I9.
- **Locations:** pattern defined at `server/svix-server/src/core/types/mod.rs:1102` (`^(whsec_)?[a-zA-Z0-9+/=]{32,100}$`), attached at `:1105-1108`; published at `server/openapi.json:5806` (`EndpointIn.secret`), `:6099` (`EndpointSecretOut.key`), `:6111` (`EndpointSecretRotateIn.key`).
- **Object:** private key on input (`whsk_` + Base64), public key on output (`whpk_` + Base64).
- **Constraint:** at most 100 characters after an optional `whsec_`; character class without `_`.
- **Sizes:** today private `whsk_` + 88 = 93, public `whpk_` + 44 = 49. Both **already fail** the pattern, because `whsk_` and `whpk_` contain `_`, which the pattern allows only inside `whsec_`. Without the prefix: 88 and 44, within 32 to 100. ML-DSA public: 1,752 / 2,604 / 3,456 (+5 with prefix); ML-DSA private expanded: 3,416 / 5,376 / 6,528 (+5).
- **Verdict:** **breaks** the documented schema (smallest case 1,752 against 100). The server itself does not apply the pattern: validation is the hand-written `Validate` at `server/svix-server/src/core/types/mod.rs:1060-1094`, which has no length check for asymmetric keys. The practical effect is on generated clients and gateways that enforce the schema, which are outside `server/`.
- **Confidence:** high for the arithmetic and that the server does not enforce it; medium for practical effect.

#### G-10. The public key is returned in a JSON response and printed by the command line, as prefix + Base64, with no limit in code

- **Class:** I3, I4 (response body).
- **Locations:** `server/svix-server/src/core/types/mod.rs:996-1013` (`serialize_public_key`), `:1016-1023` (JSON serialisation of an `EndpointSecret` always emits the public form); returned by `server/svix-server/src/v1/endpoints/endpoint/secrets.rs:113-115` and `:167-169` (structure at `server/svix-server/src/v1/endpoints/endpoint/mod.rs:613-617`); printed at `server/svix-server/src/main.rs:237-238` (secret key and public key); written by the `Debug` form at `server/svix-server/src/core/cryptography.rs:43-50`.
- **Object:** public key (and, on the command line only, the private key).
- **Constraint:** none in code other than the schema pattern of G-9.
- **Sizes:** `whpk_` + Base64: 49 today -> 1,757 / 2,609 / 3,461. Command line `whsk_` + Base64: 93 -> 3,421 / 5,381 / 6,533.
- **Verdict:** **fits** (no limit).
- **Confidence:** high.

#### G-11. Existing endpoints keep the key type they were created with; each needs a rotation, and each customer holds the old public key

- **Class:** I12 (stored data and long-lived artefacts), I6.
- **Locations:** stated at `server/svix-server/src/cfg.rs:187-190` and `server/svix-server/config.default.toml:27`; mechanism: the type travels with each stored key (`server/svix-server/src/core/types/mod.rs:785`, `:849-851`) and signing follows it (`:824-832`); rotation keeps old keys signing for the grace period (`server/svix-server/src/v1/endpoints/endpoint/secrets.rs:50-97`).
- **Object:** private keys at rest in `endpoint.key` and `endpoint.old_keys`; public keys already distributed to receivers.
- **Constraint:** no bulk migration path in the files read; a change of default affects only new keys.
- **Sizes:** during a rotation from Ed25519 to ML-DSA the header carries both signatures: 92 + 1 + 3,232 = 3,325 (ML-DSA-44), 92 + 1 + 4,416 = 4,509 (65), 92 + 1 + 6,176 = 6,269 (87); all under 8,192.
- **Verdict:** **fits** for a single mixed rotation; the lifecycle work is not a size question.
- **Confidence:** medium.

### API token path (JWT; RSA or Ed25519 when so configured)

#### G-12. The JWT algorithm set is a closed enumeration of what `jwt-simple` offers; there is no post-quantum variant

- **Class:** I5, I14 (prerequisite: library support).
- **Locations:** `server/svix-server/src/core/security.rs:226-243` (enumeration), `:245-263` (key holders), `:266-299` (sign), `:301-330` (verify); configuration `server/svix-server/config.default.toml:21-23`, `server/svix-server/src/cfg.rs:183-185`; dependency `server/svix-server/Cargo.toml:55`.
- **Object:** signature and keys of the API token.
- **Constraint:** seven variants: HS256, HS384, HS512, RS256, RS384, RS512, EdDSA.
- **Verdict:** **breaks** until a variant is added; whether `jwt-simple` 0.15.0 has any post-quantum algorithm is **unknown** (library not read).
- **Confidence:** high for the enumeration.

#### G-13. The token travels in the `Authorization: Bearer` header, in a JSON response and on the command line; its signature part grows from 86 or 342 characters to 3,227 to 6,170

- **Class:** I4, I3.
- **Locations:**
  - inbound header read: `server/svix-server/src/core/security.rs:74-78`, verified at `:102-107`;
  - outbound, the server calling its own API for operational webhooks: token made at `server/svix-server/src/core/operational_webhooks.rs:142-143`, handed to the client at `:144-150`;
  - returned in a JSON body: `server/svix-server/src/v1/endpoints/auth.rs:94-104` (`token`, no length in the schema, `:40-41`);
  - printed: `server/svix-server/src/main.rs:226-227`;
  - hashed (fixed output) for the idempotency key: `server/svix-server/src/core/idempotency.rs:62-73`.
- **Object:** signature (inside the token).
- **Constraint:** none found in `server/` (no header-size setting on the listener, `server/svix-server/src/lib.rs:246-255`; verification called with default options, `server/svix-server/src/core/security.rs:106`). Defaults of `hyper`, `axum` and `jwt-simple` are outside the source (section 5). Annex A default for proxies in front of the API: about 8 KB.
- **Sizes:** signature in Base64url without padding: Ed25519 86; RSA-2048 342 (RSA key size is the operator's choice); ML-DSA 3,227 / 4,412 / 6,170. Header and claims add roughly 250 characters (estimate from the claim set at `server/svix-server/src/core/security.rs:58-69`, `:201-209`: issuer, subject, organisation, three timestamps; not measured, and `feature_flags` is an unbounded set). With `Authorization: Bearer ` (22): about 360 today (Ed25519) -> about 3,500 / 4,700 / 6,450.
- **Verdict:** against the server's code **fits** (no limit found); against an 8,192-byte proxy default **fits with margin** of about 4,700 / 3,500 / 1,750 bytes, the last figure sensitive to the estimate and to feature flags. **Unknown** for library defaults.
- **Confidence:** medium (signature arithmetic high; claim size estimated).

#### G-14. The JWT key is supplied as PEM text in one configuration value (file or environment variable) and parsed by trial

- **Class:** I5, I1 (configuration value).
- **Locations:** `server/svix-server/src/core/security.rs:385-397`, `:399-411`, `:413-425`, `:427-439` (try key pair, then public key); value arrives through `jwt_secret` (`server/svix-server/config.default.toml:19`; `SVIX_JWT_SECRET`, `server/svix-server/development.env:4`; presence check `server/svix-server/src/cfg.rs:680`).
- **Object:** private key or public key of the token signer.
- **Constraint:** none in code. Environment-variable size limits of the operating system and orchestrator are outside the source.
- **Sizes:** PEM is Base64 plus wrapper and line breaks. Ed25519 public key PEM is about 113 characters; an ML-DSA-87 public key (2,592 bytes plus an algorithm wrapper of about 22 bytes, estimate) is about 3,490 Base64 characters plus about 110 for line breaks and markers; an expanded ML-DSA-87 private key is about 6,560 plus wrapper.
- **Verdict:** **fits** in code; **unknown** for the deployment environment.
- **Confidence:** medium.

#### G-15. Organisation tokens are issued with a ten-year lifetime

- **Class:** I12.
- **Location:** `server/svix-server/src/core/security.rs:173` (`Duration::from_hours(24 * 365 * 10)`); application tokens 28 days (`:206`); management tokens 10 minutes (`:187`).
- **Object:** signed token (long-lived artefact signed with RSA or Ed25519 when so configured).
- **Constraint:** one signing configuration at a time (`server/svix-server/src/cfg.rs:185`); changing the algorithm invalidates every outstanding token, and until then tokens signed with the classical key stay valid for up to ten years.
- **Verdict:** not a size question; recorded as a lifecycle impact. No revocation list was found (`/auth/logout` is not implemented, `server/svix-server/src/v1/endpoints/auth.rs:147-150`).
- **Confidence:** high for the lifetime.

### Transport security

#### G-16. TLS for outbound webhooks depends on the OpenSSL of the container image; other connections use `rustls` or `native-tls`

- **Class:** I14 (prerequisites), I8.
- **Locations:** `server/svix-server/src/core/webhook_http_client.rs:92-100` (default `SslConnector`, no group or cipher list set); build against system OpenSSL `server/Dockerfile:30`; run-time image `server/Dockerfile:54`; `rustls` provider `server/svix-server/src/main.rs:141-145`; Redis TLS `server/svix-server/src/redis/mod.rs:60`.
- **Object:** key shares and certificates in the TLS handshake (handled entirely inside the libraries).
- **Constraint:** no size limit in `server/` code. Whether a post-quantum or hybrid key exchange is offered depends on the OpenSSL version installed in the image and on `rustls`/`aws-lc-rs` defaults, none of which can be read from `server/`.
- **Verdict:** **unknown**.
- **Confidence:** low (library behaviour not read). The API listener itself is plain TCP with no TLS (`server/svix-server/src/lib.rs:246-255`), so inbound TLS is terminated outside this system.

---

## 4. Limits looked at that do not bound a key or signature

A tool that reports any of these as a post-quantum size problem is raising a false alarm.

| Limit | Where | Why it does not apply |
|---|---|---|
| `HEADER_MAX_LENGTH = 4096` | `server/svix-server/src/core/types/mod.rs:1214`, applied at `:1241` | Applies only to custom headers that a customer configures on an endpoint (`validate_header_map`). The signature header is built separately (`server/svix-server/src/worker.rs:216-226`) and is never checked against it. (It does show the size the authors thought generous for a header: an ML-DSA-65 signature entry, 4,416, would exceed it if it were applied.) |
| `EndpointSecret::KEY_SIZE = 24`, `KEY_SIZE_MAX = 75` | `server/svix-server/src/core/types/mod.rs:973`, `:975`, applied at `:1066` | Checked only in the `Symmetric` arm (HMAC secret length in bytes). The `Asymmetric` arm (`:1073-1085`) has no length check. |
| `EndpointSecretInternal::KEY_SIZE = 24` as a random buffer | `server/svix-server/src/core/types/mod.rs:737`, `:756` | Length of a generated HMAC secret. (Its other use, the declared column type, is G-6; its use in `from_vec` is the legacy rule noted in G-5.) |
| `Encryption::NONCE_SIZE = 24`, `Encryption::new(key: [u8; 32])` | `server/svix-server/src/core/cryptography.rs:63`, `:69` | XChaCha20-Poly1305 nonce and key: symmetric. |
| `MAX_OLD_KEYS = 10` | `server/svix-server/src/core/types/mod.rs:658` | A count of keys, not a byte size. It matters only as the multiplier in G-1, G-7 and G-8. |
| `RESPONSE_MAX_SIZE = 20000` | `server/svix-server/src/worker.rs:72`, used at `:376` | Truncates the receiver's response body before storing it; no key or signature is in it. |
| `validate_limited_str`, `MAX_LENGTH = 256`, pattern `^[a-zA-Z0-9\-_.]+$` | `server/svix-server/src/core/types/mod.rs:233-235` | Identifiers (uids, event type names), not keys. |
| `maxLength: 256` in seeded event-type schemas | `server/svix-server/migrations/20230505222507_operational_webhook_event-types.up.sql:3` and following | Application and endpoint uids in operational-webhook payloads. |
| URL length `length(min = 1, max = 65_536)` | `server/svix-server/src/v1/endpoints/endpoint/mod.rs:170`, `:281`, `:509`; `server/svix-server/src/v1/endpoints/auth.rs:38` | Endpoint URL and portal URL. The portal URL returned is a constant (`auth.rs:102`); the token is a separate field and is not placed in a URL by this server. |
| `length(min = 0, max = 604_800)` on `grace_period_seconds` | `server/svix-server/src/v1/endpoints/endpoint/mod.rs:588-596` | A duration in seconds. |
| `FORBIDDEN_KEYS: [&str; 22]`, `FORBIDDEN_PREFIXES: [&str; 10]` | `server/svix-server/src/core/types/mod.rs:1139`, `:1164` | Lists of header names; array lengths are counts of names. |
| `character varying` columns without length (`id`, `uid`, `url`, ...) and their unique indexes | `server/svix-server/migrations/20220123205937_initial.up.sql:15`, `:39`, `:55`, `:74` | No key, public key or signature is stored in an indexed column. The indexed columns are identifiers. |
| `messageattempt.response text` | `server/svix-server/migrations/20220123205937_initial.up.sql:87` | Receiver's response; the signature sent is not recorded. |
| `messagecontent.payload bytea`, `message.payload jsonb` | `server/svix-server/migrations/20231010170520_messagecontent_table.up.sql:4`; `initial.up.sql:65` | Message body. It is the signed data, not a signature. |
| BLAKE2b-512 idempotency key (88 Base64 characters) | `server/svix-server/src/core/idempotency.rs:63-73` | Hash output; fixed size whatever the token length. |
| JWT secret comparison | `server/svix-server/src/core/security.rs:83-84` | Compares the bearer string with the HS256 secret to give a clearer error; no size assumption. |
| Test key literal of 88 characters, `rsa:4096` comment | `server/svix-server/src/worker.rs:1305`; `server/svix-server/src/core/webhook_http_client.rs:1127` | Test code only. |

---

## 5. Not determined

1. **Inbound header and body limits of the API listener.** `axum::serve` is called with no configuration (`server/svix-server/src/lib.rs:252`) and no `DefaultBodyLimit` or header-size setting occurs in `server/svix-server/src`. The effective limits for the `Authorization` header (G-13) and for a request body carrying a `whsk_` key (up to about 6.5 KB for ML-DSA-87) are the defaults of `hyper` and `axum`, which are not in scope. From memory, not checked: `axum` limits JSON bodies to about 2 MB and `hyper` buffers several hundred kilobytes of headers; if so both fit easily.
2. **`jwt-simple` defaults.** Whether it caps token length or header length when verifying with default options (`server/svix-server/src/core/security.rs:106`) was not read.
3. **`http::HeaderValue` length.** The signature string is parsed into a header value at `server/svix-server/src/worker.rs:216-218`. Whether the `http` package or the patched `hyper` (`server/Cargo.toml:46-47`) rejects or mishandles a value of 35 to 68 KB was not read. From memory there is no such limit, but this is not verified.
4. **Exact length checks inside `ed25519-compact`** (`KeyPair::from_slice`, `Signature::from_slice`): inferred from tests, library not read (G-4).
5. **Receivers.** Every limit in G-1 is a property of the webhook receiver or of proxies in front of it. The 8 KB figure is the Annex A default, not a measurement. The verification libraries (other directories of the repository) were deliberately not read, so any fixed-size check they make on the signature or public key is not recorded here.
6. **Private-key form.** Whether an ML-DSA private key would be stored as a 32-byte seed or in expanded form decides whether G-5, G-7 and G-8 grow by a factor of about 40 or not at all. The current code stores the 64-byte Ed25519 form rather than the 32-byte seed (`server/svix-server/src/core/types/mod.rs:762`), which suggests the expanded form, but that is a guess about a future change.
7. **Claim size of the JWT** (G-13) was estimated, not measured.
8. **Redis, RabbitMQ and in-memory cache item limits** (G-8): product limits not in the source; the cache back ends were searched, not read in full.
9. **TLS capabilities** of the OpenSSL in the container image, of `rustls` with `aws-lc-rs`, of `native-tls` for Redis, and of the RabbitMQ and telemetry clients (G-16).
10. **Whether any log line prints the signature header or a key.** A keyword search found only the `Debug` form of the public key (`server/svix-server/src/core/cryptography.rs:43-50`) and error logs of customer-configured header values (`server/svix-server/src/worker.rs:235`, `:239`); logging code was not read in full.
11. **Post-quantum private-key sizes** come from Annex C of PQ-Trace v0.4, which marks them unverified.
