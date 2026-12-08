# Ground truth: Radicle Heartwood

Answer sheet of the places where replacing today's public-key cryptography with post-quantum algorithms causes trouble in Radicle Heartwood. Written by hand, to grade an automated tool.

## 1. Header

| Item | Value |
|---|---|
| System | Radicle Heartwood (peer-to-peer code collaboration stack, Rust) |
| Location read | `pilots/heartwood/target` |
| Commit | `7ba9e5b6f1873f04cb53ccabdc0edc76b4bdd238` |
| Scope | The Rust workspace (`crates/*`, root `Cargo.toml`, `Cargo.lock`) and the SQL schema and migration files in it |
| Out of scope | `build/`, `scripts/`, `simulation/`, nix files, man pages, test code (the few places where a test was used as evidence are marked "test evidence") |
| Date | 2026-12-08 |
| How it was written | By reading the source by hand. Nothing in the target was built, run, tested or installed. It was written before the tool was run on this system, and without reading the tool, other pilots, or any other file under `docs/` except `docs/PQ-Trace-v0.4.md` (section 5, Annexes A to C) |
| Impact classes | I1 to I14 as named in PQ-Trace v0.4 section 5 |
| Target sizes | ML-DSA-44: public key 1,312, signature 2,420. ML-DSA-65: 1,952 and 3,309. ML-DSA-87: 2,592 and 4,627 (bytes). Annex C gives the same figures and marks them unverified |

All paths below are relative to the repository root (`pilots/heartwood/target`).

### 1.1 Files read in full

- `Cargo.toml` (root)
- `crates/radicle-crypto/Cargo.toml`, `src/lib.rs`, `src/ssh.rs`, `src/seed.rs`, `src/ssh/keystore.rs`, `src/ssh/agent.rs`
- `crates/radicle-protocol/src/wire.rs`, `src/wire/message.rs`, `src/wire/frame.rs`, `src/service/message.rs`, `src/deserializer.rs`
- `crates/radicle-node/src/reactor/session.rs`, `src/fingerprint.rs`, `src/runtime/thread.rs`
- `crates/radicle/src/identity/did.rs`
- `crates/radicle-cob/src/signatures.rs`, `src/backend/git/change.rs`
- `crates/radicle-core/src/node.rs`
- All 15 SQL files: `crates/radicle/src/node/db/schema.sql`, `node/db/migrations/1.sql` to `10.sql`, `node/notifications/schema.sql`, `node/policy/schema.sql`, `cob/cache/migrations/1.sql`, `cob/cache/migrations/3.sql`

### 1.2 Files read in part (line ranges)

| File | Lines |
|---|---|
| `crates/radicle-protocol/src/wire/varint.rs` | 1–200 |
| `crates/radicle-protocol/src/bounded.rs` | 1–120 |
| `crates/radicle-protocol/src/service/gossip/store.rs` | 90–129, 326–383 |
| `crates/radicle-protocol/src/service.rs` | 110–122, 1450–1462, 2125–2160 |
| `crates/radicle-node/src/wire.rs` | 1–1299 (the rest is test code) |
| `crates/radicle-node/src/worker/upload_pack.rs` | 1–135, 255–308 |
| `crates/radicle-node/src/worker/channels.rs` | 150–230 |
| `crates/radicle-node/src/main.rs` | 300–335 |
| `crates/radicle/src/storage/refs.rs` | 1–470 |
| `crates/radicle/src/storage/refs/sigrefs/read.rs` | 186–235, 505–564 |
| `crates/radicle/src/storage/refs/sigrefs/write.rs` | 300–354 |
| `crates/radicle/src/storage/refs/sigrefs/git.rs` | 85–114 |
| `crates/radicle/src/identity/doc.rs` | 1–330, 395–584, 960–1044 |
| `crates/radicle/src/identity/project.rs` | 60–72, 194–212 |
| `crates/radicle/src/cob/identity.rs` | 48–92, 905–915, 1336–1387 |
| `crates/radicle/src/node.rs` | 50–129, 392–404 |
| `crates/radicle/src/node/config.rs` | 125–240 |
| `crates/radicle/src/profile.rs` | 110–160, 225–365 |
| `crates/radicle/src/git.rs` | 536–600, 766–790 |
| `crates/radicle-cob/src/change/store.rs` | 60–159 |
| `crates/radicle-fetch/src/state.rs` | 20–119, 290–414 |
| `crates/radicle-fetch/src/stage.rs` | 190–202 |
| `crates/radicle-cli/src/terminal/format.rs` | 15–104 |
| `crates/radicle-cli/src/git.rs` | 228–312, 425–436 |
| `crates/radicle-cli/src/commands/auth.rs` | 58–70, 196–204 |
| `crates/radicle-surf/src/repo.rs` | 372–392 |

### 1.3 Only searched (grep), not read through

Everything else under `crates/*` (in particular the rest of `radicle`, `radicle-cli`, `radicle-node`, `radicle-protocol`, `radicle-fetch`, `radicle-remote-helper`, `radicle-cob`, `radicle-git-metadata`, `radicle-git-ref-format`, `radicle-oid`, `radicle-surf`, `radicle-term`), the other crate manifests, and `Cargo.lock` (package names and versions only). Searches were for: cryptographic library names and calls; `sign`, `verify`, `Signature`, `PublicKey`, `NodeId`, `Did`; fixed arrays of 32, 33, 48 and 64 bytes; constants named `MAX`, `LIMIT`, `LEN`, `SIZE`, `CAPACITY`, `BYTES`; SQL `INSERT` statements; `to_human`, `to_namespace`, `refs/namespaces`; URL schemes. Line numbers quoted from these files were seen in the search output.

### 1.4 Not read

- `build/`, `scripts/`, `simulation/`, `systemd/`, `windows/`, nix files, man pages, `.github/`, `.radicle/`, top-level documents.
- Test modules and test fixtures, except where cited as test evidence.
- Third-party crates (`cyphernet`, `cypheraddr`, `ssh-key`, `ssh-agent-lib`, `ed25519-dalek`, `curve25519-dalek`, `multibase`, `git2`/libgit2, `sqlite`, `gix-*`) and the external `git`, `ssh-keygen` and `ssh-agent` programs. Their source is not in the repository. Anything said about them is from general knowledge and is marked so.

### 1.5 Assumptions used in the arithmetic

- **A1.** A post-quantum key or signature is carried raw wherever the Ed25519 one is raw today, with no added length prefix or type tag.
- **A2.** The multicodec prefix of a post-quantum public key stays 2 bytes, as for Ed25519 (`crates/radicle-crypto/src/lib.rs:99`). The actual code for ML-DSA is not in the workspace.
- **A3.** Where an SSH algorithm name is needed, a 12-character name is assumed (Ed25519 uses the 11-character `ssh-ed25519`). No ML-DSA name exists in the workspace.
- **A4.** Base58 length of n bytes is at most ceil(n × 1.3657) characters; it can be one shorter. Multibase adds one leading `z`.
- **A5.** A repository id in text is 29 characters (`z3gqcJUoA1n9HaHKufZs5FCSGazv5`, `crates/radicle-node/src/worker/upload_pack.rs:253`).

Encoded sizes used repeatedly:

