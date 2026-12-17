# pqtrace v0.4 — a method for migrating software to post-quantum cryptography

**Status:** working draft, 8 December 2026. Supersedes v0.3. Stages 1–6 have been applied once, to one small system, by two AI assessors working from source code only; no finding from that pilot has been confirmed by running the system. Stages 7–10 have not been applied. Not a recognised standard. No endorsement by any body cited here is implied.
**Basis for this revision:** v0.3, plus the results of the first pilot (`pilots/nostr-rs-relay/`, in particular the comparison of the two assessors). Section 13.3 lists what changed and why.
**Name:** renamed from "QMAP" to "PQ-Trace" on 7 December 2026, and to "pqtrace" on 17 December 2026 (Open issue O-1, closed). Version 0.3 and the reports of earlier runs keep the name PQ-Trace. Versions 0.1 and 0.2, the comparison report, the research notes and the second assessor's pilot output keep the old name.

---

## 0. pqtrace at a glance

```
 FROM THE PROGRAMME   deadlines · algorithm profile · who accepts risk · suppliers
          │
          ▼
 UNDERSTAND
   1 Scope       what is in and out · planning horizon Z · deadlines D
   2 Inventory   every use of cryptography · static and observed sources
                 one entry per operation and side · provisional class
   3 Trace       follow each key, signature and ciphertext to every limit
                 every stop has a stated reason
          │
          ▼
 DECIDE   (loop until stable, one use at a time)
   4 Prioritise  risk test + deadline test  →  class A / B / C / D
   5 Decide      migrate · retire · isolate · delegate · redesign · await · accept
   6 Analyse     14 impact classes · arithmetic and margin shown
                 each finding challenged before sign-off
          │
          ▼
 CHANGE   (stages 8 and 9 repeat for every rollout step)
   7 Plan        steps · rollback triggers · adoption gate · rehearsal
   8 Execute     R0 prepare → R1 make room → R2 make replaceable → R3 enable
                 → R4 produce → R5 observe → R6 require → R7 retire → (R8)
   9 Validate    12 checks, each pass / fail / undecided
          │
          ▼
 KEEP
  10 Sustain     refresh inventory · review dates · agility check
                 └─ feeds back to stages 2 and 4

 UNDER EVERY STAGE: THE EVIDENCE RULES (section 4)
   every fact graded      E1 verified · E2 documented · E3 asserted · E0 unknown
   a finding is only as strong as its weakest fact
   capable is not observed · a failed probe is inconclusive, never negative
   evidence records anyone can recompute · planted controls measure the miss rate
   a coverage statement that must add up · criteria fixed before the change
   AI agents may analyse and propose; they cannot verify themselves or sign

 WHAT COMES OUT
   per use       posture 0–6 · disposition · findings by status
   per system    coverage statement · conformance level
```

Three ideas carry the whole method:

1. **Know where every cryptographic object goes** before changing its size or shape.
2. **Say how sure you are**, and say what you did not look at.
3. **Change one reversible step at a time**, and measure before you enforce.

---

## 1. Purpose and scope

pqtrace is a repeatable procedure for moving a software system from quantum-vulnerable public-key cryptography to post-quantum cryptography (PQC) without breaking it and without leaving unexamined gaps.

It answers four questions:

1. What cryptography do we have, and where does it go?
2. What must move first, and what should happen to each use?
3. What will break when it moves?
4. How do we move it safely, prove that we did, and keep it that way?

### 1.1 What pqtrace adds, and what it does not replace

Existing frameworks (section 10) share one skeleton: prepare, inventory, prioritise, plan, execute, monitor. They are programme-level. pqtrace is engineering-level and adds what they leave out:

- tracing each cryptographic object to every limit it meets (stage 3);
- a checklist of every way a substitution can break a system (section 5, stage 6);
- graded evidence, with "unknown" as a reportable result (section 4);
- a fixed, reversible rollout sequence per change (section 7);
- exit criteria and a named sign-off for each stage.

**These elements have no external authority.** No published framework found in the comparison defines them, so they rest on this specification alone until pqtrace has been applied to real systems (Open issue O-4). Individual practices do have precedents in open-source tools, which section 10.1 credits; a weakest-link verdict, for example, is used by at least one of them. What has no precedent is the combination, and the tracing, impact checklist, dispositions, rollout sequence and conformance levels.

pqtrace does not replace an organisation's migration programme. It plugs into one (section 1.3).

### 1.2 Tool independence

Every stage can be carried out by hand. Software may automate parts; section 11 states which. Rule identifiers, graph formats and report schemas belong to tools, not to pqtrace.

### 1.3 Programme interface

pqtrace needs these inputs from the surrounding programme. If one is missing, record it as such in the scope record.

| Input | Used in |
|---|---|
| Mandated deadlines that apply to the system, with source | Stages 1, 4 |
| Required algorithm profile (for example a civilian or a national-security profile) | Stage 5 |
| Whether validated cryptographic modules are required, and under which scheme | Stage 5, impact class I11 |
| Who may accept risk | All sign-offs |
| Supplier and vendor roadmaps and contract dates | Stages 2, 7 |

pqtrace gives the programme: a status and disposition per cryptographic use, counts of findings by status, the conformance level reached, and the adoption measurements from rollout step R5.

### 1.4 Out of scope

Designing or evaluating cryptographic primitives; certifying that a system is quantum-resistant; budgeting, staffing and organisational governance.

### 1.5 Conformance language

**MUST**, **SHOULD** and **MAY** are used as in RFC 2119. A pqtrace result conforms only if every MUST in the stages it claims is met and its coverage statement (section 4.4) is published with it.

---

## 2. Principles

| # | Principle | Consequence |
|---|---|---|
| P1 | **Unknown is a result.** | Anything not examined or not established is recorded as unknown. It is never counted as a pass. |
| P2 | **Every claim carries its evidence.** | A finding states what it rests on and how strong that is. |
| P3 | **Report risk and compatibility separately.** | "This must move soon" and "this will break when moved" are separate findings. They are linked through migration time (Y): a hard migration makes a use more urgent. |
| P4 | **Size is one impact among several.** | Every substitution is checked against all impact classes in section 5. |
| P5 | **Make room, or design around, before you move.** | Capacity, prerequisite and replaceability changes ship first, while the system is still classical. |
| P6 | **Nothing is produced until it can be consumed.** | For stored and non-negotiated objects, every reader accepts the new form before any writer produces it. For negotiated protocols, the real network path is shown to tolerate the new offer before it is offered, and the offer falls back safely. |
| P7 | **Every step can be undone until it is deliberately made final.** | Each rollout step has a measurable rollback trigger and a rehearsed rollback. |
| P8 | **Replaceability is an outcome; negotiation is not.** | The migrated system must make the next algorithm change cheaper. Adding run-time negotiation is not required and is a risk in itself. |
| P9 | **Authority is stated precisely.** | Each requirement cites its source and says whether that source is normative, informative, or project policy, and how it was verified. The same marking applies to every rule, threshold and default limit in a profile or tool: **standard** (required by the cited source), **guidance** (recommended by it) or **project** (pqtrace's or the tool's own judgement). |
| P10 | **Gate each use, not the whole system.** | A use may advance as soon as its own earlier stages are complete. An unfinished inventory elsewhere does not block it. |
| P11 | **Silence is not success.** | A change is not working until measurement shows it is. Silent fallback, silent truncation and silent drops are failures. |

---

## 3. Roles

One person may hold several roles, except that the Reviewer MUST NOT review their own work.

| Role | Responsibility |
|---|---|
| **System owner** | Accountable for the system. Accepts risk. Signs stages 1, 4, 5, 7 and 10. Approves rollout steps R6 (Require) and R8 (Remove hybrid) before they run, and every Accept disposition for a class A or B use. |
| **Assessor** | Carries out stages 1–6 and maintains the artefacts. Signs stages 2 and 3. |
| **Implementer** | Makes and deploys the changes in stage 8. Signs stage 8. |
| **Reviewer** | Independent check of findings, plan and validation evidence. Signs stages 6, 7 (jointly with the system owner) and 9. |
| **Cryptography adviser** | Consulted on stage 5 and on the security review in stage 9. |

AI agents and analysis tools are not roles. They may perform activities, but a named person signs.

### 3.1 What an AI agent may do

| Class of work | Examples | Agent may | A named person must |
|---|---|---|---|
| **Read-only analysis** | Scanning, tracing, size arithmetic, drafting artefacts | Do it unattended | Review the result before it is relied on |
| **Proposing facts** | Suggesting a link in a flow map; naming what a buffer holds | Propose; the fact is E3. If it cites a pinned revision, file and line it is a **located** assertion (section 4.1) | Check it against the source before it becomes E2 |
| **Additive, reversible change** | Rollout steps R0–R2: enlarging a field, adding an identifier, adding logging | Prepare the change | Approve it before it is merged or deployed |
| **Format, key or enforcement change** | Rollout steps R3 onward; anything that alters what is stored, sent or refused | Assist | Decide and carry responsibility for it |
| **Judgement** | Dispositions, accepting risk, sign-offs, changing the criteria in section 4.8 | Not permitted | Do it |

---

