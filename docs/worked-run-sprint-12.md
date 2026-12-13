# Sprint 12: a session run by hand

**Date:** 13 December 2026. **Not a measurement.** The system is Heartwood at `7ba9e5b`, the one the held-out grading of sprint 11 was run on. Its answer sheet is spent, the person driving the session had read it, and only a small part of the system was looked at. The run was made to see whether the tools of `assisted-assessment.md` work on a real system and can express what the engine missed there. Whether an assistant using them finds more than the engine is the next sprint's question, on a system neither has seen.

The session was driven one call at a time with `quantumschema call`. Its output, with the journal, is kept outside the repository with the other pilot material.

## What the engine found alone

As in sprint 11: 31 uses from the package table, 7 sites (all containers), no findings. It has no rule for the form in which the signature library is named, `pub(crate) extern crate ed25519_dalek as ed;` inside a module, called as `dalek::ed::…`.

## What the session did

| Step | Calls | Result |
|---|---|---|
| Status | `assessment_status` | 820 files in scope. Inventory owes 94 classifications; sources owes 8 uses a site or a stop. Trace and limits owe nothing yet |
| Reading | `search_text` twice, `read_file` four times | 24 matches for `dalek::ed::` in one file; the lines around four of them served |
| A source | `add_site` | The parse `dalek::ed::VerifyingKey::from_bytes(&key.0)` at `crates/radicle-crypto/src/lib.rs:415`, tied to the engine's own use of `ed25519-dalek`, 32 bytes today |
| Where it goes | `add_site` with `from` and a route of two lines | `to_human` at `lib.rs:214-218`: the key is copied after a 2-byte prefix into a buffer of `2 + PUBLIC_KEY_LENGTH` bytes |
| The limit | `add_limit` | Exactly 34 bytes, from the code. The engine noted that 34 is not written on the cited lines and was worked out |
| The rest | `classify_package` once, `add_stop` seven times | 93 package names left undetermined in one stop; seven uses left with a stop each. All say the run did not look |
| Finish | `finish` | Record valid, five documents written |

**The finding** (conditional, class I4): an ML-DSA-44 public key is 1,312 bytes; with the 2-byte prefix 1,314 bytes go where exactly 34 fit; margin -1,280. The sizes, the sum and the status are the engine's. The finding lists four places to read: the site, the two lines of the route, and the lines of the limit.

Ledger after the run: 24 files read in full, 10 in part, 782 searched, 4 not examined, 820 in all.

## What the run showed

1. **The path form that stopped the engine did not matter.** The assistant's fact cites the call as it is written; nothing had to be taught to the engine first.
2. **The engine pointed at the gap.** "Use U-11 (Ed25519, ed25519-dalek 2.2.0) has no site" was in the first status. In sprint 11 the same gap produced no output at all.
3. **Two faults in the arithmetic's wording**, both fixed with tests: a source with no limit of its own was reported as an object that grows unbounded, and an object embedded in a buffer was described as placed in a URL.
4. **Ninety-four packages to classify is too many to do one by one.** `classify_package` now takes several names with one reason, and a group left undetermined shares one stop. The list still mixes dependencies used only by tests with the rest (#149).
5. **Each single call repeats the engine's pass**: about 6 seconds on this system. Served over the protocol the pass runs once (#150).
6. **Uses the system does not call itself are owed a stop each**: seven of the eight uses here are packages another package brings in (#151).

## What it did not show

- That an assistant finds impacts a reader would. One finding was stated by someone who knew where to look.
- That the citation rule holds up against an assistant that is wrong. No wrong fact was attempted on this system; the refusals are exercised only in the tests.
- Anything about false alarms.
