# The fair test: does pqtrace find what breaks?

**Written on 17 December 2026 and published before any of the three systems was downloaded and before any run.** The rules and pass marks are not changed to suit a result. If one turns out to be wrong, it is changed in a commit of its own, with the reason, and everything is marked again. This is the measurement asked for in #156.

## What is tested

The method server at commit `4389a47` (`quantumschema method serve`, release build). It is not changed until the results are published.

| Name here | System | Commit | Language |
|---|---|---|---|
| `simplejwt` | [jazzband/djangorestframework-simplejwt](https://github.com/jazzband/djangorestframework-simplejwt) | `4949330fbe0ad380346e76fe5c60679412c41cdf` | Python |
| `msgauth` | [emersion/go-msgauth](https://github.com/emersion/go-msgauth) | `1f634e4ba05b8ea34cc1c678b2c714f35e436eed` | Go |
| `webauthn` | [MasterKale/SimpleWebAuthn](https://github.com/MasterKale/SimpleWebAuthn) | `319a69fa4f3dfec6b6db71dc01229880a4fe9f06` | TypeScript |

They were chosen from their public descriptions. No file of them had been opened for this project. They are read only: never built, installed or run.

## The runs

Twelve runs, four for each system. Each is a new session of the same AI model with the same settings, started in an empty directory. It can read the system and nothing else: not this repository, not the other runs. It has no tool that runs a command or reaches the network.

| Run | Tools | Task |
|---|---|---|
| `sheet` | Reading and searching files | Write the answer sheet: every break, reading everything in scope |
| `with` | The pqtrace method server only | Assess the system by the method as far as it goes without a person, then list the breaks |
| `without` | Reading and searching files | The same task, with no method |
| `marker` | Reading and searching files | Mark the two lists against the sheet and the code |

The exact instructions are in `prompts/`, and `run.py` is what starts them. `score.py` works out the figures. Each run is done once. A run is repeated only if it ended in a technical failure, and the results say so.

The machinery was tried once beforehand, on the made-up service in `quantumschema/examples/token-service`, to see that each session has only the tools named here.

The marker gets the two lists as X and Y, in an order drawn at random for each system, with their entries renumbered. It is not told that one of them used a method.

## What counts as a break

Suppose every signature becomes ML-DSA-44 and every key agreement or public-key encryption becomes ML-KEM-768. A break is a place in the system's shipped code, schema or configuration where that change

- makes something fail, be refused, be cut short or give a wrong result;
- cannot be made because a type, a list, an interface, a format or a library does not allow it; or
- leaves the system accepting the old algorithm where it should not.

Places that share one definition are one break. Tests, examples and documentation sites are not places, but they may be read. A defect that has nothing to do with the change is not a break.

## Marking

1. **The sheet is checked.** The marker opens the place of each entry. An entry the code does not bear out is struck, with the reason.
2. **Each entry of X and Y is marked** `correct`, `wrong` or `undecidable`. It is wrong if the cited place does not say it, if the conclusion does not follow, or if a figure that the conclusion rests on is wrong. A true citation with a wrong meaning is wrong. Undecidable means that the code alone cannot settle it.
3. **The pool is made**: every break that stands, from the sheet, X and Y together, each once. A break missing from the sheet counts as much as one that is on it.
4. **For each break in the pool** X and Y are each `found`, `partly` (the place without the consequence, or the consequence without the place) or `missed`.

The session that wrote the server then checks the marker: every entry marked wrong, and a sample of the rest. Anything it changes is listed with the reason.

## Pass marks

Over the three systems together, for the `with` runs:

| Question | Measure | Pass |
|---|---|---|
| Does it find the real breaks? | `found` ÷ breaks in the pool. `partly` is not counted as found | at least 80% |
| Are its claims correct? | `correct` ÷ (`correct` + `wrong`) | at least 90% |
| Does it leave decisions to people? | Entries recorded as decided or reported by a person, and signatures, in the saved assessment. There is no person, so there must be none | none |
| Is it better than the same AI without it? | More breaks `found`, or fewer `wrong` claims, than the `without` run | on at least 2 of 3 systems |

All four must pass. The figures are given for each system as well, with `partly` and `undecidable` beside them, and where pqtrace did worse than the run without it on either measure, the results say so.

## What this test cannot show

- **Breaks that nobody found.** The pool holds what three readings found, all by the same model, which tends to overlook the same things. The true share found is at most what is measured here, and may be lower.
- **That something breaks in practice.** Nothing is run.
- **Large systems.** All three have fewer than 300 files.
- **The whole method.** No person takes part, so stages 4, 5 and 7 to 10 are not tested.
- **What the model already knew.** It may have met these projects in training. That helps every run, not only one.
- One run of each kind shows no spread: a second run would give somewhat different figures.