## 4. Evidence, status and coverage

### 4.1 Evidence classes

Every fact in an artefact is labelled with one class.

| Class | Meaning | Examples |
|---|---|---|
| **E1 Verified** | Reproducible by a third party from pinned inputs. | A positive result from deterministic analysis of a pinned revision; a passing test; a measurement with its method recorded. |
| **E2 Documented** | Stated in an identified source and checked by a person. | A protocol specification clause; a schema definition cited with file and line. |
| **E3 Asserted** | Claimed by a person or an AI agent without independent check. | "This buffer holds the signature"; an AI-proposed link between two components. |
| **E0 Unknown** | Not established. | A flow that leaves the examined boundary. |

Six rules apply:

1. **No self-upgrade.** An E3 fact becomes E2 or E1 only when someone other than its originator checks it against the source, or a reproducible analysis or test establishes it. An AI agent cannot upgrade its own assertion.
2. **Absence is a lower bound.** A tool or probe that reports nothing has shown only that it found nothing. Tool silence is E1 evidence that the tool ran, not that nothing is there. A claim of absence needs the tool's known blind spots stated beside it (section 4.4). A probe that fails, times out or is blocked is **inconclusive**: it is never evidence that something is absent or unsupported.
3. **Contradiction is recorded.** When two sources of evidence disagree, both are kept and the fact is marked contradictory until resolved.
4. **Capable is not observed.** Code, configuration and documentation can show at most that a system *can* use an algorithm. Only measurement of the running system shows that it *does*. Every fact about algorithm use is marked **capable** or **observed**, and a claim of "observed" cannot rest on capable-only evidence. Rollout steps R5 and R6 require observed facts.
5. **Sources are ranked.** From strongest to weakest: a completed exchange or stored object measured to use the algorithm; a peer advertising support in a live exchange; the configuration actually deployed; the source code and resolved dependency list (lock file) of the pinned revision; sample configuration; documentation. A fact records which rung it stands on. Only the first two are observed; the rest are capable. When rungs disagree (for example code against its own comment or sample configuration), rule 3 applies.
6. **Text and meaning are graded separately.** That a pinned revision contains given text at a given file and line is E1: anyone can recompute it. What that text *means* (that this value is the signature, that this check rejects a longer one, that this path is reachable) is an assertion, E3 until checked. An E3 assertion that names the revision, file and line it rests on is a **located** assertion: a person can check it by reading those lines and nothing else. An assertion that rests on recall, on a default from Annex A, or on anything outside the pinned inputs is not located.

### 4.2 Finding status

A finding's status is set by the **weakest** evidence it depends on.

| Status | Rule |
|---|---|
| **Established** | Every dependency is E1 or E2. |
| **Provisional** | Every dependency is E1, E2 or a located E3 assertion (section 4.1, rule 6). The finding lists the lines a person must read. It becomes Established when someone other than the originator has read them and agrees, and is withdrawn or corrected if they do not. |
| **Conditional** | At least one dependency is an E3 assertion that is not located: a recalled fact, an Annex A default, an assumption about deployment or about a component that was not read. The finding lists each assumption. |
| **Unresolved** | At least one dependency is E0. The finding states what is missing. |
| **Contradictory** | Dependencies disagree. The finding lists both sides. |
| **No impact found** | All applicable impact classes were checked on E1/E2 evidence and none applies. Valid only within the stated coverage. |

Where more than one row applies, the finding takes the weakest: Contradictory, then Unresolved, then Conditional, then Provisional, then Established.

"No impact found" is not a statement about security. Where its evidence includes located assertions it is reported as **"No impact found (provisional)"**.

Provisional exists so that two things are not confused: a finding that only awaits a reader, and a finding that rests on something nobody has established. An assessment carried out by an AI agent alone can reach Provisional but not Established (section 3.1).

### 4.3 Remediating party

Every finding names who can fix it: **own system**, **peer or supplier**, or **third-party network** (equipment between the parties that neither controls).

### 4.4 Coverage statement

Every pqtrace result MUST include a coverage statement listing:

- the exact system revision(s) examined;
- what was inside the boundary and what was excluded, with reasons;
- which asset sources were examined (stage 2) and which were not;
- which impact classes were checked;
- counts of findings by status, and the number of incidental findings (stage 6);
- **whether any observed source was examined.** A result that rests on static sources only says so in its first line;
- **an estimate of inventory completeness**, with its basis (for example, cross-checking static results against observed traffic);
- **for each tool used: its version, its known blind spots** (for example algorithms chosen at run time, reflection, wrapper libraries), **and its measured miss rate from planted controls** (section 4.7), or a statement that none was measured;
- **an account that adds up:** the number of items in scope (files, endpoints, certificates) MUST equal the number examined, plus the number skipped with a reason, plus the number not examined. For files, "examined" is split into read in full, read in part, and searched only. A coverage statement whose numbers do not add up is invalid;
- the versions of this specification and of any algorithm profiles.

### 4.5 Sensitivity

pqtrace artefacts describe where a system's cryptography is weak. They MUST be protected as sensitive information.

### 4.6 Evidence record

A fact may be labelled E1 only if it comes with an evidence record that lets someone else re-derive it. The record contains:

- each input, identified by revision and content hash;
- the tool or test, its version, and the rule set and configuration used, each identified by hash;
- the result;
- the exact procedure to repeat it.

Repeating the procedure on the recorded inputs MUST give the recorded result. If it does not, the fact drops to E3. A record SHOULD carry a hash over its own content so that later alteration is detectable.

### 4.7 Planted controls

A tool's miss rate on a given system is measured, not assumed:

1. Before the scan, place a known number of marked test cases in a copy of the system under examination: uses of cryptography of the kinds the tool is expected to find, written in the system's own languages and style.
2. Run the tool exactly as it will be run for real.
3. Record how many planted cases it found. The proportion missed is the measured miss rate for this tool on this system.
4. Remove the planted cases. They MUST NOT reach production or appear in the inventory.

The result goes in the coverage statement. A miss rate measured on one system does not transfer to another.

Three further rules:

- **Who plants.** The cases SHOULD be written by someone other than the person who wrote or configured the search, normally the Reviewer. A miss rate measured on cases the searcher wrote is recorded as **self-graded**.
- **When required.** Planted controls MUST be used wherever a conclusion of absence rests on a search or a tool. They are not required for files that were read in full.
- **High miss rate.** Where the measured miss rate is above the threshold set in stage 1 (one in ten if none was set), the assessor MUST name a compensating check (for example reading the dependency manifest, or reading every file) and carry it out before stage 2 is signed.

### 4.8 Criteria are fixed before the change

The rules, thresholds, exception lists and gates by which a change is judged are taken from the state **before** that change. A change cannot alter the criteria it is judged by. Changes to the criteria themselves are made separately, by a person, and reviewed as changes in their own right. This applies with particular force to changes prepared by an AI agent.

---

## 5. Impact classes

When algorithm A is replaced by B, each use of A MUST be checked against every class below. A class may be marked "not applicable" with a reason.

| ID | Class | Question to answer |
|---|---|---|
| **I1** | Capacity | Does every buffer, field, column, cache entry, queue message and file format that holds the object have room for the new size? |
| **I2** | Length representation | Can every length prefix, counter and index represent the new size? |
| **I3** | Encoding | After hex, Base64, DER, JSON or container encoding, does the encoded form still fit, and is the unit (bytes or characters) correct? |
| **I4** | Transport limits | Does the object stay within message, header, cookie, URL, frame and packet limits, including those of intermediaries not under our control? |
| **I5** | Interface shape | Does B offer the same operations as A? A key-encapsulation mechanism is not a call-for-call replacement for Diffie-Hellman; some signature schemes need state or a context value; enrolment procedures may change. |
| **I6** | State and lifecycle | Does B need state kept between operations, limits on the number of uses, or different key generation, storage, rotation or backup? |
| **I7** | Performance and resources | Are CPU time, memory, stack, bandwidth, storage growth and energy acceptable, measured on the real target, for the whole transaction and at high percentiles, not only on average? |
| **I8** | Negotiation and downgrade | Can peers agree on B? Can an attacker force them back to A? Is the choice of algorithm itself authenticated? |
| **I9** | Interoperability | Will every peer, client version, library, hardware module and intermediary that must handle the object do so? |
| **I10** | Hybrid composition | Is the combination specified exactly? Is it a registered combination? Are encodings fixed-length? Is an existing key being reused as a component (it must not be)? Can the two parts be separated by an attacker? |
| **I11** | Implementation assurance | Is the implementation of B validated under the scheme policy requires, tested against known answers, and reviewed for side channels? |
| **I12** | Stored data and long-lived artefacts | What already-encrypted data, issued certificates, signed firmware or archived signatures depend on A? Must they stay readable or verifiable after A is refused for new use? |
| **I13** | Framing and protocol dynamics | Does any code assume the object arrives in one packet, read, record or message? Does the larger object cross a budget, ratio or timer (for example an amplification limit or an initial congestion window), add round trips, or push traffic onto a rarely used fallback path? Does the count of objects per transaction multiply the effect? Is the object variable-length where the old one was fixed? |
| **I14** | Prerequisites | Does B require a newer protocol version, library, hardware or operating system than is deployed? |

