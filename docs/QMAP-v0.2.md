# QMAP v0.2 — Quantum Migration Analysis Protocol

**Status:** working draft, 6 December 2026; consistency pass 7 December 2026 (section 13.1). Supersedes v0.1. Not a recognised standard. No endorsement by any body cited here is implied.
**Basis for this revision:** the comparison against existing methods in `reports/PQC migration methodology comparison.md`. Section 13 lists what changed and why.
**Name:** "QMAP" is a working name; see Open issue O-1.

---

## 1. Purpose and scope

QMAP is a repeatable procedure for moving a software system from quantum-vulnerable public-key cryptography to post-quantum cryptography (PQC) without breaking it and without leaving unexamined gaps.

It answers four questions:

1. What cryptography do we have, and where does it go?
2. What must move first, and what should happen to each use?
3. What will break when it moves?
4. How do we move it safely, prove that we did, and keep it that way?

### 1.1 What QMAP adds, and what it does not replace

Existing frameworks (section 10) share one skeleton: prepare, inventory, prioritise, plan, execute, monitor. They are programme-level. QMAP is engineering-level and adds what they leave out:

- tracing each cryptographic object to every limit it meets (stage 3);
- a checklist of every way a substitution can break a system (section 5, stage 6);
- graded evidence, with "unknown" as a reportable result (section 4);
- a fixed, reversible rollout sequence per change (section 7);
- exit criteria and a named sign-off for each stage.

**These elements have no external authority.** No published framework found in the comparison defines them, so they rest on this specification alone until QMAP has been applied to real systems (Open issue O-4).

QMAP does not replace an organisation's migration programme. It plugs into one (section 1.3).

### 1.2 Tool independence

Every stage can be carried out by hand. Software may automate parts; section 11 states which. Rule identifiers, graph formats and report schemas belong to tools, not to QMAP.

### 1.3 Programme interface

QMAP needs these inputs from the surrounding programme. If one is missing, record it as such in the scope record.

| Input | Used in |
|---|---|
| Mandated deadlines that apply to the system, with source | Stages 1, 4 |
| Required algorithm profile (for example a civilian or a national-security profile) | Stage 5 |
| Whether validated cryptographic modules are required, and under which scheme | Stage 5, impact class I11 |
| Who may accept risk | All sign-offs |
| Supplier and vendor roadmaps and contract dates | Stages 2, 7 |

QMAP gives the programme: a status and disposition per cryptographic use, counts of findings by status, the conformance level reached, and the adoption measurements from rollout step R5.

### 1.4 Out of scope

Designing or evaluating cryptographic primitives; certifying that a system is quantum-resistant; budgeting, staffing and organisational governance.

### 1.5 Conformance language

**MUST**, **SHOULD** and **MAY** are used as in RFC 2119. A QMAP result conforms only if every MUST in the stages it claims is met and its coverage statement (section 4.4) is published with it.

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
| P9 | **Authority is stated precisely.** | Each requirement cites its source and says whether that source is normative, informative, or project policy, and how it was verified. |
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

Three rules apply:

1. **No self-upgrade.** An E3 fact becomes E2 or E1 only when someone other than its originator checks it against the source, or a reproducible analysis or test establishes it. An AI agent cannot upgrade its own assertion.
2. **Absence is a lower bound.** A tool or probe that reports nothing has shown only that it found nothing. Tool silence is E1 evidence that the tool ran, not that nothing is there. A claim of absence needs the tool's known blind spots stated beside it (section 4.4).
3. **Contradiction is recorded.** When two sources of evidence disagree, both are kept and the fact is marked contradictory until resolved.

### 4.2 Finding status

A finding's status is set by the **weakest** evidence it depends on.

| Status | Rule |
|---|---|
| **Established** | Every dependency is E1 or E2. |
| **Conditional** | At least one dependency is E3. The finding lists each assumption. |
| **Unresolved** | At least one dependency is E0. The finding states what is missing. |
| **Contradictory** | Dependencies disagree. The finding lists both sides. |
| **No impact found** | All applicable impact classes were checked on E1/E2 evidence and none applies. Valid only within the stated coverage. |

"No impact found" is not a statement about security.

### 4.3 Remediating party

Every finding names who can fix it: **own system**, **peer or supplier**, or **third-party network** (equipment between the parties that neither controls).

### 4.4 Coverage statement

Every QMAP result MUST include a coverage statement listing:

- the exact system revision(s) examined;
- what was inside the boundary and what was excluded, with reasons;
- which asset sources were examined (stage 2) and which were not;
- which impact classes were checked;
- counts of findings by status;
- **an estimate of inventory completeness**, with its basis (for example, cross-checking static results against observed traffic);
- **for each tool used: its version, its known blind spots** (for example algorithms chosen at run time, reflection, wrapper libraries), **and its measured recall if known**;
- the versions of this specification and of any algorithm profiles.

### 4.5 Sensitivity

QMAP artefacts describe where a system's cryptography is weak. They MUST be protected as sensitive information.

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

