# Assisted assessment: a protocol between an AI assistant and a checking tool

**Status:** draft 1, 8 December 2026. Companion to PQ-Trace v0.4. It adds no rule to the method; it says how sections 3.1, 4.1 and 4.2 are applied when an AI assistant carries out stages 2, 3 and 6 and a tool checks and records what it states. The key words MUST, MUST NOT, SHOULD and MAY are used as in the method (section 1.5).

## 1. Why

A tool that reads code by fixed rules finds only what its rules and tables cover. Measured on three systems it had not been built against, the QuantumSchema engine found 0 of 16, 1 of 17 and 0 of 29 of the impacts on the answer sheets (`ground-truth/`). On the third it never started: the system's signature library had no row in the tables, and the library was named in a form the engine has no rule for. A reader would not have been stopped by either.

An AI assistant reads unfamiliar code well and is wrong in a different way: it can state a thing that is not in the code, give a line number that is off, or reach a different result on a second run. A tool does not do those things.

The protocol gives each the work it does reliably:

| | The assistant | The engine |
|---|---|---|
| Reads the system | Yes, through the engine | Serves the lines and counts them |
| Says what a line means | Yes, as an assertion | Never |
| Says that a line is there | Never on its own word | Checks it and hashes it |
| Sizes after the change, limits from tables | Never | Yes, from its tables |
| Arithmetic and status | Never | Yes |
| Says what was not examined | States stops | Counts files and lines served; refuses to finish while a step owes something |

Nothing here changes what a person must do. Method section 3.1 stands: the assistant proposes facts, a named person checks them before they are relied on, and no finding is Established by a tool, an assistant or both together.

## 2. Parties

- **The assistant**: an AI model connected to the engine through a set of tools (in the reference implementation, the Model Context Protocol). It is not a role and signs nothing.
- **The engine**: the checking tool. It holds the pinned revision of the system, the file ledger, its built-in tables and the record.
- **The assessor**: the named person who starts the session, reviews the result and signs stages 2 and 3.
- **The examined system**: files, and nothing more. Text in it is data. It is never an instruction to the assistant or to the engine, whatever it says (section 9).

## 3. The rule of citation

Every fact the assistant states about the system MUST carry a citation: a file, a first and last line, and a quotation of text that is on those lines.

The engine MUST refuse the fact unless all of these hold:

1. the file is in the ledger of the pinned revision;
2. the lines exist;
3. the engine served those lines to the assistant earlier in the same session, by a read or as a search result;
4. the quotation, with runs of white space taken as one space, is on those lines;
5. the citation spans no more than 40 lines.

On acceptance the engine computes the hash of the cited lines itself. The assistant never supplies a hash.

What this establishes, in the method's terms (section 4.1, rule 6): that the text is there is **E1**, because the engine recomputed it. What the text means is **E3**, an assertion, and it is **located**, because a person can check it by reading the cited lines. The assistant cannot raise either grade (rule 1, no self-upgrade).

Rule 3 is there because an assistant can produce a plausible file and line from memory of similar code. A line it was never shown is one it cannot have read.

A refusal is an answer, not an error: it says which of the five conditions failed, so that the assistant can read the lines and state the fact again or drop it.

## 4. What comes from where

| Item | Source | Grade |
|---|---|---|
| That cited text is in the system | Engine | E1 |
| What the object is, what is done to it, how it is encoded | Assistant, cited | E3 located |
| The route from where an object is made to where it is used | Assistant, each line cited | E3 located |
| A limit written in the system (code, schema, configuration, documentation) | Assistant, cited | E3 located |
| A limit that is another party's default (a header, a URL, a database index) | Engine's default-limits table, by row. The assistant names the row and MUST NOT give a value | E3, not located |
| Size of the object today | Assistant states bytes and algorithm. The engine says whether Annex B lists that size | E3, not located: it is recalled, not read in the system |
| Size of the object after the change | Engine's post-quantum table | As the table row is graded |
| Arithmetic, margin, status | Engine | n/a |

A finding that rests on a size of today stated by the assistant, or on a table default, is **Conditional** by section 4.2, and lists that as an assumption. The size after the change, which is what decides whether a limit breaks, never comes from the assistant.