I1–I4 are structural and are expected to be largely checkable from code and schemas. That expectation is untested: no study of fixed-size assumptions in application source code was found. I5–I14 need design review, measurement or testing.

The measured failures in published deployments are mostly of class I13 and I4 through intermediaries, and they appear abruptly at thresholds, not as gradual slowdowns.

---

## 6. Stages

Ten stages. Each has a purpose, required activities, a required artefact, exit criteria and a sign-off.

```
1 Scope → 2 Inventory → 3 Trace → ┌ 4 Prioritise ⇄ 5 Decide ⇄ 6 Analyse impact ┐
                                   └────────────── loop until stable ───────────┘
      → 7 Plan → 8 Execute ⇄ 9 Validate (once per rollout step) → 10 Sustain
           ↑__________________________________________________________|
```

**Gating is per use (P10).** Stage 1 is completed once for the system. From stage 2 onward, each cryptographic use carries its own stage status. A use may enter stage 7 when stages 2–6 are complete *for that use*. The inventory as a whole stays open and keeps growing.

**Order of work.** Stage 2 gives each use a provisional priority class from what the inventory already shows. Uses are taken through stages 3–6 in that order, top tier first, so tracing effort is not spent on low-priority uses while urgent ones wait. Stage 4 then confirms or changes the class.

**No-regret work may start early**, because it is useful whatever the later findings are: rollout step R0 (prepare) once stage 1 is signed, and R1 and R2 for a use once that use has passed stage 6. Section 7 defines them. Early work is not exempt from stages 7–9: each early step still needs a plan entry with a rollback trigger, and its stage 9 checks. The plan may be issued in parts for this purpose.

### Stage 1 — Scope

**Purpose.** Fix what is being assessed, why, and under what assumptions.

**Activities.** The assessor MUST record:

- system name, repositories and exact revisions;
- the boundary: components inside, components outside, and every external party the system exchanges cryptographic objects with;
- the programme inputs in section 1.3;
- the **threat assumption**, which MUST NOT be limited to quantum computers alone: record what advances (quantum or classical) the organisation plans against;
- the **planning horizon Z**, recorded as four things: a year, the probability assumed for that year, the source and edition it was taken from, and who chose it.

pqtrace recommends no default Z. Published estimates are probabilities per horizon, not a date, and they move. **A mandated deadline is recorded separately, as D.** It sets a latest completion date for the uses it covers. It never relaxes Z: stage 4 tests each use against both.

**Artefact.** Scope record.

**Exit criteria.** Every external party is named. Every exclusion has a reason. Z is recorded, or the reduced path of section 9 is declared. Every applicable deadline D is recorded with its source. Missing programme inputs are listed.

**Sign-off.** System owner.

### Stage 2 — Inventory

**Purpose.** Find every use of cryptography inside the boundary, and what each one protects.

**Activities.** The assessor MUST examine each asset source below, or record it as not examined.

| Source | What to look for |
|---|---|
| Dependencies | Libraries and services that perform cryptography on the system's behalf. **Start here** where the language has a package manifest and lock file: every library use of cryptography must pass through a listed package |
| Source code | Calls into cryptographic libraries, hand-written cryptography, hard-coded sizes and algorithm names |
| **Documentation and deployment guides** | Shipped in or with the system: stated algorithms, recommended proxy and server settings, features described as enabled or disabled. These are often where the deployed configuration comes from |
| Build and delivery pipeline | Signing of builds, packages, containers and updates |
| Configuration | Protocol versions, cipher suites, key types and sizes |
| Certificates and keys | Algorithms, sizes, expiry, issuers, storage location, roots of trust |
| Protocols and formats | Wire formats, tokens, file formats that carry cryptographic objects |
| **Observed network traffic and active probing** | What is actually negotiated on the wire; what peers support but never use |
| **Run-time and audit logs** | Algorithms actually exercised in production |
| Hardware and managed services | Security modules, secure elements, cloud key services and their supported algorithms |
| Operational technology and firmware-update paths | Devices that cannot be updated easily, and how their updates are signed |
| Binaries without source | Vendor components; record what the vendor states |
| Suppliers | Each supplier's migration roadmap and the contract or refresh date |
| Stored data | Data at rest protected by, or signed with, a public-key algorithm |

**One entry per operation and per side.** An inventory entry is one operation that can be migrated on its own. The producing side and the consuming side of the same object (signer and verifier, encryptor and decryptor, each end of a key exchange) are separate entries, because they move at different rollout steps and are often owned by different parties.

For each use, record: algorithm and parameters; role (key establishment, signature, encryption, hashing, other); whether it is **negotiated** with a peer or **non-negotiated**; the component providing it; location; **what data or decision it protects and how long that must stay protected**; a **provisional priority class** (A–D, from the table in stage 4), used only to order the work; evidence class.

Static sources and observed sources MUST be cross-checked where both exist. Disagreements are recorded as contradictory (section 4.1). Documentation is cross-checked against code in the same way.

**How much to read.** Where the files inside the boundary number no more than a threshold set in stage 1 (300 if none was set), every one MUST be read in full or listed as not read with a reason. Above the threshold, searching is permitted, and section 4.7 then applies. Either way the coverage statement counts files read in full, read in part and searched only.

**Dependencies that may not be built.** A lock file can list packages that are never compiled or loaded (optional features, other platforms). For each cryptographic package record which dependency brings it in and whether it is part of the built system: **built**, **not built**, or **unknown**. A package that is not built is recorded but is not a use.

**Split uses whose parts move separately.** One connection can contain several uses with different urgency: in TLS, key exchange (confidentiality of recorded traffic) and certificate verification (live authentication) are separate entries.

**Artefact.** Cryptographic inventory. A machine-readable form (for example a CycloneDX cryptography bill of materials) SHOULD be produced.

**Exit criteria (per use).** The entry has a role, a negotiated/non-negotiated flag, a protected-asset lifetime, a provisional class and an evidence class. **Exit criteria (system).** Every asset source is marked examined or not examined, and a completeness estimate is recorded.

**Sign-off.** Assessor.

### Stage 3 — Trace

**Purpose.** For each quantum-vulnerable use, find everywhere its objects travel and every limit they meet. Uses are traced in order of provisional class (stage 2), top tier first.

**Activities.** For each object type (public key, private key, signature, ciphertext, shared secret, certificate or chain), the assessor MUST follow it through every step that applies:

> creation → encoding → validation → transport → persistence → retrieval → verification,
> and the side paths: **logging, replication, backup, caching, queuing, and embedding in URLs, cookies or headers.**

At each step record:

- each **constraint**: operator (exactly, at most, at least), value, unit (bytes, characters, bits), and the condition under which it applies;
- any assumption that the object arrives whole in a single packet, read or record;
- how many of the object occur per transaction (for example a whole certificate chain);
- **every place where many of the object are held or sent together**: lists, directories, batches, query filters, queues and caches. Record the largest number the system allows or expects, and whether the container is bounded by count or by bytes. A single object often fits where a collection does not;
- **every place the object is embedded inside a larger value** (a composite identifier, a memo, a URL, a token), since the enclosing value then meets its own limits;
- the evidence class of each link;
- each point where the path leaves the boundary or cannot be followed, as E0, with one **stop reason** from the table below.

| Stop reason | Meaning |
|---|---|
| **Boundary** | The object passes to a component outside the scope |
| **External party** | The object passes to a peer, supplier or network not under the team's control |
| **Opaque component** | The object enters a binary, service or library whose handling cannot be inspected |
| **Run-time choice** | The path or the algorithm is selected at run time (configuration, reflection, plug-in) |
| **Unsupported form** | The language, format or schema is one the method or tool in use cannot read |
| **Generic container** | The object is carried inside an untyped blob, map or message whose contents are not declared |
| **Effort limit** | Tracing stopped because the time or analysis budget ran out |
| **Not attempted** | This path was not traced |

A fixed-length requirement and an upper bound MUST be distinguished. Units MUST be explicit.

Annex B lists classical object sizes, with their hex and Base64 lengths, that can be used to search for candidate constraints. A match found that way is a lead, graded E3 until the link to a cryptographic object is established.

**Artefact.** Flow map: a graph or table of objects, steps, constraints and evidence.

**Exit criteria (per use).** The use has a flow map, or a recorded reason why none was produced. Every link has an evidence class. Side paths are each marked followed, not applicable or unknown.

**Sign-off.** Assessor.

### Stage 4 — Prioritise

**Purpose.** Decide what must move first. Stages 4, 5 and 6 form a loop: the first pass gives an initial priority, and it is revised when stages 5 and 6 change the migration-time estimate.

**Activities.** For each quantum-vulnerable use, estimate:

- **X** — how long what it protects must stay protected. For confidentiality: how long the data must stay secret. For signatures: how long the signature must stay trustworthy, including the lifetime of devices that cannot be updated.
- **Y** — how long migrating this use will take. Y MUST include waiting time that is outside the team's control: validated implementations becoming available, suppliers and peers migrating, and trust chains being rebuilt. For certificate infrastructure and trust chains Y MUST be estimated explicitly and not assumed small.
- **Exposure and severity** — how reachable the use is to an attacker, and the damage if it is broken.

