# Non-US government and standards-body PQC migration methodologies (state as of 6 December 2026), compared with QMAP v0.1

**Verification legend used throughout**

- **[P-full]** primary document text read in full or in the relevant sections.
- **[P-sum]** primary page retrieved, but read only through an automated page summary (wording may be paraphrased).
- **[P-snip]** only search-result snippets of the primary page were seen; the page itself could not be fetched.
- **[SEC]** secondary source only. Treat as unverified against the primary.

Sources that could NOT be fetched as primaries: ASD/ACSC pages on cyber.gov.au (repeated time-outs), ANSSI pages on cyber.gouv.fr (bot protection), the BSI "Leitlinie zur Umstellung auf PQC" PDF (HTTP 403), BSI TR-02102-1 version 2026-01 (not fetched), Japan NCO and Korea NIS documents (not attempted beyond search). ISO/IEC work was not researched (see Gaps).

---

## 1. Exact title, publisher, publication date, current status, URL

### Takeaway
The only sources that define a real *method* (ordered steps with inputs and outputs) are the two ETSI technical reports and the Dutch handbook; the UK, EU, Canadian, Australian, Singaporean, German and French documents are mainly timelines, priorities and policy positions. QMAP section 9 cites only ETSI TR 103 619 (2020) and misses its 2024 successor, ETSI TR 104 016, which is the closest published analogue to QMAP's stage structure.

### Cited Findings

**ETSI**
- "ETSI TR 103 619 V1.1.1 (2020-07), CYBER; Migration strategies and recommendations to Quantum Safe schemes". Technical Report (informative; "Normative references are not applicable"). Document history shows only "V1.1.1 July 2020 Publication"; no later version found. [P-full] — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- "ETSI TR 104 016 V1.1.1 (2024-10), CYBER; Quantum-Safe Cryptography (QSC); A Repeatable Framework for Quantum-Safe Migrations". Technical Report, reference DTR/CYBER-QSC-0024; history shows "V1.1.1 October 2024 Publication". It cites TR 103 619, the first edition of the Dutch handbook and the NCSC white paper as informative references. [P-full for clauses 1-6.4 (part), 6.6, 6.8-6.11; clauses 6.5 and 6.7 not read] — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- Related ETSI documents named inside those reports: ETSI GR QSC 004 (quantum-safe threat assessment), ETSI EG 203 310 (business continuity and algorithm selection), ETSI TR 103 617 (quantum-safe VPNs), ETSI TR 103 967 (impact on symmetric cryptography). Titles taken from the reference lists only; documents themselves not read. — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf); [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)

