# What share of impacts the engine finds on systems it was not built against

Sprint 9, 2026-12-08. Until now the only measure of what the engine misses was its self-test, whose cases the engine's author writes after the detectors. This sprint measured it against answer sheets written by readers that had not seen the engine. The sheets, the rules and the gradings are in `docs/ground-truth/`.

## The result

| System | Entries counted | Found | Partly found | Missed | Findings | False alarms |
|---|---|---|---|---|---|---|
| Svix server (never seen by the engine) | 16 | **0** | 0 | 16 | 0 | 0 |
| rauthy (a sprint of fixes already spent on it) | 17 | **1** | 1 | 15 | 2 | 1 |
| Both | 33 | **1** | 1 | 31 | 2 | 1 |

Counting only the entries where an object's size meets a limit, a fixed-size holder or a place it is stored or sent: 0 of 9 on Svix, 1 of 12 on rauthy.

The one entry found, rauthy's token length limit, was found by a detector written for it after it had been read by hand. On a system the engine has not been fitted to, the measured share is **zero**.

On the same runs the self-test reported 2 of 17 planted cases missed on each system. That figure says nothing about what the engine misses on a real system, and the record should stop presenting it next to the word "miss rate" without that warning (#41).

## What the engine did get right

- It did not invent a problem on Svix: no finding, no false alarm.
- It listed the cryptographic packages of both systems, including the one that signs Svix's webhooks.
- It found size limits by name and said of each that what it bounds was not traced.
- On rauthy its one correct finding has the right figure. The sheet, written independently, gives 4,412 characters for the same signature.

So the record is honest about what it holds. The fault is in how little it holds.

## Why it misses

Thirty-one misses, each with its cause in the gradings. Sorted, with an entry counted under its main cause:

| Cause | Svix | rauthy | Issue |
|---|---|---|---|
| Nothing is followed unless it starts at a parse into a fixed-size library type. Signatures that are made, keys that are generated, tokens that are issued or received start nothing | 4 | 3 | #108 |
| The limit is another party's default (a header, a URL, a form body), not one the system sets | 2 | 5 | #109 |
| The object fits where nothing bounds it; growth alone is not reported | 4 | 4 | #111 |
| A closed list of algorithms or an interface that assumes one | 3 | 3 | #110 |
| A limit or size in a form not read: a validator attribute, a pattern, a column type declared in code, a post-quantum size in a length check | 2 | 2 | #112 |
| A missing table row | 1 | 0 | #107 |
| Lifecycle, configuration, certificates: not something a size engine does | 4 | 1 | |

(Some entries have two causes; the columns do not sum to the misses.)

Three things stand out.

**The engine was shaped by its first system.** In the Nostr relay, keys and signatures arrive from outside as hex text and are parsed into fixed-size library types; limits are constants in the relay's own code; keys sit in indexed columns. Every detector follows from that. An identity provider and a webhook sender make signatures and send them out. They hold keys in unindexed columns. The limits that matter belong to browsers, proxies and receivers. Almost none of the engine's starting points occurs.

**Only one miss in thirty-one is a table row.** The plan assumed that breadth would come mostly from adding rows. It does not.

**A third of each sheet is not about size.** Closed lists of algorithms, lifetimes, certificates. The method has classes for them; the engine has never tried.

## Limits of this measurement

- The readers are other sessions of the assistant that wrote the engine, not people. They may share its blind spots, in which case the true share found is lower still, not higher.
- Two systems, thirty-three entries. One entry is three points.
- No entry was struck, but only the main locations of each sheet were opened by the grader, who is also the engine's author.
- The sheets count an impact that fits ("grows, no limit") the same as one that breaks. Counting only entries with a break or a limit at risk would give smaller sheets and the same zero.

## What this says about what to build

Adding detectors one form at a time, system by system, is how sprints 4 to 8 went. Each new system has needed about a sprint and has still come out near zero when first met. That pace does not reach a general tool.

The causes point at a different shape:

1. **Start from the uses, not from the parses** (#108). The inventory already knows which packages sign and generate keys. Every call into them is a source. From each source follow the value outward to where it leaves the function: a header, a column, a cache, a response, a log. This replaces the single starting point with one per cryptographic call.
2. **Report every place an object lands, with its size before and after, whether or not a limit is there** (#111). A limit turns a landing place into a margin; no limit turns it into a growth figure. The answer sheets are lists of exactly this.
3. **Bring the limits of other parties from the default-limits table** (#109): a header, a URL, a cookie, a form body each have a row. Annex A of the method already lists them.
4. **Keep the method's honesty.** Where the value cannot be followed, a stop. That part works.

Closed lists of algorithms (#110) are a separate, simpler detector: an enum or a match over algorithm names from the package table.

A decision for the owner, not taken here: whether to rebuild the tracing around sources and sinks in this way, which sets aside much of the form-by-form work of sprints 4 to 8, or to narrow the claim to what the engine does today: an inventory, the limits by name, and arithmetic for the places a person points it at.

## How to tell whether a change helped

The two sheets stay as they are. After any change to the engine, both systems are run and graded again by the same rules. A third sheet should be written, before the change, for a system no fix has been aimed at; otherwise the engine is again being fitted to its test.
