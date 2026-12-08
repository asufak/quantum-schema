# QMAP v0.1 — Quantum Migration Analysis Protocol

**Status:** working draft, 6 December 2026. Not a recognised standard. No endorsement by NIST, Microsoft or any other body is implied.
**Name:** "QMAP" is a working name; see Open issue O-1.

---

## 1. Purpose and scope

QMAP is a repeatable procedure for moving a software system from quantum-vulnerable public-key cryptography to post-quantum cryptography (PQC) without breaking it and without leaving unexamined gaps.

It answers four questions, in order:

1. What cryptography do we have, and where does it go?
2. What must move first, and to what?
3. What will break when it moves?
4. How do we move it safely, prove that we did, and keep it that way?

QMAP is **tool-independent**. Every stage can be carried out by hand with documents and spreadsheets. Software (including the QuantumSchema engine) may automate parts of it; section 10 states which. Tool-specific things such as rule identifiers, graph formats and report schemas are not part of QMAP.

Out of scope: designing or evaluating cryptographic primitives, certifying that a system is quantum-resistant, and organisational programme management beyond the sign-offs named here.

### 1.1 Conformance language

**MUST**, **SHOULD** and **MAY** are used as in RFC 2119. A QMAP assessment conforms only if every MUST in the stages it claims is met and its coverage statement (section 4.3) is published with the result.

---

## 2. Principles

| # | Principle | Consequence |
|---|---|---|
| P1 | **Unknown is a result.** | Anything not examined or not established is recorded as unknown. It is never counted as a pass. |
| P2 | **Every claim carries its evidence.** | A finding states what it rests on and how strong that is (section 4). |
| P3 | **Risk and compatibility are different questions.** | "This must move soon" (risk) and "this will break when moved" (compatibility) are assessed and reported separately. |
| P4 | **Size is one impact among several.** | Every substitution is checked against all impact classes in section 5, not only lengths. |
| P5 | **Make room before you move.** | Capacity and agility changes ship first, while the system is still classical. Algorithm changes ship afterwards. |
| P6 | **Receivers before senders.** | A component must accept the new form before any peer produces it. |
| P7 | **Every step can be undone until it is deliberately made final.** | Each rollout step has a rollback trigger and a rehearsed rollback. |
| P8 | **Agility is an outcome.** | The migrated system must make the next algorithm change cheaper than this one. |
| P9 | **Authority is stated precisely.** | Each requirement cites its source and says whether that source is normative, informative, or project policy. |

---

## 3. Roles

One person may hold several roles, except that the Reviewer MUST NOT review their own work.

| Role | Responsibility |
|---|---|
| **System owner** | Accountable for the system. Accepts risk and signs stages 1, 4, 5, 7 and 10. |
| **Assessor** | Carries out stages 1–6 and maintains the artefacts. |
| **Implementer** | Makes and deploys the changes in stage 8. |
| **Reviewer** | Independent check of findings, plan and validation evidence. Signs stages 6 and 9. |
| **Cryptography adviser** | Consulted on stage 5 (target selection) and stage 9 (security review). |

AI agents and analysis tools are not roles. They may perform activities, but a named person signs.

---

## 4. Evidence, status and coverage

### 4.1 Evidence classes

Every fact in an artefact is labelled with one class.

| Class | Meaning | Examples |
|---|---|---|
| **E1 Verified** | Reproducible by a third party from pinned inputs. | Deterministic tool analysis of a pinned revision; a test that passes; a measured value with method recorded. |
| **E2 Documented** | Stated in an identified source and checked by a person. | A protocol specification section; a schema definition read and cited with file and line. |
| **E3 Asserted** | Claimed by a person or an AI agent without independent check. | "This buffer holds the signature"; an AI-proposed link between two components. |
| **E0 Unknown** | Not established. | A flow that leaves the examined boundary. |

An E3 fact becomes E2 or E1 only when someone other than its originator checks it against the source, or when a reproducible analysis or test establishes it. An AI agent cannot upgrade its own assertion.

### 4.2 Finding status

A finding's status is determined by the **weakest** evidence class it depends on.

