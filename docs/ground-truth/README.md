# Answer sheets and grading rules

An answer sheet lists, for one system at one commit, every place where larger keys and signatures cause trouble, found by reading the source by hand. A run of the engine is graded against it.

These rules were written on 2026-12-08, before the engine was run on the first system graded with them. They are not to be changed to suit a result. If a rule turns out to be wrong, it is changed in a commit of its own and every grading is done again.

## Who writes a sheet

A reader that has not seen the engine's source, nor its output on that system. The reader may use the method document and nothing else from this repository.

So far the readers are other sessions of the assistant that wrote the engine. That is more independent than the self-test, whose cases the engine's author writes after the detectors. It is less independent than a second person: the same model tends to notice the same things and overlook the same things. A sheet checked or written by a person replaces one that was not.

## Before grading: the sheet is checked

Each entry's location is opened and read. An entry is **struck** when the line does not say what the entry says: the code is not there, or the constraint does not exist. Struck entries are listed with the reason and are not counted. An entry is not struck because the engine missed it, nor because its impact is small.

An entry that describes no impact at all (for example, "this hash is not affected") is **not an impact** and is not counted either way.

An entry with an impact in any of the method's fourteen classes is counted, whether or not it is about size. The engine computes sizes only, so entries about a closed list of algorithms, a lifetime or a dependency are expected to be missed; they are counted all the same. The figures are given twice: for all entries, and for the entries where an object's size meets a limit, a fixed-size holder or a place it is stored or sent.

(This paragraph was added on 2026-12-08 after reading the first sheet and before any run on that system: the sentence before it could be read as leaving such entries out.)

## Grading an entry of the sheet

| Grade | When |
|---|---|
| **Found** | A finding of the record is at the same site and against the same constraint as the entry, and its figure for each target agrees with the entry's, or differs only by something the finding states (for example, that it counts the object alone) |
| **Partly found** | The record has the place but not the conclusion: a finding at the site that is unresolved or computes something else; or a site with no finding; or a stop at that place that names the object or the limit |
| **Missed** | Nothing in the record's sites, constraints, findings or stops is at that place. A package listed in the inventory is not a place |

"The same site" means the same file and a line inside the same function, statement or column definition. The sheet's line and the record's need not be equal.

Where the figures disagree and nothing in the finding explains it, the entry is read again. If the sheet is wrong the entry is corrected, and the correction is recorded. If the engine is wrong the entry is **partly found** and the finding is also a **wrong figure**.

## Grading the record

Each finding of the record is one of:

| Grade | When |
|---|---|
| **Matches** an entry | As above |
| **True, not on the sheet** | The finding is read at its lines and holds. The sheet gets a new entry marked as found by the engine first; it counts as found, and the count of such entries is given separately |
| **False alarm** | The object the finding names is not at that site, or the constraint does not bound it |
| **Duplicate** | The same site and the same arithmetic as another finding, from a second source of the same limit. Counted once |

Stops are not graded as right or wrong. Their number is given, with how many are at a place on the sheet.

## The figures

- **Found**: found entries divided by counted entries.
- **Found or partly found**: the same with partly found added.
- **False alarms**: false alarms divided by findings, duplicates counted once.

Both systems are small samples. A share from twelve entries moves by eight points when one entry changes; the figures are given as counts first.

## What a grading does not show

- Impacts that neither the reader nor the engine found.
- Anything outside the scope the sheet names.
- How the engine does on a language, a framework or a kind of system not graded.

## The held-out sheet

`heartwood.md` was written on 2026-12-08, before the tracing was rebuilt, for a system the engine has never been run on. It is there to judge the rebuild.

- The engine is not run on that system until the owner asks for the grading.
- The sheet is not opened while the engine is being worked on.
- One breach of this, recorded when it happened: the reader's closing summary, a one-line list of the 29 entries with two of the figures, was returned to the session of the assistant that writes the engine. The sheet itself was committed unopened; only a script counted its entries and checked that its cited lines exist. So the engine's author knows in outline what the sheet holds, and the grading is less blind than intended. A sheet whose summary goes to the owner alone would be better.
- The grading was run on 2026-12-08 at the owner's request: `heartwood-grading.md`. The sheet is now spent. A change made after it and graded on the same sheet is not a held-out result.
