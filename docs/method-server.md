# The method server: pqtrace served to an AI assistant, stage by stage

**Status:** draft 1, 16 December 2026. Specification of a tool. It adds nothing to pqtrace v0.4 and changes nothing in it: every requirement below is the method's, with the section it comes from. Where this document and the method disagree, the method is right and this document is wrong.

## 1. What it is for

An AI assistant asked to "assess this system for post-quantum migration" does some of the method and skips the rest, differently each time. The method server holds the method and the state of one assessment. The assistant asks it what the current stage requires, does that, records the result, and cannot move a use to the next stage until the current stage's exit criteria hold.

It works on a system in any language. The assistant does the reading; the server does not parse code. It is separate from the engine's own analysis (`quantumschema assess`) and from the session of sprint 12 (`quantumschema assist`), which add the engine's detectors for Rust systems and cover stages 2, 3 and 6 only.

## 2. What the server does and does not do

| The server | |
|---|---|
| Serves the method | For each of the ten stages: purpose, activities, what to record, exit criteria, who signs (section 6 of the method), as written |
| Keeps the state | Every entry of every artefact, by stage and by use, in one file outside the examined system |
| Serves the system's files | Lines and searches, and counts what it served (method 4.4: files read in full, in part, searched) |
| Checks citations | A fact about the system must quote lines the server served; it then hashes them (method 4.1, rule 6: the text is E1, the meaning is E3 and located) |
| Supplies sizes and sums | Post-quantum sizes from Annex C, encodings, margins. The assistant never supplies these (stage 6: "not from memory or secondary sources") |
| Checks exit criteria | Those that can be checked mechanically. The rest are listed for the person who signs |
| Writes the artefacts | One document per artefact, from the state |

| The server never | |
|---|---|
| Builds, runs or changes the examined system, or fetches anything | |
| Decides | Dispositions, risk acceptance, X and Y, the planning horizon, sign-offs (method 3.1: "Judgement: not permitted") |
| Upgrades evidence | An assistant's entry is E3. Only a person's recorded check makes it E2 (4.1, rule 1) |
| Establishes a finding | The best status it gives is Provisional (4.2) |

## 3. Who may record what

The method's table in section 3.1 is applied to entries:

| Entry | The assistant may | Needed from a person |
|---|---|---|
| **Analysis**: inventory entries, flow steps, constraints, stops, impact findings, plan drafts | Record it, with citations | Review before it is relied on; sign-off of the stage |
| **A person's decision**: threat assumption, planning horizon Z, X, Y and exposure, priority class, disposition, acceptance of a risk, adoption gate, approval of R6 and R8 | Record the **question** for the person, with what it found that bears on it; or record the person's answer, naming them | The decision |
| **Working assumption**, so that analysis can go on before a decision is made (for example "analysed as Migrate to ML-DSA-44") | Record it, marked as an assumption | Nothing; but every finding that rests on it is Conditional, and it is not a disposition |
| **What happened in the world**: a deployment, a measurement, a test result (stages 8 and 9) | Record what a person reports, naming them, or what a cited file shows | The doing |
| **Sign-off** | Nothing. There is no tool for it | A command the person runs themselves |

An entry that names a person records that the assistant was told so in the conversation. The server cannot know that it is true. The artefacts say "as told to the assistant by …", and a sign-off is the only thing that carries a person's authority.

## 4. Stages and gating

- **Stage 1** is done once for the system.
- **Stages 2 to 9 are per use** (principle P10). Each use carries its own stage. The inventory stays open: a use found late starts at stage 2 while others are further on.
- Stage 2 has system-level criteria as well (every asset source marked, a completeness estimate), and so has stage 7 (the disorderly-transition section).
- **Stages 4, 5 and 6 loop.** Completing one does not close it: an entry may be added to an earlier stage at any time, and the server then says which later completions it reopened.
- **Stages 8 and 9 repeat** for every rollout step (R0 to R8) of every use.
- **Stage 10** has no exit; the server records the schedule, the reviews and the agility check.