QMAP recommends no default Z. Published estimates are probabilities per horizon, not a date, and they move. **A mandated deadline is recorded separately, as D.** It sets a latest completion date for the uses it covers. It never relaxes Z: stage 4 tests each use against both.

**Artefact.** Scope record.

**Exit criteria.** Every external party is named. Every exclusion has a reason. Z is recorded, or the reduced path of section 9 is declared. Every applicable deadline D is recorded with its source. Missing programme inputs are listed.

**Sign-off.** System owner.

### Stage 2 — Inventory

**Purpose.** Find every use of cryptography inside the boundary, and what each one protects.

**Activities.** The assessor MUST examine each asset source below, or record it as not examined.

| Source | What to look for |
|---|---|
| Source code | Calls into cryptographic libraries, hand-written cryptography, hard-coded sizes and algorithm names |
| Dependencies | Libraries and services that perform cryptography on the system's behalf |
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

For each use, record: algorithm and parameters; role (key establishment, signature, encryption, hashing, other); whether it is **negotiated** with a peer or **non-negotiated**; the component providing it; location; **what data or decision it protects and how long that must stay protected**; a **provisional priority class** (A–D, from the table in stage 4), used only to order the work; evidence class.

Static sources and observed sources MUST be cross-checked where both exist. Disagreements are recorded as contradictory (section 4.1).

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
- the evidence class of each link;
- each point where the path leaves the boundary or cannot be followed, as E0.

A fixed-length requirement and an upper bound MUST be distinguished. Units MUST be explicit.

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
| **Accept** | Keep the use as it is, with the risk, the reason and a review date recorded. |

For **Migrate**, also record:

- the target algorithm and parameter set, with the standard that defines it, chosen from the required profile (section 1.3);
- whether the target is **hybrid** or post-quantum only, and why. Hybrid is an acceptable end state for a QMAP migration;
- for hybrid: the registered combination used and its specification; whether both parts are always required ("AND") or the peer may choose ("OR"), since "OR" permits downgrade; and the **hybrid exit policy** — the condition under which the classical part would later be removed, or a statement that none is planned;
- for a chain of objects (for example a certificate chain), the choice at each position, since they need not be the same;
- the assurance route required for the implementation (impact class I11);
- whether peers and platforms support the target, and from which version;
- a fallback target.

Targets MUST be standardised algorithms unless the system owner records an exception.

**Artefact.** Disposition register: one row per use.

**Exit criteria (per use).** The use has a disposition. Every Migrate row has a target, a fallback and, if hybrid, a cited combination and an exit policy. Every Retire and Accept row has a date. Every Isolate, Delegate and Redesign row names what replaces the protection and who provides it. Every Accept row for a class A or B use is individually approved by the system owner.

**Sign-off.** System owner, after consulting the cryptography adviser.

### Stage 6 — Analyse impact

**Purpose.** Predict what breaks under the chosen disposition.

**Activities.** For each use with disposition Migrate, the assessor MUST:

- take the new object sizes from the defining standard, not from memory or secondary sources;
- for variable-length objects, use the maximum;
- recompute the size at each step of the flow map, applying each encoding and multiplying by the object count per transaction;
- compare against each constraint and record a finding for each violation, with the arithmetic shown;
- check every remaining impact class (section 5) and record a finding or "not applicable" with a reason;
- give each finding a status (section 4.2) and a remediating party (section 4.3).

For other dispositions, check the impact classes that still apply (for example I9 and I12 for Isolate; I12 for Retire).

Each finding MUST carry: the use; the disposition and target; the impact class; the location; the constraint and the computed value with units; the evidence it rests on; its assumptions; its status; its remediating party.

If no target in the required profile can satisfy a constraint that cannot be changed, record the finding **"no conforming target fits"** and return the use to stage 5 for a different disposition.

When findings change the migration-time estimate, return to stage 4.

**Artefact.** Impact report with coverage statement.

**Exit criteria (per use).** All fourteen impact classes are checked or marked not applicable. Every Conditional finding lists its assumptions. Unresolved and Contradictory findings are listed.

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
| Re-analysis | Repeat stages 2, 3 and 6 on the new revision. Findings the step was meant to close are closed; no new ones appear. |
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

For a disposition other than Migrate, the checks are the "done when" condition in section 7.1, plus Re-analysis, Rollback and Hidden dependencies.

**Artefact.** Validation record with the evidence for each check.

**Exit criteria.** Every check passes, or the failure is recorded and accepted by the system owner.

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
- A system that has completed R7 with a hybrid target is fully migrated under QMAP. R8 is not required.
- The R3/R4 split reflects deployment experience: in negotiated protocols the breakage came from equipment that could not handle the larger message, not from peers lacking the algorithm.

### 7.1 Other dispositions

Uses whose disposition is not Migrate follow the path below. Each step carries a rollback trigger and procedure, as for Migrate.