Apply two tests. T<sub>Z</sub> is the time remaining until Z. T<sub>D</sub> is the time remaining until the mandated deadline D, where one applies.

> **Risk test:** if **X + Y ≥ T<sub>Z</sub>**, the use is **urgent**.
>
> **Deadline test:** if **Y ≥ T<sub>D</sub>**, the use is **urgent**.

A use is urgent if either test says so. The deadline test ignores X, because a deadline must be met however short-lived the protected data is.

Assign a priority class:

| Class | Applies to | Why |
|---|---|---|
| **A** | Key establishment and public-key encryption protecting data with long X | Traffic and data captured today can be decrypted later. The exposure has already started. |
| **B** | Signatures that are long-lived or cannot be replaced in the field: firmware and software update signing, root certificates, archived signed records | A device or record that outlives the old algorithm cannot be fixed afterwards. |
| **C** | Signatures used for live authentication | Lower exposure today, but long lead time: certificate infrastructure and trust chains are the most complex thing to migrate. Planning starts now. |
| **D** | Symmetric ciphers and hash functions | Not broken by known quantum attacks at adequate strength. Check strengths against policy; migrate asymmetric uses first. |

**Within a class, uses are ranked by X.** Class is set by the kind of use; X sets the order inside it. Key establishment that protects only short-lived or public data is still class A but ranks last in it, and the priority register says so.

**A and B are both top tier and run in parallel.** Update-signing channels SHOULD be migrated before the rest of the product they update, so that a quantum-safe upgrade path exists first.

Produce two orderings:

- **Planning order** — longest X + Y first. These need the earliest start.
- **Execution order** — within what is ready, low-risk pilots and uses with a ready solution first, so that experience is gained before critical systems move.

**Reduced path.** Where a defensible Z cannot be set, score X and Y on ordinal scales (low, medium, high) and rank by the pair, as financial-sector guidance does. The ordinal ranking replaces the risk test only; the deadline test still applies. Record that the reduced path was used.

**Artefact.** Priority register: each use with X, Y, exposure, urgency, class, both orderings, the basis for each estimate, and its revision history.

**Exit criteria (per use).** The use has a class. X and Y have a stated basis. After stages 5 and 6, Y has been re-estimated and the entry re-signed if it changed.

**Sign-off.** System owner.

### Stage 5 — Decide disposition

**Purpose.** Decide what happens to each use. Replacement is one option among several.

**Activities.** For each use, the assessor, with the cryptography adviser, MUST record one **disposition**:

| Disposition | Meaning |
|---|---|
| **Migrate** | Replace the algorithm with a post-quantum or hybrid target. |
| **Retire** | Remove the use, or decommission the component, by a stated date. |
| **Isolate or tunnel** | Leave the use in place but wrap or segregate it inside a quantum-safe channel or boundary. |
| **Delegate** | Hand the cryptography to a platform or provider that has a committed migration plan. |
| **Redesign** | Change the design so the constrained object is no longer needed there (for example, replace a signed token in a cookie with a short reference to server-side state). |
| **Await** | The use should be migrated, but the target is set by an outside body (a protocol, a standard, a supplier) that has not yet defined one. Carry out the preparatory rollout steps now and migrate when the condition is met. |
| **Accept** | Keep the use as it is, with the risk, the reason and a review date recorded. |

For **Await**, also record: the outside body and the specific thing awaited; who watches for it; a review date; which of rollout steps R0–R2 will be carried out meanwhile; and, where the eventual target can be guessed, the candidate used for impact analysis in stage 6. Await is not a decision to tolerate the risk: when the condition is met the use returns to stage 5 for a Migrate decision.

For **Migrate**, also record:

- the target algorithm and parameter set, with the standard that defines it, chosen from the required profile (section 1.3);
- whether the target is **hybrid** or post-quantum only, and why. Hybrid is an acceptable end state for a pqtrace migration;
- for hybrid: the registered combination used and its specification; whether both parts are always required ("AND") or the peer may choose ("OR"), since "OR" permits downgrade; and the **hybrid exit policy** — the condition under which the classical part would later be removed, or a statement that none is planned;
- for a chain of objects (for example a certificate chain), the choice at each position, since they need not be the same;
- the assurance route required for the implementation (impact class I11);
- whether peers and platforms support the target, and from which version;
- a fallback target.

Targets MUST be standardised algorithms unless the system owner records an exception.

**Artefact.** Disposition register: one row per use.

**Exit criteria (per use).** The use has a disposition. Every Migrate row has a target, a fallback and, if hybrid, a cited combination and an exit policy. Every Retire and Accept row has a date. Every Await row names the awaited condition, its watcher, a review date and the preparatory steps. Every Isolate, Delegate and Redesign row names what replaces the protection and who provides it. Every Accept or Await row for a class A or B use is individually approved by the system owner.

**Sign-off.** System owner, after consulting the cryptography adviser.

### Stage 6 — Analyse impact

**Purpose.** Predict what breaks under the chosen disposition.

**Activities.** For each use with disposition Migrate, and for each Await use against its candidate target, the assessor MUST:

- take the new object sizes from the defining standard or from Annex C, not from memory or secondary sources. A size taken from an Annex C row not yet marked verified makes the finding Conditional;
- for variable-length objects, use the maximum;
- recompute the size at each step of the flow map, applying each encoding and multiplying by the object count per transaction;
- compare against each constraint and record a finding for each violation, with the arithmetic shown;
- check every remaining impact class (section 5) and record one of: a finding; **not applicable**, with a reason; or **deferred**, with a reason and the later stage that will check it (for example I7 performance and I11 implementation assurance, which cannot be settled from code);
- give each finding a status (section 4.2) and a remediating party (section 4.3).

For other dispositions, check the impact classes that still apply (for example I9 and I12 for Isolate; I12 for Retire).

Each finding MUST carry: the use; the disposition and target; the impact class; the location; the object and its encoding; **the size before and the size after**, with units; the constraint; **the margin** (limit minus new size, negative when violated); the evidence it rests on; its assumptions; its status; its remediating party.

Where the system does not state a limit, a default from Annex A MAY be used. A finding that rests on such a default is Conditional until the limit is confirmed in the deployed system.

**Challenge before sign-off.** Before the impact report goes to the Reviewer, the assessor MUST try to disprove each Established or Provisional finding and each "No impact found": look for a path that avoids the constraint, a configuration that changes the limit, or an object that was missed. The attempt and its outcome are recorded with the finding.

If no target in the required profile can satisfy a constraint that cannot be changed, record the finding **"no conforming target fits"** and return the use to stage 5 for a different disposition.

When findings change the migration-time estimate, return to stage 4.

**One finding, one thing.** A finding covers one location and one constraint, so that it can later be scored true or false. Related findings may be grouped under a heading but keep their own identifiers.

**Incidental findings.** Tracing often turns up defects that have nothing to do with migration: a crash on malformed input, a secret written to a log, a limit that is advertised but not enforced. They are listed separately in the impact report with location and evidence class, are not counted in the findings by status, and are passed to the system owner.

**Artefact.** Impact report with coverage statement.

**Exit criteria (per use).** All fourteen impact classes are checked, marked not applicable, or deferred to a named stage. Every Provisional finding lists the lines to be read. Every Conditional finding lists its assumptions. Unresolved and Contradictory findings are listed. Each Established, Provisional and "No impact found" finding has a recorded challenge.

**Sign-off.** Reviewer.

### Stage 7 — Plan

**Purpose.** Turn dispositions and findings into an ordered, reversible sequence of changes.

**Activities.** The plan MUST, for each use it covers:

- resolve or explicitly accept every Unresolved, Contradictory and Conditional finding before that use passes rollout step R3. (No-regret steps R0–R2 need not wait.);
- place its changes in the rollout sequence of section 7, choosing the negotiated or non-negotiated path, or in the path of section 7.1 for a disposition other than Migrate;
- for each step, state the change, its prerequisites, the test evidence required, the **rollback trigger** (a measurable condition) and the rollback procedure;
- define the **adoption gate** for step R5: what is measured, and the threshold that permits moving to Require;
- state the downgrade policy: until when classical-only is accepted, and what happens to peers that have not migrated by then;
- cover stored data and long-lived artefacts (I12): re-encrypt, re-sign, re-issue, keep readable under a legacy allowance, or accept with a reason;
- for each finding whose remediating party is not "own system", name the party, how they will be engaged, and what happens if they do not act;
- note any contractual or legal consequence of the change that was identified;
- state, for each accepted risk, which deadline it is being traded against.

The plan MUST also contain:

- a **rehearsal**: the sequence is exercised in a non-production environment before any use passes R3, and the result recorded;
- a **disorderly-transition section**: what would be done if the old algorithm had to be abandoned at short notice.

**Artefact.** Migration plan.

**Exit criteria (per use).** Every finding maps to a plan step or a recorded acceptance. Every step has its required test evidence, a rollback trigger and a rollback procedure. For a use going beyond R2, in addition: the adoption gate and the downgrade policy are defined; stored data and long-lived artefacts (I12) have a stated handling; every finding with an outside remediating party names that party and a fallback; every accepted risk names the deadline it is traded against; and the rehearsal has been run.