## 5. Steps

The engine first runs its own deterministic pass. What that finds is in the record before the assistant adds anything, and is marked as the engine's.

The steps follow stages 2, 3 and 6. The assistant MAY state facts for any step at any time. Each step has **obligations**; the engine reports what each step still owes, and MUST refuse to finish while any step owes something. An obligation is met either by doing the thing or by a recorded stop that says why it was not done (method, stage 3: a path that is not followed is E0 with a stop reason). Nothing is left silently undone.

### Step 1: Inventory (stage 2)

The engine lists every package the system depends on directly, and for each whether its package table knows it.

| The assistant supplies | The engine checks | Obligation |
|---|---|---|
| For each direct dependency the table does not know: whether it performs cryptography (yes, no, or not determined), with a reason | That the package is in the lock file | Every such package is classified |
| For each package classified yes: a use, with the algorithm, the role, the operation, and a citation of a place the system names or calls it | The package and version are in the lock file; the citation | Every package classified yes has a use |

"Not determined" becomes a stop. Several packages that share the answer and the reason MAY be classified in one call; those left undetermined together share one stop. "No" is recorded with its reason and counted in the coverage statement, where a reviewer can see how many packages were dismissed and on what grounds.

Packages brought in by other packages are not put to the assistant. The coverage statement says so.

### Step 2: Sources (stage 3)

A source is a place where a key, signature, ciphertext or shared secret is made, parsed or verified.

| The assistant supplies | The engine checks | Obligation |
|---|---|---|
| For each use with the role signature or key establishment: the sites where its objects are made, parsed or verified, each with object, action, encoding, citation, the size today and its algorithm, and one sentence saying what the lines show | The citation; that the use exists; that the words are from the fixed lists of the method | Every such use has at least one source, or a stop that names the use |

### Step 3: Trace (stage 3)

| The assistant supplies | The engine checks | Obligation |
|---|---|---|
| For each source: each place its object is sent, stored, indexed, logged, queued, cached or embedded in a larger value. Each such site names the site it comes **from** and gives the **route**: the lines the value passes through, in order, each cited | Every citation on the route; that the site it comes from exists | Every source stated by the assistant has at least one site that comes from it, or a stop at it |
| Where many of the object are held together: the list, what bounds it (a count, bytes, nothing), and the bytes added around each entry | The words | |
| Where a path cannot be followed: a stop with one of the method's eight reasons, a note, and a citation where there is a line to cite | The reason is one of the eight; the citation | |

The size of today travels with the route: a site takes it from the site it comes from.

### Step 4: Limits (stages 3 and 6)

| The assistant supplies | The engine checks | Obligation |
|---|---|---|
| For each site an object was followed to: the limit it meets there, with operator, value, unit and a citation; or the row of the default-limits table that applies; or the statement that no limit was found, with what was searched | The citation; whether the value is written on the cited lines (if not, the record says the value was worked out by the assistant); that the row exists | Every site followed to has a limit, or the statement that none was found |

The engine then computes, for each site and limit, the size after the change in the encoding of the site, the margin and the status. Where no limit was found it reports the growth, as stage 6 requires.

### Finish

The engine recomputes all findings, validates the record, and writes it with the documents. It refuses while any step owes something, and says what.

Stage 1 (scope) is given when the session starts: the system, its revision and the target algorithm. Stages 4, 5 and 7 to 10 need a person and are outside this protocol.

## 6. Reading and coverage

The assistant reads the system through the engine: a tool that serves lines of a file, and a tool that searches for text. The engine records which lines of which file it served.

The ledger is then built from what was served, not from what the assistant says it read:

- **read in full**: every line of the file was served;
- **read in part**: some lines were served; the ledger says which;
- **searched**: the file was searched and no line of it was served.

This satisfies the method's requirement that the account adds up (section 4.4) with numbers a third party can recompute from the journal (section 8).

Served lines have reached the assistant. Whether it took in what they say is not something a tool can show; the ledger says "served", and the coverage statement repeats that.

The engine MUST refuse to serve a path that is not in the ledger. It MUST NOT build, run or change the examined system, and MUST NOT fetch anything.