| Disposition | Execution steps | Done when (checked in stage 9) |
|---|---|---|
| **Retire** | Announce the date. Observe remaining use. Refuse new use. Remove code, keys and certificates. Handle stored data (I12). | Observed traffic and the hidden-dependency search show no remaining use. |
| **Isolate or tunnel** | Treat the quantum-safe channel or boundary as a use of its own with disposition Migrate, and take it through R0–R7. Route the legacy use through it. Block every path that bypasses it. | The wrapping channel has passed R6. Probing shows the legacy algorithm cannot be reached from outside the boundary. |
| **Delegate** | Obtain the provider's committed plan and dates. Move the use to the provider. Remove the local implementation. | The algorithm the provider actually uses is measured, not assumed (non-upgrade check). The provider's dates fall within T<sub>Z</sub> and T<sub>D</sub>. |
| **Redesign** | Treat as a format change: readers accept the new design (R3), writers produce it (R4), observe (R5), remove the old design (R6–R7). | Re-analysis shows the constrained object no longer appears at that location. |
| **Accept** | No change. Record the risk, the reason, the approver and the review date. | The review takes place on its date under stage 10. |

---

## 8. Conformance levels

A QMAP result states the highest level reached and the coverage it applies to. Levels are cumulative: each requires the one before it.

| Level | Requirement | What may be claimed |
|---|---|---|
| **QMAP-Assessed** | Stages 1–6 complete for all class A, B and C uses | "The impact of migrating the quantum-vulnerable public-key uses of this system has been analysed within the stated coverage." |
| **QMAP-Planned** | Stage 7 complete for the same uses | "A reviewed migration plan exists." |
| **QMAP-Migrated** | Every class A and B use has its disposition carried out and validated: Migrate uses have passed R6; Retire, Isolate, Delegate and Redesign uses meet their "done when" condition in section 7.1. Every class C use is at least Planned. | "Priority uses have been migrated and validated." |
| **QMAP-Migrated-All** | The same, for class C uses as well | "All quantum-vulnerable public-key uses have been migrated and validated." |
| **QMAP-Sustained** | QMAP-Migrated or QMAP-Migrated-All, and the stage 10 schedule is being met | "The migration is being maintained." |

Rules for claiming a level:

- **Accept is not migration.** If any class A or B use has disposition Accept, the level MUST be claimed as "QMAP-Migrated with exceptions", and each such use listed with its reason and review date.
- Every Migrated claim MUST give the number of uses under each disposition and state, per migrated use, whether the target is hybrid or post-quantum only.
- A Migrated claim MUST state the status of class C uses.
- **QMAP-Sustained lapses** when a scheduled review is missed, or an Accept review date or a Retire date passes without action. The result then reverts to the Migrated level until the schedule is restored.

No level is a claim of quantum resistance.

---

## 9. Proportionality

For a small system, the full procedure is reduced as follows, and the result states that the reduced path was used:

- per-use gating (P10) means work starts on the first use as soon as it is found;
- the ordinal prioritisation of stage 4 may replace Z and the risk test; the deadline test still applies;
- System owner, Assessor and Implementer may be one person; the Reviewer remains separate;
- impact classes may be marked not applicable in bulk where a use has no stored or transmitted object under the team's control (for example a fully delegated TLS endpoint).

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
| **ETSI TR 104 016, *A Repeatable Framework for Quantum-Safe Migrations*** | Oct 2024 | Informative; **closest analogue to QMAP** | P (part) | Stages 1–2, 4–5, 7–8, 10 |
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

Where QMAP departs from a source, it is deliberate: QMAP keeps signed exit criteria where most frameworks have none, but gates per use because every detailed framework says stages overlap.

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
| O-1 | **Name.** "QMAP" collides with an existing quantum-computing tool, and "Quantum Migration" can be read as migrating *to* quantum computing. Decide before first publication. |
| O-2 | **Reference verification.** Section 10 is corrected but not complete: every row marked S or P-sum, and exact clause numbers for all rows, still need checking against the primary text. The PQCC roadmap and CNSA 2.0 have not been read at all. ISO/IEC work has not been researched. |
| O-4 | **Validation of the method.** QMAP has not been applied to a real system. Carry one through all ten stages and record the design rationale. |
| O-5 | **Artefact templates and formats.** Templates for each artefact; a format for flow maps and impact reports. |
| O-6 | **Class D.** Symmetric and hash review is stated only as a policy check; the specific strength thresholds and dates need pinning to the final NIST timeline once the revised one is published. |
| O-8 | **Unvalidated claims in this draft.** That I1–I4 are checkable from code; that per-use gating causes fewer stalls than system gating; that the R0–R8 order minimises breakage. None has measured support. |
| O-9 | **Moving timeline.** Deadlines cited in section 10 were announced as under revision in December 2026. Re-check before publication. |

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
| 1 | QMAP-Migrated could be reached by marking every use Accept | Accept forces "with exceptions" and a listed reason; dispositions counted in the claim (section 8) |
| 2 | Class C was outside every conformance level | Assessed and Planned cover class C; Migrated requires C to be Planned; new level Migrated-All (section 8) |
| 3 | QMAP-Sustained did not require Migrated and could not lapse | Levels are cumulative; lapse rule added (section 8) |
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