| Status | Rule |
|---|---|
| **Established** | Every dependency is E1 or E2. |
| **Conditional** | At least one dependency is E3. The finding lists each such assumption. |
| **Unresolved** | At least one dependency is E0. The finding states what is missing. |
| **No impact found** | All applicable impact classes were checked on E1/E2 evidence and none applies. Valid only within the stated coverage. |

"No impact found" is not a statement about security.

### 4.3 Coverage statement

Every QMAP result MUST include a coverage statement listing:

- the exact system revision(s) examined;
- what was in the boundary and what was excluded, with reasons;
- which asset sources were examined (section 6, stage 2);
- which impact classes were checked;
- counts of findings by status, including Unresolved;
- versions of this specification, of any algorithm profiles, and of any tools used.

---

## 5. Impact classes

When algorithm A is replaced by algorithm B, each use of A MUST be checked against every class below. A class may be marked "not applicable" with a reason.

| ID | Class | Question to answer |
|---|---|---|
| **I1** | Capacity | Does every buffer, field, column and file format that holds the object have room for the new size? |
| **I2** | Length representation | Can every length prefix, counter and index represent the new size? |
| **I3** | Encoding | After hex, Base64, DER, JSON or other encoding, does the encoded form still fit, and is the unit (bytes or characters) correct? |
| **I4** | Transport | Does the object still fit message, header, frame, packet and fragmentation limits, including those of intermediaries not under our control? |
| **I5** | Interface shape | Does B offer the same operations as A? A key-encapsulation mechanism is not a call-for-call replacement for Diffie-Hellman; some signature schemes need state or a context value. |
| **I6** | State and lifecycle | Does B need state kept between operations, limits on the number of uses, different key generation, storage, rotation or backup? |
| **I7** | Performance and resources | Are CPU time, memory, stack, bandwidth, storage growth and energy acceptable, measured on the real target? |
| **I8** | Negotiation and downgrade | Can peers agree on B, and can an attacker force them back to A? |
| **I9** | Interoperability | Will every peer, client version, library and hardware module that must handle the object do so? |
| **I10** | Composition | For hybrid schemes, is the way the classical and post-quantum parts are combined and serialised specified exactly? |
| **I11** | Implementation assurance | Is the implementation of B validated, tested against known answers, and reviewed for side channels to the level policy requires? |
| **I12** | Stored data and long-lived artefacts | What already-encrypted data, issued certificates, signed firmware or archived signatures depend on A, and what happens to them? |

I1–I4 are structural and largely checkable from code and schemas. I5–I12 need design review, measurement or testing.

---

## 6. Stages

Ten stages. Each has a purpose, required activities, a required artefact, exit criteria and a sign-off. A stage is complete only when its exit criteria are met and signed.

```
1 Scope → 2 Inventory → 3 Trace → 4 Prioritise → 5 Select targets
      → 6 Analyse impact → 7 Plan → 8 Execute → 9 Validate → 10 Sustain
                 ↑______________________________________________|
```

Stages 8 and 9 repeat for each rollout step. Stage 10 feeds back into stage 2.

### Stage 1 — Scope

**Purpose.** Fix what is being assessed and why.

**Activities.** The assessor MUST record:
- system name, repositories and exact revisions;
- the boundary: components inside, components outside, and external parties the system exchanges cryptographic objects with;
- objectives and any compliance deadlines that apply, each with its source;
- the threat assumptions, including the **planning horizon Z**: the year by which the organisation assumes a cryptographically relevant quantum computer may exist. Z is a policy choice and MUST be recorded with who chose it.

**Artefact.** Scope record.

**Exit criteria.** Every external party is named. Every exclusion has a reason. Z is recorded.

**Sign-off.** System owner.

### Stage 2 — Inventory

**Purpose.** Find every use of cryptography inside the boundary.

**Activities.** The assessor MUST examine each asset source below, or record it as not examined:

| Source | What to look for |
|---|---|
| Source code | Calls into cryptographic libraries, hand-written cryptography, hard-coded sizes |
| Dependencies | Libraries and services that perform cryptography on the system's behalf |
| Configuration | Protocol versions, cipher suites, key types and sizes |
| Certificates and keys | Algorithms, sizes, expiry, issuers, where stored |
| Protocols and formats | Wire formats, tokens, file formats that carry cryptographic objects |
| Hardware and managed services | Security modules, secure elements, cloud key services and their supported algorithms |
| Binaries without source | Vendor components; record what the vendor states |
| Stored data | Data at rest protected by, or signed with, a public-key algorithm |