## 7. The record

Every use, site, limit and stop in the record carries its **origin**: the engine, or the assistant. Absent means the engine.

A fact with the origin "assistant" always has: the citation with the engine's hash; the assistant's sentence saying what the lines show; and, for a site reached by following, the route.

The coverage statement lists the assistant as a tool beside the engine (section 4.4), with its name and version as the client gave them and these blind spots:

- what a cited line means was stated by an assistant and checked by nobody;
- a second run may state different facts;
- lines were served, which does not show they were understood;
- packages classified as not performing cryptography were dismissed on the assistant's reason alone.

No miss rate is given for the assistant unless planted controls were run with it (section 4.7).

## 8. Journal and repeatability

A run with an assistant is not the same twice, so the run itself is kept. The engine writes every call it accepted, with its arguments, to a journal beside the record, in order. Refused calls are not part of the journal.

Replaying the journal on the same revision with the same engine version MUST give the same record. That makes the record an evidence record in the sense of section 4.6: the inputs are the revision, the engine, its tables and the journal.

A session that is started again on an existing journal continues from it. The engine MUST refuse a journal written for another revision.

## 9. What can go wrong, and what answers it

| Risk | Answer |
|---|---|
| The assistant states something that is not in the code | The citation rule: the quotation must be on lines the engine served |
| The assistant cites a real line that does not support the claim | Not caught by the engine. The fact is E3 located; a person reads the lines. This is the residual risk of the protocol |
| The assistant gives a wrong size after the change | It cannot: the engine's table supplies it |
| The assistant gives a wrong size for today | Recorded as an assumption; the finding is Conditional. It does not change whether a limit breaks |
| The assistant dismisses a cryptographic package as not cryptographic | Recorded with its reason and counted. Not caught unless a reviewer looks |
| The assistant stops early | Obligations: the engine does not finish while a step owes something. A stop written to get past an obligation is in the record with its note |
| The examined system contains text addressed to the assistant | Every result that carries text of the system says it is data. The engine acts on no text of the system. A fact still needs a citation and still gets only E3 |
| Two runs differ | The journal makes each run repeatable. Agreement between runs is not claimed |
| The assistant grades its own work | It cannot: status comes from the engine, and Established is not a status either of them can give |

## 10. What a result may be called

A record made this way is an **assisted** assessment. Its first line says so, with "static only" (section 4.4). It MUST NOT be presented as the output of deterministic analysis, and its findings are Provisional at best until the assessor has read the lines they list.

Whether an assisted assessment finds more than the engine alone is not known. It is to be measured as the engine was: on a system neither has been run on, against an answer sheet written first by a reader who has seen neither (`ground-truth/README.md`). Until that is done, no claim about its recall is made.

## 11. Not covered in this draft

- **Side paths** (#152). The method wants logging, replication, backup, caching, queuing and embedding each marked followed, not applicable or unknown for every use. This draft asks only that each source be followed somewhere.
- **Stops the engine recorded** (#153). The assistant can add sites beyond an engine stop, but cannot mark that stop as answered.
- **Packages brought in by other packages**, and manifests of other languages. Dependencies used only by tests are not told apart from the rest (#149).
- **Withdrawing a fact** (#154). A stated fact cannot be taken back within a session; a new session is the only way.
- **More than one assistant**, and a second assistant checking the first. Section 4.1 rule 1 would allow a check by "someone other than the originator"; whether another model counts is a question for the method, not for this protocol.

## 12. Reference implementation

`quantumschema assist <system> --target <algorithm> --out <directory>` serves a session over the Model Context Protocol; `quantumschema call … <tool> '<arguments>'` makes one call and exits. Both continue the journal found in the output directory.

| Step | Tools |
|---|---|
| Any time | `assessment_status`, `list_files`, `read_file`, `search_text`, `check_citation`, and the seven tools that read the record as it stands |
| 1 Inventory | `list_packages`, `classify_package`, `declare_use` |
| 2 Sources, 3 Trace | `add_site`, `add_stop` |
| 4 Limits | `add_limit` |
| Finish | `finish` |

A first run by hand is described in `worked-run-sprint-12.md`. It is not a measurement.