**Exit criteria (system).** The disorderly-transition section exists.

**Sign-off.** System owner and Reviewer.

### Stage 8 — Execute

**Purpose.** Make the changes, one rollout step at a time.

**Activities.** The implementer MUST:

- follow the rollout sequence in section 7, or the path in section 7.1 for a disposition other than Migrate;
- pilot on non-critical systems before critical ones;
- deploy each step to a limited population before the whole, with an operator opt-out where peers are outside the team's control;
- make each step observable: log the algorithm actually used and the object lengths, and surface truncation, rejection and fallback as errors, not silence;
- record what was deployed where and when;
- stop and roll back if a rollback trigger fires.

**Artefact.** Change log linking each deployed change to its plan step.

**Exit criteria.** The step is fully deployed, or rolled back with the reason recorded.

**Sign-off.** Implementer. Steps R6 and R8 also need the system owner's approval before they run.

### Stage 9 — Validate

**Purpose.** Prove that the step did what the plan said and nothing else broke.

**Activities.** For each completed step, the following MUST be done and recorded, or marked not applicable with a reason:

| Check | Requirement |
|---|---|
| Re-analysis | Repeat stages 2, 3 and 6 on the new revision, **with the same rules, profiles and tool versions as the baseline**. If any of those has changed, re-run the baseline first so the two results are comparable. Findings the step was meant to close are closed; no new ones appear. |
| Correctness | The implementation passes the known-answer tests for the target algorithm. |
| Boundary | Tests just below, at and above every limit, at maximum object sizes, through every step of the flow map including side paths. |
| Negative | Malformed, truncated and oversized objects are rejected safely, not truncated. |
| Interoperability | Exchange succeeds with at least one independent implementation and with every supported peer version. |
| **Real path** | Exchange succeeds across the real network path, including proxies, load balancers, firewalls and delivery networks, under constrained packet sizes and packet loss. |
| Downgrade | Attempts to force the classical algorithm are refused wherever policy says they must be. |
| **Non-upgrade** | Connections and objects that should now use the new algorithm are measured to be using it. Silent fallback to classical is detected and counted. |
| Performance | Whole-transaction measurements on the real target, at high percentiles, against the limits set in the plan. |
| Rollback | The rollback procedure has been exercised. |
| Security review | Independent review of the change, to the depth policy requires. |
| **Hidden dependencies** | Before the Retire step: a closing search for remaining uses of the old algorithm, including observed traffic. |

Each check ends as **pass**, **fail** or **undecided**. A check is undecided when what it needed could not be resolved: a key whose type is unknown, a peer that could not be reached, a path that could not be exercised. Undecided is not a pass.

For a disposition other than Migrate, the checks are the "done when" condition in section 7.1, plus Re-analysis, Rollback and Hidden dependencies.

**Artefact.** Validation record with the evidence for each check.

**Exit criteria.** Every check passes. A failed or undecided check blocks the step unless the system owner records acceptance of it, with the reason.

**Sign-off.** Reviewer.

### Stage 10 — Sustain

**Purpose.** Keep the system migrated and ready for the next change.

**Activities.** The system owner MUST ensure that:

- the inventory is refreshed on a stated schedule and on every release that touches cryptography;
- new quantum-vulnerable uses are detected before release;
- changes to standards, deadlines, algorithm guidance and Z are reviewed on a stated schedule, and trigger a return to stage 4;
- Accept and Retire dispositions are revisited on their recorded dates;
- hybrid exit policies are reviewed; removing the classical part is a new migration through stages 4–9;
- lessons learned are recorded after each rollout;
- an **agility check** is recorded, answering each question below with an evidence class:

| Agility question |
|---|
| Is the algorithm identifier stored with, and authenticated together with, every protected object? |
| Are algorithm choices and size limits set in configuration or one central place, not spread through code? |
| Are any field widths, buffers or schemas still specific to one algorithm's sizes? |
| Can an algorithm be disabled everywhere without a code release? |
| How long did this migration take from decision to Require, and what was the largest single delay? |
| Which suppliers or peers would block the next change? |

**Artefact.** Sustainment record.

**Exit criteria.** None; this stage is continuous. It is conformant while the schedule is being met.

**Sign-off.** System owner, at each scheduled review.

---

## 7. Rollout sequence

Each use with disposition Migrate moves through these steps. Stages 8 and 9 run once per step. Steps R3 and R4 differ by whether the use is negotiated.

| Step | Name | Non-negotiated objects (stored data, tokens, certificates, signed files, fixed schemas) | Negotiated protocols (for example TLS, SSH) |
|---|---|---|---|
| **R0** | **Prepare** | Meet prerequisites (I14): protocol and library versions, certificate automation, removal of hard-coded parameters. Add logging of algorithm and object length. | Same |
| **R1** | **Make room or design around** | Enlarge buffers, fields, columns, length fields and limits; add streaming and reassembly; or redesign so the large object is not carried there. | Same |
| **R2** | **Make replaceable** | Store an authenticated algorithm identifier or format version with every object. Dispatch on it; reject unknown values. Centralise algorithm policy. | Ensure algorithms can be enabled and excluded by configuration. Do not add new negotiation unless it is bound into the authenticated transcript. |
| **R3** | **Enable** | **Accept:** every reader and verifier accepts both old and new forms. | **Prove tolerance:** show by probing and test that peers and intermediaries on real paths tolerate the larger offer. |
| **R4** | **Produce** | Writers and signers produce the new form, limited population first, then all. | Offer the new algorithm with safe fallback, a percentage ramp, an operator opt-out and telemetry. Either side may go first. |
| **R5** | **Observe** | Measure adoption, failures and silent fallback until the adoption gate in the plan is met. Warn peers still using the old form. | Same |
| **R6** | **Require** | Refuse classical-only for new use. Enforcement MAY be applied per peer or per session before it is global. A legacy allowance MAY keep verify-only and decrypt-only paths for already-protected stored artefacts (I12). | Refuse classical-only. Downgrade protection enforced. |
| **R7** | **Retire** | Remove classical-only code paths, keys and certificates. Complete the handling of stored data. Run the hidden-dependency check first. | Same |
| **R8** | **Remove hybrid** *(optional)* | Only under the hybrid exit policy. Treated as a new migration through stages 4–9. | Same |

Notes:

- R0–R2 are done while the system is still classical. They are where most structural breakage is prevented and may start early.
- R6 is the first step that is hard to undo and MUST have explicit system-owner approval, given against the measured adoption gate.
- A system that has completed R7 with a hybrid target is fully migrated under pqtrace. R8 is not required.
- The R3/R4 split reflects deployment experience: in negotiated protocols the breakage came from equipment that could not handle the larger message, not from peers lacking the algorithm.

### 7.1 Other dispositions

Uses whose disposition is not Migrate follow the path below. Each step carries a rollback trigger and procedure, as for Migrate.

| Disposition | Execution steps | Done when (checked in stage 9) |
|---|---|---|
| **Retire** | Announce the date. Observe remaining use. Refuse new use. Remove code, keys and certificates. Handle stored data (I12). | Observed traffic and the hidden-dependency search show no remaining use. |
| **Isolate or tunnel** | Treat the quantum-safe channel or boundary as a use of its own with disposition Migrate, and take it through R0–R7. Route the legacy use through it. Block every path that bypasses it. | The wrapping channel has passed R6. Probing shows the legacy algorithm cannot be reached from outside the boundary. |
| **Delegate** | Obtain the provider's committed plan and dates. Move the use to the provider. Remove the local implementation. | The algorithm the provider actually uses is measured, not assumed (non-upgrade check). The provider's dates fall within T<sub>Z</sub> and T<sub>D</sub>. |
| **Redesign** | Treat as a format change: readers accept the new design (R3), writers produce it (R4), observe (R5), remove the old design (R6–R7). | Re-analysis shows the constrained object no longer appears at that location. |
| **Await** | Carry out the recorded preparatory steps from R0–R2 as for Migrate. Watch for the awaited condition. When it is met, return the use to stage 5. | The preparatory steps have passed their stage 9 checks, and each review has taken place on its date. Await is never "done": it ends by becoming another disposition. |
| **Accept** | No change. Record the risk, the reason, the approver and the review date. | The review takes place on its date under stage 10. |

### 7.2 Posture

Every use with disposition Migrate or Await carries a posture, which states in one number how far it has moved. Posture is reported per use and per side (section 6, stage 2).

| Posture | Name | Reached when |
|---|---|---|
| **0** | Classical | No rollout step complete |
| **1** | Ready | R0–R2 complete: room made, prerequisites met, replaceable |
| **2** | Enabled | R3 complete: new form accepted, or the path shown to tolerate it |
| **3** | Producing | R4 complete: new form produced or offered for all of the intended population |
| **4** | Adopted | R5 gate met: measured adoption at the planned threshold |
| **5** | Required | R6 complete: classical-only refused |
| **6** | Retired | R7 complete: classical-only paths, keys and certificates removed |

An Await use cannot go above posture 1. Postures 0–3 may be supported by capable evidence. Postures 4 and above MUST rest on observed evidence (section 4.1, rule 4).