For each use, record: algorithm and parameters; role (key establishment, signature, encryption, hashing, other); the library or component providing it; location; evidence class.

**Artefact.** Cryptographic inventory. A machine-readable form (for example a CycloneDX cryptography bill of materials) SHOULD be produced.

**Exit criteria.** Every asset source is marked examined or not examined. Every entry has a role and an evidence class. Quantum-vulnerable entries are flagged.

**Sign-off.** Assessor.

### Stage 3 — Trace

**Purpose.** For each quantum-vulnerable entry, find everywhere its objects travel and every limit they meet.

**Activities.** For each object type (public key, private key, signature, ciphertext, shared secret, certificate), the assessor MUST record:
- where it is created;
- each step it passes through: encoding, validation, transmission, storage, verification;
- each **constraint** it meets, with operator (exactly, at most, at least), value, unit (bytes, characters, bits) and the condition under which it applies;
- each link in the path with its evidence class;
- each point where the path leaves the boundary or cannot be followed, as E0.

A fixed-length requirement and an upper bound MUST be distinguished. Units MUST be explicit.

**Artefact.** Flow map: a graph or table of objects, steps, constraints and evidence.

**Exit criteria.** Every quantum-vulnerable inventory entry has a flow map or a recorded reason why none was produced. Every link has an evidence class.

**Sign-off.** Assessor.

### Stage 4 — Prioritise

**Purpose.** Decide what must move first. This stage is about risk only, not about difficulty.

**Activities.** For each quantum-vulnerable use, the assessor MUST estimate:
- **X** — how long what it protects must stay protected (for confidentiality: how long the data must stay secret; for signatures: how long the signature must stay trustworthy, including the lifetime of devices that cannot be updated);
- **Y** — how long migrating this use will take, including peers.

Apply the rule:

> If **now + X + Y ≥ Z**, the use is **urgent**.

Then assign a priority class:

| Class | Applies to | Why |
|---|---|---|
| **A** | Key establishment and public-key encryption protecting data with long X | Traffic and data captured today can be decrypted later. The exposure has already started. |
| **B** | Signatures that are long-lived or cannot be replaced in the field: firmware and code signing, root certificates, archived signed records | Forgery becomes possible once a quantum computer exists, and the verifier cannot be updated in time. |
| **C** | Signatures used for live authentication with short-lived keys | At risk only once a quantum computer exists; can be replaced closer to Z. |
| **D** | Symmetric ciphers and hash functions | Not broken by known quantum attacks at adequate sizes; check sizes against policy. |

Within a class, order by X + Y, then by business criticality.

**Artefact.** Priority register: each use with X, Y, urgency, class and the reasoning.

**Exit criteria.** Every quantum-vulnerable use has a class. Every X and Y has a stated basis.

**Sign-off.** System owner.

### Stage 5 — Select targets

**Purpose.** Choose what each use migrates to.

**Activities.** For each use, the assessor, with the cryptography adviser, MUST record:
- the target algorithm and parameter set, with the standard that defines it;
- whether the target is **hybrid** (classical and post-quantum combined) or post-quantum only, and why;
- for hybrid, the exact combination and serialisation specification;
- the security level required and the policy or regulation that sets it;
- whether peers and platforms support the target, and from which version;
- a fallback target if the first choice proves unworkable in stage 6.

Targets MUST be standardised algorithms unless the system owner records an exception. A target with a different interface shape from the algorithm it replaces (impact class I5) MUST be flagged here.

**Artefact.** Target profile: one row per use.

**Exit criteria.** Every class A and B use has a target. Every hybrid target cites its combination specification.

**Sign-off.** System owner, after consulting the cryptography adviser.

### Stage 6 — Analyse impact

**Purpose.** Predict what breaks when each target is substituted.

**Activities.** For each use and its target, the assessor MUST:
- take the new object sizes from the defining standard, not from memory or secondary sources;
- recompute the size at each step of the flow map, applying each encoding;
- compare against each constraint and record a finding for each violation, with the arithmetic shown;
- check each remaining impact class (section 5) and record a finding or "not applicable" with a reason;
- give each finding a status under section 4.2.

