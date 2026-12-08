# Held-out grading: the engine on Radicle Heartwood

| | |
|---|---|
| Answer sheet | `heartwood.md`, 29 entries, written before the tracing was rebuilt and committed unopened (36ed942) |
| Engine | `main` at 9ca2611, the merge of sprint 10. Nothing was changed between the merge and the run, or between the run and this grading |
| System | commit `7ba9e5b6f1873f04cb53ccabdc0edc76b4bdd238`; read, not built or run |
| Run | 2026-12-08, once: `assess . --name heartwood`, targets ML-DSA-44, 65 and 87. SHA-256 of the record: `b6a5c4fbd1d7fe3536c07d6863ac44881fc3fd538055b08eb6fbf72cac317f0c` |
| Rules | `README.md` in this directory |

## How blind this was

The engine had never been run on this system and no file of it had been opened to guide the engine. The sheet was not opened before the run. One breach, recorded in the rules when it happened: the reader's closing summary, a one-line list of the 29 entries, had come back to the session that wrote the engine. Nothing in the engine was written for an entry of that list; the result below does not suggest otherwise.

## Result

| | All entries | Size entries |
|---|---|---|
| Counted | 29 | 22 |
| Found | **0** | **0** |
| Partly found | 1 (G-8) | 1 |
| Missed | 28 | 21 |
| Findings in the record | 0 | |
| False alarms | 0 | |

The rebuilt tracing did nothing on this system: it found no call that makes or parses a key or a signature, so it followed nothing and lost nothing. The record has no site for a key or a signature at all.

The self-test on the same run reported 26 cases planted and 2 missed.

No entry was struck. The 146 cited lines were checked to exist when the sheet was committed. For this grading the locations of G-1 and G-8 and the rows of section 4 that concern the engine's limits were read; no entry is graded as found, so nothing rests on the others.

## The one entry partly found

| Entry | What the record has |
|---|---|
| G-8 Frame limit 131,072 and inbox limit 2 MiB: one announcement passes under them | Two limits found by name, at `crates/radicle-protocol/src/wire/frame.rs:213` and `crates/radicle-node/src/wire.rs:51`, each with a stop that says what it bounds was not traced. The place and the limit; no object and no figure |

## Why the tracing started nothing

The system's keys and signatures come from `ed25519-dalek`. Its own crate `radicle-crypto` wraps them:

```
pub(crate) extern crate ed25519_dalek as ed;      // inside `mod dalek`
dalek::ed::SigningKey::from_bytes(…)
dalek::ed::VerifyingKey::from_bytes(…)
```

Two things each stop the engine here, and either alone would have:

1. **No table row.** The sources table and the known-types table have rows for `secp256k1` and `ed25519-compact`, the libraries of the systems the engine was built and tuned on. They have none for `ed25519-dalek`, which is the most used Ed25519 library in Rust. The package is in the inventory; nothing follows from that.
2. **The path.** The library is named through `extern crate … as` inside a module of the system, and called by a path through that module. The engine expands `use` imports. It does not know this form.

Whether the follower would have gone anywhere with those two in place is not known and was not tried: adding them and running again would not be a held-out result.

## The misses, grouped

The grouping is by what each entry is about, from the sheet's own headings. Only G-1 and G-8 were read in the code for this grading.

| Group | Entries | Count | What the engine lacks |
|---|---|---|---|
| The system's own fixed-size types and exact-length readers and writers: `[u8; 32]`, 64-byte signature, wire encoding, stored blobs, agent reply | G-1, G-2, G-3, G-4, G-17, G-22, G-26 | 7 | A detector for a fixed-size array type the system defines for a key. It knows fixed-size types of libraries, from a table, and had no row here |
| A message limit met by a list bounded by a count of items | G-5, G-6, G-7 | 3 | The limits are counts (`INVENTORY_LIMIT`, `REF_REMOTE_LIMIT`) and a 16-bit length; none was found. Nothing ties a count, an item's size and a message limit |
| Where the key's text form goes: node id, git ref, DID, URL, commit author, configuration and logs, signature blocks, JSON, database keys, SSH key text | G-11 to G-16, G-19, G-21, G-23, G-27 | 10 | Sources. With nothing to start from, nothing was followed. Most of these have no limit in the code and would be findings about growth, or stops |
| Protocol and format fixed to one algorithm | G-9, G-10, G-18, G-20, G-24 | 5 | No detector for this (#110) |
| Seed size, identity bound to the key, archived signatures | G-25, G-28, G-29 | 3 | Not looked for |

## What the record does hold

- **Inventory.** 31 packages from the lock file, `ed25519-dalek` among them. None is marked built: the root is a workspace without a package of its own, and all 31 are reached only through members. `cyphernet`, `ssh-key` and `ssh-agent-lib`, through which the handshake, the key store and the agent work, are not in the engine's package list and so are not in the inventory at all.
- **Seven limits found by name, each a stop.** Two are G-8's. Four are on the sheet's list of limits that bound no key (alias length, user-agent length, string length, type-name length); the engine did not claim they do. One is in a test mock.
- **One lead that is wrong:** the alias length check at `crates/radicle/src/node.rs:426` compares with 32, and the engine notes it as equal to a classical key size. The sheet lists that 32 as a coincidence. A lead claims nothing, but it points a reader at the wrong line.
- **Two stops for a file the engine could not read:** `cob/cache/migrations/3.sql`, two `create index if not exists` statements with quoted names. The reader of the sheet read them without trouble.

## What this says

On a system it had not seen, the engine after the rebuild did what it did before the rebuild on a system it had not seen: it found none of the impacts. Sprint 9: 0 of 16 on Svix at first run. Now: 0 of 29.

The mechanism built in sprint 10 is not shown to be wrong by this; it never ran. What is shown is that the engine reaches only as far as its tables, and the tables hold the libraries of the systems already seen. Each of the three gradings of a new system has found the same thing in a different place.

The self-test said 2 of 26 missed on a run that missed 28 of 29.