| Object | Ed25519 today | ML-DSA-44 | ML-DSA-65 | ML-DSA-87 |
|---|---|---|---|---|
| Public key, raw bytes | 32 | 1,312 | 1,952 | 2,592 |
| Signature, raw bytes | 64 | 2,420 | 3,309 | 4,627 |
| Node id text: `z` + base58(2 + key) | 48 chars (34 bytes → 47) | 1,795–1,796 (1,314 bytes) | 2,669–2,670 (1,954 bytes) | 3,543–3,544 (2,594 bytes) |
| DID text: `did:key:` + node id | 56 | 1,803–1,804 | 2,677–2,678 | 3,551–3,552 |
| Signature as multibase text: `z` + base58(sig) | 88–89 | 3,305–3,306 | 4,519–4,520 | 6,319–6,320 |

## 2. Cryptographic uses

"QV" = quantum-vulnerable (broken by a large quantum computer running Shor's algorithm).

| # | Library | Algorithm | Purpose | Call site (path:line) | QV |
|---|---|---|---|---|---|
| U1 | `ed25519-dalek` 2.2.0 | Ed25519 signing | The one signing primitive; all signatures below go through it | `crates/radicle-crypto/src/lib.rs:646-649` | **Yes** |
| U2 | `ed25519-dalek` 2.2.0 | Ed25519 verification (`verify_strict`) | The one verification primitive | `crates/radicle-crypto/src/lib.rs:437-440` | **Yes** |
| U3 | `ed25519-dalek`, `getrandom` | Ed25519 key generation from a 32-byte seed | Node identity key, created by `rad auth` | `crates/radicle-crypto/src/lib.rs:540-542`; `crates/radicle-crypto/src/ssh/keystore.rs:98`; `crates/radicle-cli/src/commands/auth.rs:62-67` | **Yes** |
| U4 | `curve25519-dalek` 4.1.3 | Diffie-Hellman on Edwards25519, using the Ed25519 secret scalar | Key agreement for the peer handshake | `crates/radicle-crypto/src/lib.rs:599-605`, `683-691` | **Yes** (key exchange) |
| U5 | `cyphernet` 0.5.4 (`noise-framework` 0.4.1) | Noise XK handshake, SHA-256 | Peer session handshake; authenticates the remote node id | `crates/radicle-node/src/wire.rs:43-46`, `67`, `1264-1276`; ephemeral key at `1269` | **Yes** (key exchange) |
| U6 | via U1, U2 | Ed25519 | Signing and verifying gossip announcements (node, inventory, refs) | `crates/radicle-protocol/src/service/message.rs:272`, `379`; `crates/radicle-protocol/src/service.rs:1457` | **Yes** |
| U7 | via U1, U2 | Ed25519 | Signed refs (`rad/sigrefs`): signature over the canonical refs list | `crates/radicle/src/storage/refs/sigrefs/write.rs:328-331`; `crates/radicle/src/storage/refs/sigrefs/read.rs:371-373`; `crates/radicle/src/storage/refs.rs:450` | **Yes** |
| U8 | via U1, U2; `ssh-key` 0.6.7 | Ed25519 in OpenSSH signature (SSHSIG) format | Collaborative object (COB) change signature, stored in the commit's `gpgsig` header | `crates/radicle-cob/src/backend/git/change.rs:118`; `crates/radicle-cob/src/change/store.rs:133-136`, `146-147`; `crates/radicle-crypto/src/ssh.rs:29-57` | **Yes** |
| U9 | via U1, U2 | Ed25519 | Identity document signatures by delegates | `crates/radicle/src/identity/doc.rs:1029`, `984-987`; `crates/radicle/src/cob/identity.rs:1168`, `1302` | **Yes** |
| U10 | `ssh-key` 0.6.7 | OpenSSH private and public key file format; optional passphrase encryption | Key storage on disk (`keys/radicle`, `keys/radicle.pub`) | `crates/radicle-crypto/src/ssh/keystore.rs:110-115`, `150`, `165`, `184`, `201-204` | Key type **yes**; the passphrase encryption is symmetric (not size-affected; cipher is chosen inside `ssh-key`, not in the workspace) |
| U11 | `ssh-agent-lib` 0.6.0 | Ed25519 via the SSH agent protocol | Signing with a key held by `ssh-agent`; adding the key to the agent | `crates/radicle-crypto/src/ssh/agent.rs:101-114`, `126-134`; `crates/radicle/src/profile.rs:351` | **Yes** |
| U12 | external `git` and `ssh-keygen` | Ed25519 SSH signatures | Signing the user's ordinary git commits with the node key; `.gitsigners` allowed-signers file | `crates/radicle-cli/src/git.rs:240-260`, `433-435` | **Yes** (performed outside the workspace) |
| U13 | `ssh-key` | SHA-256 fingerprint of the SSH-encoded public key | Node key fingerprint file; `rad self` output | `crates/radicle-crypto/src/ssh.rs:72-76`; `crates/radicle-node/src/fingerprint.rs:76`, `85` | No (hash; output size does not depend on key size) |
| U14 | `scrypt` 0.11 | scrypt | Proof-of-work over node announcements | `crates/radicle-protocol/src/service/message.rs:84-93` | No (not size-affected) |
| U15 | libgit2, `gix-hash` | SHA-1 | Git object ids; repository id; **every signature in U7–U9 signs data named by SHA-1 ids** | `crates/radicle/src/identity/doc.rs:1017`; `crates/radicle-oid/src/lib.rs:80`; `crates/radicle-protocol/src/wire.rs:386-395` | No (hash; not size-affected; weakness of SHA-1 is a separate matter) |
| U16 | `siphasher` 1.0 | SipHash-1-3, randomly keyed | Hash-map hasher | `crates/radicle/src/collections.rs:33-36` | No |
| U17 | `bloomy` 1.2 | Bloom filter | Gossip subscription filter (not cryptographic) | `crates/radicle-protocol/src/service/filter.rs:9-15` | No |
| U18 | `getrandom`, `fastrand` | OS randomness; non-cryptographic generator | Key seeds (`getrandom`); timers, sampling, ping lengths (`fastrand`) | `crates/radicle-node/src/wire.rs:1265`; `crates/radicle-protocol/src/service/message.rs:545` | No |
| U19 | `cypheraddr` 0.4.1 | Tor onion v3 address (an Ed25519 public key of the Tor network) | Peer address type on the wire | `crates/radicle-protocol/src/wire.rs:529-536` | Yes, but the key belongs to Tor, not to this system |
| U20 | `Cargo.lock` only | `p256`, `p384`, `rsa`, `ecdsa`, `aes-gcm`, `chacha20poly1305`, `ed25519` 1.5.3, `ec25519`, `sha3`, `hmac`, `pbkdf2`, `bcrypt-pbkdf` | Transitive dependencies of `ssh-key`, `ssh-agent-lib` and `cyphernet`. No call site in the workspace | `Cargo.lock:42`, `296`, `459`, `924`, `934`, `948`, `2542`, `2554`, `3393` | Not used directly |

Count: 20 uses. Quantum-vulnerable and under the system's control: U1–U12 (12). U19 is quantum-vulnerable but external.

One key does everything: the node's Ed25519 key is its network identity (node id), its DID, its git namespace, its gossip signing key, its COB and signed-refs signing key, its SSH commit-signing key, and (through U4) its Diffie-Hellman static key in the handshake.

## 3. Impacts

Fields: **Class** (PQ-Trace), **Size** (is this a size impact), **Where**, **Object**, **Constraint**, **Sizes**, **Verdict**, **Confidence**.

### A. Fixed-size types

#### G-1 — The public key type is a 32-byte array

- **Class:** I1. **Size:** yes.
- **Where:** `crates/radicle-crypto/src/lib.rs:101` (`PublicKeyBytes = [u8; PUBLIC_KEY_LENGTH]`), `:131` (`struct PublicKey(PublicKeyBytes)`, `Copy`, `repr(transparent)`), `:143-150` (pointer cast that depends on that layout).
- **Object:** public key. The same type is the node id (`crates/radicle-core/src/node.rs:24`), the DID (`crates/radicle/src/identity/did.rs:19`), the COB author (`crates/radicle/src/cob/op.rs:16`), and the key of in-memory maps (for example `crates/radicle-cob/src/signatures.rs:23`, `crates/radicle-fetch/src/state.rs:94-95`).
- **Constraint:** array length 32, fixed at compile time (`dalek::ed::PUBLIC_KEY_LENGTH`).
- **Sizes:** 32 today; 1,312 / 1,952 / 2,592. Over by 1,280 / 1,920 / 2,560.
- **Verdict:** breaks.
- **Confidence:** high; the type definition was read.

#### G-2 — The signature type is the 64-byte Ed25519 signature

- **Class:** I1. **Size:** yes.
- **Where:** `crates/radicle-crypto/src/lib.rs:26` (re-export of `ed25519::Signature`). Places that parse bytes into it and so require exactly 64: `crates/radicle/src/storage/refs/sigrefs/read.rs:530`; `crates/radicle-protocol/src/service/gossip/store.rs:353`; `crates/radicle-crypto/src/ssh.rs:55`; `crates/radicle/src/cob/identity.rs:1381`. Use of the Ed25519 `r`/`s` halves: `crates/radicle/src/storage/refs/sigrefs/read.rs:202-203`.
- **Object:** signature.
- **Constraint:** 64 bytes, in the `ed25519` crate (not in the workspace; the `[u8; 64]` at `crates/radicle-protocol/src/wire.rs:316` shows it).
- **Sizes:** 64 today; 2,420 / 3,309 / 4,627.
- **Verdict:** breaks.
- **Confidence:** high.

### B. Wire protocol

#### G-3 — A public key is encoded on the wire as exactly 32 bytes with no length or type

- **Class:** I1 (also I2: there is no length field at all). **Size:** yes.
- **Where:** `crates/radicle-protocol/src/wire.rs:185-189` (encode), `:331-335` (decode `<[u8; 32]>`).
- **Object:** public key (announcer node id in every announcement; remote id in each `RefsAt`, `crates/radicle-protocol/src/wire.rs:500-513`).
- **Constraint:** `[u8; 32]`, `crates/radicle-protocol/src/wire.rs:333`.
- **Sizes:** 32; 1,312 / 1,952 / 2,592.
- **Verdict:** breaks.
- **Confidence:** high.

#### G-4 — A signature is encoded on the wire as exactly 64 bytes with no length or type

- **Class:** I1 (also I2). **Size:** yes.
- **Where:** `crates/radicle-protocol/src/wire.rs:314-319` (encode), `:398-404` (decode).
- **Object:** signature over an announcement.
- **Constraint:** `[u8; 64]`, `crates/radicle-protocol/src/wire.rs:316`, `:400`.
- **Sizes:** 64; 2,420 / 3,309 / 4,627.
- **Verdict:** breaks.
- **Confidence:** high.

#### G-5 — An inventory announcement at its item limit no longer fits the 65,535-byte message limit

- **Class:** I4 (and I13: a count limit tuned to the old sizes). **Size:** yes.
- **Where:** `crates/radicle-protocol/src/service/message.rs:27` (`INVENTORY_LIMIT = 2973`), `:236-241`; encoding at `crates/radicle-protocol/src/wire/message.rs:112-117`, `:214-222`.
- **Object:** public key and signature in the announcement header.
- **Constraint:** a message is written through `buf.limit(wire::Size::MAX)`, that is 65,535 bytes: `crates/radicle-protocol/src/wire/message.rs:200`; `Size = u16` at `crates/radicle-protocol/src/wire.rs:42`. Writing past the limit panics (test evidence: `crates/radicle-protocol/src/wire/message.rs:490-507`, "advance out of bounds").
- **Sizes:** message = type 2 + key + signature + count 2 + items × 22 + timestamp 8. A repository id is 22 bytes (2-byte length + 20, `crates/radicle-protocol/src/wire.rs:321-327`).
  - Today: 2 + 32 + 64 + 2 + 2,973 × 22 + 8 = 65,514. Margin 21 bytes, less than one item: the limit 2,973 was chosen to fill the message exactly with Ed25519 sizes.
  - ML-DSA-44: 2 + 1,312 + 2,420 + 2 + 65,406 + 8 = 69,150. Over by 3,615. Items that fit: (65,535 − 3,744) ÷ 22 = 2,808.
  - ML-DSA-65: 70,679. Over by 5,144. Items that fit: 2,739.
  - ML-DSA-87: 72,637. Over by 7,102. Items that fit: 2,650.
- **Verdict:** breaks (a node with a full inventory cannot encode its announcement).
- **Confidence:** high for the arithmetic; medium that the failure is a panic and not an error, since that rests on a test and on the `bytes` crate.

#### G-6 — A refs announcement at its remote limit exceeds the message limit about twentyfold

- **Class:** I4, I13 (object count per message multiplies the effect). **Size:** yes.
- **Where:** `crates/radicle-protocol/src/service/message.rs:25` (`REF_REMOTE_LIMIT = 1024`), `:166-173`; decode at `crates/radicle-protocol/src/wire/message.rs:98-110`; each entry is a public key plus an object id, `crates/radicle-protocol/src/wire.rs:500-513`; built at `crates/radicle-protocol/src/service.rs:2134-2154`.
- **Object:** public key (one per remote, plus the announcer's) and signature.
- **Constraint:** 65,535 bytes, as in G-5. Then the frame limit of 131,072 (G-8).
- **Sizes:** message = 2 + key + signature + repository id 22 + count 2 + n × (key + 22) + 8.
  - Today: 130 + 1,024 × 54 = 55,426. Margin 10,109. The byte limit alone would allow 1,211 entries.
  - ML-DSA-44: 3,766 + 1,024 × 1,334 = 1,369,782. Entries that fit in 65,535: 46.
  - ML-DSA-65: 5,295 + 1,024 × 1,974 = 2,026,671. Entries that fit: 30.
  - ML-DSA-87: 7,253 + 1,024 × 2,614 = 2,683,989 (also above the 2,097,152-byte inbox, G-8). Entries that fit: 22.
- **Verdict:** breaks. The number of remotes one announcement can carry falls from 1,024 to 46 / 30 / 22.
- **Confidence:** high.

#### G-7 — A node announcement still fits

- **Class:** I4. **Size:** yes.
- **Where:** `crates/radicle-protocol/src/service/message.rs:50-66`, `:124-134`.
- **Object:** public key and signature in the header.
- **Constraint:** 65,535 bytes (as G-5).
- **Sizes:** largest body = version 1 + features 8 + timestamp 8 + alias 1 + 32 + address count 2 + 16 addresses × 259 (type 1, DNS name 1 + 255, port 2) + nonce 8 + agent 1 + 64 = 4,269. With header: today 4,367; 8,003 / 9,532 / 11,490.
- **Verdict:** fits with margin 57,532 / 56,003 / 54,045 bytes.
- **Confidence:** medium; the maximum address size was derived from the string encoding (`crates/radicle-protocol/src/wire.rs:225-236`), not from a stated constant. The announcement no longer fits one 1,500-byte packet (Annex A), which is a cost, not a failure, on TCP.

#### G-8 — Frame and inbox limits: a single announcement passes under them, an oversized one stalls the stream

- **Class:** I4, I13. **Size:** yes.
- **Where:** `crates/radicle-protocol/src/wire/frame.rs:214` (`LENGTH_LIMIT = 1 << 17` = 131,072), enforced at `:366` and `crates/radicle-protocol/src/wire/varint.rs:168-178`; `crates/radicle-node/src/wire.rs:52` (`MAX_INBOX_SIZE` = 2,097,152), used at `:190`, `:698-706`.
- **Object:** any message carrying a key and a signature.
- **Constraint:** payload of one gossip frame ≤ 131,072 bytes; bytes buffered per peer ≤ 2,097,152.
- **Sizes:** the sender caps a message at 65,535 (G-5), so a frame payload is at most half the frame limit, today and after. Key + signature alone: 96 today; 3,732 / 5,261 / 7,219.
- **Verdict:** fits with margin (65,537 bytes between the message cap and the frame limit). If the message cap were raised to carry G-6 as it is, the frame limit breaks next (1,369,782 > 131,072), and for ML-DSA-87 the inbox limit after it.
- **Confidence:** high for the limits. Medium for this further observation: a frame over the limit is reported as "nothing decoded" without removing its bytes (`crates/radicle-protocol/src/deserializer.rs:65-72`), so the same bytes would be parsed again until the inbox fills and the peer is disconnected (`crates/radicle-node/src/wire.rs:698-706`). Not traced further.

#### G-9 — No algorithm identifier and no negotiation in the protocol

- **Class:** I8, I9. **Size:** no.
- **Where:** `crates/radicle/src/node.rs:59` (`PROTOCOL_VERSION = 1`); `crates/radicle-protocol/src/wire/frame.rs:13`, `:32-42`, `:346-352` (any other version is rejected); key and signature carry no tag (G-3, G-4), whereas a git object id does carry a length "to support future SHA-2 object ids" (`crates/radicle-protocol/src/wire.rs:321-327`).
- **Object:** public key, signature, handshake.
- **Constraint:** one protocol version, one implied algorithm.
- **Verdict:** breaks interoperability: old and new nodes cannot tell each other's keys or signatures apart, and peers cannot agree on an algorithm. A new protocol version is needed.
- **Confidence:** high that no identifier exists in the files read; whether the handshake library can negotiate was not determined.

#### G-10 — The handshake uses the signing key for Diffie-Hellman; a signature scheme or a KEM is not a drop-in

- **Class:** I5 (also I10 if a hybrid is wanted). **Size:** no (see note).
- **Where:** `crates/radicle-node/src/wire.rs:43-46` (Noise XK), `:67`, `:1264-1276` (static key `s` is the node's signing key, ephemeral key `e` is a fresh Ed25519 key); the node id is taken from the handshake's remote static key at `:587`; `crates/radicle-crypto/src/lib.rs:599-605`, `:683-691` (Diffie-Hellman with the signing key); `:370`, `:478` (`COMPRESSED_LEN` = 32); `:35` (`SharedSecret = [u8; 32]`).
- **Object:** static and ephemeral public keys, shared secret.
- **Constraint:** the Noise XK pattern needs a Diffie-Hellman operation between static keys. ML-DSA cannot do it, and ML-KEM is an encapsulation mechanism, not Diffie-Hellman. The identity key is also the key-exchange key, which a post-quantum design cannot keep.
- **Sizes:** outside this sheet's arithmetic. For reference only, Annex C (unverified) gives ML-KEM-768: public key 1,184, ciphertext 1,088, against 32 for an X25519-sized key today. The handshake message lengths are set inside `cyphernet`, which is not in the workspace.
- **Verdict:** breaks (needs a redesigned handshake and a separate key-exchange key).
- **Confidence:** high for the interface problem; sizes not assessed.

### C. Text encodings and identifiers

#### G-11 — The text form of a key (node id) grows from 48 to about 1,800–3,500 characters, and its codec is fixed to Ed25519

- **Class:** I3. **Size:** yes.
- **Where:** `crates/radicle-crypto/src/lib.rs:99` (`MULTICODEC_TYPE = [0xED, 0x01]`), `:213-219` (buffer `[0; 2 + 32]`, base58), `:272-292` (decode: prefix must equal the Ed25519 code, remainder must be 32 bytes).
- **Object:** public key as text (`z6Mk…`). This text is the node id everywhere outside the wire format.
- **Constraint:** encode buffer of 34 bytes (`:214`); decode into `[u8; 32]` (`:286-290`); one accepted multicodec (`:282-284`).
- **Sizes:** 48 characters today; 1,795–1,796 / 2,669–2,670 / 3,543–3,544 (table in 1.5).
- **Verdict:** breaks at decode (`InvalidLength` or `Multicodec` error). The encoder has no length limit of its own.
- **Confidence:** high.

#### G-12 — The node id is a git ref path component (`refs/namespaces/<node id>/…`)

- **Class:** I3 (identifier used in a path; also I4 if a limit of git applies). **Size:** yes.
- **Where:** `crates/radicle-crypto/src/lib.rs:232-236`, `:245-247`, `:299-306` (key to ref component), `:261-268` (ref back to key); `crates/radicle/src/git.rs:195-196`, `:212-246`; `crates/radicle/src/storage/git.rs:541-542`, `:832`; `crates/radicle/src/storage.rs:433`.
- **Object:** public key as one component of every ref name in storage.
- **Constraint:** none in the workspace: `radicle-git-ref-format` has no length check (searched). The limits that matter are outside it and were not read: the file-name limit of the file system for loose refs (commonly 255 bytes per component: general knowledge, not in Annex A), and any ref-name limit in libgit2 or git.
- **Sizes:** component 48 characters today; 1,796 / 2,670 / 3,544. `refs/namespaces/<id>/refs/rad/sigrefs` = 16 + id + 17: 81 today; 1,829 / 2,703 / 3,577.
- **Verdict:** unknown. If the usual 255-byte file-name limit applies to loose refs, it breaks for all three (1,796 > 255).
- **Confidence:** high for the location and sizes; low for the verdict, because the limit is outside the code read.

#### G-13 — DIDs in the identity document and in COB data

- **Class:** I3, I7. **Size:** yes.
- **Where:** `crates/radicle/src/identity/did.rs:26-28` (`did:key:` + node id), `:30-38`; delegates list `crates/radicle/src/identity/doc.rs:424`, `:527`, `:562-577`; allow list `:398-403`; document written as canonical JSON at `:1011-1020`.
- **Object:** public key as DID text in `radicle.json` and in COB action JSON.
- **Constraint:** `MAX_DELEGATES = 255` (`crates/radicle/src/identity/doc.rs:42`, enforced at `:567`) bounds the count, not the bytes. No limit on the document size was found. `MAX_STRING_LENGTH` (`:40`) does not apply to DIDs (section 4).
- **Sizes:** one DID 56 characters today; 1,804 / 2,678 / 3,552. A document with 255 delegates, counting DID plus quotes and comma (+3): today 255 × 59 = 15,045 bytes; 255 × 1,807 = 460,785; 255 × 2,681 = 683,655; 255 × 3,555 = 906,525.
- **Verdict:** fits (no limit found); storage and transfer grow about 30 to 60 times for this part.
- **Confidence:** medium; the COB JSON types (`issue.rs`, `patch.rs`) were only searched.

#### G-14 — Repository URLs carry the node id

- **Class:** I4. **Size:** yes.
- **Where:** `crates/radicle/src/storage/git/transport/local/url.rs:36-43`, `:81-98` (`rad://<repo>[/<namespace>]`); `crates/radicle/src/storage/git/transport/remote/url.rs:36-45`, `:85-100` (`heartwood://<node>/<repo>[/<namespace>]`); written into the working copy's git configuration as remote `url` and `pushurl` at `crates/radicle/src/git.rs:565-590`.
- **Object:** public key as text in a URL.
- **Constraint:** none in the workspace. Annex A gives "about 2,000 to 8,000 bytes" for URLs in web servers; these URLs are handled by git and the remote helper, not by a web server, so that figure is only a lead (finding Conditional).
- **Sizes:** `rad://` form = 6 + 29 + 1 + id: 84 today; 1,832 / 2,706 / 3,580. `heartwood://` form with namespace = 12 + id + 1 + 29 + 1 + id: 139 today; 3,635 / 5,383 / 7,131.
- **Verdict:** unknown (no stated limit); the longest form is above the lower end of the Annex A range for all three targets.
- **Confidence:** medium.

#### G-15 — Node id in git author and committer fields of storage commits

- **Class:** I3, I7. **Size:** yes.
- **Where:** `crates/radicle/src/git.rs:785-789` (email = `<alias>@<public key>`), set as `user.email` at `crates/radicle/src/storage/git.rs:485-486`, `:1139-1140`, used for COB commits at `crates/radicle-cob/src/backend/git/change.rs:291`, `:304-311`, `:341-349` (author and committer are the same value); signed-refs committer email = node id at `crates/radicle/src/storage/refs/sigrefs/git.rs:100-105`.
- **Object:** public key as text, twice in every COB commit and every signed-refs commit.
- **Constraint:** none in the workspace; git's own limits on identity fields were not determined.
- **Sizes:** email up to 32 + 1 + 48 = 81 characters today (alias limit 32, `crates/radicle/src/node.rs:66`); 1,829 / 2,703 / 3,577. Per commit, two copies: about 3.6 / 5.4 / 7.1 KB added.
- **Verdict:** unknown (limit outside the workspace); otherwise fits with storage growth.
- **Confidence:** medium.

#### G-16 — Node ids in configuration, command line, control socket, logs and terminal output

- **Class:** I3, I7. **Size:** yes.
- **Where:** connect addresses `<node id>@<host>:<port>` `crates/radicle/src/node/config.rs:332-345`; control socket, one JSON command per line read with no length limit `crates/radicle-node/src/control.rs:88-97`; terminal short form takes the first and last 7 characters `crates/radicle-cli/src/terminal/format.rs:21-27`, `:96-99`; full form `:31-33`; log lines print the full id (for example `crates/radicle-node/src/wire.rs:608`); debug-build thread names contain the full id `crates/radicle-node/src/runtime/thread.rs:38-44`.
- **Object:** public key as text.
- **Constraint:** none found. The short form works for any id of 7 characters or more.
- **Sizes:** 48 today; 1,796 / 2,670 / 3,544 per occurrence.
- **Verdict:** fits (no limit); full ids become unusable for people to read, type or compare, and each log line that names a peer grows by 1.7 to 3.5 KB.
- **Confidence:** medium; the command-line code was searched, not read.

### D. Signed refs

#### G-17 — The signed-refs signature is a raw 64-byte blob in every `rad/sigrefs` commit

- **Class:** I1, I7. **Size:** yes.
- **Where:** written at `crates/radicle/src/storage/refs/sigrefs/write.rs:326-339` (blob named `signature`, `crates/radicle/src/storage/refs.rs:33`); read and parsed at `crates/radicle/src/storage/refs/sigrefs/read.rs:527-532`; held in `SignedRefs` at `crates/radicle/src/storage/refs.rs:374-391`.
- **Object:** signature over the canonical refs list.
- **Constraint:** the reader converts the blob to the 64-byte signature type (`read.rs:530`); any other length is a parse error. The git blob itself has no size limit.
- **Sizes:** 64 bytes per signed-refs commit today; 2,420 / 3,309 / 4,627. One such commit is made per push per node, and the whole history is kept and transferred. Signatures do not compress.
- **Verdict:** breaks (reader); the storage itself fits.
- **Confidence:** high.

#### G-18 — Replay detection hashes the Ed25519 `r` and `s` halves

- **Class:** I5. **Size:** no.
- **Where:** `crates/radicle/src/storage/refs/sigrefs/read.rs:194-205`, used at `:215-225`.
- **Object:** signature used as a hash-map key while walking the signed-refs history.
- **Constraint:** `r_bytes()` and `s_bytes()` exist only for Ed25519 signatures. The check also assumes that signing the same content twice gives the same signature; that holds for Ed25519 and not for ML-DSA in its default randomised mode (general knowledge of FIPS 204).
- **Verdict:** breaks at compile level; the duplicate-signature logic needs review for a randomised scheme.
- **Confidence:** high for the code; medium for the remark on randomised signing.

### E. Collaborative objects (COBs) and identity

#### G-19 — COB change signature: an OpenSSH signature block in the commit header grows from about 0.3 KB to 5–10 KB per change

- **Class:** I3, I7. **Size:** yes.
- **Where:** `crates/radicle-cob/src/backend/git/change.rs:118-119` (sign the tree id), `:295-302` (`gpgsig` header), `:190-198` (read); format built at `crates/radicle-crypto/src/ssh.rs:29-38`.
- **Object:** public key and signature together, base64 inside PEM, inside a git commit object.
- **Constraint:** none found on header or commit size (`radicle-git-metadata` searched: no length limit).
- **Sizes:** signature block bytes = 59 + 2 × name length + key + signature (magic 6, version 4, key field 12 + name + key, namespace `radicle` 11, reserved 4, hash name `sha256` 10, signature field 12 + name + signature). Base64 = 4 × ceil(bytes ÷ 3), in lines of 70 (test evidence for the line width: `crates/radicle-surf/src/test/platinum/signatures/diff-test.sig`), plus 56 for the two marker lines.
  - Today (name 11): 177 bytes → 236 characters, 4 lines → about 297 bytes of PEM.
  - ML-DSA-44 (name 12, A3): 3,815 → 5,088 characters, 73 lines → about 5,218.
  - ML-DSA-65: 5,344 → 7,128, 102 lines → about 7,287.
  - ML-DSA-87: 7,302 → 9,736, 140 lines → about 9,933.
  - Every COB operation (a comment, a label change, a review, a reaction) is one commit with one such block.
- **Verdict:** fits by size (no limit found); breaks by format (G-20).
- **Confidence:** medium; the PEM line width and exact layout come from the `ssh-key` crate, which was not read, and from one test fixture.

#### G-20 — The COB signature reader accepts only Ed25519 and exactly one signature

- **Class:** I5, I9. **Size:** no.
- **Where:** `crates/radicle-crypto/src/ssh.rs:41-57` (any key type but Ed25519 → `UnsupportedAlgorithm`, `:44-51`; writer fixes `Algorithm::Ed25519`, `:34`); `crates/radicle-cob/src/backend/git/change.rs:193-198` (no signature or more than one → error); `crates/radicle-cob/src/signatures.rs:57-76`.
- **Object:** signature and key in SSHSIG form.
- **Constraint:** key type and signature count.
- **Verdict:** breaks. A hybrid made of two signature headers is also refused ("more than one signature"). Whether `ssh-key` 0.6.7 can carry an ML-DSA key or signature at all was not determined.
- **Confidence:** high.

#### G-21 — Identity document signatures are multibase strings inside COB action JSON

- **Class:** I3. **Size:** yes.
- **Where:** `crates/radicle/src/cob/identity.rs:67-69`, `:83-85` (actions `revision` and `revision.accept`), `:911-913` (verdict), serialiser `:1357-1383`; signing at `crates/radicle/src/identity/doc.rs:1024-1032`; verification at `:972-988`.
- **Object:** signature as `z` + base58 text in a JSON blob in git.
- **Constraint:** deserialiser requires 64 bytes (`crates/radicle/src/cob/identity.rs:1381`). No size limit on the JSON.
- **Sizes:** 88–89 characters today; 3,305–3,306 / 4,519–4,520 / 6,319–6,320. One per delegate per identity revision, in addition to the COB signature of G-19 on the same commit.
- **Verdict:** breaks (deserialiser); the storage fits.
- **Confidence:** high.

### F. Databases (SQLite)

#### G-22 — The gossip store keeps each announcement's signature as a blob and reads it back as 64 bytes

- **Class:** I1, I7. **Size:** yes.
- **Where:** column `announcements.signature blob not null`, `crates/radicle/src/node/db/schema.sql:57-83` (same in `migrations/1.sql:57-83`); written at `crates/radicle-protocol/src/service/gossip/store.rs:96-124`; read at `:351-367`.
- **Object:** signature; the `message` blob beside it holds the encoded announcement, which for refs announcements contains one 32-byte key per remote.
- **Constraint:** column has no declared length (SQLite, `strict` table: type only). Reader requires 64 bytes (`store.rs:353`).
- **Sizes:** signature 64 → 2,420 / 3,309 / 4,627 per row; one row per (node, repo, type). A refs-announcement `message` grows by 1,280 / 1,920 / 2,560 bytes per remote.
- **Verdict:** the column fits; the reader breaks. Rows written before a change stay Ed25519 (migration 6 already shows the project's answer to a format change: `delete from "announcements"`, `crates/radicle/src/node/db/migrations/6.sql:4-5`).
- **Confidence:** high.

#### G-23 — The node id is a text primary key or unique-index member in eight tables

- **Class:** I1, I7. **Size:** yes.
- **Where:** stored as text by `crates/radicle-crypto/src/lib.rs:339-344`, read back by `:308-326`. Columns: `nodes.id` primary key (`crates/radicle/src/node/db/schema.sql:4`); `addresses.node` in `unique (node, type, value)` (`:21`, `:40`); `routing.node` in `primary key (repo, node)` (`:49`, `:53`) and index `routing_node` (`crates/radicle/src/node/db/migrations/10.sql:5`); `announcements.node` in `unique (node, repo, type)` (`schema.sql:62`, `:81`); `repo-sync-status.node` in `unique (repo, node)` (`:90`, `:96`); `refs.namespace` in `unique (repo, namespace, ref)` (`crates/radicle/src/node/db/migrations/3.sql:9`, `:17`); `ips.node` (`crates/radicle/src/node/db/migrations/4.sql:7`); `following.id` primary key (`crates/radicle/src/node/policy/schema.sql:8`).
- **Object:** public key as 48-character text.
- **Constraint:** no declared column length. Annex A lists index-entry limits for PostgreSQL and MySQL only; SQLite is not listed and its limits were not read (general knowledge: no index-key limit comparable to those; large values go to overflow pages).
- **Sizes:** 48 → 1,796 / 2,670 / 3,544 characters per value, stored once in the table and again in every index that includes it. Example: a `routing` row is stored in the table's primary-key index and in `routing_node`, so about 96 bytes of key text today become about 3.6 / 5.3 / 7.1 KB.
- **Verdict:** fits (no limit known); database size and index depth grow by a factor of roughly 37 / 56 / 74 for these columns.
- **Confidence:** medium; depends on SQLite behaviour not read here.

### G. Key storage, agent and git signing

#### G-24 — The key store reads and writes only Ed25519 keys in OpenSSH format

- **Class:** I5, I6, I9. **Size:** yes (private key).
- **Where:** `crates/radicle-crypto/src/ssh/keystore.rs:104-119` (store: `Ed25519Keypair::from_bytes`), `:150`, `:165` (files), `:184-187` (public key: any other type → `InvalidKeyType`), `:210-213` (secret key likewise); 64-byte key pair at `crates/radicle-crypto/src/lib.rs:550-552`, `:626-632`; loaded by the node at `crates/radicle-node/src/main.rs:315-325`.
- **Object:** private key and public key files `keys/radicle`, `keys/radicle.pub`.
- **Constraint:** key type Ed25519; key pair array `[u8; KEYPAIR_LENGTH]` = 64 bytes.
- **Sizes:** private key 64 bytes (32 secret + 32 public) today. Annex C (unverified): ML-DSA private key 2,560 / 4,032 / 4,896 in expanded form, or a 32-byte seed.
- **Verdict:** breaks. Whether the OpenSSH key format and `ssh-key` 0.6.7 have an ML-DSA key type was not determined.
- **Confidence:** high for the code.

#### G-25 — The key-generation seed is 32 bytes

- **Class:** I6. **Size:** no change expected.
- **Where:** `crates/radicle-crypto/src/seed.rs:4-7`; environment override, 64 hexadecimal characters, `crates/radicle/src/profile.rs:144-159`; `crates/radicle-cli/src/commands/auth.rs:62-67`.
- **Object:** private key seed.
- **Constraint:** `Seed::BYTES = 32`.
- **Sizes:** 32 today. ML-DSA key generation takes a 32-byte seed (general knowledge of FIPS 204; Annex C notes that a short seed may be stored).
- **Verdict:** fits with margin 0, if the implementation chosen generates keys from a 32-byte seed.
- **Confidence:** medium.

#### G-26 — Signing through `ssh-agent` assumes Ed25519 and a 64-byte reply

- **Class:** I1, I5, I9. **Size:** yes.
- **Where:** `crates/radicle-crypto/src/ssh/agent.rs:126-134` (returns `[u8; 64]`; `try_into().unwrap()` at `:133` panics on any other length), `:101-114` (key added as `Ed25519Keypair`), `:152-165` (only Ed25519 identities are listed), `:167-169`, `:178-187`; chosen as signer at `crates/radicle/src/profile.rs:336-357`.
- **Object:** signature returned by the agent; private key handed to the agent.
- **Constraint:** 64 bytes; key type.
- **Sizes:** 64; 2,420 / 3,309 / 4,627.
- **Verdict:** breaks. It also depends on the user's `ssh-agent` supporting the new key type (I9, I14), which is outside the system.
- **Confidence:** high.

#### G-27 — Git commit signing with the node key: SSH public key text in `user.signingkey` and `.gitsigners`

- **Class:** I3, I9, I14. **Size:** yes.
- **Where:** `crates/radicle-crypto/src/ssh.rs:66-68` (`ssh-ed25519 AAAA…`); `crates/radicle-cli/src/git.rs:240-260` (git configuration: `user.signingkey`, `gpg.format ssh`, `gpg.ssh.program ssh-keygen`, allowed-signers file), `:265-279`, `:297-312` (read back and compared), `:433-435` (line = node id, space, SSH key).
- **Object:** public key in SSH text form, in git configuration and in a file committed to the repository.
- **Constraint:** none on length in the workspace. The signing itself is done by the user's `git` and `ssh-keygen`.
- **Sizes:** SSH key text = name + 1 + base64(4 + name + 4 + key): today 11 + 1 + 68 = 80 characters; with a 12-character name (A3) 1,789 / 2,645 / 3,497. A `.gitsigners` line = node id + 1 + SSH key: 129 today; 3,586 / 5,316 / 7,042.
- **Verdict:** unknown: it works only if the installed OpenSSH and git can sign and verify with the new key type.
- **Confidence:** medium.

### H. Stored data and identity lifecycle

#### G-28 — The key is the identity: changing algorithm changes every node id, DID and git namespace

- **Class:** I6, I12. **Size:** no.
- **Where:** `crates/radicle-core/src/node.rs:15-24` (node id is the public key; the comment calls the coupling "very tight"); `crates/radicle/src/identity/did.rs:19`; namespaces G-12; delegates G-13; the schema's remark on key rotation, `crates/radicle/src/node/db/schema.sql:36-39`.
- **Object:** public key as permanent identifier.
- **Constraint:** no level of indirection between a node or person and their key.
- **Verdict:** breaks continuity: a post-quantum key is a new node, a new DID and a new namespace. Each repository's delegate list must be changed by its current (Ed25519) delegates, and follow lists, seeding policies and configured peers that name old ids must be redone.
- **Confidence:** high.

#### G-29 — Existing signed history must stay verifiable after Ed25519 is retired

- **Class:** I12. **Size:** no.
- **Where:** signed-refs history is walked and verified on read, `crates/radicle/src/storage/refs/sigrefs/read.rs:215-235`; each COB change is verified against its recorded key, `crates/radicle-cob/src/change/store.rs:141-149`; identity revisions are verified against the delegates of the parent document, `crates/radicle/src/cob/identity.rs:546-571`, `:677-679`.
- **Object:** archived Ed25519 signatures in git history (signed refs, COB changes, identity revisions) and `.gitsigners` entries.
- **Constraint:** git history is immutable; these signatures cannot be re-made in place, and their keys are the old node ids.
- **Verdict:** breaks unless both algorithms are accepted side by side for as long as old history is read: every reader in G-2 must tell them apart, which nothing does today (G-9, G-20).
- **Confidence:** high for the dependence; the full verification paths were read only in part.

### Summary of G entries

| Entry | Class | Size impact | Verdict |
|---|---|---|---|
| G-1 Public key type `[u8; 32]` | I1 | yes | breaks |
| G-2 Signature type 64 bytes | I1 | yes | breaks |
| G-3 Wire public key 32 bytes | I1, I2 | yes | breaks |
| G-4 Wire signature 64 bytes | I1, I2 | yes | breaks |
| G-5 Inventory announcement over 65,535 | I4, I13 | yes | breaks |
| G-6 Refs announcement over 65,535 | I4, I13 | yes | breaks (1,024 → 46 / 30 / 22 remotes) |
| G-7 Node announcement | I4 | yes | fits, margin ≥ 54,045 |
| G-8 Frame 131,072 and inbox 2 MiB | I4, I13 | yes | fits, margin 65,537 |
| G-9 No algorithm identifier or negotiation | I8, I9 | no | breaks |
| G-10 Handshake key exchange | I5, I10 | no | breaks |
| G-11 Node id text codec | I3 | yes | breaks |
| G-12 Node id as ref path component | I3 | yes | unknown (breaks if 255-byte file names apply) |
| G-13 DIDs in identity document | I3, I7 | yes | fits (no limit) |
| G-14 URLs with node id | I4 | yes | unknown |
| G-15 Node id in commit author fields | I3, I7 | yes | unknown |
| G-16 Node id in config, CLI, socket, logs | I3, I7 | yes | fits (no limit) |
| G-17 Signed-refs signature blob | I1, I7 | yes | breaks (reader) |
| G-18 Replay detection on `r`, `s` | I5 | no | breaks |
| G-19 COB signature block size | I3, I7 | yes | fits (no limit) |
| G-20 COB signature reader Ed25519-only | I5, I9 | no | breaks |
| G-21 Identity signatures in JSON | I3 | yes | breaks (reader) |
| G-22 Gossip store signature blob | I1, I7 | yes | column fits, reader breaks |
| G-23 Node id in SQLite keys and indexes | I1, I7 | yes | fits (no limit known) |
| G-24 Key store Ed25519-only | I5, I6, I9 | yes | breaks |
| G-25 32-byte seed | I6 | no | fits, margin 0 |
| G-26 SSH agent, 64-byte reply | I1, I5, I9 | yes | breaks |
| G-27 SSH key text for git signing | I3, I9, I14 | yes | unknown |
| G-28 Key is the identity | I6, I12 | no | breaks |
| G-29 Archived signatures | I12 | no | breaks |

29 entries; 22 are size impacts, 7 are not (G-9, G-10, G-18, G-20, G-25, G-28, G-29).

## 4. Limits and names that do not bound a key or signature

A tool that reports any of these as a key or signature limit should be judged a false alarm.

| Location | What it is | Why it is not a key or signature bound |
|---|---|---|
| `crates/radicle/src/node.rs:66` `MAX_ALIAS_LENGTH = 32`; `:397-403` `[u8; 32]` | Node alias length and its padded array | A human-chosen name. The number 32 is a coincidence |
| `crates/radicle/src/node.rs:244` `UserAgent::LEN_MAX = 64` | User-agent string length | Text; 64 is a coincidence |
| `crates/radicle/src/node.rs:68`, `:70` penalty thresholds 32 and 64 | Peer penalty scores | Counters |
| `crates/radicle-protocol/src/service/message.rs:84-85` `[0u8; 32]` | scrypt proof-of-work output | A hash output. The proof-of-work input excludes key and signature (`:87-88`) |
| `crates/radicle-protocol/src/service/message.rs:23` `ADDRESS_LIMIT = 16` | Addresses per node announcement | Count of network addresses |
| `crates/radicle-protocol/src/service/message.rs:536-542` ping and pong zero-byte limits | Padding lengths | No key material |
| `crates/radicle-protocol/src/wire.rs:225-236`, `:455-466` one-byte string length (255) | Strings on the wire: alias, user agent, DNS name, ref name | Keys and signatures are sent as raw bytes, not strings (G-3, G-4) |
| `crates/radicle-protocol/src/wire.rs:386-395`; `crates/radicle-oid/src/lib.rs:80`, `:141` | Git object id, 20 bytes, 40 hex characters | SHA-1 hash |
| `crates/radicle-core/src/repo.rs:115` | Repository id (`rad:z…`) | SHA-1 of the first identity document, not a key, although it looks like a node id |
| `crates/radicle-protocol/src/service/filter.rs:9-15`; `crates/radicle-protocol/src/wire.rs:482-487` | Bloom filter sizes 1,024 / 4,096 / 16,384 | Subscription filter over repository ids |
| `crates/radicle-protocol/src/wire/frame.rs:17` `Version([u8; 4])` | Protocol magic `rad` + version | Not key material |
| `crates/radicle/src/identity/doc.rs:40` `MAX_STRING_LENGTH = 255` | Project name, description and default branch (`crates/radicle/src/identity/project.rs:69`, `:198`, `:208`) | Not applied to DIDs or signatures |
| `crates/radicle/src/identity/doc.rs:42` `MAX_DELEGATES = 255` | Number of delegates | A count; it bounds how many keys, not their size (used in G-13) |
| `crates/radicle-cob/src/type_name.rs:25-26` 255 and 63 | COB type-name lengths | Names such as `xyz.radicle.issue` |
| `crates/radicle-node/src/reactor/transport.rs:11` `READ_BUFFER_SIZE = 65,535`; `crates/radicle-node/src/worker/upload_pack.rs:103`, `:126` 65,536-byte buffers | Read buffers | A stream is read in pieces; no object has to fit in one read |
| `crates/radicle-node/src/worker/channels.rs:15` `MAX_WORKER_CHANNEL_SIZE = 64`; `crates/radicle-node/src/runtime.rs:42`; `crates/radicle/src/node/events.rs:18`; `crates/radicle-protocol/src/service.rs:95` | Queue lengths and sample counts | Item counts |
| `crates/radicle-fetch/src/state.rs:27`, `:30` 5 MiB and 5 GiB fetch limits | Declared data limits for fetching special refs and data refs | The stage fields that carry them are marked dead code (`crates/radicle-fetch/src/stage.rs:197-199`) and no use was found. Not a limit on a single key or signature in any case |
| `crates/radicle/src/node/config.rs:232-236` 500 MiB; `crates/radicle-node/src/worker/channels.rs:167-178` | Byte limit on one git fetch stream | Bounds a whole pack. Signatures and keys inside git objects pass under it; growth per object is G-15, G-17, G-19 |
| `crates/radicle-node/src/fingerprint.rs:76`, `:85`, `:94-96` | `node/fingerprint` file | SHA-256 fingerprint, 50 characters whatever the key size. (It is built through the Ed25519 SSH encoding, which falls under G-24) |
| `crates/radicle/src/collections.rs:33-36` | SipHash keys | Hash-map seeding |
| `crates/radicle-node/src/wire.rs:1264-1265` `[0; 32]` | Random bytes for the ephemeral handshake key | A seed, covered by G-10; not a stored key bound |
| `crates/radicle-protocol/src/wire.rs:529-536` | Tor onion v3 address, fixed length | An address defined by Tor (U19) |
| `crates/radicle-cli/src/terminal/format.rs:43-45`, `:90-92` `{:.7}` | Short form of object and COB ids | Hash prefixes |
| `crates/radicle/src/storage/git/temp.rs:27` | Random suffix length 6 | Temporary directory name |

## 5. Not determined

1. **Handshake internals.** The Noise XK message lengths, any fixed buffers, and whether algorithms can be negotiated are inside `cyphernet`, not in the workspace. Not assessed.
2. **Whether session traffic is encrypted after the handshake.** In `crates/radicle-node/src/reactor/session.rs:76-79` and `:107-110`, once the handshake is complete, reads and writes go straight to the inner session, and no cipher call appears in the workspace. If traffic is not encrypted, "harvest now, decrypt later" does not apply to it; if `cyphernet` encrypts elsewhere, it does. Not settled.
3. **Support for other algorithms in `ssh-key` 0.6.7 and `ssh-agent-lib` 0.6.0**, and in the user's OpenSSH (`ssh-keygen`, `ssh-agent`) and git. Decides G-20, G-24, G-26, G-27.
4. **Names and codes for ML-DSA**: the multicodec prefix (A2) and the SSH algorithm name (A3) are assumptions. A different prefix or name length changes the text sizes by a few characters only.
5. **PEM layout of the signature block** (G-19): line width 70 rests on one test fixture and general knowledge; a trailing newline may add one byte.
6. **Limits of git and libgit2**: ref-name length, file-name length for loose refs, length of author and committer fields, configuration value length, packet-line length (65,520 bytes by general knowledge), URL handling. These decide G-12, G-14 and G-15 and are outside the workspace.
7. **SQLite limits and page size** of the bundled library (G-23): assumed to have no index-key limit of the PostgreSQL or MySQL kind.
8. **Failure mode in G-5 and G-6**: that an oversized message panics the encoder rests on tests for ping messages (`crates/radicle-protocol/src/wire/message.rs:490-507`), not on a traced path for announcements.
9. **Stall on an over-limit frame** (G-8): inferred from `crates/radicle-protocol/src/deserializer.rs:65-72`; not confirmed.
10. **COB cache contents**: the `issues.issue` and `patches.patch` JSON columns (`crates/radicle/src/cob/cache/migrations/1.sql:8`, `:18`) very probably contain author DIDs, which would grow as in G-13, but the cache code and the issue and patch types were not read.
11. **Other commands and crates**: `radicle-cli` beyond the lines listed, `radicle-remote-helper`, `radicle-surf`, `radicle-term`, `radicle-fetch` beyond the lines listed, and most of `radicle-protocol/src/service.rs` were only searched. A fixed-width table column or a truncation applied to a node id could have been missed.
12. **In-memory cost** (I7): `PublicKey` is copied by value throughout (`Copy`); at 1.3–2.6 KB per copy the cost in memory and stack was not measured.
13. **Performance** of ML-DSA signing and verification, of base58 on kilobyte inputs, and of gossip relay bandwidth: not assessed (needs measurement).
14. **Hybrid signatures** (I10), SLH-DSA, and implementation assurance (I11): not assessed.
15. **Annex C figures** are unverified in PQ-Trace v0.4; the ML-DSA figures used here equal those given for FIPS 204 in the task.
16. **Repository id length** (A5) was taken from one example; it may be 28 characters for some ids.