Each finding MUST carry: the use; the target; the impact class; the location; the constraint and the computed value with units; the evidence it rests on; its assumptions; its status.

**Artefact.** Impact report with coverage statement.

**Exit criteria.** Every use with a target has been checked against all twelve impact classes. Every Conditional finding lists its assumptions. Unresolved findings are counted and listed.

**Sign-off.** Reviewer.

### Stage 7 — Plan

**Purpose.** Turn findings into an ordered, reversible sequence of changes.

**Activities.** The plan MUST:
- resolve or explicitly accept every Unresolved and Conditional finding for class A and B uses before execution begins;
- order changes by dependency and by the rollout sequence in section 7;
- for each step, state the change, its prerequisites, the test evidence required, the **rollback trigger** (a measurable condition) and the rollback procedure;
- state the downgrade policy: when classical-only connections are still accepted, and the date or condition on which they stop being accepted;
- cover stored data and long-lived artefacts (I12): re-encrypt, re-sign, re-issue, or accept with a recorded reason;
- name the external parties who must change and how they will be coordinated.

**Artefact.** Migration plan.

**Exit criteria.** Every finding maps to a plan step or a recorded acceptance. Every step has a rollback trigger and procedure.

**Sign-off.** System owner and Reviewer.

### Stage 8 — Execute

**Purpose.** Make the changes, one rollout step at a time.

**Activities.** The implementer MUST follow the sequence in section 7, deploy each step to a limited population before the whole, record what was deployed where and when, and stop and roll back if a rollback trigger fires.

**Artefact.** Change log linking each deployed change to its plan step.

**Exit criteria.** The step is fully deployed, or rolled back with the reason recorded.

**Sign-off.** Implementer.

### Stage 9 — Validate

**Purpose.** Prove that the step did what the plan said and nothing else broke.

**Activities.** For each completed step, the following MUST be done and recorded:

| Check | Requirement |
|---|---|
| Re-analysis | Repeat stages 2, 3 and 6 on the new revision. Findings the step was meant to close are closed; no new ones appear. |
| Correctness | The implementation passes the known-answer tests for the target algorithm. |
| Boundary | Tests at maximum object sizes pass through every step of the flow map. |
| Negative | Malformed, truncated and oversized objects are rejected safely. |
| Interoperability | Exchange succeeds with at least one independent implementation and with every supported peer version. |
| Downgrade | Attempts to force the classical algorithm are refused wherever policy says they must be. |
| Performance | Measured on the real target against the limits set in the plan. |
| Rollback | The rollback procedure has been exercised. |
| Security review | Independent review of the change, to the depth policy requires. |

**Artefact.** Validation record with the evidence for each check.

**Exit criteria.** Every check passes, or the failure is recorded and accepted by the system owner.

**Sign-off.** Reviewer.

### Stage 10 — Sustain

**Purpose.** Keep the system migrated and ready for the next change.

**Activities.** The system owner MUST ensure that:
- the inventory is refreshed on a stated schedule and on every release that touches cryptography;
- new quantum-vulnerable uses are detected before release;
- changes to standards, algorithm guidance and the planning horizon Z are reviewed on a stated schedule, and trigger a return to stage 4;
- the classical algorithms are removed, and their keys and certificates retired, on the dates in the plan;
- an **agility check** is recorded: what it would now take to replace the current algorithm again.

**Artefact.** Sustainment record.

**Exit criteria.** None; this stage is continuous. It is conformant while the schedule is being met.

**Sign-off.** System owner, at each scheduled review.

---

## 7. Rollout sequence

Each use migrates through these steps in order. Stages 8 and 9 run once per step.

| Step | Name | What changes | Still classical? |
|---|---|---|---|
| R1 | **Make room** | Enlarge buffers, fields, columns, length fields and message limits to fit the target. | Yes |
| R2 | **Make agile** | Add algorithm identifiers, versioning and negotiation where they are missing. | Yes |
| R3 | **Accept** | Every receiver and verifier accepts both the old and the new form. | Yes, on the wire |
| R4 | **Produce** | Senders and signers begin producing the new form, for a limited population first, then all. | Both in use |
| R5 | **Require** | Receivers refuse the old form. Downgrade protection is enforced. | No |
| R6 | **Retire** | Remove classical code paths, keys and certificates. Complete the handling of stored data. | No |