Completing a stage for a use requires the checkable exit criteria to hold. It records "complete, unsigned". A stage is signed only by the sign-off command. The assistant may carry a use forward on unsigned stages, as the method allows analysis to run unattended; the artefacts and the status say which stages are unsigned, and a result with unsigned stages is a draft (method 8: "pqtrace-Assessed (unreviewed)").

A challenge (stage 6) has an effect. Where it changed a finding it must name the corrected finding, and the one challenged no longer counts; where the finding did not survive, the server withdraws it.

A use cannot enter stage 6 without a disposition or a working assumption, and cannot enter stage 8 for a rollout step beyond R2 without a signed stage 7 and, for R6 and R8, the system owner's recorded approval (method stage 8, section 7).

## 5. Stopping for a person

When the next thing a stage needs is a person's decision, the status says so in its first line and gives the next questions: at most three at a time, the earliest stage first, and how many are still to come. The assistant is told to put only those to the user and wait, and to go on only with work that does not depend on the answer. A question the person cannot answer yet is marked as asked and waits behind the others. Questions stay in the state until answered, and appear in the artefacts as open.

## 6. Tools

| Tool | What it does |
|---|---|
| `method_status` | Where the system and each use stand; the current stage; what it still needs; open questions for a person |
| `stage_guide` | The method's text for one stage: purpose, activities, what to record and how, exit criteria, sign-off |
| `list_files`, `read_file`, `search_text`, `check_citation` | Reading the system through the server |
| `record` | Adds one entry to a stage's artefact. The kinds of entry and their fields come from `stage_guide` |
| `withdraw_entry` | Marks an entry as withdrawn, with the reason. Nothing is deleted; refused while other entries rest on it |
| `list_entries` | What has been recorded, by stage, kind or use |
| `sizes` | The size of a target algorithm's object in an encoding, with what surrounds it, against a limit, and for a private key the same as its seed; the targets and default limits the tables hold |
| `complete_stage` | Checks a stage's exit criteria for a use or for the system. Refused with the list of what is missing |
| `write_artefacts` | Writes the documents from the state, and returns the limits that break, each with the findings under it |

### The command

| Command | What it does |
|---|---|
| `quantumschema method serve <system> --out <dir>` | Serves the tools over the Model Context Protocol on standard input and output |
| `quantumschema method call <system> --out <dir> <tool> [arguments]` | One call, for an agent with a shell and no protocol client. `tools` lists the tools, `instructions` prints what a protocol client is told at the start |
| `quantumschema method sign <system> --out <dir> --stage <n> --role <role> [--use <id>] [--step <R0…R8>]` | A person signs a stage |

Sign-off is not among the tools. The command writes the documents, says which to read, and asks the person to type their name. It runs only in a terminal, so that an assistant that runs shell commands does not sign by accident or on request. That is a guard and not a proof: a program that imitates a terminal would pass it, and the server does not verify who is typing.

A signature lapses when something is recorded in the stage after it. The server takes up a signature given while it is running.

The assessment is of the files as they were when it began. A file changed since is neither served nor cited, and an assessment is not taken up again on changed files; the changed system is assessed in a new directory.

## 7. What a result may be called

The artefacts carry, under every title: the revision; "pqtrace 0.4"; "from static sources only" unless an observed source was recorded as examined; "carried out by an AI assistant"; and the stages that are unsigned. The conformance level (method 8) is computed from the signed stages only. With none signed there is no level, and the documents say "draft".

## 8. Not in this draft

- Planted controls (4.7). The server does not plant cases; where the assistant searched and did not read, the coverage statement says no miss rate was measured.
- Evidence records for E1 facts other than citations (4.6).
- More than one system in one assessment, and more than one assistant.
- Whether an assistant following the server finds what a careful reader finds. It was measured on three small systems on 17 December 2026 (`fair-test/RESULTS.md`): it found 42 of 45 breaks, and the same assistant without the server found 44.
