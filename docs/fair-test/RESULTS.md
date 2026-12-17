# The fair test: results

**The test was not passed.** 17 December 2026. Three of the four pass marks were met. The fourth was not: the assistant that followed pqtrace did not find more than the same assistant without it. On one system it found less.

The rules, pass marks, instructions and scoring were published first (`README.md`, commit `ee0cc91`) and have not been changed.

## Against the pass marks

| Question | Pass | Result | |
|---|---|---|---|
| Does it find the real breaks? | at least 80% | 42 of 45 (93%) | Pass |
| Are its claims correct? | at least 90% | 33 of 33 (100%) | Pass |
| Does it leave decisions to people? | none made | none | Pass |
| Is it better than the same AI without it? | on 2 of 3 systems | on 0 of 3 | **Fail** |

## By system

| System | Breaks in the pool | With pqtrace | Without |
|---|---|---|---|
| `simplejwt` | 9 | 7 found, 1 partly, 1 missed | 9 found |
| `msgauth` | 16 | 16 found | 16 found |
| `webauthn` | 20 | 19 found, 1 partly | 19 found, 1 missed |
| **All** | **45** | **42 (93%)** | **44 (98%)** |

No claim of either was marked wrong. One claim of the pqtrace runs was undecidable. One entry of 44 on the answer sheets was struck. pqtrace did worse than the run without it on `simplejwt`, and better on neither measure anywhere.

The difference between 42 and 44 is two breaks in 45, from one run of each kind. It does not show that pqtrace makes an assistant worse. It gives no ground for saying that it finds more.

## What it cost

| | With pqtrace | Without |
|---|---|---|
| Time, three systems | 35 minutes | 6 minutes |
| Text written by the model | 145,000 tokens | 28,000 tokens |

About five times the work for the same list.

## What the pqtrace runs fell short on

| System | Break | What happened |
|---|---|---|
| `simplejwt` | The check at start-up does not notice that the cryptography library lacks ML-DSA | Missed; it is not in the saved assessment either |
| `simplejwt` | A fresh PyJWT instance does not see an algorithm registered globally, and the error it raises is not caught | It said that preparing the key fails, not why or how |
| `webauthn` | The U2F format itself is tied to one curve and has no field for an algorithm | It gave the failing conversion, not that the format cannot be moved |

None is a matter of size. They concern how a system uses its library and its formats (classes I5 and I14). Three cases are too few to call it a pattern.

## Checks

- **The marker.** It marked no entry of X or Y wrong, so there were none of those to check. A random sample of four entries for each system, and the breaks on which the two runs differ, were read in the code. Every one held, and no mark was changed. The session that wrote the server did this and it knew by then which list was which.
- **One inconsistency was left as it is.** The same point, that a large DNS record depends on DNS over TCP, was struck from the sheet and marked undecidable in the pqtrace list. Neither choice affects a pass mark.
- **The sessions.** No run failed and none was repeated. Several tried to look outside their system, mostly for the source of a library. Those attempts were refused. The only files read outside were a session's own long search results.

## What this does and does not show

- **These systems were too easy to tell the two apart.** They are small enough for the model to read whole, and both runs found nearly everything in the pool. Where there is nothing left to find, a method cannot show that it helps.
- **The shared task text already carried part of the method.** Both runs were told what a break is, including that accepting the old algorithm is one. A person asking in their own words would not say that, so the run without pqtrace was better instructed than most.
- **What pqtrace leaves behind was not measured**: cited evidence for each fact, what was not read, open questions and reports that can be checked later. The run without it left a list. Whether that is worth five times the work is a separate question, and this test does not answer it.
- **The pool holds what one model found** in three readings. Breaks that all three overlooked are not counted, so both shares may be too high.
- `webauthn` turned out to have some ML-DSA support already. The search made beforehand had not shown it.
- Nothing is said about large systems, about the stages that need a person, or about what happens when a system is run.

## The data

`results/` holds, for each system, the answer sheet, the two lists, the marking, and the key that says which list was X and which Y. `score.py` was run on the same files in the layout that `run.py` makes. The full sessions and assessments are kept by the owner and are not published.