### 7.3 Proving tolerance with a paired probe

Rollout step R3 for negotiated protocols requires showing that the real path tolerates a larger opening message. The test is paired, so that a failure can be attributed to size and not to something else:

1. From the same vantage point, to the same endpoint, send one opening message of ordinary size and one enlarged to at least the size the target algorithm will produce.
2. Repeat enough times, and from enough vantage points, to rule out chance and to cover the network paths real clients use.

| Small message | Large message | Reading |
|---|---|---|
| Answered | Answered | The path tolerates the size, from this vantage point |
| Answered | Fails at transport level, repeatedly | **Size intolerance** on the path. Record as an I4 or I13 finding; the remediating party is usually a third-party network or the peer |
| Fails | Fails | Inconclusive: the endpoint is unreachable or refuses for another reason |
| Fails | Answered | Inconclusive; investigate |

A single pass does not show tolerance for all paths; the coverage statement records which vantage points were used.

---

## 8. Conformance levels

A pqtrace result states the highest level reached and the coverage it applies to. Levels are cumulative: each requires the one before it.

| Level | Requirement | What may be claimed |
|---|---|---|
| **pqtrace-Assessed** | Stages 1–6 complete for all class A, B and C uses | "The impact of migrating the quantum-vulnerable public-key uses of this system has been analysed within the stated coverage." |
| **pqtrace-Planned** | Stage 7 complete for the same uses | "A reviewed migration plan exists." |
| **pqtrace-Migrated** | Every class A and B use has its disposition carried out and validated: Migrate uses have passed R6; Retire, Isolate, Delegate and Redesign uses meet their "done when" condition in section 7.1. Every class C use is at least Planned. | "Priority uses have been migrated and validated." |
| **pqtrace-Migrated-All** | The same, for class C uses as well | "All quantum-vulnerable public-key uses have been migrated and validated." |
| **pqtrace-Sustained** | pqtrace-Migrated or pqtrace-Migrated-All, and the stage 10 schedule is being met | "The migration is being maintained." |

Rules for claiming a level:

- **Accept and Await are not migration.** If any class A or B use has disposition Accept or Await, the level MUST be claimed as "pqtrace-Migrated with exceptions", and each such use listed with its reason, its awaited condition where there is one, and its review date.
- **Static-only results say so.** A result with no observed source can reach pqtrace-Assessed and pqtrace-Planned and no higher, and the claim MUST read "from static sources only".
- **Provisional findings are counted.** A claim of pqtrace-Assessed states how many findings are Provisional. A result in which no person has checked any finding is "pqtrace-Assessed (unreviewed)" and is a draft, not a result.
- Every Migrated claim MUST give the number of uses under each disposition and state, per migrated use, whether the target is hybrid or post-quantum only.
- A Migrated claim MUST state the status of class C uses.
- **pqtrace-Sustained lapses** when a scheduled review is missed, or an Accept or Await review date or a Retire date passes without action. The result then reverts to the Migrated level until the schedule is restored.

No level is a claim of quantum resistance.

---

## 9. Proportionality

For a small system, the full procedure is reduced as follows, and the result states that the reduced path was used:

- per-use gating (P10) means work starts on the first use as soon as it is found;
- the ordinal prioritisation of stage 4 may replace Z and the risk test; the deadline test still applies;
- System owner, Assessor and Implementer may be one person; the Reviewer remains separate;
- impact classes may be marked not applicable in bulk where a use has no stored or transmitted object under the team's control (for example a fully delegated TLS endpoint).

- planted controls are not needed where every file inside the boundary is read in full (section 4.7).

The evidence rules, the coverage statement and the rollback requirement are not reduced.

---

## 10. Relationship to existing guidance

Verification codes: **P** primary text read; **P-sum** official page read through an automated summariser, wording unchecked; **S** secondary sources only. All retrievals were made in early December 2026. "Read" means read by the research behind the comparison report, not independently re-checked.

| Source | Date and status | Type | Ver. | Corresponds to |
|---|---|---|---|---|
| NIST FIPS 203, 204, 205 | Final | Normative for algorithm definitions and sizes | — (texts not re-read) | Stages 5, 6 |
| NIST IR 8547, *Transition to Post-Quantum Cryptography Standards* | Final, 27 Oct 2026; a more aggressive timeline was announced as forthcoming on 3 Dec 2026 | Informative; timelines | P | Stages 1, 4, 5; class D |
| NIST CSWP 39upd1, *Considerations for Achieving Crypto Agility* | 19 Dec 2025, updated 29 June 2026 | Informative | P | P8, R2, stage 10 |
| NIST SP 1800-38 vols A–C, *Migration to Post-Quantum Cryptography* | Preliminary drafts, 2023; no plans to finalise | Informative | P (B, C); status P-sum | Stage 2; stages 6, 9 |
| NIST SP 800-227, *Recommendations for Key-Encapsulation Mechanisms* | Final, 2025 | Informative | — (not read) | I5, I10 |
| Executive Order 14412; OMB M-26-15 | June 2026 | Mandatory for US federal civilian agencies | P-sum; P | Stages 1, 4, 7 |
| CISA, NSA, NIST, *Quantum-Readiness: Migration to PQC* | 17 Aug 2023 | Informative | P | Stage 2 |
| NSA CNSA 2.0 and FAQ | 2022; FAQ update reported Oct 2026 | Mandatory for US national security systems | **S** | Stage 5 profile |
| ETSI TR 103 619, *Migration strategies and recommendations to Quantum Safe schemes* | July 2020 | Informative | P | Stages 2, 7, 8 |
| **ETSI TR 104 016, *A Repeatable Framework for Quantum-Safe Migrations*** | Oct 2024 | Informative; **closest analogue to pqtrace** | P (part) | Stages 1–2, 4–5, 7–8, 10 |
| UK NCSC, *Timelines for migration to post-quantum cryptography* | 20 Mar 2025 | Informative | P | Stages 1, 9; R5 gate |
| EU NIS Cooperation Group, *Coordinated Implementation Roadmap for the Transition to PQC*, Part 1 v1.1 | 11 June 2025 | Informative | P (mirror) | Stage 4; P8, R2 |
| AIVD, CWI, TNO, *The PQC Migration Handbook*, 2nd ed. | Dec 2024 | Informative | P (part) | Stages 2, 4, 5; hybrid AND/OR |
| Canadian Centre for Cyber Security, ITSM.40.001 | June 2025 | Mandatory for Government of Canada | P-sum | Stages 2, 5, 8 |
| IETF RFC 9958, *Post-Quantum Cryptography for Engineers* | Informational, June 2026 | Informative | P | §5; stages 4, 5 |
| IETF RFC 9794, 9954, 9955, 10024, 10073 (hybrid terminology, TLS hybrid key exchange, hybrid signatures, composite signatures) | 2025–2026 | Informative / standards track | P / datatracker | I8, I10 |
| Europol QSFF, FS-ISAC, CFDIR, *Prioritising PQC migration activities in financial services* | Jan 2026 | Informative | P | Stage 4 reduced path |
| GSMA PQ.03 v2.0 | Oct 2024 | Informative | P | Section 4.3 (remediating party); stages 6, 7; R8 |
| Microsoft (M. Howard), *When Bigger PQC Keys and Signatures Break Software Assumptions* | 28 Oct 2026 | Informative | P-sum | I1–I4, I7, I13; stages 3, 9; R1, R2 |
| OWASP CycloneDX 1.7 (CBOM) | Oct 2025 | Format | Schema parsed | Stage 2 artefact |
| Mosca, IACR ePrint 2015/1075; Mosca and Piani, *Quantum Threat Timeline Report 2025* (GRI) | 2015; Mar 2026 | Informative | P (abstract, summary) | Stage 4 rule; Z |
| Hohm, Heinemann, Wiesmaier, crypto-agility maturity model (CAMM) | 2022 | Informative | P | Stage 10 |
| PQCC, *PQC Migration Roadmap* | May 2025 | Informative | **S — primary not read** | Not mapped |

The research papers are listed in the repository's `README.md`, each with the part of pqtrace it bears on.

Where pqtrace departs from a source, it is deliberate: pqtrace keeps signed exit criteria where most frameworks have none, but gates per use because every detailed framework says stages overlap.

### 10.1 Practices adopted from open-source tools

The practices below were observed in open-source projects and restated here in pqtrace's own terms. No code or text was copied. Each is marked **project** under principle P9: pqtrace adopts it on its own judgement, and the tool is credited as the place the idea was seen, not cited as an authority. The repositories were read on 7 December 2026; none of the tools was run.

