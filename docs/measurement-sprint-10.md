# Sprint 10: the tracing rebuilt, and what the two seen systems say

2026-12-08. Sprint 9 found that the engine's tracing had one starting point, a parse into a fixed-size library type, and that on two systems it found 1 of 33 impacts. The owner chose to rebuild the tracing. This is an account of what was built and what it does on those two systems. They are no longer unseen, and the figures below must be read with that in mind.

## What was built

- **Sources.** A table of library calls that make a key or a signature, read in the library's source at the locked versions (`ed25519-compact`: generate, sign, derive the public key). A parse into a fixed-size type is a source as before.
- **A value-flow graph for each function.** Names are resolved to the values they hold; a node is a call, a field, an element, a struct literal, a format macro, a closure, a branch.
- **Following.** From each source the value is followed forward: through same-value steps, encoders, format macros, closures given to iterators, a buffer written through an argument, a field assigned and read elsewhere, into the system's own functions and back out to the call it came in by.
- **Sinks.** A header set on something named for headers; a value bound to a query; a log macro. A header is measured against the common 8,192-byte default, and the finding says that limit is another party's.
- **Growth with no limit** is a finding (class I7) where a followed object reaches a sink that nothing bounds.
- **Lost values are stops.** Where the follower has no rule, the stop names the call and gives the steps that led there.

The older detectors are unchanged and run beside it. They were not moved onto the graph.

## The two systems, graded again by the same rules

| | Svix, sprint 9 | Svix, now | rauthy, sprint 9 | rauthy, now |
|---|---|---|---|---|
| Entries counted | 16 | 16 | 17 | 17 |
| Found | 0 | 2 | 1 | 1 |
| Partly found | 0 | 1 | 1 | 3 |
| Missed | 16 | 13 | 15 | 13 |
| Distinct findings in scope | 0 | 3 | 2 | 5 |
| False alarms | 0 | 0 | 1 | 1 |
| Stops | 12 | 20 | 113 | 137 |

Together: 3 of 33 found, where there was 1; 4 partly found, where there was 1.

The gradings are `ground-truth/svix-grading-sprint-10.md` and `ground-truth/rauthy-grading-sprint-10.md`.

## What that does and does not show

**It shows that the mechanism works on real code.** On Svix the engine now starts at the Ed25519 signing call, which sits in a file that does not import the library, and arrives three functions later at the two lines that set the signature header, with the Base64, the text around it and the fact that there is one per key. Its count of how many fit under 8 KB agrees with the reader's for all three targets. That finding was the first entry of the sheet and the engine had nothing near it before.

**It does not show that the engine finds impacts on a system it has not seen.** Both systems were open while the follower was written. Eight faults were found by running on them and fixed: an import inside a test module taken for the file's; a signing call missed because its file imports nothing; the system's own `unwrap`, `encode` and `insert` swallowing values; a value returned to every caller of a function; a buffer written through an argument; RSA keys taken for Ed25519 ones. Each was fixed as a general rule with a test, not as a special case, but which faults were looked for was decided by these two systems.

**The gain is small.** Thirty of thirty-three entries are still not found. On rauthy nothing new was found.

## Why it still misses

| Cause | Entries (both systems) |
|---|---|
| The value is followed, then handed to something with no rule: a struct that is serialised as a response or a form, a database call made through a macro, a cache | 9 |
| A key or token that arrives from outside is not a source | 5 |
| A library that makes the object has no row in the sources table | 1 |
| No detector for a closed list of algorithms (#110) | 5 |
| A limit in a pattern, a validator attribute or a declared column type (#112) | 3 |
| Lifecycle, configuration, dependencies and other things not looked for | 7 |

The first row is the nearest (#124): in each case a stop already marks the line where the value was lost. The older detectors were not moved onto the graph (#127).

## New weaknesses the rebuild brought

- **Calls are resolved by name and number of arguments** (#126). Types are used only where they are written on a parameter, a local or `self`. Where two things share a name the engine either leaves the call undecided and says so, or, if only one candidate is visible, takes it.
- **A value placed in a field is taken to be in every value of that type** (#122). On Svix this reports the Ed25519 key as reaching the HMAC call, because one field holds either kind. These are stops, not findings, but they are wrong paths a reader has to rule out.
- **A fixed-size parse inside a branch for one algorithm is reported as a break** (#123) even where the other algorithm has its own branch. Three such findings on rauthy.
- **More stops.** 24 more on rauthy, 8 more on Svix.
- **The self-test does not exercise the follower** (#125). Its 26 cases are the old ones.

## What decides whether this was worth it

The held-out sheet, `ground-truth/heartwood.md`, written before the rebuild for a system the engine has never been run on. It has 29 entries. The engine is run on it when the owner asks, once, and graded by the same rules. One breach of blindness is recorded in the rules: the reader's closing summary came back to the session that writes the engine.
