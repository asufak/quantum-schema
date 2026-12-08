# US government PQC migration methodologies and guidance (state as of 6 December 2026)

Verification legend used throughout:
- **[P]** read in the primary document text (PDF text extracted locally, or the official page).
- **[P-sum]** official page read only through an automated page summariser; wording not checked line by line.
- **[S]** secondary source only; primary could not be fetched (nsa.gov and media.defense.gov returned HTTP 403; nccoe.nist.gov/pqc returned 403).
- **[M]** from memory, not verified in this session.

Short source tags: **IR8547** = NIST IR 8547 final; **M-26-15** = OMB memo; **EO14412**; **CSWP39** = NIST CSWP 39upd1; **38B / 38C** = NIST SP 1800-38 volumes B / C; **Factsheet** = CISA/NSA/NIST Quantum-Readiness factsheet; **ACDI** = CISA automated discovery strategy; **CNSA** = NSA CNSA 2.0 and FAQ.

---

## 1. Exact title, publisher, date, status, URL (and what could not be verified)

### Takeaway
The US landscape changed materially in 2026: EO 14412 (22 June 2026) and OMB M-26-15 (24 June 2026) set hard federal deadlines (PQC key establishment by 31 Dec 2030, signatures by 31 Dec 2031 for high-value/high-impact systems), NIST IR 8547 went final on 27 Oct 2026, and "CSWP 39upd1" (29 June 2026) does exist. SP 1800-38 A/B/C are still 2023 preliminary drafts with no plan to finalise.