| Practice in pqtrace | Section | Seen in |
|---|---|---|
| Planted controls to measure a tool's miss rate | 4.7 | qrp-mcp |
| Coverage figures that must add up | 4.4 | qrp-mcp |
| Fixed list of reasons a trace stopped | Stage 3 | qrp-mcp |
| Evidence record that can be recomputed | 4.6 | pqproof |
| "Undecided" as a check result | Stage 9 | pqproof |
| Same rules judge before and after | Stage 9 | pqproof |
| Criteria fixed before the change | 4.8 | pqc-anything |
| Capable versus observed | 4.1 rule 4 | pqc-anything, KEMtrail |
| Ordered posture per use | 7.2 | pqc-anything |
| Classes of work an agent may do | 3.1 | pqc-anything |
| A failed probe is inconclusive | 4.1 rule 2 | KEMtrail |
| Ranked strength of observations | 4.1 rule 5 | KEMtrail |
| Paired small and large probe | 7.3 | KEMtrail |
| Rules marked standard, guidance or project | P9 | pq-inventory |
| One entry per operation and per side | Stage 2 | Cloudflare crypto-discovery-prompts |
| Challenge each finding before sign-off | Stage 6 | Cloudflare crypto-discovery-prompts |
| Size before, size after and margin on each finding | Stage 6 | kyberpunk |
| Table of common default limits | Annex A | kyberpunk, quantum-safe |
| Classical sizes as search leads | Annex B | pqc-migration-readiness |

---

## 11. Automation boundary

A tool's output never replaces a sign-off.

| Stage | Automatable | Needs a person |
|---|---|---|
| 1 Scope | Record revisions | Boundary, programme inputs, Z, threat assumption |
| 2 Inventory | Source code, dependencies, pipeline, configuration, certificates; traffic capture and probing | Hardware, suppliers, stored data, protected-asset lifetimes |
| 3 Trace | Flows and constraints within supported languages and schemas | Cross-system links; side paths the tool cannot see; anything marked unknown |
| 4 Prioritise | Apply the rule once X, Y and T are given | X, Y, exposure, class |
| 5 Decide | Reject mismatched substitutions; look up sizes; flag unregistered hybrids | The disposition |
| 6 Analyse impact | I1–I4 arithmetic and comparison; parts of I5, I10, I13, I14 | I6–I9, I11, I12 |
| 7 Plan | Order steps from the dependency graph | Triggers, gates, policy, coordination |
| 8 Execute | — | All |
| 9 Validate | Re-analysis; running supplied tests; non-upgrade measurement | Interoperability, real-path testing, security review |
| 10 Sustain | Detect new uses and regressions per release | Scheduled reviews; agility check |

CycloneDX can carry the stage 2 inventory. It has no field for constraints, flows or coverage, so the stage 3 and stage 6 artefacts need their own format (Open issue O-5).

---

## 12. Open issues

| ID | Issue |
|---|---|
| O-1 | **Name. Closed 7 December 2026.** The working name "QMAP" collided with an existing quantum-computing tool, and "Quantum Migration" could be read as migrating *to* quantum computing. Renamed "PQ-Trace", then "pqtrace" on 17 December 2026 to match the package name. A web search for "PQ-Trace" found no project or package with that exact name, and npm had no package called "pqtrace" on 17 December 2026; the nearest is an unrelated .NET tool called PqcTracer. No trademark search was done. |
| O-2 | **Reference verification.** Section 10 is corrected but not complete: every row marked S or P-sum, and exact clause numbers for all rows, still need checking against the primary text. The PQCC roadmap and CNSA 2.0 have not been read at all. ISO/IEC work has not been researched. |
| O-4 | **Validation of the method.** Partly addressed. Stages 1–6 were applied to one small system by two AI assessors (`pilots/nostr-rs-relay/`). Their size arithmetic agreed; their coverage and their finding statuses did not, which v0.4 addresses. Still needed: a ground-truth run to score the predictions; stages 7–10 on a real change; a person, not a model, as assessor; a second system. |
| O-5 | **Artefact templates and formats.** Templates for each artefact; a format for flow maps and impact reports. The two pilot outputs differ four-fold in length for the same content, which shows the need. To be derived from them, together with a JSON schema. |
| O-6 | **Class D.** Symmetric and hash review is stated only as a policy check; the specific strength thresholds and dates need pinning to the final NIST timeline once the revised one is published. |
| O-8 | **Unvalidated claims in this draft.** That I1–I4 are checkable from code; that per-use gating causes fewer stalls than system gating; that the R0–R8 order minimises breakage. None has measured support. |
| O-9 | **Moving timeline.** Deadlines cited in section 10 were announced as under revision in December 2026. Re-check before publication. |
| O-10 | **Annex figures.** The default limits in Annex A and the sizes in Annexes B and C are commonly cited values written from general knowledge. Each needs checking against the product documentation or the standard, with the version, before publication. |
| O-11 | **Weight.** Partly addressed. In the pilot the method's own author left three impact classes unchecked and half the challenges undone, and neither assessor wrote a per-fact evidence record. v0.4 adds "deferred" for impact classes and drops planted controls where everything is read, but also adds requirements. Whether a person can carry the whole is still untested. |
| O-12 | **The Provisional status is new and untested.** It was introduced because two assessors graded the same findings Established and Conditional. Whether it makes grading repeatable needs a further pilot. |

Closed since v0.1: O-3 (no default Z; section 6, stage 1) and O-7 (proportionality; section 9).

---

## 13. Changes from v0.1

| Area | v0.1 | v0.2 | Reason |
|---|---|---|---|
| Rollout order | Receivers always before senders | Split into non-negotiated and negotiated paths; tolerance proven before offering | TLS and SSH were migrated offer-first; breakage came from intermediaries |
| End state | Classical removed | Hybrid is a valid end state; removing it is optional step R8 | European guidance recommends hybrid now |
| Rollout steps | R1–R6 | R0–R8: added Prepare, Observe, Remove hybrid | Prerequisites; measured adoption gate; silent failure |
| "Make agile" | Add negotiation where missing | "Make replaceable": authenticated identifiers; no new negotiation unless transcript-bound | Negotiation invites downgrade |
| Priority classes | C "can be replaced closer to Z"; B below A | C has long lead time and starts now; A and B are parallel top tier | Current policy and deployment practice |
| Planning horizon | One year, quantum only | Year, probability, source; deadline recorded and tested separately; threat not quantum-only; ordinal fallback | Timelines are probabilistic and moving |
| Other dispositions | — | Section 7.1: execution path and "done when" for Retire, Isolate, Delegate, Redesign, Accept | Stage 8 had a path for Migrate only |

### 13.1 Consistency pass, 7 December 2026

| # | Problem | Fix |
|---|---|---|
| 1 | pqtrace-Migrated could be reached by marking every use Accept | Accept forces "with exceptions" and a listed reason; dispositions counted in the claim (section 8) |
| 2 | Class C was outside every conformance level | Assessed and Planned cover class C; Migrated requires C to be Planned; new level Migrated-All (section 8) |
| 3 | pqtrace-Sustained did not require Migrated and could not lapse | Levels are cumulative; lapse rule added (section 8) |
| 4 | Stage 3 traced every use before stage 4 set any priority, defeating per-use gating | Provisional class recorded in stage 2 orders stages 3–6 (section 6, stages 2, 3) |
| 5 | "Deadline overrides Z" could make a use less urgent, and X + Y ≥ T was the wrong test for a deadline | Separate risk test and deadline test; urgent if either (stages 1, 4) |
| 6 | Dispositions other than Migrate had no execution or validation path | Section 7.1; stages 7, 8, 9 refer to it |
| 7 | Roles table omitted the Reviewer's stage 7 sign-off and the Assessor's and Implementer's sign-offs | Roles table completed (section 3) |
| 8 | Stage 7 exit criteria did not cover its own MUSTs (rehearsal, downgrade policy, I12, outside parties, disorderly transition) | Exit criteria extended |
| 9 | Stage 8 sign-off omitted the owner approval that section 3 and section 7 require for R6 and R8 | Sign-off line corrected |
| 10 | Early no-regret work appeared to bypass planning and validation; rehearsal "before stage 8" contradicted early starts | Early steps need a plan entry and stage 9 checks; rehearsal is before R3 |
| 11 | Section 10 marked two summariser-read sources as P | Microsoft post and SP 1800-38 status retagged P-sum |
| 12 | Stage 1 exit criterion demanded Z even on the reduced path | Reduced path accepted as an alternative |
| 13 | Stage 5 had no exit criterion for Isolate, Delegate, Redesign | Added |
| Prioritisation | "Risk only" | Risk and difficulty reported separately but linked through Y; planning and execution orders; loop with stages 5–6 | Y depends on the solution and on findings |
| Stage 5 | Select a target for every use | Decide a disposition: migrate, retire, isolate, delegate, redesign, accept | Replacement is not always right or possible |
| Gating | Whole system, stage by stage | Per use; no-regret work may start early | Programmes stall in inventory |
| Inventory | Eight static sources | Adds traffic, probing, logs, pipeline, operational technology, suppliers; records data lifetime | Static sources miss what is actually used |
| Trace | Five steps | Adds retrieval and side paths (logs, replication, backup, cache, queue, URLs) | Failures occur in secondary destinations |
| Impact classes | Twelve | Fourteen: adds framing and protocol dynamics, prerequisites; I10 hybrid rules; I7 percentiles | Measured failures are budgets, timers and one-packet assumptions |
| Evidence | Four classes, four statuses | Adds lower-bound rule, Contradictory status, remediating party; coverage lists tool blind spots and completeness | Tool silence is not absence |
| Validation | Nine checks | Twelve: adds real path, non-upgrade, hidden dependencies | Silent fallback; intermediaries |
| Sustain | Unspecified agility check | Six concrete questions | Check must be answerable |
| Scope | Stand-alone | Programme interface; artefacts are sensitive | Fit with governance |
| References | Unverified mapping | Corrected list with verification codes; ETSI TR 104 016 added | Stale and incomplete |