R1 and R2 are safe to deploy early and are where most structural breakage is prevented. R5 is the first step that is hard to undo and MUST have explicit system-owner approval.

---

## 8. Conformance levels

A QMAP result states the highest level reached.

| Level | Stages complete | What may be claimed |
|---|---|---|
| **QMAP-Assessed** | 1–6 | "The impact of migrating this system has been analysed within the stated coverage." |
| **QMAP-Planned** | 1–7 | "A reviewed migration plan exists." |
| **QMAP-Migrated** | 1–9 for all class A and B uses, through R5 | "Priority uses have been migrated and validated." |
| **QMAP-Sustained** | 1–10 | "The migration is being maintained." |

No level is a claim of quantum resistance.

---

## 9. Relationship to existing guidance

QMAP does not replace the frameworks below. It adds explicit evidence classes, per-stage exit criteria, a full impact-class checklist and a fixed rollout sequence.

| Source | Type | Corresponds to |
|---|---|---|
| NIST FIPS 203, 204, 205 | Normative for algorithm definitions and sizes | Stages 5, 6 |
| NIST NCCoE, Migration to Post-Quantum Cryptography (SP 1800-38) | Informative | Stages 2, 9 |
| NIST IR 8547, Transition to Post-Quantum Cryptography Standards | Informative; timelines | Stages 1, 4 |
| NIST CSWP 39, Considerations for Achieving Crypto Agility | Informative | Principle P8; R2; stage 10 |
| ETSI TR 103 619, migration strategies for quantum-safe schemes | Informative | Stages 2, 7, 8 |
| Post-Quantum Cryptography Coalition migration roadmap | Informative | Overall stage structure |
| IETF, Post-Quantum Cryptography for Engineers | Informative | Section 5; stage 5 |
| Microsoft, "When Bigger PQC Keys and Signatures Break Software Assumptions" | Informative | Impact classes I1–I4 |

**This mapping is preliminary.** Titles, revision identifiers, publication status and section numbers have not yet been verified against the sources and MUST be pinned, with retrieval dates, before v0.2 (Open issue O-2).

---

## 10. Automation boundary

What a tool can do, per stage. A tool's output never replaces a sign-off.

| Stage | Automatable | Needs a person |
|---|---|---|
| 1 Scope | Record revisions | Boundary, objectives, Z |
| 2 Inventory | Source code, dependencies, configuration, certificates | Hardware, vendors, stored data |
| 3 Trace | Flows and constraints within supported languages and schemas | Cross-system links; anything the tool marks unknown |
| 4 Prioritise | Apply the rule once X, Y, Z are given | X, Y and criticality |
| 5 Select targets | Reject mismatched substitutions; look up sizes | The choice itself |
| 6 Analyse impact | I1–I4 arithmetic and comparison; partial I5, I10 | I6–I9, I11, I12 |
| 7 Plan | Order steps from the dependency graph | Rollback triggers, downgrade policy, coordination |
| 8 Execute | — | All |
| 9 Validate | Re-analysis; running supplied tests | Interoperability, security review |
| 10 Sustain | Detect new uses and regressions per release | Schedule reviews; agility check |

---

## 11. Open issues

| ID | Issue |
|---|---|
| O-1 | **Name.** "QMAP" collides with an existing quantum-computing tool (MQT QMAP, quantum circuit mapping), and "Quantum Migration" can be read as migrating *to* quantum computing. Decide before first publication. |
| O-2 | **Reference pinning.** Verify and pin every source in section 9. |
| O-3 | **Planning horizon.** Should QMAP recommend a default Z, or only require that one be recorded? |
| O-4 | **Worked example.** Add one complete example carried through all ten stages. |
| O-5 | **Templates.** Provide a template for each artefact. |
| O-6 | **Symmetric and hash review.** Class D is only sketched; decide whether it is in scope. |
| O-7 | **Proportionality.** Define a reduced path for small systems so the full ten stages are not a barrier. |