**UK NCSC**
- "Timelines for migration to post-quantum cryptography", NCSC guidance. Footer: "PUBLISHED 20 March 2025, REVIEWED 20 March 2025, VERSION 1.0". A PDF capture hosted under a `2026-08` path (created 3 August 2026) still shows version 1.0 and the same three milestones, so no content revision was found as of December 2026. [P-full via the August 2026 PDF capture; P-sum for the HTML page] — [NCSC timelines page](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines); [NCSC PDF capture, 2026-08](https://www.ncsc.gov.uk/sites/default/files/2026-08/Timelines-for-migration-to-post-quantum-cryptography.pdf)
- Companion white paper "Next steps in preparing for post-quantum cryptography" (November 2023, updated August 2024), referenced from the timelines page; not read directly. [P-sum] — [NCSC timelines page](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines)

**EU**
- "A Coordinated Implementation Roadmap for the Transition to Post-Quantum Cryptography, Part 1, Version: 1.1, EU PQC Workstream, 11.06.2025". First deliverable of the NIS Cooperation Group work stream on PQC, following Commission Recommendation (EU) 2024/1101 of 11.04.2024. Self-described as "a first high-level paper aimed at the Member States". [P-full; text read from a mirror copy of the official PDF] — [Roadmap PDF mirror](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf); official landing page: [EC library entry](https://digital-strategy.ec.europa.eu/en/library/coordinated-implementation-roadmap-transition-post-quantum-cryptography)
- Follow-ups per the Commission's PQC policy page (last updated 25 November 2026): a public survey ran 11 August to 29 September 2025; the NIS CG then published an FAQ and survey results; the work stream "is working on a second deliverable to supplement the EU Roadmap" (no title or date given); a Quantum Act proposal is listed as adopted in November 2026. [P-sum] — [EC PQC policy page](https://digital-strategy.ec.europa.eu/en/policies/post-quantum-cryptography)

**Netherlands**
- "The PQC Migration Handbook: Guidelines for Migrating to Post-Quantum Cryptography, Revised and Extended Second Edition", AIVD, CWI and TNO, December 2024, funded by AIVD. The management summary says it extends "the handbook published in March 2023". Disclaimer: "no rights can be derived from this publication". [P-full for chapters 2-4.2 and extracts of 4.4, 5.3, 5.4, 6.4] — [Handbook 2nd edition PDF](https://ir.cwi.nl/pub/34604/34604D.pdf); announcement: [AIVD news, 3 Dec 2024](https://english.aivd.nl/latest/news/2024/12/03/aivd-cwi-and-tno-publish-renewed-handbook-for-quantum-safe-cryptography)

**Canada**
- "Roadmap for the migration to post-quantum cryptography for the Government of Canada (ITSM.40.001)", Canadian Centre for Cyber Security, effective 23 June 2025, first release. Scope: non-classified systems (UNCLASSIFIED, PROTECTED A, PROTECTED B). [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- Companion Treasury Board Security Policy Implementation Notice "Migrating the Government of Canada to Post-Quantum Cryptography", reported effective 9 October 2025. [P-snip] — [TBS SPIN](https://www.canada.ca/en/government/system/digital-government/policies-standards/spin/migrating-government-canada-post-quantum-cryptography.html)

**Germany (BSI)**
- BSI TR-02102-1 "Cryptographic Mechanisms: Recommendations and Key Lengths", listed on the BSI quantum topic page as Version 2026-01 and as the place where current quantum-safe key agreement and signature recommendations live. Content of the 2026-01 edition not read. [P-sum] — [BSI quantum technologies page](https://www.bsi.bund.de/EN/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Quantentechnologien-und-Post-Quanten-Kryptografie/quantentechnologien-und-post-quanten-kryptografie.html)
- "Leitlinie zur Umstellung auf PQC", joint guideline of BMDS, BMI and BSI, announced by a BSI press release dated 12 October 2026 (per the press-release URL). The EC policy page lists it as the German national roadmap. [SEC for content; existence corroborated by P-sum of the EC page] — [Quantum Computing Report, 15 Oct 2026](https://quantumcomputingreport.com/germany-issues-joint-federal-pqc-migration-guidelines-to-align-with-eu-post-quantum-roadmap/); [EC PQC policy page](https://digital-strategy.ec.europa.eu/en/policies/post-quantum-cryptography)
- Older BSI documents listed on the topic page: "Migration to Post Quantum Cryptography" (April 2020), "Quantum-safe cryptography – fundamentals, current developments and recommendations" (December 2021), and the joint statement "Securing Tomorrow, Today: Transitioning to Post-Quantum Cryptography" (November 2024). [P-sum] — [BSI quantum technologies page](https://www.bsi.bund.de/EN/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Quantentechnologien-und-Post-Quanten-Kryptografie/quantentechnologien-und-post-quanten-kryptografie.html)

**France (ANSSI)**
- "ANSSI views on the Post-Quantum Cryptography transition" (2022) and "(2023 follow up)" are the position papers the EU roadmap cites; ANSSI also maintains a PQC FAQ. [Titles P-full from the EU roadmap reference list; ANSSI content P-snip] — [ANSSI 2023 follow-up paper](https://cyber.gouv.fr/sites/default/files/document/follow_up_position_paper_on_post_quantum_cryptography.pdf); [ANSSI PQC FAQ](https://cyber.gouv.fr/enjeux-technologiques/cryptographie-post-quantique/faq-pqc/)
- A new ANSSI opinion on advances enabled by AI and their impact on cryptography was reported as published on 4 December 2026; the ANSSI page exists at the URL below but could not be read. [SEC] — [Le Monde Informatique](https://www.lemondeinformatique.fr/cybersecurite-conformite/ia-et-cryptographie-l-anssi-maintient-le-cap-sur-2030); [ANSSI news page (blocked)](https://cyber.gouv.fr/actualites/avis-de-lanssi-sur-avancees-permises-par-lia-et-leur-impact-sur-la-cryptographie/)

**Australia (ASD/ACSC)**
- "Planning for post-quantum cryptography", ASD's ACSC; first published 6 July 2022, with a "(September 2025)" edition PDF, and a copy re-hosted under a `2026-10` path. Companion: "Post-quantum questions to ask your vendors". [P-snip] — [ASD planning page](https://www.cyber.gov.au/business-government/secure-design/planning-post-quantum-cryptography); [September 2025 PDF](https://www.cyber.gov.au/sites/default/files/2025-09/Planning%20for%20post-quantum%20cryptography%20%28September%202025%29.pdf); [vendor questions](https://www.cyber.gov.au/publication/post-quantum-questions-to-ask-your-vendors)

**Singapore (CSA)**
- "Quantum-Safe Handbook" and "Quantum Readiness Index" (QRI): public-consultation drafts October 2025; Handbook V1 dated 16 July 2026; CSA's 14 October 2026 press release refers to "the updated Quantum Readiness Index and Quantum-Safe Handbook, which incorporate feedback from the public consultation". [Press release P-full; handbook itself not read] — [CSA press release, 14 Oct 2026](https://www.csa.gov.sg/news-events/press-releases/csa-sets-out-quantum-safe-migration-timeline-for-organisations-and-launches-new-grant/); [CSA handbook and QRI page](https://www.csa.gov.sg/resources/publications/quantum-safe-handbook-and-quantum-readiness-index/)

**Japan and Korea**
- Japan: the National Cyber Office (内閣官房国家サイバー統括室) published an interim report on 20 November 2025; a detailed roadmap was to be drafted in fiscal 2026. No published roadmap was found. [SEC] — [@IT, 8 Dec 2025](https://atmarkit.itmedia.co.jp/ait/articles/2512/08/news045.html); [postquantum.com](https://postquantum.com/security-pqc/japan-nco-pqc-2035-target/)
- Korea: PQC master plan of July 2023 targeting 2035; MSIT/KISA pilot 2025-2028; in November 2026 the NIS and the National Security Research Institute were reported to have published draft cryptographic safety standards and a PQC transition guidebook for public bodies. [SEC] — [postquantum.com on KpqC](https://postquantum.com/security-pqc/south-korea-kpqc-pqc-algorithms/); [eWeek](https://www.eweek.com/news/south-korea-post-quantum-cryptography-2031-apac/); [Asia Economy, Mar 2025](https://www.asiae.co.kr/en/article/2025031409333595112)

### Inferences
- QMAP section 9 should add ETSI TR 104 016 (2024-10) alongside TR 103 619; the EU roadmap itself points to TR 104 016, not TR 103 619, for dependency analysis.
- The QMAP section 9 mapping of TR 103 619 to "Stages 2, 7, 8" is defensible: its three stages are inventory, plan, execute. It does not cover QMAP stages 3, 6 or 9 in any detail.
- No evidence was found that NCSC changed its timeline text during 2026; the August 2026 file appears to be a re-capture of version 1.0.

### Gaps
- ISO/IEC: not researched. The only ISO references encountered were incidental (ISO/IEC 27001 as the risk-management frame in the EU roadmap and Dutch handbook; ISO/IEC 11889 TPM in TR 103 619). Whether ISO/IEC JTC 1/SC 27 has a migration-method document is unknown from this research.
- EU second deliverable: title, date and content not published on the Commission page as of its 25 November 2026 update.
- German Leitlinie, BSI TR-02102-1 2026-01, ANSSI FAQ and opinion, all ASD pages, Japan and Korea documents: primaries not read.
- Search summaries gave "December 2023" for the first Dutch edition; the second edition itself says March 2023. The primary is followed here.

---

## 2. Stages or phases defined, and their order

### Takeaway
Stage counts range from 3 (ETSI TR 103 619, Dutch handbook, Canada) to 11 (ETSI TR 104 016); all put inventory before planning before execution, and the more detailed ones insist the steps overlap or iterate rather than run strictly in sequence. None has separate trace, impact-analysis or validation stages comparable to QMAP stages 3, 6 and 9.

### Cited Findings

**ETSI TR 103 619 (three stages)** [P-full] — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- Clause 4: "1) Inventory compilation. 2) Preparation of the migration plan. 3) Migration execution."
- Two named states: the non-quantum-safe initial state and the "Fully Quantum Safe Cryptographic State (FQSCS)", "wherein all cryptographic assets use QSC".
- Each stage has "business process requirements": an inventory manager and budget (5.3); a single migration manager, budget, and pre-approved "down time" (6.8); and in execution the manager "should not stop partway through a phase of the migration plan" (7.3).
- Clause 6.1: "Only when the migration plan is in place can migration be implemented."

**ETSI TR 104 016 (eleven steps, iterated)** [P-full for the summary table] — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- Table 1 steps and outputs: (1) Identify enterprise architecture → Enterprise Partition; (2) Generate asset inventories → Enterprise Asset Inventory; (3) Dependency analysis → Enterprise Dependency Digraph; (4) Vulnerability analysis → Enterprise Vulnerability Report; (5) Cross-department analysis → Cross-Analysis Report; (6) Migration requirements analysis → Migration Requirements Report; (7) Migration risk analysis → Migration Risk Report, with candidate solutions selected; (8) Initial priority analysis → Migration Priority Report; (9) Generate migration plans → Enterprise Migration Plan; (10) Execute migration plans → Migration Status Report; (11) Prepare for next iteration.
- It is a "divide and conquer-style framework": partition the enterprise into "departments", plan per department, then reconcile across departments.
- "The framework is designed to be iterated"; a "migration interval" is one iteration, and the "migration period" spans all iterations.
- Steps "can be combined or performed in an alternative order"; "it is expected that profiles of this framework be used in practice rather than the general framework itself."
- It assumes ownership, awareness, training and governance support are already in place before step 1 (clause 5.3).

**Dutch PQC Migration Handbook (three steps)** [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- "(1) Quantum-Vulnerability Diagnosis, (2) Planning and (3) Execution."
- Diagnosis comprises: determine PQC persona; inventory of cryptographic assets; inventory of data; inventory of suppliers/dependencies; quantum risk assessment; review of cryptographic policies.
- Planning comprises: when to migrate (Mosca-based scenario choice); business-process planning (migration manager, budget, downtime); PQC maturity assessment; technical planning (dependencies and order, replace/redesign/retire decision, asset isolation, hardware replacement, testing); cost estimate.
- Execution comprises: general strategies (hybrid, pre-shared keys), recommended primitives, per-protocol migration (TLS, SSH, S/MIME, PGP, IPsec, X.509), cryptographic agility.
- Not strictly sequential: "in practice an organisation should not wait to entirely complete one step before starting the next one"; start with the most critical assets while extending the diagnosis.
- Pre-step: "migrate outdated protocols to protocols that are currently recommended by the NCSC-NL first. This will test the asset management and the overall agility... Only once this is done is it recommended to begin the migration to PQC."

**UK NCSC (three dated phases)** [P-full via PDF capture] — [NCSC timelines](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines)
- By 2028: "Define your migration goals", "Carry out a full discovery exercise", "Build an initial plan for migration".
- By 2031: "Carry out your early, highest-priority PQC migration activities", "Refine your plan so that you have a thorough roadmap for completing migration".
- By 2035: "Complete migration to PQC of all your systems, services and products".

**EU Coordinated Implementation Roadmap** [P-full] — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- "First Steps" (due 31.12.2026): identify and involve stakeholders; support mature cryptographic asset management; create dependency maps; perform quantum risk analysis; include the supply chain; national awareness and communication programme; share knowledge with the NIS CG work stream; develop a timeline and implementation plan.
- "Next Steps" (due 31.12.2030): support cryptographic agility and a quantum-safe upgrade path; allocate resources; adapt certification schemes; evolve the rules; look for opportunities within the ecosystem; transversal activities (standards, research); implement pilot use cases and contribute to testing centres.
- Suggests three high-level plan steps, "prepare", "plan", and "act", but "these are not three consecutive phases of the PQC transition, but rather follow different timelines for each individual use case."
- Addressed to Member States, not to system owners.

**Canada ITSM.40.001 (three phases)** [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- Preparation (committee, executive lead, technical lead, initial plan, cost estimate, education); Identification (cryptographic discovery and inventory); Transition. Phases "will likely overlap".
- Transition is described as two-stage for many systems: first support PQC, then disable legacy cryptography.

**Australia ASD (LATICE)** [P-snip] — [ASD Annual Cyber Threat Report 2025-26, PQC section](https://www.cyber.gov.au/publication/annual-cyber-threat-report-2025-26/resilience/preparing-for-post-quantum-cryptography)
- Five phases: locate, assess, triage, implement, communicate/educate. Activities per phase not verified.

**Germany, Leitlinie (three phases)** [SEC] — [Quantum Computing Report](https://quantumcomputingreport.com/germany-issues-joint-federal-pqc-migration-guidelines-to-align-with-eu-post-quantum-roadmap/)
- Phase 1 Readiness (target end 2026): cryptographic inventories, governance bodies with named migration leads. Phase 2 High-risk migration (2030). Phase 3 Full migration (2035).

**Singapore CSA** [SEC for structure] — [CMS law update](https://cms.law/en/sgp/legal-updates/singapore-cyber-regulator-releases-quantum-safe-migration-handbook-and-quantum-readiness-index)
- The handbook is reported to organise migration into five domains of effort, with risk assessment as the starting point; the QRI is a self-assessment questionnaire. Domain names not verified.

### Inferences
- QMAP's ten stages map most closely onto TR 104 016: QMAP 1 ≈ step 1; 2 ≈ step 2; 3 has no equivalent (TR 104 016 step 3 traces dependencies between assets, not the path and size limits of each cryptographic object); 4 ≈ steps 7-8; 5 ≈ solution selection in steps 4 and 7; 6 ≈ partly step 6 (requirements); 7 ≈ step 9; 8 ≈ step 10; 9 has no equivalent; 10 ≈ step 11.
- A structural difference: TR 104 016 selects candidate solutions (step 7) *before* computing priority (step 8) because Y depends on the chosen solution. QMAP prioritises (stage 4) before selecting targets (stage 5), yet QMAP's Y ("how long migrating this use will take") cannot be estimated well without a target.
- Every detailed framework says its steps overlap and should be started for critical assets before the inventory is complete (handbook, Canada, EU). QMAP's rule that "a stage is complete only when its exit criteria are met and signed" is stricter; QMAP open issue O-7 (proportionality) is where this tension sits.
- TR 104 016's first step, partitioning the organisation, addresses a scale QMAP does not: QMAP is scoped to "a software system", these frameworks to an enterprise or a state.

### Gaps
- LATICE phase activities, the CSA handbook's five domains, and the German Leitlinie's step detail were not verified from primaries.
- TR 104 016 clauses 6.5 (cross-department analysis) and 6.7 (migration risk analysis) were not read in detail.

---

## 3. Prioritisation rule or risk model

### Takeaway
Mosca's inequality is the common core, but each source modifies it: ETSI TR 103 619 adds a trust-building term T, TR 104 016 turns it into a numeric priority level X + Y − Z, and the Dutch handbook replaces it for scoring purposes with a three-factor lookup table (weakness, impact, migration effort) that the EU roadmap then adopts and maps to its high/medium/low deadlines. The Dutch handbook is the only source with organisation-level "personas".

### Cited Findings

**ETSI TR 103 619** [P-full] — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- Annex B gives four variables: X (years the cryptography must remain unbroken), Y (years to replace the system), Z (years until current tools are broken), and "T = the number of years it will take to develop trust in Quantum Safe algorithms." Rule: "If 'X + Y + T > Z' any data protected by that public key cryptographic system is at risk and immediate action needs to be taken."
- "An organization is in the position to determine X and Y. Industry at large will be able to give guidance on T and Z."
- Annex A.1.1 puts a risk assessment first: "Quantifying the level of risk is the first step of inventory compilation", with questions on magnitude (monetary, compliance, legal, reputation), duration of confidentiality, scope (keys or certificates issued to third parties), and response plans.
- There is no scoring scheme or ranking algorithm; ordering comes from dependencies (see question 6).

**ETSI TR 104 016** [P-full for clause 6.8] — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- X is generalised: the time a cryptographically protected asset requires protection "or for which the cryptographic asset is required to be operational".
- Priority level: "For asset..., the migration priority level can be computed as X + Y − Z"; "assets with a non-negative migration priority level are at risk". "it is recommended to treat the case of equality the same as the X + Y > Z case."
- Separate X and Y per asset; "A single Z variable estimate can be used for all assets in the enterprise". X, Y and Z "should be revised during every iteration".
- Warns against false precision: "cautioned against using a level of specificity not commensurate with their confidence in the accuracy of the estimates".
- Y estimation questions (Table 9) include state of standards, certification/validation delays, resources, expertise, and supplier roadmaps.
- Risk-based order is then corrected for practicality in step 9: "Just because the risk-based analysis of Step 8 suggests that assets be migrated in a certain order does not imply that the assets can practically be migrated in that order."

**Dutch handbook** [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- Personas: urgent adopters (sub-personas: organisationally sensitive data handler, personal data handler, critical infrastructure provider, long-lived infrastructure provider), regular adopters, and cryptography experts (standard developing organisations, cryptographic infrastructure providers, providers of cryptography beyond secure communication). Determined by a flowchart (Figure 2.2); the threshold questions use "long confidentiality span" and systems "with a long life-span (more than 10 years)".
- Personas are inherited through the supply chain: "an organisation inherits all the personas of organisations that are below it in the supply-chain". Organisations are told "to be conservative in determining their PQC persona."
- Regular adopters "do not need to react to the quantum threat yet" but should modernise (for example TLS 1.2 to 1.3), favour crypto-agile solutions, and may start the diagnosis.
- Quantum risk score per system = lookup on three scores (Figure 2.7): quantum weakness (0 safe, 1 symmetric/hash "will need attention in the future", 2 not safe); impact (1-3); migration effort (1 = up to two years, 2 = up to 8 years, 3 = more than 8 years). Output 0-4: no, low, medium, high, acute risk.
- Selected table rows: weakness 2, impact 3, effort 2 or 3 → 4 (acute); weakness 2, impact 3, effort 1 → 3; weakness 2, impact 2, effort 3 → 3; weakness 2, impact 1, effort 1-2 → 1; weakness 1 never exceeds 2.
- Impact flowchart (Figure 2.6): confidentiality with realistic interception and secrecy of at least 10 years → impact 3; signatures valid for at least 10 years → impact 2; access-control authentication → impact 1 ("Only a vulnerability once a quantum computer is available"); integrity such as software updates → impact 2.
- System-level weakness is the maximum over the algorithms used, except in a true "hybrid-AND" construction, where it is the minimum.
- Timing uses Mosca explicitly: "A migration is executed in that time if X + Y < Z", extended with a milestone term M (availability of production-level or industry-certified PQC libraries): "so that the migration time X + Y + M is less than Z". Three scenarios: 1 urgent (migrate now, before certified libraries), 2a semi-urgent, 2b less urgent.
- Z guidance: from the Mosca/Piani expert survey, "a conservative estimate is that quantum computers will break public-key cryptography in 2040, while a less conservative one fears that it already happens in 2030."
- The risk assessment should be repeated periodically; prioritisation ultimately depends on "risk management process, available resources and the general risk appetite".

**EU roadmap** [P-full] — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- "For the quantum risk analysis, we use the model described in Section 2.4 of 'The PQC Migration Handbook'", compatible with ISO 27001 and BSI-Standard 200-3.
- Mapping: handbook score 1 → low; 2 → medium; 3-4 → high.
- The model "focuses on the parts that are under the control of the organisation"; "The estimated time until a cryptographically relevant quantum computer will be available is, however, factored into the dates given".
- Rough rules: confidentiality protected by public-key cryptography is medium or high; confidentiality needed for at least 10 years with significant impact is high; transition effort above 8 years is medium or high; transition effort above 8 years with high impact, "for example for securing software updates", is high.
- Threat basis: the BSI study update of 2024 indicates a CRQC "will be feasible in a maximum of 16 years (i.e. by 2040 or earlier)", possibly reduced to 10 years.

**UK NCSC** [P-sum/P-full] — [NCSC timelines](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines)
- No formula. Priority goes to services handling the most valuable or long-lived data, systems dependent on long-lived hardware, supply chains and service providers, and legacy risks. The record of data should include "expected lifetime and value to an adversary".
- Per-system strategy options: in-place migration, re-platforming, retiring the service, running until end-of-life, or tolerating the risk.

**Canada** [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- Highest priority: systems protecting information in transit over public network zones (harvest now, decrypt later). Other factors: information lifespan, support for cryptographic agility, impact of compromise. A quantum-threat risk assessment is suggested. Each inventory entry carries a priority field.

**Germany, Japan, Singapore, Korea** [SEC unless noted]
- Germany: 2030 tier covers classified IT, long-term confidential data, and critical-infrastructure control. — [Quantum Computing Report](https://quantumcomputingreport.com/germany-issues-joint-federal-pqc-migration-guidelines-to-align-with-eu-post-quantum-roadmap/)
- BSI states key agreement is the main near-term concern because of "store now, decrypt later"; signatures mainly need short-term security but long-lived signature keys also need timely change. [P-sum] — [BSI quantum technologies page](https://www.bsi.bund.de/EN/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Quantentechnologien-und-Post-Quanten-Kryptografie/quantentechnologien-und-post-quanten-kryptografie.html)
- Singapore: "a risk-based approach that prioritises CII systems". [P-full] — [CSA press release](https://www.csa.gov.sg/news-events/press-releases/csa-sets-out-quantum-safe-migration-timeline-for-organisations-and-launches-new-grant/)
- Japan: systems holding sensitive data with long protection periods should consider migrating before 2035. — [@IT](https://atmarkit.itmedia.co.jp/ait/articles/2512/08/news045.html)

### Inferences
- QMAP's rule "now + X + Y ≥ Z" matches TR 104 016 (including treating equality as at-risk) and the handbook. QMAP lacks the two extra terms used elsewhere: T (trust in the new algorithms, TR 103 619) and M (wait for production-level or certified implementations, handbook). M is a practical constraint on QMAP stage 5 ("whether peers and platforms support the target, and from which version") that is not fed back into Y.
- QMAP's A-D classes agree with the handbook's impact flowchart (confidentiality with ≥10-year secrecy highest; long-lived signatures next; live authentication lowest; symmetric last). The EU roadmap differs in one respect: it puts software/firmware update signing into the *same* "high" tier and 2030 deadline as long-lived confidentiality, whereas QMAP ranks it as class B below class A.
- The handbook and EU model let high migration effort raise priority on its own (effort 3 lifts a weakness-2, impact-2 system to "high"). QMAP says stage 4 "is about risk only, not about difficulty" while also using Y; the wording could be read as contradicting its own formula. The other frameworks are explicit that long migration time is itself a risk factor.
- QMAP requires Z to be recorded with who chose it; TR 104 016 and the handbook add that Z, X and Y should be re-estimated every iteration, and the EU roadmap removes Z from the organisation's hands by fixing dates. QMAP open issue O-3 (default Z) could cite the handbook's 2030-2040 range and the BSI-based "2040 or earlier, possibly 10 years" figure as external anchors.
- No source other than the handbook uses organisation-level personas; QMAP has no equivalent, and no notion of urgency inherited from customers downstream.

### Gaps
- ASD "triage" criteria and the CSA handbook's risk-assessment method were not verified.
- TR 104 016 clause 6.7 (impact and exploit-probability tables 5-7) was not read, so how its conventional risk analysis combines with the X + Y − Z level is not documented here.

---

## 4. Cryptographic inventory and discovery: method and asset types

### Takeaway
All sources make the inventory the first substantive step and several endorse CBOM, but none prescribes per-entry evidence classes or a coverage statement as QMAP does. They do name discovery sources QMAP's stage 2 table lacks: observed network traffic and runtime telemetry, roots of trust and key-management processes, a separate data inventory, and a supplier inventory with contract terms.

### Cited Findings

**ETSI TR 103 619** [P-full] — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- Method: use "the questions contained in clause A.1" or "the methods described in ETSI TR 103 305-1" (Critical Security Controls), or both.
- Annex A.1 has five question sets: risk assessment; data assessment (classes of data, protection duration, retention, disclosure impact, exposure); cryptographic assessment (per key: strength, algorithm, usage, effective strength under classical and quantum attack, issuance and expiry, revocability); infrastructure inventory (crypto software and protocol libraries, keys by application, admin inventory of who may manage keys and modules, certificates, crypto hardware, application-to-library/key/protocol mapping); supplier inventory (CA agreements and SLAs, code-signing re-sign capability, retained CSRs, vendor upgrade obligations).
- Third-party assets: "the dependency, including the party liable to assure migration of the asset, should be clearly indicated in the inventory."
- "the inventory should include identification of the root of trust of the asset" (RTV, RTS, RTM, RTR, policy enforcement engine) with trust chain.
- The inventory should assess "the ability of devices... to generate and store a key pair for the Quantum Safe Cryptography solution".
- Expectation of incompleteness: "it is highly probable that the inventory will be incomplete" (7.2).

**ETSI TR 104 016** [P-full for clause 6.2] — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- "Details on how an asset inventory is obtained is outside the scope of the present document"; it defers to TR 103 619, ASC X9 IR-F01-2022 and the Dutch handbook, and says SBOMs or CBOMs "can aid".
- Distinguishes "cryptographic assets" (perform operations, for example a TLS server) from "cryptographically protected assets" (have operations performed on them, for example encrypted data, an X.509 certificate).
- The inventory should mark owned versus shared assets and classification level; assets due for decommissioning may be excluded; already-migrated assets stay in; new assets trigger "a partial reanalysis of each completed Step".
- Step 3 builds a dependency digraph (direct and indirect dependencies) per department; step 5 adds cross-department and external dependencies.

**Dutch handbook** [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- Four prerequisites: inventory of cryptographic assets, of data, of suppliers, and a risk assessment. The cryptographic inventory should be "an exhaustive list of all uses of cryptography, both software and hardware", including "assets that will soon enter the organisation"; it "could take the form of a Configuration Management Database (CMDB)".
- Data inventory is by type, not exhaustive: kind (at rest, in transit, in use), location, value, classification, risk.
- Supplier inventory: products, contracts, contacts, certificate authorities, plus "internal communication tools... as well as shadow IT". "vendors will not always be explicit about their (lack of) support for PQC."
- Process: identify cryptographic policies first; then a six-part discovery strategy (objective, scope, methodology, data analysis, reporting, review cadence).
- Three discovery scenarios, taken from NIST NCCoE SP 1800-38B: software development (static/dynamic analysis in CI/CD; manual review "is prone to error"); operational systems and applications (executable assets such as libraries, firmware, hardware, and non-executable assets such as tokens, key-stores, certificates); network traffic (scanning across OSI layers; example tools nmap, testssl.sh, Wireshark, tcpdump), "combining this network analysis with agent-based detection".
- Format: CBOM (CycloneDX 1.6) recommended; a CodeQL-to-CBOM route is described.
- Stated tool limits: tools "often face challenges in mapping all dependencies"; CBOMs "do not capture procedures concerning key management"; HSMs and TEEs cannot be scanned; tools "cannot establish a connection between different cryptographic elements" such as a certificate and its key pair; "it is imperative to perform sanity checks on the output of the tools"; "the process of reporting cannot be fully automated."
- The inventory "is very sensitive as it contains vulnerabilities of an organisation" and must be secured; it "should be continuously updated"; "creating an inventory of cryptographic assets is the most important and most difficult part of the diagnosis."
- A partial, risk-first inventory is allowed: "conduct a partial risk assessment first, and focus the initial inventory only on the high-risk components".

**UK NCSC** [P-sum] — [NCSC timelines](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines)
- Discovery covers key services and applications, a record of data held (lifetime and value), and how data is protected in transit and at rest. Asset types: networking hardware (routers, switches, VPNs, gateways, base stations), servers, workstations, mobile devices, software with cryptographic or communications functions, IoT and ICS devices, end-user tokens, field sensors, cloud versus on-premises, managed-service dependencies.
- "Not a formal asset register"; record scale, version, patch level and dependencies; use both top-down and bottom-up analysis.
- NCSC planned "a pilot scheme to assure those consultancy companies that offer support to the discovery, assessment and planning activities."

**EU roadmap** [P-full] — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- "create and maintain current inventories of assets that perform cryptographic operations and of assets that have cryptographic operations performed on them", on premises and in cloud; a "no-regret" move.
- "Using a standardised format for a cryptographic inventory, like CBOM... is recommended."
- Separate step "Create dependency maps" for applications, products, platforms and operations, internal and third-party; "Essential information for prioritisation and planning can only be provided after this step." Points to ETSI TR 104 016 for guidance.

**Canada** [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- Each entry records components, vendor and version, dependent security controls, network zones, current configurations, hosting platform, dependencies, contract expiry dates, expected refresh year, point of contact, and priority.
- Asset types: network services, operating systems, applications, code development pipelines, and physical assets (server racks, desktops, laptops, mobile phones, network appliances, printers, VoIP telephony, HSMs, smart cards, hardware tokens); on-premises, contracted/cloud, or in employees' possession.
- Discovery methods: existing IT service management processes, SIEM, network monitoring, EDR, and independent scanning of networks, hosts, logs or source code. Start incomplete and iterate; engage vendors.

**Germany** [SEC] — [Quantum Computing Report](https://quantumcomputingreport.com/germany-issues-joint-federal-pqc-migration-guidelines-to-align-with-eu-post-quantum-roadmap/)
- Phase 1 reportedly requires cryptographic inventories (CBOMs) and cryptographic catalogues.

### Inferences
- QMAP's stage 2 table has eight sources but omits runtime observation: network traffic capture/scanning and host telemetry (handbook, Canada, NCCoE via the handbook). A use found only on the wire (for example a negotiated cipher suite from a load balancer) would have no QMAP source to be recorded under.
- QMAP also omits: roots of trust and trust chains per asset (TR 103 619); key-management *processes* and administrative roles (TR 103 619 "admin inventory"; handbook notes CBOM cannot hold them); contract and refresh dates per asset (Canada); supplier SLAs and retained CSRs (TR 103 619); upcoming assets not yet deployed (handbook); and CI/CD pipelines as an asset type (Canada).
- QMAP's separation of stage 2 (inventory) and stage 3 (trace) is not found elsewhere. The nearest analogues are dependency maps and digraphs (EU, TR 104 016), which link *assets*, not the path of each key, signature or ciphertext with its size limits. QMAP stage 3 is therefore additional to these frameworks, not a restatement.
- QMAP's requirement to label each entry with an evidence class, mark each source "examined or not examined", and publish a coverage statement has no counterpart. The closest statements are qualitative: the inventory will be incomplete (TR 103 619), tools need manual sanity checks (handbook), start incomplete and iterate (Canada).
- No source addresses confidentiality of the inventory except the handbook and TR 104 016; QMAP is silent on protecting its own artefacts, which list an organisation's weak points.

### Gaps
- ASD "locate" guidance and any CBOM stance could not be verified.
- NCSC's consultancy-assurance pilot: whether it launched in 2025-2026 was not checked.

---

## 5. Impact analysis of the swap itself (sizes, protocols, performance, interoperability)

### Takeaway
None of these sources contains a systematic impact-analysis procedure or checklist comparable to QMAP section 5 and stage 6; size and performance effects appear only as scattered warnings, estimation factors or anecdotes. The most concrete material is in the Dutch handbook (hardware limits, a Google stack-overflow case, certificate-chain costs) and in ETSI TR 103 619 (PKI entities that cannot handle larger keys and signatures; HSM/TPM limits).

### Cited Findings

**ETSI TR 103 619** [P-full] — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- PKI: "The planning should identify the ability of any PKI entity to handle certificates containing the larger Quantum Safe public keys and signatures. If any PKI entity cannot handle QSC primitives these entities should be marked for replacement."
- "Although Quantum Safe algorithms generally have much larger public keys than classical algorithms, experiments [i.5] have shown that many existing cryptographic libraries are able to handle large certificates."
- Ease of use "depends on whether the application allows the negotiation of cryptographic algorithms; for example, via the Signature Algorithms extension in TLS 1.3".
- Hardware (6.3): hardware-based security environments "have not been optimized" for quantum-safe algorithms; ISO/IEC 11889 TPM "supports only RSA and ECC"; fielded HSMs may be more than 10 years old. HSM agility is often only "within the same cryptographic model".
- Annex B: "Can existing hardware cope with hybrid systems...? Not always... the required combination of memory, i/o and processor, bandwidth may not be available. Hardcoded systems with no crypto-agility may not be able to cope at all."
- Assumes "like-for-like" migration (6.1 Note 1).

**ETSI TR 104 016** [P-full for clause 6.6] — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- Step 6 gathers "migration requirements" per asset through questions: why the asset is in use; reasons for limitations ("currently used hardware, protocol specifications, system dependencies, third-party dependencies"); KPIs and availability requirements; expected lifetime; policy or regulatory changes needed; bottlenecks to each candidate solution (not standardised, not certified, vendor-dependent).
- Step 3 frames interoperability loss as the central hazard: "If an asset is migrated, then interoperability can be lost between that asset and assets with which it has dependencies."
- No treatment of buffer, field, encoding or message-size limits was found in the clauses read.

**Dutch handbook** [P-full extracts] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- Migration-effort factors include "Limited hardware capabilities: ...the bandwidth, storage, speed and supported operations"; affected: "smartcards, IoT devices, OT systems and high-end systems that run many cryptographic operations such as corporate network devices."
- HSM dependency: "The HSM needs to support the PQC algorithm first before another application can use the algorithm." Unsupported hardware acceleration "can have significant impact on the performance".
- Agility section: "the hardware will for example need to be able to support larger keys or ciphertexts."
- Lessons learnt, Google ALTS: caching larger public keys "caused problems with key sizes, resulting in unexpected stack overflows on certain architectures"; moving keys to the heap "introduced latency issues not foreseen during initial benchmarks."
- Summary of lessons: "The larger size of public keys can increase computation time due to the memory allocation, or even cause memory issues on constrained environments. Extensive testing on different architectures is necessary"; post-quantum signatures "tend to have larger signatures and/or slower verification time... particularly problematic for the Web public key infrastructure, which relies on chains of certificates."
- Chapter 6 tabulates key and signature sizes per primitive; the PQChoiceAssistant tool (TNO/CWI) is "an interactive questionnaire" on "performance and security requirements" that scores ML-KEM, FrodoKEM, Classic McEliece, HQC, BIKE, ML-DSA, FN-DSA, SLH-DSA and XMSS for a use case.
- Interface/state: stateful signatures (XMSS, LMS, HSS) "can only produce a fixed number of signatures and require careful state management... if the state is lost, the scheme is insecure."
- Hybrid cost: "it can induce an overhead (in time and/or memory)".

**UK NCSC** [P-sum/P-full] — [NCSC timelines](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines)
- No discussion of sizes. It notes PQC brings compatibility-breaking changes, harder standardisation for TLS, WebPKI and ICS protocols, constrained IoT devices, and expects implementation efficiency to improve during 2026-27 with hardware acceleration.

**EU roadmap** [P-full] — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- "At this point, this document does not contain detailed technical recommendations." The only swap-impact content is the instruction to run "pilots and testing to ensure business continuity" and interoperability testing centres.

**Canada** [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- Requires "an impact assessment" within change management but does not say what it covers; nothing on key sizes, performance or interoperability testing.

**Singapore** [P-full] — [CSA press release](https://www.csa.gov.sg/news-events/press-releases/csa-sets-out-quantum-safe-migration-timeline-for-organisations-and-launches-new-grant/)
- The Quantum-Safe Kickstarter Grant (1 November 2026 to 31 October 2027) prioritises pilots on end-to-end migration of an application or system, cryptographic discovery and inventory, and migration of OT, legacy and infrastructure-heavy systems; participants must submit a report of learnings.

### Inferences
- QMAP's twelve impact classes and the per-constraint arithmetic of stage 6 are the area where QMAP goes furthest beyond every source reviewed. I1-I4 (capacity, length representation, encoding, transport) have no structured counterpart; the sources offer anecdotes (Google stack overflow) and one planning instruction (mark PKI entities that cannot handle larger objects).
- Items in the sources that map to QMAP classes: I5 (KEM/negotiation dependence, TR 103 619 6.4); I6 (stateful signatures, handbook); I7 (hardware acceleration and constrained devices, handbook; hybrid overhead); I8 (downgrade, handbook and TR 104 016); I9 (HSM-before-application, PKI entities); I11 (certified libraries, CMVP); I12 (archives and quarantine, TR 103 619 6.7).
- Items in the sources with no QMAP class: (a) memory-allocation behaviour and stack versus heap placement as a distinct failure mode (QMAP I7 lists "memory, stack" under performance, so it is partly covered); (b) the device's ability to *generate and store* the new key pair, including entropy adequacy (TR 103 619 5.2 and 6.2); (c) trust-anchor and ceremony logistics (TR 103 619 6.5); (d) policy, regulatory and contractual changes required before an asset can move (TR 104 016 Table 4).
- The Google ALTS case supports QMAP's I7 wording "measured on the real target": the latency problem was "not foreseen during initial benchmarks".

### Gaps
- Whether the CSA handbook, the German Leitlinie, ASD guidance or the EU second deliverable contain a technical impact checklist is unknown.
- TR 104 016 clauses 6.5 and 6.7 were not read; they may contain further solution-selection considerations (Table 7).

---

## 6. Hybrid position, rollout ordering, validation and testing, evidence and assurance, deadlines

### Takeaway
The sources split on hybrid: continental agencies (BSI, ANSSI, Dutch handbook, EU roadmap) recommend or require it, ETSI TR 103 619 treats it as a waypoint that is not the end state, and NCSC is reported as preferring PQ-only as the eventual goal. Rollout ordering is expressed as dependency order and "support PQC, then disable legacy", never as a fixed sequence like QMAP's R1-R6, and assurance means certification and progress reporting, not per-finding evidence.

### Cited Findings

**Hybrid**
- ETSI TR 103 619, Annex B: "Hybrid solutions are a way-point on the path to QSC and do not represent the end state (thus a system with hybrid solutions has not achieved FQSCS). Hybrid solutions have themselves to be migrated to the end state." The plan must record per asset "replacement by full QS crypto or a hybrid solution". [P-full] — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- ETSI TR 104 016 classifies approaches as pure, parallel, and backwards-compatible; composite hybrids are "parallel systems designed as single systems". Backwards-compatible solutions are "a convenient intermediary solution, but likely not an acceptable end-state" because they "can potentially permit downgrade attacks". [P-full] — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- EU roadmap: "it is recommended to use standardised and tested hybrid solutions, whenever feasible and suitable." It defines hybrid as combining "a post-quantum algorithm and a quantum-vulnerable algorithm for the same mechanism". "For high-risk use cases, quantum-vulnerable public-key mechanisms shall not be used stand-alone after the end of 2030, analogously after the end of 2035 for medium-risk use cases." [P-full] — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- Dutch handbook: "The main recommendation for almost all protocols is to utilise a hybrid approach." ML-KEM in hybrid with ECDH; ML-DSA in hybrid with ECDSA or EdDSA; SLH-DSA need not be hybrid. Recommended parameters ML-KEM-1024 and ML-DSA-87, acceptable ML-KEM-768 and ML-DSA-65; footnote: "BSI, ANSSI, NLNCSA recommend the use of NIST level 5 or 3 parameter sets." [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- Dutch handbook distinguishes "hybrid AND" (both algorithms always used) from "hybrid OR" (client may choose), warning that hybrid OR enables downgrade and store-now-decrypt-later; "internal systems use hybrid in the hybrid AND form"; for external systems "hybrid OR might be the only option". It also requires "a clear policy that states when and how to perform the shift from the hybrid approach to fully post-quantum." [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- Dutch handbook alternative: symmetric pre-shared keys instead of public-key cryptography, only when six listed conditions hold (urgent scenario, fully controlled and trusted systems, practical key distribution, stable confidential network). [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- BSI: "Post-quantum schemes should only be used in combination with classical schemes ('hybrid') if possible"; a hybrid of two or more post-quantum schemes is presented as an option for later. [P-sum] — [BSI quantum technologies page](https://www.bsi.bund.de/EN/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Quantentechnologien-und-Post-Quanten-Kryptografie/quantentechnologien-und-post-quanten-kryptografie.html)
- ANSSI: insists on hybridisation wherever post-quantum protection is needed, with hash-based signatures (SLH-DSA, XMSS, LMS) as the exception; not a general regulatory obligation except in the regulated perimeter, where hybridisation is mandatory. [P-snip] — [ANSSI PQC FAQ](https://cyber.gouv.fr/enjeux-technologiques/cryptographie-post-quantique/faq-pqc/)
- NCSC: notes browsers already use hybrid key exchange with ML-KEM and that the mechanism "is not yet standardised across the industry". [P-sum] The handbook's summary of NCSC's position: hybrids "should be used only when their application is necessary" and organisations "should eventually aim for fully post-quantum algorithms". [SEC, the handbook describing NCSC] — [NCSC timelines](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines); [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- Canada: the roadmap does not use the term "hybrid". [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- Germany's Leitlinie reportedly makes hybrid key exchange mandatory for high-risk systems in the 2030 phase. [SEC] Secondary sources disagree on whether TR-02102-1 mandates or only recommends hybrid; the BSI page wording is "if possible". — [Quantum Computing Report](https://quantumcomputingreport.com/germany-issues-joint-federal-pqc-migration-guidelines-to-align-with-eu-post-quantum-roadmap/); [postquantum.com on hybrid vs pure](https://postquantum.com/pqc-migration-timelines/hybrid-vs-pure-pqc-compliance/)
- Japan's interim report reportedly recommends cryptographic agility and hybrid schemes. [SEC] — [PQShield summary](https://pqshield.com/?p=9978)

**Rollout ordering**
- ETSI TR 103 619: "if A depends on B, then B should be migrated before A"; a hardware security environment "should be migrated... before the depending asset is migrated"; PKI needs new trust anchors, via "parallel classical and Quantum Safe certificate chains, or... hybrid certificate chains"; sub-systems should be isolated into security domains interconnected by quantum-safe VPNs; encrypted data must not "go clear" between old and new protection. [P-full] — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- ETSI TR 104 016: a sequential pure migration "from the top-down, bottom-up, or middle out" risks breaking interoperability; remedies are simultaneous migration, a parallel system built over several intervals, or backwards-compatible updates; dependency cycles (for example cross-signed certificates) are a named conflict type. [P-full] — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- Dutch handbook: "the post-quantum protocol can be made optional at first, until all the related assets have been migrated"; keep "the traditional cryptographic protection on the asset until after the asset is protected with the new quantum-safe solution", else isolate the asset. [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- EU roadmap: a "quantum-safe upgrade path" comes first: "even if a product is not fully transitioned to PQC, the software and firmware upgrade routines should use quantum-safe signatures." [P-full] — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- Canada: two stages, support PQC then disable legacy; options are upgrade, replacement, tunnelling, or isolation. [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- NCSC: for enterprise PKI, parallel PKI or a new PQC root that cross-signs the old one; plan criteria for when to end support for traditional algorithms. [P-sum] — [NCSC timelines](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines)

**Validation and testing**
- NCSC: testing must cover integration and "interoperability with other services"; "check that your systems are actually using them, and not falling back to traditional cryptography"; "a rigorous assurance process" with metrics, for example "how many of your software clients are using PQC", to decide "when you will be able to turn off support for the traditional algorithms". Plan must include "tolerable outage levels and a rollback plan". [P-full via PDF capture] — [NCSC PDF capture](https://www.ncsc.gov.uk/sites/default/files/2026-08/Timelines-for-migration-to-post-quantum-cryptography.pdf)
- ETSI TR 103 619: the plan includes "Testing including dependency testing"; execution includes "conducting exercises to simulate and test the migration, with the aim to determine the viability of the plan", which "can uncover missing inventory elements"; management checkpoints are "metrics to track progress"; exercises produce playbooks. [P-full] — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- Dutch handbook: tests "should make sure that the new algorithms are compatible with the rest of the infrastructure and indeed provide the promised security"; a backup and "a robust procedure for recovering" are required; not verifying the update everywhere "can introduce vulnerabilities because an attacker will simply attack the part where the old configuration is still in use." [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- Canada: change management with impact assessment, rollback playbook, staging environment, and post-change monitoring. [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- EU roadmap: interoperability testing through national expertise centres, EU testing infrastructure under the Digital Europe Programme, ETSI Plugtests and IETF hackathons. [P-full] — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- ETSI TR 104 016: no test stage; step 10 output is a Migration Status Report recording whether each asset reached its planned end state, deviations, and lessons learned. [P-full] — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)

**Evidence and assurance**
- Canada: annual progress reporting to TBS from April 2026; CMVP-validated modules and ITSP.40.111 compliance in procurement; milestone met only when "Quantum-vulnerable algorithms must be disabled, isolated, or tunnelled. Merely supporting PQC does not meet the milestone." [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- EU roadmap: adapt certification schemes; the ECCG "Agreed Cryptographic Mechanisms" version 2 (2025) includes PQC recommendations for EUCC; management liability under NIS2 and DORA; CRA requirements from 11.12.2027; Member States "encouraged to provide regular status updates". [P-full] — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- ANSSI: quantum threat to be imposed in qualification requirements from 2027 for the most critical products, from 2028 for other products concerned. [P-snip] — [ANSSI PQC FAQ](https://cyber.gouv.fr/enjeux-technologiques/cryptographie-post-quantique/faq-pqc/)
- Dutch handbook: using uncertified libraries in the urgent scenario "can lead to certification issues and using non-production-level code can lead to a slew of security problems"; a hybrid approach can keep existing certification. [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- Singapore: plan submission and a self-assessment index (QRI); CII owners received guidance with milestones in June 2026. [P-full for the press release] — [CSA press release](https://www.csa.gov.sg/news-events/press-releases/csa-sets-out-quantum-safe-migration-timeline-for-organisations-and-launches-new-grant/)

**Deadlines**

| Source | Plan / readiness | High priority | Everything | Status |
|---|---|---|---|---|
| UK NCSC | 2028: goals, full discovery, initial plan | 2031: highest-priority migrations | 2035 | [P-full] |
| EU roadmap | 31.12.2026: First Steps, national roadmaps, pilots started | 31.12.2030: high-risk complete; quantum-safe upgrades by default | 31.12.2035: medium-risk complete, low-risk "as much as feasible" | [P-full] |
| Canada | April 2026: initial departmental plan; annual reports thereafter | End of 2031: high-priority systems | End of 2035: remaining systems | [P-sum] |
| Germany (Leitlinie) | End 2026 | 2030 | 2035 | [SEC] |
| Germany (TR-02102-1 2026-01) | n/a | Classical-only key agreement: end 2030 for most sensitive uses, end 2031 generally | Classical signatures: planned end 2035 | [SEC] |
| France (ANSSI) | Qualification requirements 2027 / 2028 | Sensitive systems by end 2030; no purchase of non-PQC products after 2030 | not found | [P-snip / SEC] |
| Australia (ASD) | not verified | n/a | Stop using traditional asymmetric cryptography by end of 2030 | [P-snip] |
| Singapore (CSA) | Migration plan by 2027 (organisations at risk) | CII systems by 2031 | Other exposed organisations by 2035 | [P-full] |
| Japan (NCO) | Roadmap drafted in fiscal 2026 | earlier than 2035 for long-lived sensitive data | 2035 in principle | [SEC] |
| Korea | Pilot 2025-2028 | Reported moved to 2031 for critical systems (single outlet) | 2035 (2023 master plan) | [SEC] |

Sources for the table: [NCSC](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines); [EU roadmap](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf); [Canada](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001); [Germany Leitlinie, secondary](https://quantumcomputingreport.com/germany-issues-joint-federal-pqc-migration-guidelines-to-align-with-eu-post-quantum-roadmap/); [TR-02102-1, secondary](https://postquantum.com/security-pqc/germany-bsi-pqc-deadlines-2030/); [ANSSI FAQ](https://cyber.gouv.fr/enjeux-technologiques/cryptographie-post-quantique/faq-pqc/); [ASD](https://www.cyber.gov.au/business-government/secure-design/planning-post-quantum-cryptography); [CSA](https://www.csa.gov.sg/news-events/press-releases/csa-sets-out-quantum-safe-migration-timeline-for-organisations-and-launches-new-grant/); [Japan, @IT](https://atmarkit.itmedia.co.jp/ait/articles/2512/08/news045.html); [Korea, eWeek](https://www.eweek.com/news/south-korea-post-quantum-cryptography-2031-apac/)

**2025-2026 updates noted**
- 2025: NCSC timelines (20 March); EU roadmap v1.1 (11 June), survey (Aug-Sep) and FAQ; Canada ITSM.40.001 (23 June) and SPIN (October); ASD September 2025 edition; Japan NCO interim report (20 November); CSA consultation drafts (October).
- 2026: BSI TR-02102-1 version 2026-01 with reported first fixed end dates for classical-only use [SEC]; CSA guidance to CII owners (June), Handbook V1 (16 July) and timeline advisory plus grant (14 October) [P-full]; German Leitlinie (12 October) [SEC]; Korean NIS drafts (November) [SEC]; EU Quantum Act proposal (November) [P-sum]; EU end-2026 milestone falls due on 31 December 2026 [P-full].
- Reported in early December 2026, not verified: an ANSSI opinion (4 December 2026) on AI-enabled advances and cryptography that maintains the 2030 objective, and an ASD blog "AI and the future of cryptography" that, per a search summary, refers to a December 2026 research paper describing a theoretical attack on lattice-based PQC and advises continuing the transition and building agility. Neither page could be read. — [Le Monde Informatique](https://www.lemondeinformatique.fr/cybersecurite-conformite/ia-et-cryptographie-l-anssi-maintient-le-cap-sur-2030); [ASD blog (not fetched)](https://www.cyber.gov.au/blog/ai-and-the-future-of-cryptography)

### Inferences
- QMAP treats hybrid as a per-use choice recorded in stage 5 and takes no position. That is compatible with all sources, but QMAP's rollout table conflicts with a hybrid target: R5 and R6 are marked "Still classical? No" and R6 says "Remove classical code paths, keys and certificates", which cannot be done while a hybrid target keeps its classical component. Under TR 103 619 a hybrid system has *not* reached the end state; under BSI/ANSSI/EU guidance hybrid is the recommended target for now. QMAP's conformance level "QMAP-Migrated" does not say which reading applies.
- QMAP's R1-R6 sequence is more explicit than anything in these sources, and the individual steps have support: R3-R4 match "make PQC optional first" (handbook) and "support PQC, then disable legacy" (Canada); R5 matches NCSC's metric-gated switch-off and the EU's "shall not be used stand-alone" dates; R1 (make room) and R2 (make agile) as separate early steps are not stated anywhere reviewed, though the handbook's advice to modernise protocols before PQC is in the same spirit.
- The handbook's hybrid-AND versus hybrid-OR distinction is a sharper statement of what QMAP's R3-R4 window is: an "OR" state that is exposed to downgrade and store-now-decrypt-later until R5. QMAP does not say that class A uses remain exposed throughout R3-R4.
- QMAP's stage 9 checks (known-answer, boundary, negative, interoperability, downgrade, performance, rollback, security review) exceed every source. NCSC adds one QMAP lacks as a named check: an adoption metric (share of peers actually using PQC) used as the gate for R5. TR 103 619 adds a rehearsal of the whole migration before execution, and Canada adds a staging environment and post-change monitoring.
- "Assurance" in the government sources means product certification (CMVP, EUCC, ANSSI qualification) and progress reporting to an oversight body. QMAP's evidence classes concern the truth of individual findings. The two are complementary; QMAP I11 is the only hook for certification and leaves the level to "policy".
- QMAP sets no deadlines. Stage 1 asks for "compliance deadlines that apply, each with its source"; the table above is the candidate list for non-US jurisdictions, with 2030/2031 for high-priority uses and 2035 for completion as the dominant pattern and ASD's end-2030 as the outlier.

### Gaps
- TR-02102-1 2026-01 end dates and its exact hybrid wording; the Leitlinie's "mandatory" language; ANSSI's three-phase model and its current dates; ASD's interim milestones (2026/2028) and approved algorithm list: none verified from primaries.
- The Korean 2031 date rests on a single news outlet.
- The two December 2026 AI-and-cryptography items are unverified and should not be relied on without reading the ANSSI and ASD originals.

---

## 7. What each source leaves out

### Takeaway
The documents are strongest on governance, inventory and timelines and weakest on engineering detail: none specifies how to analyse or test the effect of larger objects, none defines evidence standards for findings, and only one (ETSI TR 103 619) says anything about emergency or "disorderly" transition, which it then declares out of scope.

### Cited Findings
- ETSI TR 103 619: "The concept of 'emergency migration'... is not fully addressed"; QKD and quantum RNGs "are not addressed"; assumes like-for-like replacement; written before any NIST PQC standard (2020), so it names no algorithms. It has no prioritisation algorithm, no test specification and no rollback procedure beyond "mitigations as detailed in the plan". [P-full] — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- ETSI TR 104 016: inventory method "is outside the scope"; no explanation of quantum attacks and "no recommendations are given on symmetric key lengths or hash function outputs"; governance, awareness and training are assumed done; human-asset retraining "outside the scope"; "the exact outputs and their content and formatting are left to the discretion of the framework implementor". No testing or validation step. [P-full] — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- EU roadmap: "does not contain detailed technical recommendations"; "Later versions and additional parts... will provide more (technical) details"; aimed at Member States, so nothing at system level on inventory method, targets, rollout or tests. [P-full] — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- Dutch handbook: protocol guidance "is still quite high-level" and covers "only very common protocols" (TLS, SSH, S/MIME, PGP, IPsec, X.509); the risk methodology covers only risks to cryptography; "not intended as a standard approach for each organisation"; migration effort has "no generic way" of being scored; the TLS hybrid advice rests on an Internet-Draft "bound to be updated". [P-full] — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- UK NCSC: sets dates and planning content but no risk formula, no inventory format, no algorithm or parameter guidance in this document, and no discussion of key or signature sizes. [P-sum] — [NCSC timelines](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines)
- Canada: covers only non-classified federal systems; says nothing on larger keys, performance or interoperability testing; does not use the term hybrid; assurance limited to CMVP and annual reporting. [P-sum] — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)

### Inferences
- Across all sources read, the following are absent: a per-finding evidence standard; a requirement to state coverage and unknowns; tracing of each cryptographic object through encodings and size limits; a checklist of substitution impacts; explicit rollback triggers per step; negative and boundary tests; and conformance levels. These are the parts of QMAP with no external precedent in this set, so QMAP cannot cite these sources as authority for them.
- Conversely, the sources cover organisational material QMAP declares out of scope (programme governance, budget, awareness, procurement clauses, regulatory alignment).
- None of the sources addresses how AI agents or automated tools may contribute findings; the handbook only says tool output needs manual sanity checks. QMAP's rule that an AI agent cannot upgrade its own assertion has no counterpart.

### Gaps
- Omissions of the ASD, ANSSI, BSI, CSA, Japanese and Korean documents cannot be assessed because the primaries were not read.

---

## 8. What these sources have that QMAP lacks, and where they contradict QMAP

### Takeaway
No source flatly contradicts QMAP's core logic, but there are five points of real tension (definition of agility, whether hybrid counts as "migrated", prioritise-before-select ordering, strict stage gating, and whether replacement is the only outcome) and about a dozen concrete elements QMAP could adopt, most cheaply from ETSI TR 104 016, the Dutch handbook and the NCSC testing guidance.

### Cited Findings (each is the source statement that the comparison rests on)

**Tensions or contradictions**
1. Agility versus negotiation. EU roadmap definition: crypto-agility is modular design enabling replacement; "This concept must not be confused with a requirement to negotiate the cipher suite during protocol execution; the latter often leads to downgrade attacks if not done very carefully." QMAP R2 "Make agile: Add algorithm identifiers, versioning and negotiation where they are missing." — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
2. Hybrid as end state. TR 103 619: a system with hybrid solutions "has not achieved FQSCS". EU, BSI, ANSSI and the handbook recommend hybrid as the current target. QMAP R5/R6 assume no classical component remains. — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf); [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
3. Order of prioritisation and target selection. TR 104 016 selects candidate solutions in step 7 and computes priority in step 8 "assuming the assets are migrated to the solutions identified in Step 7". QMAP prioritises in stage 4 and selects targets in stage 5. — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
4. Sequential gating. Handbook: "an organisation should not wait to entirely complete one step before starting the next one"; EU: prepare/plan/act "are not three consecutive phases"; TR 104 016: steps "can be combined or performed in an alternative order". QMAP: "A stage is complete only when its exit criteria are met and signed." — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf); [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
5. Replacement as the only outcome. NCSC lists in-place migration, re-platforming, retiring, running to end-of-life, or tolerating the risk; Canada lists upgrade, replacement, tunnelling, isolation; TR 103 619 allows quarantine zones for archives too costly to re-encrypt; the handbook allows asset isolation and pre-shared keys; the EU notes symmetric alternatives. QMAP stage 5 requires a target algorithm for every class A and B use, and stage 7 offers "accept with a recorded reason" only for stored data. — [NCSC timelines](https://www.ncsc.gov.uk/guidance/pqc-migration-timelines); [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001); [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
6. "Risk only, not difficulty". Handbook and EU risk models make migration effort one of three risk factors; effort above 8 years alone yields medium or high. QMAP stage 4 says it "is about risk only, not about difficulty", while including Y. — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
7. Ranking of update signing. EU: long transition effort plus high impact, "for example for securing software updates", is high risk with the 2030 deadline. QMAP: firmware and code signing are class B, below class A. — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)

**Elements present in the sources and absent from QMAP**
- Extra Mosca terms: T, time to develop trust in the new algorithms (TR 103 619); M, wait for production-level or certified libraries, giving three urgency scenarios (handbook). — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf); [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- A numeric priority level (X + Y − Z) and an explicit caution against false precision (TR 104 016). — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- Organisation personas with supply-chain inheritance of urgency (handbook). — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- Discovery from network traffic and runtime telemetry; data inventory; supplier inventory with SLAs, retained CSRs and contract/refresh dates; roots of trust per asset; admin inventory; CI/CD pipelines as assets (handbook, Canada, TR 103 619). — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf); [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- Protection of the inventory itself as sensitive information (handbook; TR 104 016 clause 5.3). — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- A "quantum-safe upgrade path first" rule: put post-quantum signatures on software and firmware update channels before migrating the rest, and require products with lifetimes beyond 2030 to be upgradable (EU). — [Roadmap v1.1](https://www.key4biz.it/wp-content/uploads/2025/06/Roadmap_on_postquantum_cryptography_PzBJxNUYyeuEdVUacWL696DofZQ_117507.pdf)
- Migration approach taxonomy (pure, parallel, backwards-compatible) and conflict resolution for dependency cycles and cross-unit conflicts (TR 104 016); parallel PKI or cross-signed new root (NCSC, TR 103 619). — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- "Never go clear": keep existing protection until the new protection is applied, otherwise isolate (TR 103 619 6.2; handbook 3.2.3). — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- Hybrid-AND versus hybrid-OR terminology, and a required policy for when hybrid moves to PQ-only (handbook). — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- An adoption metric as the gate for switching off classical algorithms, and a test that systems are not silently falling back (NCSC). — [NCSC PDF capture](https://www.ncsc.gov.uk/sites/default/files/2026-08/Timelines-for-migration-to-post-quantum-cryptography.pdf)
- A rehearsal or simulation of the migration before execution, and playbooks derived from exercises (TR 103 619 7.2, A.3.2); staging environment and post-change monitoring (Canada). — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- "Disorderly transition" planning: algorithm-failure exercises, supplier and CA agreements covering algorithm failure, emergency software distribution "while network protocol and code signing cryptography is insecure", cyber insurance (TR 103 619 A.2.2). — [ETSI TR 103 619](https://etsi.org/deliver/etsi_tr/103600_103699/103619/01.01.01_60/tr_103619v010101p.pdf)
- A prior modernisation step: move deprecated protocols to currently recommended ones before PQC, as a test of asset management and agility (handbook). — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)
- A definition of "done" that excludes mere support: vulnerable algorithms "disabled, isolated, or tunnelled" (Canada). — [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- A status report per asset with enumerated outcome states (fully migrated; migrated to an alternative or intermediary solution; halted because the solution proved insufficient; and so on) and a lessons-learned loop (TR 104 016 Table 12). — [ETSI TR 104 016](https://www.etsi.org/deliver/etsi_tr/104000_104099/104016/01.01.01_60/tr_104016v010101p.pdf)
- Maturity self-assessment instruments: the handbook's eight-aspect, five-stage PQC maturity matrix; Singapore's Quantum Readiness Index. — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf); [CSA press release](https://www.csa.gov.sg/news-events/press-releases/csa-sets-out-quantum-safe-migration-timeline-for-organisations-and-launches-new-grant/)
- Vendor engagement artefacts: a public "statement of intent" (NCSC), procurement clauses requiring PQC, CMVP validation and agility (Canada), vendor question lists (ASD, not verified). — [NCSC PDF capture](https://www.ncsc.gov.uk/sites/default/files/2026-08/Timelines-for-migration-to-post-quantum-cryptography.pdf); [ITSM.40.001](https://www.cyber.gc.ca/en/guidance/roadmap-migration-post-quantum-cryptography-government-canada-itsm40001)
- Symmetric guidance for QMAP class D and open issue O-6: prefer 256-bit keys, 128-bit acceptable; "only allocate resources to increasing symmetric key lengths if they have migrated all of their asymmetric primitives" (handbook). — [Handbook 2nd edition](https://ir.cwi.nl/pub/34604/34604D.pdf)

### Inferences
- Points 1 and 2 are the two places where a reader holding the EU roadmap or TR 103 619 next to QMAP would see a direct clash in wording. Both can be resolved by clarification, not redesign: R2 could separate "modular replaceability" from "negotiation" (the latter only with downgrade protection, already QMAP I8), and R5/R6 could state what "retire classical" means when the target is hybrid.
- Point 3 is a real ordering question. QMAP's own stage 5 has a fallback target "if the first choice proves unworkable in stage 6", which already implies iteration between stages 4-6; TR 104 016's iteration model and its explicit "initial" priority followed by conflict resolution is a documented precedent for making that loop explicit.
- Point 5 matters for QMAP's exit criteria: a use that is retired, isolated, tunnelled or run to end-of-life has no target profile row, so stage 5's exit criterion ("Every class A and B use has a target") cannot be met as written without treating "retire/isolate/tunnel" as a kind of target.
- The strongest support for QMAP's distinctive features comes from the handbook's lessons-learnt section (size-driven failures not caught by benchmarks) and NCSC's testing section (silent fallback, metrics before switch-off). These are citable as external motivation for stages 3, 6 and 9, though not as authority for their specific content.
- QMAP open issues the sources bear on: O-2 (pin TR 103 619 as V1.1.1, 2020-07, and add TR 104 016 V1.1.1, 2024-10); O-3 (default Z: sources give 2030-2040 ranges and fix 2030/2031 and 2035 as policy dates); O-6 (handbook's symmetric position); O-7 (handbook's regular-adopter path and the allowance for partial, risk-first inventories are precedents for a reduced path).
- QMAP's name issue O-1 is unaffected, but note the vocabulary split: ETSI says "quantum-safe" and "QSC"; the EU defines both "PQC" (asymmetric only) and "quantum-safe" (also covers symmetric); the UK, Canada and Australia say "PQC".

### Gaps
- The comparison could not include ISO/IEC, the ASD LATICE detail, the CSA handbook body, the German Leitlinie text, ANSSI's phase model, or the Japanese and Korean guidebooks, so elements unique to those documents are not represented.
- The EU work stream's second deliverable may add system-level technical guidance that changes several of the "leaves out" findings above; it had not been published on the Commission page as of 25 November 2026.
- QMAP section 9 lists other US-centric sources (NIST, PQCC, IETF, Microsoft) that were outside this assignment and were not checked.