### 13.2 Changes in v0.3, 7 December 2026

All additions; nothing in v0.2 was removed. Sources are credited in section 10.1.

| Area | Added |
|---|---|
| Overview | Section 0, the method on one page |
| Roles | 3.1: what an AI agent may do, by class of work |
| Evidence | Capable versus observed; ranked observations; failed probe is inconclusive (4.1). Evidence record (4.6). Planted controls (4.7). Criteria fixed before the change (4.8) |
| Coverage | Figures must add up; miss rate measured by planted controls (4.4) |
| Principle P9 | Every rule and default marked standard, guidance or project |
| Stage 2 | One entry per operation and per side |
| Stage 3 | Fixed list of stop reasons; classical sizes as search leads (Annex B) |
| Stage 6 | Size before, size after and margin on every finding; default limits (Annex A); challenge before sign-off |
| Stage 9 | Checks end pass, fail or undecided; re-analysis uses the same rules as the baseline |
| Rollout | Posture 0–6 per use (7.2); paired probe for proving tolerance (7.3) |
| Novelty statement | Section 1.1 now says which practices have precedents |

### 13.3 Changes in v0.4, 8 December 2026

From the first pilot. "V" numbers refer to `pilots/nostr-rs-relay/comparison-claude-vs-gemini.md`.

| Area | Change | Reason |
|---|---|---|
| Name | QMAP renamed PQ-Trace (since 17 December 2026: pqtrace) | Open issue O-1 |
| Evidence (4.1) | Rule 6: text is graded apart from its meaning; "located" assertions. Rule 5 ranks deployed configuration, code and lock file, sample configuration, documentation | V-1, V-7 |
| Status (4.2) | New status Provisional, between Established and Conditional; order of precedence stated | V-1: one assessor graded ten findings Established, the other none |
| Coverage (4.4) | Files counted as read in full, in part, searched only; static-only results flagged | V-2 |
| Planted controls (4.7) | Planted by someone else where possible; required only where a search stands in for reading; compensating check on a high miss rate | V-8 |
| Stage 2 | Documentation is an asset source; manifest first; read everything below a size threshold; built or not built; split TLS key exchange from certificate checking | V-2; four findings were missed for want of reading |
| Stage 3 | Prompts for collections of objects and for objects embedded in larger values | V-9 |
| Stage 4 | Rank by X within a class | V-6 |
| Stage 5 | New disposition Await | V-3, reported independently by both assessors |
| Stage 6 | Sizes from Annex C; impact classes may be deferred to a named stage; Provisional findings challenged; one finding per location and constraint; incidental findings list | V-4, V-10, pilot feedback |
| Rollout (7.1, 7.2) | Path and posture limit for Await | V-3 |
| Conformance (8) | Await counts as an exception; static-only and unreviewed results labelled | Pilot feedback |
| Annexes | A: database index limits, encodings, QR codes. B: hex and Base64 lengths. C: post-quantum sizes | V-4, V-5 |

---

## Annex A — Common default limits

Use these only when the system under examination does not state its own limit. Each is a **project** default under principle P9: a commonly cited figure, not verified here against the current version of each product. A finding that rests on one is Conditional until the limit is confirmed in the deployed system. Limits are often configurable and differ between versions.

| Where | Commonly cited default | Notes |
|---|---|---|
| HTTP cookie | About 4,096 bytes per cookie | Browsers may drop a larger cookie without an error |
| HTTP request headers, common web servers and proxies | About 8 KB per header or header block | Configurable; delivery networks and firewalls set their own |
| HTTP request headers, Node.js | About 16 KB in total | Configurable |
| URL and query string | About 2,000 to 8,000 bytes depending on server | Also limited by logs, links and QR codes |
| HTTP/2 header compression table | 4,096 bytes | Larger values are resent in full on every request |
| TCP initial flight | About 14.6 KB (ten segments) | Beyond it the handshake costs a further round trip |
| QUIC before address validation | Three times the bytes received from the client | A ratio, not a fixed size |
| DNS over UDP | 1,232 bytes | Larger answers fall back to TCP |
| Ethernet payload | 1,500 bytes; about 1,460 for a TCP segment over IPv4 | Objects above this span more than one packet |
| IPv6 minimum link size | 1,280 bytes | |
| Database page | About 8 KB in several common engines | Larger values are stored off the row |
| Message queues and caches | Product-specific item limits | Check the product. Many are bounded by item count, not bytes, so memory grows with object size |
| PostgreSQL b-tree index entry | About 2,700 bytes (a third of the default 8 KB page) | **A hard limit: the insert fails.** Applies to primary keys and unique constraints. The whole entry counts, including other columns and overhead |
| MySQL InnoDB index key | About 3,072 bytes | Depends on row format and character set; multi-byte text counts in bytes |
| QR code | About 2,950 bytes in binary mode at the lowest error correction; less at higher levels | Lower-case text cannot use the denser alphanumeric mode |

**Encodings.** Apply before comparing with any limit.

| Encoding | Size |
|---|---|
| Hexadecimal | Twice the bytes |
| Base64 | Four characters for every three bytes, rounded up: about one third larger |
| Base32 and Bech32 | Eight characters for every five bytes, plus any prefix and checksum |
| PEM | Base64 plus header, footer and line breaks |
| URL-encoding of Base64 | Larger again where `+`, `/` and `=` are escaped |

## Annex B — Classical object sizes as search leads

Fixed sizes in code or schemas that equal one of these values may be holding a classical key or signature. A match is a lead to investigate in stage 3, not a finding. Sizes are in bytes and are the usual encodings; other encodings exist.

| Bytes | Hex characters | Base64 characters | May be |
|---|---|---|---|
| 32 | 64 | 44 | X25519 or Ed25519 public key; x-only secp256k1 public key; one P-256 coordinate; a 256-bit hash or symmetric key |
| 33 | 66 | 44 | Compressed P-256 or secp256k1 point |
| 48 | 96 | 64 | One P-384 coordinate |
| 64 | 128 | 88 | Ed25519 signature; raw P-256 signature; secp256k1 Schnorr signature |
| 65 | 130 | 88 | Uncompressed P-256 point |
| 70 to 72 | 140 to 144 | 96 | DER-encoded P-256 ECDSA signature |
| 91 | 182 | 124 | P-256 public key in its standard DER wrapper |
| 96, 97 | 192, 194 | 128, 132 | Raw P-384 signature; uncompressed P-384 point |
| 256 | 512 | 344 | RSA-2048 signature or modulus |
| 294 | 588 | 392 | RSA-2048 public key in its standard DER wrapper |
| 384 | 768 | 512 | RSA-3072 signature or modulus |
| 512 | 1,024 | 684 | RSA-4096 signature or modulus |

In systems that carry keys as text (JSON, URLs, configuration), the check in code is usually on the character length, so search for the hex and Base64 figures as well. Base64 figures include padding.

Many of these numbers are also common for unrelated reasons (32, 64, 256 and 512 especially), so expect false leads. Sizes written as named constants or computed at run time will not be found by searching for the number. In the first pilot the only literal `64` check in storage code concerned a hash, not a key.

## Annex C — Post-quantum object sizes

Sizes in bytes for use in stage 6. **Status of this table: written from general knowledge of FIPS 203, 204 and 205; no row has yet been checked against the published standard** (Open issue O-10). Until a row is marked verified, a finding that uses it is Conditional.

| Algorithm | Public key | Private key | Signature or ciphertext | Verified |
|---|---|---|---|---|
| ML-KEM-512 | 800 | 1,632 | 768 (ciphertext) | No |
| ML-KEM-768 | 1,184 | 2,400 | 1,088 (ciphertext) | No |
| ML-KEM-1024 | 1,568 | 3,168 | 1,568 (ciphertext) | No |
| ML-DSA-44 | 1,312 | 2,560 | 2,420 | No |
| ML-DSA-65 | 1,952 | 4,032 | 3,309 | No |
| ML-DSA-87 | 2,592 | 4,896 | 4,627 | No |
| SLH-DSA-128s | 32 | 64 | 7,856 | No |
| SLH-DSA-128f | 32 | 64 | 17,088 | No |
| SLH-DSA-192s | 48 | 96 | 16,224 | No |
| SLH-DSA-192f | 48 | 96 | 35,664 | No |
| SLH-DSA-256s | 64 | 128 | 29,792 | No |
| SLH-DSA-256f | 64 | 128 | 49,856 | No |
| X25519MLKEM768 (TLS hybrid) | 1,216 (client key share) | — | 1,120 (server key share) | No |

Private keys may be stored as a short seed instead of in expanded form: 32 bytes for ML-DSA (RFC 9881) and 64 bytes for ML-KEM (RFC 9935). Check which the implementation uses, and where the expanded form does not fit a limit, whether the seed would.