### Cited Findings
- **IR8547 [P]**: "Transition to Post-Quantum Cryptography Standards", NIST IR 8547, NIST (Moody, Perlner, Regenscheid, Robinson, Cooper). Final, October 2026; CSRC history lists "10/27/26: IR 8547 (Final)" and "11/12/24: IR 8547 (Draft)". DOI 10.6028/NIST.IR.8547. Abstract says it "also supports the implementation of Executive Order 14412 and OMB Memorandum M-26-15". — [CSRC](https://csrc.nist.gov/pubs/ir/8547/final); [PDF](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **CSWP39 [P]**: "Considerations for Achieving Crypto Agility: Strategies and Practices", NIST CSWP 39-upd1. Cover: "December 19, 2025 — INCLUDES UPDATES AS OF 06-29-2026; SEE APPENDIX C"; "Approved by the NIST Editorial Review Board on 2026-06-24"; "Supersedes NIST CSWP 39 (December 2025)". Status final. **The claimed "CSWP 39upd1 dated June 2026" is confirmed.** — [CSRC](https://csrc.nist.gov/pubs/cswp/39/upd1/considerations-for-achieving-crypto-agility/final); [PDF](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **CSWP39 [P]**: the update is a single edit. Appendix C replaces the third paragraph of Section 2.3: the old text said IR 8547 "stated that the 112-bit security strength for the current public-key algorithms would be disallowed in 2031"; the new text says IR 8547 and "SP 800-131Ar3 [50] described a revised transition strategy for asymmetric algorithms ... due to the threat of a cryptanalytically relevant quantum computer". No methodological change. — [PDF](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **CSWP 39 history [P-sum]**: initial public draft 5 March 2025, second public draft 17 July 2025, final 19 Dec 2025. — [NIST news](https://csrc.nist.gov/news/2025/considerations-for-achieving-crypto-agility)
- **SP 1800-38 [P-sum]**: "Migration to Post-Quantum Cryptography: Preparation for Considering the Implementation and Adoption of Quantum Safe Cryptography", NIST NCCoE. Vol A (executive summary, 24 Apr 2023), Vol B "Quantum Readiness: Cryptographic Discovery" and Vol C "Quantum Readiness: Testing Draft Standards for Interoperability and Performance" (both 19 Dec 2023, comments closed 20 Feb 2024). All are "preliminary draft". — [CSRC](https://csrc.nist.gov/pubs/sp/1800/38/iprd-(1)); [38B PDF](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38b-preliminary-draft.pdf); [38C PDF](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38c-preliminary-draft.pdf)
- **SP 1800-38 [P-sum]**: the NCCoE project FAQ (last updated 4 Dec 2026) says there are no current plans for second drafts or final versions of 38A/B/C. No later volumes (D, E) were found. A related NIST CSWP 48 (mapping project capabilities to a risk framework) exists as an initial public draft. — [NCCoE PQC FAQ](https://pages.nist.gov/nccoe-migration-post-quantum-cryptography/FAQ/); [CSWP 48 ipd](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.48.ipd.pdf)
- **EO14412 [P-sum]**: Executive Order 14412, "Securing the Nation Against Advanced Cryptographic Attacks", signed 22 June 2026; Federal Register 25 June 2026 (doc 2026-12909). — [White House](https://www.whitehouse.gov/presidential-actions/2026/06/securing-the-nation-against-advanced-cryptographic-attacks/); [Federal Register](https://www.federalregister.gov/documents/2026/06/25/2026-12909/securing-the-nation-against-advanced-cryptographic-attacks/)
- **M-26-15 [P]**: OMB Memorandum M-26-15, "Execution of the Migration to Post-Quantum Cryptography", 24 June 2026, Director Russell T. Vought. Implements EO 14412 and the Quantum Computing Cybersecurity Preparedness Act (Pub. L. 117-260 § 4(c)). "This memorandum does not apply to national security systems." — [PDF](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **M-23-02 [P via ACDI; S for status]**: OMB M-23-02, "Migrating to Post-Quantum Cryptography", 18 Nov 2022. The M-26-15 text contains no statement rescinding it and does not mention it by number; commentators describe M-26-15 as "functionally" superseding it. — [M-23-02 PDF](https://www.whitehouse.gov/wp-content/uploads/2022/11/M-23-02-M-Memo-on-Migrating-to-Post-Quantum-Cryptography.pdf); [postquantum.com](https://postquantum.com/security-pqc/omb-m-26-15-pqc-migration/)
- **Factsheet [P]**: "Quantum-Readiness: Migration to Post-Quantum Cryptography", CISA, NSA, NIST, "As of August 17, 2023", TLP:CLEAR, 3 pages. Pre-dates the final FIPS (it says standards are "to be released in 2024"). Not updated. — [CISA](https://cisa.gov/resources-tools/resources/quantum-readiness-migration-post-quantum-cryptography); [PDF](https://www.cisa.gov/sites/default/files/2023-08/Quantum%20Readiness_Final_CLEAR_508c%20%283%29.pdf)
- **ACDI [P]**: "Strategy for Migrating to Automated Post-Quantum Cryptography Discovery and Inventory Tools", CISA, cover "Publication: August 15, 2024" (the file sits in a 2024-09 path; press coverage dates release to late Sept 2024). Written to satisfy an M-23-02 tasking. — [PDF](https://cisa.gov/sites/default/files/2024-09/Strategy-for-Migrating-to-Automated-PQC-Discovery-and-Inventory-Tools.pdf); [CISA page](https://www.cisa.gov/resources-tools/resources/strategy-migrating-automated-post-quantum-cryptography-discovery-and-inventory-tools)
- **CNSA [S]**: NSA "Commercial National Security Algorithm Suite 2.0" (Sept 2022) and "CNSA 2.0 and Quantum Computing FAQ". FAQ versions: v1.0 Sept 2022, v2.0 April 2024, v2.1 Dec 2024. NSA's advisory listing shows an "October 2026 Update" dated 13 Oct 2026 (reported document number PP-26-3194). — [NSA guidance listing](https://www.nsa.gov/cybersecurity-guidance); [FAQ PDF (403 for me)](https://media.defense.gov/2022/Sep/07/2003071836/-1/-1/0/CSI_CNSA_2.0_FAQ_.PDF); [postquantum.com guide](https://postquantum.com/cnsa-2-0/complete-guide/); [Quantum Computing Report](https://quantumcomputingreport.com/nsa-advises-immediate-acceleration-of-post-quantum-cryptography-transition-ahead-of-2027-cnsa-2-0-procurement-mandate/?noamp=mobile)
- **NSA advisory [S]**: "Immediate Actions to Push Toward Post-Quantum" (reported as PP-26-4956), press release 2 Dec 2026, addressed to National Security System owners, operators and vendors. — [NSA press release (403 for me)](https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4662430/nsa-advises-immediate-transition-to-post-quantum-cryptography-to-protect-nation/); [Quantum Computing Report](https://quantumcomputingreport.com/nsa-advises-immediate-acceleration-of-post-quantum-cryptography-transition-ahead-of-2027-cnsa-2-0-procurement-mandate/?noamp=mobile)
- **December 2026 statements [P-sum]**: (a) ONCD/NSA/CISA joint statement, 2 Dec 2026, on recent AI-model advances affecting "some cryptography in use"; assessment is that they "do not present an immediate and widespread threat". (b) NIST statement, 3 Dec 2026: NIST "remains confident in the security of our post-quantum cryptography standards" and "will soon release a revised and more aggressive deprecation timeline that emphasizes PQC deployment". **IR 8547's 2030/2035 schedule is therefore announced as about to change.** — [CISA](https://www.cisa.gov/news-events/news/joint-statement-recent-advances-cryptographic-and-cybersecurity-capabilities); [NIST](https://www.nist.gov/pqc/nist-statement-implications-recent-research-cryptographic-security)
- **FIPS status [P, as of Oct 2026]**: IR 8547 final names FIPS 203, 204, 205 as the three released standards; says "NIST is developing a FIPS that specifies a digital signature algorithm derived from FALCON" and "A FIPS that specifies HQC-KEM is under development". So FIPS 206 (FN-DSA) and the HQC standard were not final on 27 Oct 2026. SP 800-227 "Recommendations for Key-Encapsulation Mechanisms" is cited as a 2025 final publication (DOI 10.6028/NIST.SP.800-227). SP 800-131A is cited at r2 (2019) with r3 still an initial public draft (2024). — [IR 8547 PDF](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **Other 2025-2026 items listed by NIST's FAQ [P-sum]**: EO 14306 (6 June 2025); CISA "Product Categories for Technologies That Use Post-Quantum Cryptography Standards" (Jan 2026); Department of War PQC Strategy (April 2026); NIAP Policy Letter #33 on PQC (Aug 2026); NIST third round of additional signatures, nine candidates (May 2026). — [NCCoE PQC FAQ](https://pages.nist.gov/nccoe-migration-post-quantum-cryptography/FAQ/)

### Inferences
- QMAP section 9 should cite "NIST CSWP 39upd1 (19 Dec 2025, updated 29 June 2026)" and "NIST IR 8547 (final, 27 Oct 2026)", and should describe SP 1800-38 as "preliminary drafts, 2023, not being finalised". It should add EO 14412, OMB M-26-15, SP 800-227 and the CNSA 2.0 FAQ.
- IR 8547 is "informative" in NIST terms, but M-26-15 makes alignment with it mandatory for agency plans, so for a federal system it is effectively policy. QMAP principle P9 needs that distinction.
- Any pinned IR 8547 date table should carry a note that NIST announced on 3 Dec 2026 that a more aggressive timeline is coming.

### Gaps
- CNSA 2.0 FAQ October 2026 text was not read; nsa.gov and media.defense.gov blocked automated fetch. Its version number is uncertain (one secondary source labels a link "v2.2").
- SP 1800-38A text not read. M-23-02 full text not read (only as quoted by CISA's ACDI strategy).
- FIPS 206 status after 27 Oct 2026 not confirmed. The secondary claim "final expected late 2026 or early 2027" is unverified.
- EO 14412 was read through a page summariser; exact wording should be checked against the Federal Register.
- Search results show one vendor page labelling the order "EO 14409"; NIST and the Federal Register use 14412.

---

## 2. What stages or phases does each define, and in what order?

### Takeaway
Only M-26-15 defines a dated, ordered phase model (five phases, 2026 to 2035), and it is programme-level. CSWP 39 gives a five-activity repeating loop. NIST IR 8547 defines no stages at all, only an algorithm status schedule. None defines engineering rollout steps comparable to QMAP's R1-R6.

### Cited Findings
- **M-26-15 [P]** — plan "should treat migration as a multi-year effort executed in phases":
  1. Phase 1, Strategy, Planning and Discovery, 2026-2027: inventory (including HVAs and high-impact systems), assessment, strategy, awareness and training, governance, accountable officials, relative risk.
  2. Phase 2, Pilots and Early Migration, 2027-2028: pilots, early migrations of prioritised systems, refine plan from lessons learned.
  3. Phase 3, Prioritized Migration, 2028-2030: PQC key establishment for all HVAs, high-impact systems, highly sensitive data systems. "Ensure all systems are cryptographically agile."
  4. Phase 4, Signature Migration, 2031: PQC digital signatures for the same set.
  5. Phase 5, Full Migration, 2035: remaining systems, by risk and "availability of commercial offerings".
  — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **M-26-15 [P]** — two "Required Agency Actions": (1) execute a prioritised migration "with the objective of mitigating as much quantum risk as feasible by December 31, 2030"; (2) submit a PQC Migration Plan to OMB and ONCD within 120 days (about 22 Oct 2026). — same source
- **CSWP39 [P]**, Section 5 "crypto agility strategic plan", five activities that "are continuously repeated": (1) integrate into governance, name a responsible official; (2) inventory cryptography with "an assets-centric approach informed by the criticality of the data"; (3) identify gaps in enterprise management tools and add automated discovery; (4) "develop a prioritized list of assets" using a "cryptographic policy-informed risk assessment engine" and agility KPIs; (5) implement, migrating where agile enough or applying "compensating security controls as part of a zero-trust approach" where not. — [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **IR8547 [P]**: no stage model. Structure is background, migration considerations by use case, hybrid, then timeline tables. It says organisations should begin "with cryptographic inventories, migration planning, and early deployments of PQC-enabled products and services". — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **Factsheet [P]**, implied order: establish a project management team and quantum-readiness roadmap; cryptographic discovery and inventory; risk assessment and prioritisation; engage technology vendors on their roadmaps; supply-chain review (custom, COTS, cloud); vendors plan and test integration. — [Factsheet](https://www.cisa.gov/sites/default/files/2023-08/Quantum%20Readiness_Final_CLEAR_508c%20%283%29.pdf)
- **38B [P]**: describes a discovery workflow (discover in three areas, normalise outputs to a common format, feed a prioritisation list); the prioritisation component is deferred to "future versions". It surveys other people's phase models: Mosca/Global Risk Institute five phases and CARAF five phases (identify threats, inventory, risk estimation, mitigate, roadmap). — [38B](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38b-preliminary-draft.pdf)
- **ACDI [P]**: no migration stages; a tooling roadmap (pilot ACDI tools in CDM, extend CDM data model and dashboards, add tools to the CDM approved products list, enhance CyberScope) with a notional 2023-2035 timeline. — [ACDI](https://cisa.gov/sites/default/files/2024-09/Strategy-for-Migrating-to-Automated-PQC-Discovery-and-Inventory-Tools.pdf)
- **CNSA [S]**: two-step per product class: "support and prefer" CNSA 2.0 by one date, "exclusively use" by a later date (dates in section 7). — [postquantum.com](https://postquantum.com/cnsa-2-0/complete-guide/)
- **NSA Dec 2026 advisory [S]**, six ordered priorities: inventory algorithms and dependencies across TLS, IPsec, SSH, PKI, code signing; upgrade servers to TLS 1.3 with PQ or hybrid key exchange; stand up PQC-capable CAs and roots of trust; reissue X.509 certificates and re-sign firmware; apply vendor updates to disable legacy defaults; isolate non-upgradable systems and deploy detection for residual weak cryptography. — [Quantum Computing Report](https://quantumcomputingreport.com/nsa-advises-immediate-acceleration-of-post-quantum-cryptography-transition-ahead-of-2027-cnsa-2-0-procurement-mandate/?noamp=mobile)

### Inferences
- Rough mapping to QMAP: M-26-15 Phase 1 covers QMAP stages 1-5 and 7; Phase 2 is a pilot loop of stages 8-9; Phases 3-5 are stages 8-9 by priority class. QMAP stage 3 (Trace) and stage 6 (Analyse impact) have no named counterpart in any US document.
- US guidance orders by **function**: key establishment first, then signatures. QMAP orders by priority class A then B, which is the same idea, but US guidance gives signatures only one extra year.
- CNSA's "support and prefer, then exclusive use" corresponds to QMAP R3/R4 then R5.
- M-26-15 Appendix B asks for milestones "to achieve all three migration phases" while the body defines five. This is an internal inconsistency in the memo.

### Gaps
- Whether any agency plan template adds finer stages was not researched.
- SP 1800-38A may contain a higher-level workflow; not read.

---

## 3. What prioritisation rule does each use?

### Takeaway
Federal policy prioritises by system category (FIPS 199 high-impact, High Value Asset) plus data that stays sensitive past a fixed year, not by a computed X+Y versus Z test. NIST IR 8547 cites Mosca's X/Y/Z explicitly and treats harvest-now-decrypt-later as the reason key establishment goes first.

### Cited Findings
- **M-26-15 [P]**: "Agencies must prioritize" (a) a high impact system (FIPS 199 "high" on any objective), (b) a High Value Asset, (c) "Any other system with highly-sensitive data or systems that an agency determines is likely to be particularly vulnerable to CRQC-based attacks". Agencies "should include" logical access control systems based on asymmetric cryptography (such as PKI), and systems that "Contain data expected to remain mission-sensitive in 2030". — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **M-26-15 [P]**: "Systems incapable of supporting PQC or hybrid cryptography must be identified and given priority for replacement or decommissioning." Also: "Agencies must prioritize identifying and re-encrypting long-lived sensitive data using keys protected by PQC mechanisms." — same source
- **M-23-02 as quoted by ACDI [P]**: same three categories, but the data test was "data expected to remain mission-sensitive in 2035", defined as "data that if recorded now, and later decrypted by a CRQC in 2035, would still be considered mission sensitive". The reference year moved from 2035 to 2030 in M-26-15. — [ACDI](https://cisa.gov/sites/default/files/2024-09/Strategy-for-Migrating-to-Automated-PQC-Discovery-and-Inventory-Tools.pdf)
- **IR8547 [P]**: states Mosca's theorem: X = years data must be kept secure, Y = time to complete the transition; organisations "must start transitioning ... before X + Y exceeds the expected time Z". HNDL "is one of the main reasons why the transition ... is urgent". — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **IR8547 [P]** on signatures: "While signatures are not vulnerable to HNDL attacks, transitioning to post-quantum signatures is also urgent due to the longer duration and greater complexity of the transition process and the need for a greater number of parties to coordinate." Yet for live authentication: systems "may continue to use quantum-vulnerable algorithms until quantum computers ... become available, at which point authentication ... will need to immediately transition". — same source
- **IR8547 [P]** on code signing: where verification code cannot be updated after manufacture, devices should "be designed to require quantum-resistant signatures ... if there is a risk that the devices will still be in use after" a CRQC exists. — same source
- **IR8547 [P]**: TLS "is an early priority" because it protects data in transit for nearly every federal system; NIST "expects to prioritize the migration to quantum-resistant key-establishment schemes ... particularly in interactive protocols like TLS and Internet Key Exchange (IKE)". PIV/FICAM trust infrastructure must start early because of multi-year issuance cycles. Hardware vendors: "high priority ... to initiate the integration of PQC support immediately". — same source
- **Factsheet [P]**: "Prioritization should be given to high impact systems, industrial control systems (ICSs), and systems with long-term confidentiality/secrecy needs." Inventory should "include estimates on length of protection for these datasets" and flag datasets with outside access as "more exposed and at higher risk". — [Factsheet](https://www.cisa.gov/sites/default/files/2023-08/Quantum%20Readiness_Final_CLEAR_508c%20%283%29.pdf)
- **38B [P]**: surveys Mosca, CARAF, FS-ISAC Cryptographic Agility Index, GSMA telco guidelines, and DHS/CISA factors (is it a high-value asset; what is it protecting, e.g. key stores, root keys, signing keys, PII; which systems it communicates with; sharing with federal or outside entities; critical infrastructure support; "How long does the data need to be protected?"). It picks none; prioritisation tooling is deferred. — [38B](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38b-preliminary-draft.pdf)
- **CSWP39 [P]**: prioritised list driven by "criticality of the data" and by agility KPIs: "the time, cost, and ease to migrate and mitigate in accordance with technology refresh cycles". — [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **CNSA [S]**: priority by product class; software and firmware signing first (2025 prefer, 2030 exclusive), ahead of browsers, servers and operating systems. — [postquantum.com](https://postquantum.com/cnsa-2-0/complete-guide/)
- **NSA Dec 2026 [S]**: cites both "Harvest Now, Decrypt Later" and "Trust Now, Forge Later" as collection threats. — [Quantum Computing Report](https://quantumcomputingreport.com/nsa-advises-immediate-acceleration-of-post-quantum-cryptography-transition-ahead-of-2027-cnsa-2-0-procurement-mandate/?noamp=mobile)

### Inferences
- QMAP stage 4 matches IR 8547's Mosca framing closely. Federal policy fixes Z by decree (data "mission-sensitive in 2030"; deadlines 2030/2031), which bears on QMAP open issue O-3 (default Z).
- QMAP class C ("can be replaced closer to Z") is consistent with IR 8547 section 3.1.2 in principle, but US policy still demands signatures by end of 2031, one year after key establishment, on the grounds of coordination effort. QMAP's Y term captures this only if Y for PKI is estimated honestly; QMAP could say so.
- NSA puts firmware and software signing first. QMAP puts it in class B, after class A. Not a contradiction, but a different emphasis.
- US prioritisation uses inputs QMAP does not name: FIPS 199 impact level, HVA designation, external exposure of the dataset, critical-infrastructure role, and systems that cannot be upgraded at all (replace or decommission).
- QMAP keeps risk and difficulty separate (P3). CSWP 39 deliberately mixes them (cost and ease to migrate are prioritisation KPIs). This is a real difference in approach.

### Gaps
- No US document gives a numeric scoring formula.
- CSWP 48 (risk-framework mapping) was not read.

---

## 4. How does each say to do cryptographic inventory/discovery, and across which asset types?

### Takeaway
US guidance treats inventory as a continuous, automated, enterprise-wide capability built from several discovery vantage points (code pipeline, endpoint filesystems and binaries, live and captured network traffic, vendor attestations), feeding a central CBOM and dashboards. It openly admits that most required data items cannot be collected automatically.

### Cited Findings
- **M-26-15 [P]**: inventory is "The foundation of the migration plan ... a dynamic, continuously updated inventory of all cryptographic assets", built with "Software Composition Analysis (SCA) to analyze Software Bills of Materials (SBOMs), Static/Dynamic Application Security Testing (SAST/DAST) to find cryptographic functions in code, and network scanners to detect protocols and cipher suites", populating "a central Cryptographic Bill of Materials (CBOM)". Plans must state "The methodologies and automated tools used for the cryptographic inventory". — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **M-26-15 [P]**: for unlisted asymmetric algorithms, "Agencies are encouraged to treat as quantum-vulnerable any asymmetric algorithm that is not definitively known to be quantum-resistant." — same source
- **EO14412 [P-sum]**: within 270 days (about 19 March 2027) DHS/CISA with NIST must publish guidance on minimum elements for a cryptographic bill of materials that enable automated assessment. — [White House](https://www.whitehouse.gov/presidential-actions/2026/06/securing-the-nation-against-advanced-cryptographic-attacks/)
- **M-23-02 data items as quoted by ACDI [P]** — nine items per cryptographic system: (1) FISMA system identifier; (2) FIPS 199 categorisation; (3) HVA identifier; (4) algorithm, service provided (key creation/exchange, encrypted connections, signature creation/validation), key length; (5) COTS/GOTS/custom and vendor; (6) operating system and version; (7) hosting (on-premises, commercial cloud, government cloud, hybrid); (8) "Lifecycle characteristics of the data ... how long the data and associated metadata need protection (i.e., 'time to live')"; (9) notes. — [ACDI](https://cisa.gov/sites/default/files/2024-09/Strategy-for-Migrating-to-Automated-PQC-Discovery-and-Inventory-Tools.pdf)
- **ACDI [P]**: "Most of the nine data items cannot be detected or collected using currently available automated tools"; only items 4, 5, 6 are candidates. ACDI tools cover four discovery types: "network, file system, database system, or software package". CISA "has not been able to confirm the full scope of cryptographic algorithm detection capabilities"; embedded algorithms in custom or government software may be invisible, so agencies "may have to identify and request vendors provide information" and keep manual tracking. — same source
- **ACDI [P]**: M-23-02 defined "cryptographic system" as "an active software or hardware implementation" providing key creation/exchange, encrypted connections, or signature creation/validation. Inventory was submitted annually to ONCD and CISA. — same source
- **Factsheet [P]**: discovery tools should cover (a) network protocols, (b) "Assets on end user systems and servers, including applications and associated libraries, both within application functionality and for firmware and software updates", (c) "Cryptographic code or dependencies in the continuous integration/continuous delivery development pipeline". Covers IT and OT. "Discovery tools may not be able to identify embedded cryptography used internally within products ... Organizations should ask vendors for lists of embedded cryptography." Correlate with asset inventory, ICAM, EDR and CDM data. — [Factsheet](https://www.cisa.gov/sites/default/files/2023-08/Quantum%20Readiness_Final_CLEAR_508c%20%283%29.pdf)
- **38B [P]**, three discovery areas in a reference architecture: (1) code development pipeline: build a queryable database from the codebase, run queries for vulnerable algorithms, from CLI, IDE plugin, on-prem CI, or on each pull request; output in SARIF; (2) operational systems and applications: filesystem scanning sensors on Linux and Windows hosts, including scanning binaries "to discover algorithms that there might not be a source code for"; EDR integration; (3) transport protocols and network services: real-time scanning plus "passive" analysis of historical packet captures, across cloud, on-premises and remote-user segments. — [38B](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38b-preliminary-draft.pdf)
- **38B [P]**: tools "do not use a common format"; the guide defines preliminary common data elements (IP address, destination port, hostname, application-layer protocol, application software/OS/vendor as CPE 2.3 strings) so results can be normalised into enterprise dashboards. "It does not define a schema." Data-at-rest discovery (database protection, S/MIME, code signing, record integrity) is listed as future work. A CWE for quantum-vulnerable cryptography was submitted to MITRE. — same source
- **NCCoE FAQ [P-sum]**: inventory covers algorithms, protocols, keys, certificates, dependencies, data, libraries, hardware roots of trust and an agility assessment. Audit logs are a discovery source (cloud KMS and control planes, network/load balancers, OS/endpoints, identity providers, PKI/CA logs). Points to CycloneDX CBOM and the PQCC inventory workbook. — [NCCoE PQC FAQ](https://pages.nist.gov/nccoe-migration-post-quantum-cryptography/FAQ/)
- **CSWP39 [P]**: assets to inventory: "application codes, libraries, software, hardware, firmware, user-generated content, communication protocols, enterprise services, and systems". Vendors should supply "a comprehensive list of cryptographic components". — [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)

### Inferences
- QMAP stage 2's eight asset sources cover most of this. What QMAP lacks as named sources: **observed network traffic** (live and historical captures), **runtime and audit logs**, **OT/ICS devices**, **firmware-update paths**, **CI/CD pipeline components**, and **cloud/SaaS services not under IT control** found through traffic capture.
- QMAP does not record the non-technical data items federal inventories require: system categorisation, hosting model, vendor/COTS status, OS version, and data "time to live". The last one is the X in QMAP stage 4, so it is collected later in QMAP rather than in the inventory.
- QMAP's "record what the vendor states" for binaries matches US guidance, but 38B also scans binaries directly.
- QMAP's explicit "examined / not examined" marking and E0 unknowns are stricter than anything in US guidance, which acknowledges tool blind spots but gives no way to report them.
- QMAP says a CBOM "SHOULD be produced". M-26-15 expects a central CBOM, and CISA minimum-element guidance is due around March 2027; QMAP should track that.

### Gaps
- Whether CISA's ACDI/CDM pilot ran, and its results, was not found.
- Whether CISA's CBOM minimum-elements guidance has been drafted was not checked.

---

## 5. Does each address impact analysis of the swap itself (sizes, protocols, performance, interoperability)? How concretely?

### Takeaway
Hardly at all at method level. Policy documents mention larger sizes in one sentence each. The only concrete material is SP 1800-38C's lab findings, which are empirical lessons from pre-standard algorithms, not a checklist. No US document tells an organisation to trace objects through buffers, fields, encodings and length limits.

### Cited Findings
- **IR8547 [P]**: protocols: "In some cases, this will involve simply assigning an identifier for the new algorithm. In other cases, more significant changes will be required to accommodate the larger sizes of the PQC algorithms or as a result of the new algorithms having different interfaces." Hardware modules must handle "larger key sizes and different computational requirements". Applications require "adjusting to changes in key sizes and algorithm performance"; developers "need to refactor code, conduct extensive testing". Libraries must be "secure against side-channel attacks". No size tables, no method. — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **IR8547 [P]**: stateful hash-based signatures need "strict operational controls to track signature indices across distributed systems" and "are not intended for general use". ML-DSA-44's category drops to 1 "if an approved RBG with less than 192 bits of security is used". Pre-hash digest must match parameter-set strength. — same source
- **M-26-15 [P]**, Appendix A pros/cons table: ML-KEM "Larger overhead than classical" ECC; ML-DSA "~1–2 KB signatures can strain bandwidth in certain use cases"; SLH-DSA "Larger signatures (tens of KB), slower signing". Key management systems and HSMs "must be able to generate, store, and manage different types of keys". DLP tools "must be updated to recognize and properly handle PQC-protected data". — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **38C [P]**, concrete lessons (tested with Kyber/Dilithium/Falcon/SPHINCS+ drafts, 2023):
  - TLS 1.3: a client that sent a key share only for X25519+Kyber-512 while advertising other groups negotiated plain X25519 because the server lacked that hybrid group. "This was not a violation of the TLS 1.3 standard", but it was an unintended silent classical fallback.
  - TLS/SSH: implementations tracking different draft versions failed handshakes; ambiguous key encodings led to incompatible implementations; recommends versioned temporary identifiers.
  - QUIC: amplification protection and congestion control add round trips; initial RTT "would add 65 ms to the handshake". "Experimentation can sometimes reveal issues which theoretical intuition does not." Recommends measuring time-to-last-byte, not only handshake time.
  - X.509: "Falcon signature has variable size and caused some issues"; ASN.1 encoding differences for Dilithium keys (settled on OCTET STRING); PEM/DER edge cases needed special parsers; "Having OIDs to reference specification versions is critical."
  - HSMs: "No single vendor at this time has a complete offering of PQC algorithm support that has been validated"; one SPHINCS+ SHA2 variant failed cross-vendor verification.
  - TLS 1.2 excluded because retrofitting PQC "introduces downgrade concerns". IKEv2/IPsec, DTLS, MQTT, firmware signing and IoT were out of scope.
  - Overall: Kyber cost "is competitive" with elliptic curves and hybrid "would be practical for most use cases".
  — [38C](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38c-preliminary-draft.pdf)
- **CSWP39 [P]**: discusses protocol interoperability, integrity of algorithm negotiation, balancing strengths within a cipher suite, protocol complexity, and handling already-encrypted data and "already-signed documents" when an algorithm is replaced. Discussion paper, not a procedure. — [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **Factsheet, ACDI [P]**: no impact analysis content. — [Factsheet](https://www.cisa.gov/sites/default/files/2023-08/Quantum%20Readiness_Final_CLEAR_508c%20%283%29.pdf); [ACDI](https://cisa.gov/sites/default/files/2024-09/Strategy-for-Migrating-to-Automated-PQC-Discovery-and-Inventory-Tools.pdf)

### Inferences
- QMAP stages 3 and 6 and impact classes I1-I4 have no US government equivalent. This is QMAP's clearest addition, and section 9's claim to add "a full impact-class checklist" is supported.
- 38C supplies real examples for several QMAP classes: I3 (ASN.1, PEM/DER), I4 (QUIC amplification limits), I7 (handshake versus time-to-last-byte), I8 (silent fallback to X25519), I9 (draft-version mismatch, HSM cross-vendor failure), and a case QMAP's I1 wording should cover: **variable-length signatures** (Falcon), where "the new size" is a range, not a number.
- M-26-15's "~1–2 KB" for ML-DSA signatures looks too low: FIPS 204 signature sizes are about 2.4 KB to 4.6 KB **[M, not verified here]**. If confirmed, it illustrates QMAP stage 6's rule to take sizes from the defining standard, not secondary sources.
- QMAP section 9 maps SP 1800-38 to stages 2 and 9. Volume C is also relevant to stage 6 (I7-I9) as evidence, with the caveat that it pre-dates final FIPS 203/204/205.

### Gaps
- No US document found giving authoritative end-to-end size or limit tables for protocols.
- 38C per-protocol performance tables were not extracted, only the lessons-learned sections.

---

## 6. Position on hybrid; rollout ordering; validation/testing; evidence or assurance; deadlines

### Takeaway
Civilian guidance permits but does not require hybrid and calls it a temporary, costly stopgap; NIST will validate hybrids if one component is approved. Rollout ordering is by function (key establishment, then signatures) and by calendar date, not by engineering step. Assurance means FIPS 140-3/CMVP validation and plan reporting to OMB, not per-finding evidence.

### Cited Findings
**Hybrid**
- **IR8547 [P]**: hybrids hedge "against a cryptographic or implementation flaw", but "add complexity ... which can increase security risks and costs" and are "typically expected to be temporary measures that lead to a second transition". "NIST leaves the decision to each specific application." NIST "will accommodate the use of a hybrid key-establishment mode and dual signatures in FIPS 140 validation when suitably combined with a NIST-approved scheme". — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **IR8547 [P]**, mechanics: SP 800-56C generic composite Z' = Z||T followed by an approved KDF; NIST will update SP 800-56C so Z may come from FIPS 203 and so order may be reversed; "The order of the shared secrets will need to be specified at the protocol level". Allowed "even if T is derived from an unapproved source (including a disallowed algorithm)"; such a combination "can be FIPS 140-validated, even if other inputs are disallowed". Key combiner guidance is in SP 800-227. Dual signatures: all components must verify; accommodated "provided that at least one component digital signature algorithm is NIST-approved". — same source
- **IR8547 [P]**: running classical and PQC side by side with negotiation is **not** hybrid: "Such approaches are not considered hybrid solutions if each session only uses a single cryptographic algorithm." — same source
- **M-26-15 [P]**: hybrid "can be a useful tool ... however, because it introduces its own risks and complexities, agencies ... should perform a thorough evaluation of its tradeoffs, as it is an intricate and resource-intensive stopgap". Agencies "may choose to implement hybrid architectures". Describes TLS 1.3 hybrid key exchange (e.g. x25519 plus ML-KEM-768, secrets concatenated into the key schedule). — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **CSWP39 [P]**: hybrid "may lead to a second transition when the traditional algorithm is disallowed"; some implementations may keep the hybrid indefinitely if overhead is small. Treats "hybrid" and "composite" as the same at its level of discussion. — [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **CNSA [S]**: hybrid key establishment may continue during transition in certain protocols, with CNSA 2.0 algorithms present and preferred. CNSA 2.0 set: ML-KEM-1024, ML-DSA-87, AES-256, SHA-384/512, LMS/XMSS (single-tree, firmware and software signing only). Excluded: SLH-DSA, FN-DSA, HashML-DSA, HSS, XMSS^MT, smaller ML-KEM/ML-DSA parameter sets. — [postquantum.com](https://postquantum.com/cnsa-2-0/complete-guide/)

**Parameter and algorithm choice**
- **IR8547 [P]**: "NIST recommends using ML-KEM-768 as the default parameter set." NIST "does not expect to need to transition away from" symmetric standards; primitives with at least 128-bit classical security meet Category 1; 112-bit symmetric standards "will be disallowed in 2030". — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)

**Rollout ordering**
- **M-26-15 / EO14412 [P]**: key establishment first (2030), signatures second (2031), everything else by 2035. TLS 1.3 support is a prerequisite "not later than January 2, 2030". Fold PQC upgrades into "planned cloud migrations, software development lifecycles, and hardware-refresh schedules". — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **IR8547 [P]**: infrastructure such as PKI "would need to be updated to support the PQC algorithms before the applications themselves can migrate". "Ensuring backward compatibility and interoperability during the transition period is crucial." — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **M-26-15 [P]**: protocols should negotiate capabilities; "To avoid downgrade attacks, ensure that devices can be configured to use only acceptable algorithms." Algorithm choice "must be specified in external configuration files, not compiled into the application binary". — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **38C [P]**: support for old temporary identifiers "can be removed in a phased fashion". — [38C](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38c-preliminary-draft.pdf)

**Validation, testing, assurance**
- **IR8547 [P]**: classical and PQC algorithms "will coexist and be validated by NIST"; NIST is "revising Cryptographic Module Validation Program (CMVP) processes to accelerate the validation" as directed by EO 14412 (180-day task). SP 800-131A status terms: acceptable, deprecated ("may be used, but there is some security risk. The data owner must examine this risk"), disallowed, and **legacy use** ("may only be used to process already protected information (e.g., to decrypt ciphertext data or to verify a digital signature)"). — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **CSWP39 [P]**: CAVP algorithm validation "is a prerequisite for cryptographic module validation". — [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **M-26-15 [P]**: assurance is by plan submission and monitoring: plans to OMB/ONCD; dashboards to "track migration progress against agency timelines"; plan must include testing and deployment milestones for TLS 1.3, "A risk management strategy for the migration period", "An estimate of funding and personnel resources", "A third-party coordination plan", governance roles. A "PQC Technical Lead" oversees "inventory, algorithm selection, testing, and deployment". No test procedure is specified. — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **EO14412 [P-sum]**: NIST to run its own PQC migration pilot, complete by 31 Dec 2027; FAR Council proposed rules requiring covered contractors to comply with NIST FIPS including PQC FIPS by 31 Dec 2030, and vulnerability disclosure programmes covering use of non-FIPS algorithms. — [White House](https://www.whitehouse.gov/presidential-actions/2026/06/securing-the-nation-against-advanced-cryptographic-attacks/)
- **CNSA [S]**: NSS products need NIAP validation against Protection Profiles; CAVP testing for verify-only products; CMVP for signing or key encapsulation, reported as taking 12-18 months. — [postquantum.com](https://postquantum.com/cnsa-2-0/complete-guide/)

**Deadlines**
- 22 July 2026 (30 days): agencies name a PQC migration lead. [P-sum] — [EO 14412](https://www.whitehouse.gov/presidential-actions/2026/06/securing-the-nation-against-advanced-cryptographic-attacks/)
- About 22 Oct 2026 (120 days from 24 June): agency PQC Migration Plans due. [P] — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- 1 Jan 2027: new NSS acquisitions must be CNSA 2.0 compliant. [S] — [postquantum.com](https://postquantum.com/cnsa-2-0/complete-guide/)
- 2 Jan 2030: agencies support TLS 1.3 or successor (EO 14306, M-26-15). [P] — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- 31 Dec 2030: PQC key establishment for HVAs and high-impact systems; "as much quantum risk as feasible" mitigated; contractors FIPS-compliant (proposed). [P] — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- After 2030: **all** quantum-vulnerable public-key algorithms at 112 bits or more (ECDSA, EdDSA at 128+, RSA, finite-field and elliptic-curve DH/MQV, RSA key establishment) are "Deprecated after 2030, Disallowed after 2035". [P] — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- 31 Dec 2031: PQC digital signatures for HVAs and high-impact systems. [P] — same source
- 2035: full federal migration (NSM-10 target "remains in place"); classical public-key disallowed after 2035. The 2030-2035 window "does not alter the earlier deadlines". [P] — same source
- CNSA 2.0 by class (from FAQ v2.0; v2.1 reportedly dropped per-class dates) [S]: software/firmware signing prefer 2025, exclusive 2030; browsers/servers/cloud 2025, 2033; traditional networking 2026, 2030; operating systems 2027, 2033; niche equipment 2030, 2033; legacy replace by 2033. A second source gives "non-CNSA 2.0 equipment phased out by 31 Dec 2030; full quantum resistance mandated by 31 Dec 2031". These two accounts differ. — [postquantum.com](https://postquantum.com/cnsa-2-0/complete-guide/); [Quantum Computing Report](https://quantumcomputingreport.com/nsa-advises-immediate-acceleration-of-post-quantum-cryptography-transition-ahead-of-2027-cnsa-2-0-procurement-mandate/?noamp=mobile)
- Pending: NIST said on 3 Dec 2026 it "will soon release a revised and more aggressive deprecation timeline". [P-sum] — [NIST](https://www.nist.gov/pqc/nist-statement-implications-recent-research-cryptographic-security)

### Inferences
- The final IR 8547 is stricter than the 2024 draft: secondary coverage says the draft left 128-bit-and-above classical algorithms (e.g. RSA-3072) untouched until 2035, while the final deprecates every strength after 2030. I confirmed the final table; the draft comparison is from secondary coverage and memory.
- QMAP's stance on hybrid (record choice and reason; cite the combination specification; I10) agrees with NIST. NIST supplies the specific references QMAP should name: SP 800-56C composite, SP 800-227 combiners, and the rule that concatenation order is fixed at protocol level.
- NIST's distinction between hybrid and side-by-side negotiation is useful for QMAP: R3/R4 dual acceptance is coexistence, not hybrid.
- NIST's "legacy use" status is missing from QMAP. R5 ("receivers refuse the old form") and R6 should allow continued decrypt/verify of already-protected data where policy permits, otherwise R5 collides with I12.
- QMAP stage 9 checks (known-answer tests, boundary, negative, interoperability, downgrade, rollback) are far more specific than any US document. US assurance is validated modules plus programme reporting. QMAP I11 should name CAVP/ACVP and CMVP (FIPS 140-3) as the US validation route, and NIAP for NSS.
- No US document mentions rollback triggers, rehearsed rollback, receivers-before-senders, or making room before the algorithm change. QMAP P5, P6, P7 and R1 are additions, not restatements.

### Gaps
- IR 8547 draft-to-final change list was not found in a primary source; NIST's news item does not itemise changes.
- CNSA 2.0 dates need checking against the October 2026 FAQ.
- Whether CMVP process changes (due about Dec 2026) and the FAR proposed rule (due about Dec 2026) have been issued was not checked.

---

## 7. What does each leave out?

### Takeaway
US guidance is strong on who, what and by when, and thin on how at system level. Nothing covers object tracing, constraint analysis, evidence grading, reversible rollout, or per-step acceptance tests.

### Cited Findings
- **IR8547 [P]**: no stages, no inventory method, no test method, no size or limit data; defers application detail to future revisions of SP 800-131A, SP 800-52, SP 800-56C and PIV standards. — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **M-26-15 [P]**: excludes national security systems; gives no inventory schema, no test or acceptance criteria, no rollback guidance, no definition of "cryptographically agile" that can be tested; appendix is advisory. It cites IR 8547 at the draft URL because the final did not yet exist. — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **CSWP39 [P]**: a survey; its own abstract says it "highlights critical working areas that require additional consideration". No metrics are defined for the agility KPIs it proposes. — [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **38B [P]**: no schema ("It does not define a schema"), no prioritisation component (deferred), no data-at-rest discovery (future work), tied to named vendor tools. — [38B](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38b-preliminary-draft.pdf)
- **38C [P]**: used pre-standard algorithm versions and draft protocol specs; excluded TLS 1.2, IKEv2/IPsec, DTLS, MQTT, firmware signing and IoT. — [38C](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38c-preliminary-draft.pdf)
- **SP 1800-38 overall [P-sum]**: never progressed past preliminary draft; no plans for further drafts. — [NCCoE PQC FAQ](https://pages.nist.gov/nccoe-migration-post-quantum-cryptography/FAQ/)
- **Factsheet [P]**: three pages, pre-standard, no hybrid position, no testing, no deadlines. — [Factsheet](https://www.cisa.gov/sites/default/files/2023-08/Quantum%20Readiness_Final_CLEAR_508c%20%283%29.pdf)
- **ACDI [P]**: about reporting progress, not migrating; covers FCEB only; admits tool capability is unconfirmed. — [ACDI](https://cisa.gov/sites/default/files/2024-09/Strategy-for-Migrating-to-Automated-PQC-Discovery-and-Inventory-Tools.pdf)

### Inferences
- Absent from all US sources reviewed: flow tracing of cryptographic objects; buffer, field, length-prefix and encoding checks; evidence classes; "unknown" as a reportable result; coverage statements; rollback triggers; receiver-before-sender ordering; per-step exit criteria; independent reviewer separation; conformance levels.
- US sources also say little about signatures already archived or firmware already signed, beyond CSWP 39's remark that a mechanism "is required" and M-26-15's instruction to re-encrypt long-lived sensitive data.

### Gaps
- CNSA 2.0 FAQ omissions cannot be assessed without the primary text.

---

## 8. What US guidance has that QMAP lacks, and where it contradicts QMAP

### Takeaway
There is no direct contradiction on technical substance. The differences are that QMAP is per-system and silent on programme matters the US documents treat as mandatory, and that several QMAP references and assumptions are now out of date after June-December 2026.

### Cited Findings
Items present in US guidance and absent or weaker in QMAP v0.1:
- **Governance and funding**: named migration lead; CIO/CISO "Accountable for prioritization, risk acceptance, and resource allocation"; CFO role; "estimate of funding and personnel resources"; awareness and training. QMAP section 1 puts programme management out of scope. — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **Vendor and supply chain**: ask vendors for PQC roadmaps and embedded-cryptography lists; write PQC and agility into contracts; cloud shared-responsibility split; CISA product-category list. QMAP names "external parties" but has no procurement step. — [Factsheet](https://www.cisa.gov/sites/default/files/2023-08/Quantum%20Readiness_Final_CLEAR_508c%20%283%29.pdf); [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **Systems that cannot migrate**: prioritise for "replacement or decommissioning"; apply "compensating security controls as part of a zero-trust approach"; isolate and monitor. QMAP offers only "accept with a recorded reason". — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf); [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **Prerequisite protocol upgrade**: TLS 1.3 before PQC; TLS 1.2 not a PQC target because of downgrade exposure. QMAP R2 "Make agile" is generic. — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf); [38C](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38c-preliminary-draft.pdf)
- **Infrastructure before applications**: PKI, HSM/KMS, identity credentials (PIV), libraries first. QMAP orders "by dependency" without naming these layers. — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **Validated modules as the assurance route**: CAVP then CMVP/FIPS 140-3; hybrids validatable. QMAP I11 is generic. — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **Algorithm status vocabulary**: acceptable / deprecated / disallowed / legacy use. QMAP has only "quantum-vulnerable" and priority classes. — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **Runtime and network discovery, OT/ICS, binaries scanning, common output format, dashboards, continuous monitoring**. — [38B](https://www.nccoe.nist.gov/sites/default/files/2023-12/pqc-migration-nist-sp-1800-38b-preliminary-draft.pdf); [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **Pilot phase** before prioritised migration, with plan refinement from lessons learned. QMAP has "limited population first" inside stage 8 but no pilot stage. — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **Agility mechanisms named**: provider-style libraries, configuration-driven algorithm choice, negotiation fields, agile KMS/HSM; agility KPIs (time, cost, ease). QMAP's stage 10 "agility check" has no stated measure. — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf); [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **Default parameter recommendation**: ML-KEM-768 (civilian) versus ML-KEM-1024 and ML-DSA-87 only (NSS). QMAP stage 5 asks for "the policy or regulation that sets" the level but does not warn that the two US regimes differ. — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf); [postquantum.com (S)](https://postquantum.com/cnsa-2-0/complete-guide/)

Points of tension with QMAP:
- **Threat model.** QMAP defines Z only as the CRQC year. US statements of 2-3 Dec 2026 say non-quantum advances (AI-assisted mathematics) affect "some cryptography in use" and NIST will tighten deprecation dates. A CRQC-only Z no longer captures the stated US risk picture. — [CISA joint statement](https://www.cisa.gov/news-events/news/joint-statement-recent-advances-cryptographic-and-cybersecurity-capabilities); [NIST statement](https://www.nist.gov/pqc/nist-statement-implications-recent-research-cryptographic-security)
- **Class C timing.** QMAP: live-authentication signatures "can be replaced closer to Z". IR 8547: signature migration "is also urgent" because of coordination effort; federal deadline is 2031. — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **Class D.** QMAP calls symmetric and hash review "only sketched". IR 8547 is specific: 128-bit and above is fine; 112-bit symmetric is disallowed in 2030; SHA-1 disallowed in validated modules after 2030; SHA-224 and SHA3-224 collision resistance falls below Category 1. — [IR 8547](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- **M-26-15 oddity.** Appendix A ends its quantum-vulnerable table with "Symmetric-key-based protocols should also be avoided." This conflicts with IR 8547's position on symmetric cryptography and is unexplained; possibly a drafting error. — [M-26-15](https://www.whitehouse.gov/wp-content/uploads/2026/06/M-26-15-Execution-of-the-Migration-to-Post-Quantum-Cryptography.pdf)
- **Risk versus difficulty.** QMAP P3 separates them; CSWP 39 uses migration cost and ease as prioritisation inputs; M-26-15 ties sequencing to refresh cycles and commercial availability. — [CSWP 39upd1](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.39-upd1.pdf)
- **QMAP section 9 table** is stale: omits FIPS 206/HQC status, SP 800-227, EO 14412, M-26-15, CNSA 2.0; lists CSWP 39 without "upd1"; describes SP 1800-38 without noting it is an abandoned preliminary draft. — [NCCoE PQC FAQ](https://pages.nist.gov/nccoe-migration-post-quantum-cryptography/FAQ/)

### Inferences
- QMAP could keep programme management out of scope but should state the inputs it needs from the programme level: the deadline set, the mandated algorithm profile (civilian FIPS versus CNSA 2.0), and the validated-module requirement.
- For O-3 (default Z): US federal practice implies planning dates of 2030 (key establishment), 2031 (signatures) and 2035 (everything), with tightening announced. A QMAP default later than 2030 for class A would be out of step with US policy.
- For O-7 (proportionality): 38B's worked scenario is a 1,000-person business using three discovery prongs; it could serve as a reference point for a reduced path.
- QMAP's requirement to resolve Unresolved findings before execution may conflict with fixed federal dates. US guidance handles this with risk acceptance by the CIO/CISO and reporting to OMB; QMAP's "explicitly accept" path covers it, but the plan stage could require a statement of which mandated deadline each acceptance is traded against.

### Gaps
- The CNSA 2.0 October 2026 FAQ may contain positions on hybrid, timelines or validation that differ from the secondary summaries used here.
- The forthcoming NIST revised deprecation timeline is not yet published, so any comparison of QMAP's Z against NIST dates is provisional.
- The Department of War PQC Strategy (April 2026) and its October 2026 memo and implementation plan were found listed but not read.
