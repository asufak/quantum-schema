# Public GitHub repositories for PQC migration, compared with QMAP v0.2

Assessed 7 December 2026. Twenty repositories. Compared against `docs/QMAP-v0.2.md` features:

- (a) trace each cryptographic object through code, storage and network to every size limit
- (b) 14-class impact checklist with size and encoding arithmetic
- (c) graded evidence, weakest-link status, mandatory coverage statement, no AI self-upgrade
- (d) dispositions per use
- (e) fixed rollout sequence with rollback triggers and a measured adoption gate
- (f) validation checks
- (g) conformance levels

## How this was gathered, and its limits

- The GitHub REST API returned 403 (rate limit already used up for this IP) on every call. No API metadata or recursive file tree was obtained.
- Instead: `raw.githubusercontent.com` for READMEs, docs and selected source files; the public repository HTML page for stars, forks, watchers, commit count, licence and top-level listing; the public `commits.atom` and `releases.atom` feeds for dates and releases; public HTML directory pages for a few sub-directory listings.
- "Last commit" below is the newest entry in the commits feed, not the API `pushed_at`. Primary language is inferred from the file listing and README, not from GitHub's language statistic.
- Nothing was cloned, installed or run. No tool's output was reproduced. Every statement about behaviour comes from the project's own text unless marked **source read**.
- "Read" means I read the file. "Skimmed" means headings plus keyword search. "Not read" is stated where relevant.
- Downloads are under `/private/tmp/claude-502/s/820638099674/scratchpad/repos/<owner>__<repo>/`.

## Second pass: source inspected in local clones

After the first pass, shallow clones became available under `external_repos/<owner>__<repo>/`. I searched and read source there (read-only, nothing executed). Paths below are relative to each clone. This section overrides the per-repository notes where they differ; the per-repository notes were written from READMEs and docs.

### What each repository does with PQC object sizes

Search: the FIPS byte counts (3309, 2420, 4627, 1088, 1184, 1568, 3293) in non-test source, and limit terms (`varchar`, `varbinary`, `@Column`, column width, max header, cookie limit, MTU, initcwnd, congestion window) in code files across all 27 clones.

**Result: no repository compares a PQC size with a buffer, column or limit that it discovered in the target system. No repository does data-flow from a cryptographic object to a sink.** The limit-term search matched code in only three places: `bjornaer__kyberpunk/crates/kyberpunk-scan/src/size.rs` (warning strings), `Arpan0995__pqc-migration-readiness/auditor/.../report/MigrationPlan.java` (plan text), and `mvdmanish4__pq-inventory/internal/collect/ike/groups.go:110` (a comment about path MTU for IKE).

| Repo | Where the numbers are | What is done with them |
|---|---|---|
| Arpan0995/pqc-migration-readiness | No PQC sizes in auditor source (only in agility-provider tests). Classical widths in `auditor/src/main/java/org/pqcreadiness/auditor/rules/FragilityRules.java:23-24` | **Heuristic match, no arithmetic.** `scan/DetectionVisitor.java:91-97` (`ByteBuffer.allocate`) and `:100-112` (`new byte[C]`) call `sentinelSize` (`:155-162`), which accepts only an `IntegerLiteralExpr` whose value is in the sentinel set. A named constant is not resolved here. The signal is keyed by enclosing scope and merged onto crypto findings in the same scope (`scan/Scanner.java:160-167`). Weight 1.5 in `score/ScoreModel.java:30`. Fixed text in `report/Explanations.java:59`: "A fixed-size buffer nearby will not hold multi-KB PQC artifacts." F2 has a weight (`ScoreModel.java:31`) and text (`Explanations.java:60`) but no detection code. |
| bjornaer/kyberpunk | `crates/kyberpunk-scan/src/size.rs` | **Data table plus fixed warning.** `impact()` returns before/after bytes per rule ID. Emitted in JSON at `report.rs:46`, as note text at `report.rs:105`, and aggregated as "What grows after migration" in `org.rs:150, 230`. No limit is looked up. |
| TANTIRA/pqc-anything | `src/plan.rs:202` | **One advisory string** in the signature plan steps: "Size effects: an ML-DSA signature is 2420 to 4627 bytes and its public key 1312 to 2592 bytes; check the fields, headers and storage that hold them." Nothing else. (Missed in the first pass.) |
| quantakrypto/pqc-tools | `packages/core/src/detectors/pqc-parameter.ts:90-101`; `packages/sieve/src/sizes.ts`; `packages/qprobe/src/clienthello.ts`, `mlkem768.ts:22` | **Three unrelated uses, none about limits.** (1) A detector that flags a literal ML-KEM size next to a different advertised level (a mislabelled parameter set). (2) FIPS size tables to check that an implementation under test emits correct lengths. (3) Building a well-formed 1184 + 32 byte key share for the TLS probe. |
| Nextron-Labs/KEMtrail | `src/tls/codepoints.rs:89-94`, `src/tls/keyshare.rs`, `src/ssh.rs:443` | **Wire-format lengths for probing.** Separately, `src/assess.rs:940-969` implements the large-ClientHello finding: a probe is "large" if its ClientHello is over 1000 bytes (`:942`); the finding fires when every large probe failed at transport level while a small one got a TLS answer (`:957`). This is a measured threshold failure on the real path, the only one in the set. |
| mvdmanish4/pq-inventory | `internal/collect/ike/groups.go:57, 79-80` | **IKE key-exchange payload lengths** for the IKEv2 probe. Not impact analysis. |
| xuxu298/PQCAnalyzer | `src/scanner/pq_probe.py:57` | **One constant** (1216-byte key share) for the TLS probe. Other hits are benchmark tests. |
| g1mn/pqproof | Tests and golden evidence files only | **None in analysis code.** |
| StanimirTenev/qrp-mcp | `tests/_pqc_material.py:25-26` | **Test fixtures only.** |
| cbomkit/sonar-cryptography | `enricher/src/main/java/com/ibm/enricher/algorithm/SHA3Enricher.java:53` | **Coincidence:** 1088 is the SHA3-256 block size in bits. Other hits are test files. |

### Auto-rewriters: how the rewrite is done

- **Savaid-Khan-Official/Quantum-Migration-Toolkit.** `engine/patch/AutoRemediator.hpp` (header-only, like the rest of the engine).
  - Apply path: copy the original to `<file>.qm_apply_backup` (`:319-328`), write the LLM's replacement, then `compile_check` (`:345`). On failure, restore and record as rejected (`:346-352`).
  - The check is syntax only (`:440-485`): `python -m py_compile`, `node --check` (JS; the comment says TS falls back to the same), `clang -fsyntax-only` or `gcc -fsyntax-only`, run through `std::system`.
  - If no checker is on PATH the patch is **applied anyway** with a warning: "applied but NOT compile-verified" (`:356-360`).
  - Divergent AI fixes for the same function are reported, not silently overwritten (`:125`).
  - No test execution, no check of data or peer compatibility. No LICENSE file in the clone.
- **bjornaer/kyberpunk.** `crates/kyberpunk-scan/src/fix.rs:1-5`: "Only TLS curve / group lists are edited: X25519MLKEM768 goes first, the existing curves stay as fallback... Everything else (RSA/ECC library code) changes key and data formats, so it is never rewritten; `fix` prints the matching recipe instead."
  - Tree-sitter locates the literal list (`:21-33`, `walk` at `:68`); edits are insertions at byte offsets (`:13-18`); output is a diff (`:190`).
  - `go_mod_too_old` (`:154-158`) warns when the module's Go version cannot negotiate the group, so the edit would have no effect.
  - This is the most conservative rewriter: additive, fallback kept, and it refuses the format-changing cases on principle.
- **DrCintas/quantum-safe.** There is no rewrite code. `skills/quantum-safe/scripts/pqc_scan.py` (935 lines) is a regex scanner: a `Rule` class compiling patterns (`:118-142`), suppression patterns, secret redaction (`:481-498`), a file-size cap (`:614`). It contains no size-limit logic. All rewriting and all size checks are done by the agent following `SKILL.md`; safeguards are instructions, not enforcement.
- **TANTIRA/pqc-anything** (also rewrites). `src/fix/mod.rs:1`: "one deterministic, additive edit for one finding". Codemods in `src/fix/codemods.rs`, judged by `src/fix/judge.rs` before anything is written.

### How "evidence" is defined and graded

- **XiantingWu/PQCensus.** `src/quantumguard/models.py:27-31`: `Confidence` is HIGH, MEDIUM, LOW, UNKNOWN; `Purpose` includes UNKNOWN (`:16-24`).
  - The Python analyzer assigns HIGH or UNKNOWN from which API shape matched (`analyzers/python.py:139-141, 166-196`). The text analyzer for other languages is always LOW (`analyzers/textual.py:113`).
  - Abstention is real: `migration/engine.py:37-42` sets `target_class = "unknown"` with the note "Cryptographic purpose is UNKNOWN; QuantumGuard intentionally abstains from an algorithm recommendation."
  - **The migration plan is a fixed template.** `migration/engine.py` is 94 lines. `deployment_ordering` (`:68-74`), `rollback_considerations` (`:75-78`) and `verification_steps` (`:79-84`) are the same hard-coded strings for every finding, for example "Keep a bounded compatibility rollback while validating interoperability." Only targets, constraints and unknowns vary. The README's "migration planning" is therefore boilerplate attached to each finding, not analysis of the system. The whole analysis code is about 1,350 lines.
  - Confidence is the analyzer's own label. There is no independent check and no weakest-link rule.
- **g1mn/pqproof.** Analysis code is in `pqlite/` (about 8,100 lines; comments and labels are in Korean).
  - Each location gets a row status ranked `block > review > allow > comment > check > scope > info` (`pqlite/rules.py:160`).
  - "review" is forced where the tool cannot resolve something: an unreadable key or an unresolved public-key API (`rules.py:488, 511`), a composite signature (`:476, 509`), or an allowlisted line that sits on a write path, which a person must confirm (`:533, 558`). Unresolved items are counted separately (`:597`).
  - Checks end as pass, fail or undecided; for example the TLS check is undecided when the probe measurement cannot be trusted (`rules.py:787-792`).
  - Evidence is a JSON receipt with a fixed schema (`pqlite/receipt.py:96-124`), an identifier that is the SHA-256 of the canonical receipt (`:347`), a hash per artefact (`:423, 433`) and a tree hash of the inputs (`:508`). Verification recomputes these and re-derives the verdict (`:557, 692, 1096`).
  - Grading is by the tool's deterministic rules. A person enters only through the allowlist, with a recorded reason.
- **TANTIRA/pqc-anything.** `src/gate/rules.rs:47-51` defines `Verdict { Allow, Deny, Ask, Error }`.
  - The verdict is the minimum reason code over all rule groups, with codes ordered E, then D, then A (`rules.rs:152-157`): any E code gives Error, else any D code gives Deny, else any A code gives Ask, else Allow. This is a weakest-link rule, the same shape as QMAP 4.2.
  - What could not be read is carried as `not_assessed` on the result (`src/gate/mod.rs:64, 876`) and feeds the rules (`rules.rs:358, 787`).
  - Observed posture is an ordered scale: `Classical < PqOffered < PqPreferred < PqRequired` (`src/model.rs:45-49, 253`). Witness readings are capped by kind (`src/witness/mod.rs:332-350`).
  - Upgrading an expectation needs a named approver in the base configuration; the agent cannot supply one through MCP.
- **StanimirTenev/qrp-mcp** (not asked for, but relevant): the coverage block is built in `src/qrp_mcp/coverage.py` (`out_of_scope_by_design` at `:260`, the skipped-by-type and `not_examined` accounting at `:494-498`); the planted control is `src/qrp_mcp/control.py`.

### Effect on the conclusions

- Headline finding 1 is confirmed from source, and is now stronger: it rests on a code search of all clones, not on READMEs.
- Arpan0995's F1 is weaker than its documentation suggests. The docs say "in same method as (or dataflow-adjacent to)"; the code matches integer literals only and attaches by enclosing scope. `private static final int SIG_LEN = 256; new byte[SIG_LEN]` would not be caught by `sentinelSize`.
- PQCensus drops in the ranking: its plan content is static text.
- pqc-anything has one size sentence; it stays "none" for impact analysis in substance.
- Ranking of the closest repositories is unchanged.

### Extra clones (not on the original list of twenty), briefly

- `cbomkit/sonar-cryptography`: the detection engine behind cbomkit; SonarQube AST rules with Java, Python, Go and C# modules and an `enricher` that fills in algorithm properties. Inventory only.
- `cbomkit/cbomkit-theia`: Go tool that finds certificates, keys and secrets in container images and directories and writes a CBOM. Inventory only.
- `csnp/cryptodeps`: Go scanner of dependencies, separating crypto the code calls from crypto merely available. Inventory only.
- `qubitac/AC-Scanner`: Python and shell scripts wrapping OpenSSL and SSH probes, with a CBOM writer. README not read beyond the banner.
- `neoground/pqcheck`: Python tool using the local OpenSSL and OpenSSH clients to observe real handshakes for HTTPS, SSH and mail; reports key exchange, signature and fallback separately. Probe only.
- `usnistgov/nccoe-migration-post-quantum-cryptography`: documentation source for the NCCoE project, not a tool.
- `CycloneDX/specification`: the CBOM schema. Not examined.
- None of these contains size-limit analysis in code (same search).

## Headline findings

1. **No repository traces a cryptographic object to a size limit and computes whether the new size fits.** That is QMAP (a) plus the arithmetic in (b), and it is the planned tool. Nothing read here does it.
2. Three repositories come part of the way:
   - `Arpan0995/pqc-migration-readiness` flags literal buffer sizes equal to classical key or signature widths next to Java crypto code (rule F1, implemented). Its rule for database column widths and fixed-width wire formats (F2) is specified but not implemented.
   - `bjornaer/kyberpunk` attaches a before/after byte count and a fixed warning text to each finding, from a hard-coded table per rule. It does not look for the limit.
   - `DrCintas/quantum-safe` tells the agent, in prose, to check column widths, cookie and header limits, and gives the numbers. The check is done by the LLM, not by code.
3. Evidence discipline (c) is the area where several small projects are ahead of typical scanners: `StanimirTenev/qrp-mcp` (coverage block inside the CBOM), `TANTIRA/pqc-anything` (allow / ask / deny / error, "not assessed" list), `g1mn/pqproof` (recomputable evidence, "undecided"), `Nextron-Labs/KEMtrail` (evidence strength, "inconclusive, never negative"), `mvdmanish4/pq-inventory` (guidance versus inference), `cloudflare/crypto-discovery-prompts` (confidence rule, "try to prove yourself wrong").
4. No repository defines dispositions comparable to (d), an adoption-gated rollout sequence comparable to (e), or conformance levels (g). The nearest things to (e) are ordering principles in `DrCintas/quantum-safe` ("readers accept old and new; writers switch; old algorithms removed last") and a one-line plan model in `XiantingWu/PQCensus`.
5. Most of these repositories are days old. Eleven of twenty had their first visible commit or burst of commits between 1 and 6 December 2026, after the NSA advisory of 2 December 2026 that several of them cite. Maturity is low across the set, with `cbomkit/cbomkit` the main exception.

---

## Per-repository notes

Format: metadata; claim; what it does; method; impact analysis; evidence; rewrite; hybrid, rollout, validation; agent integration; maturity; QMAP overlap.

### 1. XiantingWu/PQCensus

- **Metadata:** 264 stars, 1 fork, 0 watchers, 1 commit (5 Sep 2026). Apache-2.0. Python. No releases. Tests directory with about 30 test files (listing seen, not read). No CI workflows (README says so).
- **Stars look inflated.** 264 stars against 1 fork, 0 watchers, a single commit, no release and no PyPI package is not a normal ratio. The README itself says "No GitHub Release or PyPI release is authorized."
- **Claim:** "Evidence-grounded cryptographic inventory and post-quantum migration planning for software repositories."
- **Does:** Python AST analysis of Python code (stable); token matching for JS/TS, Go, Java, Rust, C/C++ (declared experimental, low confidence). Outputs JSON inventory, CycloneDX 1.7 CBOM, SARIF 2.1.0, a migration-plan JSON. Baseline and diff. Source lives under `src/quantumguard/` (renamed project); `src/pqcensus/` is a thin alias.
- **Correction from source:** the plan fields below exist, but they are identical hard-coded strings for every finding (`src/quantumguard/migration/engine.py:68-84`). See "Second pass".
- **Method:** one paragraph in `docs/PQC_MIGRATION.md`: "Plans model `legacy -> abstraction -> negotiation -> hybrid/dual -> PQ-preferred -> legacy retirement`. They include affected path, compatibility constraints, abstraction changes, deployment ordering, rollback limits, verification steps, confidence, and unresolved unknowns. Verifiers/readers are deployed before signer/writer cutover." I did not read the migration module to check the plan JSON contains these.
- **Impact analysis:** none. README only says candidate targets "still require validation" for "message size".
- **Evidence:** per-finding analyzer and confidence. Central rule: "`UNKNOWN` purpose does not receive an automatic PQC migration target." TLS key-share group reported as `UNKNOWN` because the Python stdlib cannot observe it. Limits section records skipped files.
- **Rewrite:** none ("not a drop-in code patch").
- **Agent integration:** none.
- **Maturity:** large amount of governance and release-process text for a one-commit project (GOVERNANCE, SUPPORT, ROADMAP, release fingerprinting). Benchmarks are self-described as "corpus-specific and author-curated" (26 synthetic cases, 6 call sites, 2 repositories). Reads as AI-assisted boilerplate around a real but small Python analyzer.
- **QMAP overlap:** (c) partly (abstain on unknown purpose, confidence). (e) in one sentence. Nothing on (a), (b), (d), (g).

### 2. mpaymenremora/QuantumSeal

- **Metadata:** 51 stars, 4 forks, 544 commits, last commit 30 Aug 2026. MIT. Rust CLI (std only) plus TypeScript viewer. 7 releases in feed (latest v0.6.0). Tests and CI directories present.
- **Claim:** "Post-quantum migration workbench: inventories cryptographic indicators in source/config files, assigns migration priorities, and emits a CryptoBOM."
- **Does:** lower-cases each line and matches a static table of names (`src/rules.rs`, not read; `docs/RULES.md` skimmed). Scores each component 0–100 from risk class plus occurrence and file counts. Emits its own JSON format `quantumseal-cbom/1` (not CycloneDX). Diffs two scans.
- **Method:** six-step loop in the README: baseline, triage, migrate (by hand), re-scan and diff, CI gate, refresh baseline.
- **Impact analysis:** none.
- **Evidence:** strong disclaimers ("A finding means a known cryptographic *name* appears on a line", "Absence of a finding is **not** evidence of safety"). No grading.
- **Rewrite, hybrid, rollout, validation, agent integration:** none.
- **Maturity:** honest about being a text matcher. 544 commits for a line-matcher with themed prose ("Signal-to-orbit", "Flight plan") suggests heavy AI-generated churn. Classifies MD5/SHA-1 as "quantum-relevant" and TLS as `high_shor`, which is coarse.
- **QMAP overlap:** stage 2 inventory only, at the weakest level. The "absence is not evidence" wording matches QMAP 4.1 rule 2.

### 3. DrCintas/quantum-safe

- **Metadata:** 160 stars, 27 forks, 2 watchers, 4 commits (all 5 Dec 2026). MIT. Markdown skill plus one Python scanner and one shell script. 1 release (v1.0.0). Tests for the scanner and package; CI directory present.
- **Stars:** 160 in two days with 27 forks. Forks are in proportion, and the author advertises a social-media account, so this looks like audience reach, not obvious inflation. Not verifiable.
- **Claim:** "Agent skill that migrates any codebase to post-quantum cryptography ... without breaking it. Finds weak crypto, fixes it, verifies with tests and TLS checks."
- **Does:** `SKILL.md` (read in full) instructs a coding agent through an 11-step checklist. `scripts/pqc_scan.py` is a regex scanner (not read; README says stdlib only, read-only, redacts secrets). `scripts/check_tls.sh` checks the negotiated TLS group with OpenSSL 3.5+. Output is `QUANTUM_SAFE.md` and code changes made by the agent.
- **Method:** yes, the most complete of the agent skills. Steps: 0 preflight (clean tree, baseline tests), 1 inventory, 2 plan (priority by data lifetime), 3 crypto module with algorithm IDs, 4 key exchange, 5 data at rest, 6 symmetric and hash clean-up, 7 signatures and tokens, 8 verify, 9 lock in rules in `CLAUDE.md`, 10 report. Per finding the agent decides: "**migrate now**, **hybrid**, **make agile and wait** (`TODO(pqc)`), **leave as is** (with reason) or **outside repo**".
- **Impact analysis:** yes, as text for the LLM, with numbers. No code does the check.
  - `references/testing.md` line 62: "**DB columns:** `VARCHAR(255)` / `VARBINARY(512)` columns that store keys, signatures or ciphertext headers will overflow (ML-DSA-65 sig 3,309 B; ML-KEM-768 ciphertext 1,088 B; base64 adds ~33%). Write a migration that widens them (`TEXT`/`BYTEA`/`VARBINARY(MAX)`) and list it for the user to run."
  - line 63: "**HTTP:** cookies (~4 KB each), header buffers (nginx 8 KB lines by default, Node 16 KB total, many LBs/CDNs 8–32 KB), URL lengths for signed URLs."
  - line 64: "**Messages:** Kafka/SQS/SNS/PubSub size limits, gRPC max message size, JWT in query strings."
  - line 65: larger ClientHello and middleboxes; UDP/DTLS/QUIC fragmentation.
  - `references/tokens-certs-signing.md` line 35: "an ML-DSA-65 signature is 3,309 bytes (~4.4 KB base64url). Check cookie limits (~4 KB per cookie), header limits (nginx default `large_client_header_buffers 4 8k`, Node `--max-http-header-size` 16 KB, ALB/CDN limits)".
  - `SKILL.md` step 7: "an ML-DSA-65 JWS is ~4.5 KB base64 and won't fit in a 4 KB cookie".
  - `references/algorithms.md` has a size table (ML-KEM-768 1184/2400/1088/32; ML-DSA-65 1952/4032/3309).
- **Evidence:** findings are "**candidates**: open the file and confirm each one". Report template has "Still classical, and why" and "Outside the repo". No grading scheme; no rule stopping the agent from confirming its own findings.
- **Rewrite:** yes, by the agent. Safeguards are instructions: baseline tests before the first change and after every change; revert a change that breaks a passing test; never touch live keys; one concern per change; risky switches behind config; never push or deploy unasked; re-encryption only as a separate resumable job the user schedules.
- **Hybrid, rollout, validation:** hybrid by default for key exchange. Ordering principle: "Readers accept old and new formats; writers switch; old algorithms are removed last" and "Verify dual, sign new." Validation: round-trip tests, old-format data still decrypts, unknown algorithm IDs fail closed, live TLS check, size checks. No adoption measurement, no rollback trigger, no gate before removal.
- **Agent integration:** `SKILL.md`, Claude Code plugin manifest, rules block for `CLAUDE.md`/`AGENTS.md`.
- **Maturity:** four commits, two days old. Content is careful and technically current. It is a prompt, so results depend on the model.
- **QMAP overlap:** (b) I1, I3, I4, I13 covered in prose with correct arithmetic; (d) roughly (five decisions, close to QMAP's six); (e) the accept-before-produce order; (f) partly. Missing: (a) as a procedure, (c), (g), adoption gate.
- **Has that QMAP lacks:** concrete default limits for common infrastructure (nginx, Node, cookies, queues); `TODO(pqc)` markers at the exact line; lock-in rules for future agent sessions.

### 4. g1mn/pqproof

- **Metadata:** 11 stars, 3 forks, 165 commits, last commit 6 Dec 2026. MIT. Python and shell. 10+ releases (latest v0.12.0, 3 Dec 2026). Tests, CI and fuzzing directories present. `DESIGN.md` is 92 KB, `ASSURANCE.md` 39 KB (first part of DESIGN read; rest skimmed).
- **Claim:** "Offline check that a post-quantum (PQC) migration is complete: the same rules judge the code before and after, with evidence anyone can recompute."
- **Does:** takes two trees (before, after). Runs a CBOM scan and a line-rule scan on both, counts classical lines left, compares changed files for TLS weakening, optionally probes TLS targets. Eight checks give one verdict. Writes `receipt.json` with hashes; `--verify` recomputes them. Also checks Korean KpqC implementations against reference KATs without running them.
- **Method:** not a migration method. It is a completion check (QMAP stage 9).
- **Impact analysis:** none found.
- **Evidence:** strong. Check results are pass, fail, undecided, needs review, or not applicable. Example: `b-tls` is undecided when "the code shows a TLS server but no `TLS_TARGETS` were given". Allowlist entries need a recorded reason. "No AI model in the verdict." Evidence hash over inputs and outputs.
- **Rewrite:** none here (a sibling repo `g1mn/pq-proof` is the agent; not assessed).
- **Hybrid, validation:** checks the negotiated hybrid group, whether an old client is accepted or refused (`CLASSIC=allow|deny`), minimum NIST category 3.
- **Agent integration:** none in this repo; designed to judge an agent's output.
- **Maturity:** hackathon origin, stated openly. Extensive specification. Single author.
- **QMAP overlap:** (c) and (f). Close to QMAP's "hidden-dependency check" and non-upgrade check.
- **Has that QMAP lacks:** a recomputable evidence file format with a hash and a verify command; a "TLS got weaker" check on the diff.

### 5. TANTIRA/pqc-anything

- **Metadata:** 5 stars, 0 forks, 288 commits, last commit 4 Dec 2026 (20 newest commits within one day). Apache-2.0. Rust. 4 releases (v0.1.3). Tests, CI, npm wrapper. An 84 KB design spec under `docs/superpowers/specs/` (skimmed).
- **Claim:** "A referee, in development, for post-quantum cryptography migrations done by coding agents."
- **Does:** `scan` (rule-based source and config inventory, 8 languages, CBOM 1.7 and SARIF), `probe` (TLS/SSH handshake), `pcap`, `plan <id>`, `check <id>`, `fix <id>` (five codemods that add the PQ option beside the classical one), `gate` (verdict on a change).
- **Method:** a four-stage flow: 1 map, 2 move the wire to hybrid TLS 1.3, 3 protect stored data with AES-256, 4 build crypto agility. Each finding carries a tier (1–5 urgency) and a stage.
- **Impact analysis:** none found (searched README, skill and design spec for size terms).
- **Evidence:** the strongest gate design in the set.
  - Verdicts: allow, deny, ask, error. "When it cannot judge at all, it returns an **error**, never a silent pass."
  - "`Not assessed` lists what the tool could not judge, and why... a file in it is not a pass."
  - "**Only what is observed counts.** New post-quantum code in the source is not a migration, and legacy code that is gone from the source is not a fix."
  - "**Two moments of judgement.** Before merge, the gate runs a check on the build and says it is capable. After deployment, the probe says the real endpoint does it. The tool never claims the second from the first."
  - Witnesses: scripts under protected paths that the gate runs against the built head (kinds: `handshake`, `client`, `file`, `command`). A `command` witness is capped below the tool's own observation.
  - Control files are read from the merge base, so a change cannot edit the rules that judge it. A change that edits them gets no better than `ask`.
  - Approvals are named: `--approved-by NAME@COMMIT`, from an `approvers` list.
- **Rewrite:** `fix` makes one small additive edit, judged before it is written; rejected edits write nothing; MCP `fix` never writes. `plan` returns who may do the change: `agent`, `agent-side-by-side`, `manual-only`, `needs-classification`, `no-change`.
- **Hybrid, rollout, validation:** side-by-side is valid for key exchange; "for signatures it is progress but still debt, until the verifier refuses the old kind". Ratchet: existing debt never blocks, regressions do. Target dates per asset.
- **Agent integration:** MCP server (6 tools), `SKILL.md`, Claude Code plugin, `setup` for five agents. Every MCP result is marked `untrusted`.
- **Maturity:** three days old, 288 commits, 5 stars. README says recall is 257 of 258 on its own labelled corpus. Lists its own limits in detail. Witnesses do not run on Windows.
- **QMAP overlap:** (c) strongly (ask/deny/error maps to Conditional/Unresolved; human approval of every raised expectation maps to "no self-upgrade"); (f); part of (e) (the ratchet is like R6 held in CI). Nothing on (a), (b), (d), (g).
- **Has that QMAP lacks:** tamper-resistant control files; witness kinds with a ceiling on how much each can prove; eligibility classes for agent work.

### 6. Arpan0995/pqc-migration-readiness

- **Metadata:** 13 stars, 14 forks, 95 commits, last commit 1 Dec 2026. Apache-2.0. Java (JavaParser). 6+ releases (v1.5.0, on Maven Central per README). CI, tests, case studies, JMH benchmarks.
- **Stars:** 14 forks against 13 stars is unusual; the README asks for stars. No conclusion drawn.
- **Claim:** "Static auditor estimating post-quantum (PQC) migration effort for Java codebases: detects quantum-vulnerable JCA usage and structural fragility, with a runtime crypto-agility layer".
- **Does:** syntactic AST scan of Java source (no build needed) for JCA entry points, with constant propagation within and across files. Emits JSON, Markdown and SARIF with ranked hotspots, a difficulty score, an effort tier, and an ordered migration plan with engineer-hour ranges. A separate `agility-provider` library offers classical, hybrid and PQC-only modes with negotiation and audit logging.
- **Method:** a research design, not a migration process. Hypothesis H1: a score from API usage plus "structural fragility indicators" predicts effort better than counting call sites. Weights are pre-registered. Phase 2 (correlation against measured effort) is "deferred, not started".
- **Impact analysis:** yes, the closest thing to the planned tool, but narrow.
  - `docs/research/02-detection-rule-catalog.md` line 22: "Sentinel constants for fragility detection: `32, 64, 65, 70, 72, 91, 128, 256, 294, 384, 512` appearing as buffer sizes / column widths / length checks near crypto dataflow."
  - Rule **F1** (line 50): "`new byte[C]`, `ByteBuffer.allocate(C)`, `Arrays.copyOf(x, C)` with C ∈ sentinel set, in same method as (or dataflow-adjacent to) a Key/Signature/Cipher value | ML-DSA sig (3.3 KB) will not fit a 256 B buffer".
  - Rule **F2** (line 51): "JPA `@Column(length=C)` / `columnDefinition="VARBINARY(C)"` on key/sig/cert fields; `DataOutputStream` length-prefixed writes with constant lengths; fixed-offset parsing".
  - **Source read:** `auditor/.../rules/FragilityRules.java` defines `SENTINEL_SIZES = Set.of(32, 64, 65, 70, 72, 91, 128, 256, 294, 384, 512)`. `scan/DetectionVisitor.java` emits signal "F1" for `ByteBuffer.allocate(sentinel)` and `new byte[C]`, keyed by enclosing scope. So F1 is a literal-constant match scoped to the enclosing method. It is not data flow, and it does not compare against the PQC size.
  - F2 is **not implemented** (README status: "Remaining detection (optional): F2 (fixed-width persistence), F8"). F1, F3 (TLS pinning), F4 (concrete key-type coupling), F6 (persisted key material) are implemented.
  - The catalogue also has a PQC size table (ML-KEM-768 1,184 / 1,088; ML-DSA-65 1,952 / 3,309; hybrid key share 1,216).
- **Evidence:** honest about status ("Every score/tier ... is a Phase 1 estimate, not a validated prediction"; "its accuracy is to be measured, not assumed"). Reports `skippedFiles` with reasons. Test-source findings ranked separately. No per-finding grading.
- **Rewrite:** none.
- **Hybrid, rollout, validation:** the plan lists ordered steps ("provider setup, key-type decoupling, ML-KEM/ML-DSA call-site moves, keystore re-issue, testing and rollout"). The agility layer supports hybrid. No rollback or adoption gate.
- **Agent integration:** none.
- **Maturity:** real engineering (Maven Central, case studies on four codebases, ecosystem scan of 27 projects, benchmark results). Self-critical. Java only.
- **QMAP overlap:** (b) I1 by heuristic, I5 (type coupling), I8 (pinning), I12 (persisted key material), I7 (measured allocation cost). Stage 4 input (effort). Not (a): no tracing.
- **Has that QMAP lacks:** the sentinel-constant heuristic; an effort model with stated assumptions; "agility credit" for algorithm names sourced from config (F5); third-party API boundary as a schedule risk (F8); JVM allocation measurements (hybrid KE keygen 47 KB/op against 3.7 KB).

### 7. Savaid-Khan-Official/Quantum-Migration-Toolkit

- **Metadata:** 21 stars, 11 forks, 9 watchers, 20 commits, last commit 4 Dec 2026. No licence shown on the repository page (no LICENSE file in the top-level listing). C++17. No releases. No tests directory at top level (a `test_repo/` sample exists). A 75 KB `research_paper.md` (skimmed).
- **Claim:** "Detect quantum-vulnerable cryptography, rewrite it with AI, inject a working PQC SDK, and patch your build system — in one command."
- **Does:** 18 regex rules with optional Tree-sitter validation across 9+ languages; Shannon-entropy secret detection; text, SARIF and CycloneDX 1.6 CBOM output; a local LLM (llama.cpp, Qwen2.5-Coder) proposes function rewrites as a unified diff; copies liboqs wrapper headers into the target project; edits CMake, pip, Cargo, Maven, Gradle, Go, npm build files.
- **Method:** a 12-stage pipeline of the tool, not a migration method.
- **Impact analysis:** none found (README and paper searched).
- **Evidence:** hand-labelled precision on OpenSSH (124 of 128). No per-finding confidence, no unknowns.
- **Rewrite:** yes. `--remediate` writes a patch only. `--apply` writes source: "Each file is backed up and compile-checked (where a compiler is available); a patched file that fails to compile is rolled back and left as a proposal". Backup directory and manifest. No test run, no behaviour check, no compatibility handling for existing data or peers.
- **Hybrid, rollout, validation:** names hybrid X25519 + ML-KEM-768 as preferred for key exchange; has a `HybridKemWrapper`. No rollout or validation.
- **Agent integration:** none (embedded local model).
- **Maturity:** tagline "Enterprise" and "one of the most complete" is not backed by tests or releases. Vendors liboqs, which its own project says is not for production. A compile check is a weak safeguard for a cryptographic rewrite. No licence means it cannot legally be reused.
- **QMAP overlap:** stage 2 and an unsafe form of stage 8. It is the clearest example of what QMAP's stages 3–7 exist to prevent: swap the call, do not look downstream.

### 8. bjornaer/kyberpunk

- **Metadata:** 5 stars, 0 forks, 70 commits, last commit 6 Dec 2026 (20 newest commits over 3 days). Apache-2.0. Rust, with Python, Node, Go, Java and C bindings. 3 releases (v0.3.0 "pre-audit"). CI, fuzzing (ClusterFuzzLite), a recall corpus, tests.
- **Claim:** "Kyberpunk finds RSA and elliptic-curve cryptography in your code and infrastructure and replaces it with hybrid post-quantum crypto (ML-KEM, ML-DSA)."
- **Does:** scanner for 6 languages plus key and certificate files plus live TLS endpoints; text, JSON, SARIF, CycloneDX 1.6 CBOM. Priority P1–P3, rule IDs, deadlines from a policy profile (NIST IR 8547, CNSA 2.0, BSI, custom). A wrapper library over AWS-LC whose default is hybrid (X25519 + ML-KEM-768; ML-DSA-65 + Ed25519) in its own formats. `kyberpunk fix` rewrites TLS group lists only.
- **Method:** scan, read findings in priority order, explain rule, apply recipe, verify (tests, re-scan), baseline in CI. `docs/SPEC.md` has milestones with exit criteria (skimmed).
- **Impact analysis:** yes, a hard-coded table. **Source read:** `crates/kyberpunk-scan/src/size.rs` (140 lines).
  - Module comment: "Size impact of migrating a finding: post-quantum keys, ciphertexts and signatures are larger, and that breaks things with fixed limits."
  - Struct `SizeImpact { what, before_bytes: Option<u32>, after_bytes: u32, note }`.
  - `before_bytes` is derived from the algorithm name (RSA bits / 8; P-256 signature 72, point 65; and so on). `after_bytes` is fixed per rule: KP001 ciphertext 1140, KP002 signature 3377, KP003/4 TLS key share 1216, KP005 secret key 2436, KP006 certificate 1952 + 3309, KP007 public key 1220.
  - Notes are fixed strings, for example KP002: "Composite signatures are 3,377 bytes (verifying key 1,988). Signed tokens in HTTP headers or cookies can exceed common limits (8 KB headers, 4 KB cookies)." KP006: "A three-certificate chain can exceed TCP's initial congestion window (about 14.6 KB) and cost an extra round trip."
  - There is no search for the limit, no encoding arithmetic, no comparison. It is a per-finding warning with numbers.
- **Evidence:** findings can be labelled "(heuristic)". Recall and precision per language measured on a 40-repository corpus (`corpus/RESULTS.md`, not read). No unknowns list.
- **Rewrite:** TLS group lists only; "Rewrites of encryption and signature code" is listed as planned. Agents apply recipes by hand.
- **Hybrid, rollout, validation:** hybrid by default; every key, ciphertext and signature carries a format identifier (per README). No rollout sequence. The library's formats are its own, not X-Wing or LAMPS composite (listed as planned), which is an interoperability risk QMAP class I10 would flag.
- **Agent integration:** `SKILL.md`, MCP server (`scan_repo`, `explain_finding`, `suggest_fix`, `generate_cbom`), `AGENTS.md`, `llms.txt`.
- **Maturity:** days old, 5 stars, but disciplined: states "Nothing here is audited or production-ready yet", signed release provenance, KATs, fuzzing.
- **QMAP overlap:** (b) I1, I4, I13 as warnings; stage 2; stage 4 (deadlines). Not (a).
- **Has that QMAP lacks:** a machine-readable `SizeImpact` field on each finding; policy-profile deadlines.

### 9. cloudflare/crypto-discovery-prompts

- **Metadata:** 12 stars, 0 forks, 1 commit (29 Sep 2026). Apache-2.0. Markdown only. No releases or tests.
- **Claim:** "Prompts for AI-assisted discovery of cryptography in source code and post-quantum migration analysis".
- **Does:** three prompts. `01-discovery.md` (read by heading and search): three passes (map the repository, search, reconcile) producing raw findings with a Coverage section and "Exclusions and gaps". `02-deep-analysis.md`: one finding at a time, four phases (questions, trace the code, follow outside boundaries, "try to prove yourself wrong"), then PQ classification, confidence, prerequisites and a Markdown report. `hard-cases.md`: custom protocols, size-constrained signatures, hardware-bound crypto, third-party dependencies.
- **Method:** a two-stage analysis procedure for an LLM, pinned to one commit, read-only. Not a migration process.
- **Impact analysis:** asked for, in text.
  - `02-deep-analysis.md` line 135: "**Constraints:** size limits, compatibility requirements, or fallback behavior that would affect a migration of that cryptography."
  - `hard-cases.md` line 31: "Public keys or signatures in places with strict size limits, such as a JWT in a URL or a header. Post-quantum keys and signatures are much larger and may not fit." Line 45: "**Obstacle:** explain what makes it hard, such as the size limit it would exceed".
  - No size table, no arithmetic.
- **Evidence:** explicit.
  - Line 93: "**High** if you read the code that picks the algorithm and serves the feature, **medium** if one important fact is inferred, **low** if the evidence is indirect or contradictory."
  - Classifications include "More evidence needed" (must name the missing source) and "Unknown".
  - "Keep what the code shows separate from what you infer." Every claim linked to exact lines at the pinned revision.
  - README: "No guarantee of complete coverage... We do not have a ground-truth dataset".
  - The model grades its own confidence; there is no independent check.
- **Rewrite:** none; read-only by design.
- **Splitting rule worth noting:** "Make one finding per operation that would be migrated on its own... TLS key exchange and the TLS certificate are separate findings, and so are signing and verifying the same token." Also "Record verification as well as signing: a service that only verifies ... has to be updated before the signer".
- **Maturity:** one commit, labelled experimental, from an organisation with real deployment experience. Internal tool (CryptoLabe) is not published.
- **QMAP overlap:** (a) in spirit (trace, follow boundaries, name where the trail stops); (c) partly; I14 (prerequisites). Closest published analogue of QMAP stage 3 run by an AI.

### 10. Nextron-Labs/KEMtrail

- **Metadata:** 72 stars, 7 forks, 31 commits, last commit 3 Dec 2026 (20 newest commits within about 5 hours). Apache-2.0. Rust. 3 releases (v0.3.0). CI, tests.
- **Stars:** 72 in under a week; the owner is an established security vendor, so plausible.
- **Claim:** "Find out which of your TLS and SSH services are ready for post-quantum cryptography, and what to change."
- **Does:** network probes (about 11 per endpoint) over TLS, STARTTLS and SSH. Reports supported, negotiated, classical fallback, and a fix, separately for key exchange and authentication. HTML, JSON, JSONL, CSV. CI gate with `--require hybrid` (exit 0 pass, 2 fail, 3 unconfirmed). Imports nmap and masscan results.
- **Method:** none (a scanner).
- **Impact analysis:** one finding that measures a size failure on the real path. `docs/FINDINGS.md`, `KT-TLS-LARGE-HELLO-FAILS`: "A hybrid key share adds about 1.2 KB, which pushes the ClientHello past one TCP segment. Some middleboxes and servers read only the first segment and then fail... KEMtrail saw every large ClientHello fail at the transport level while small ones were answered; it cannot tell which device on the path is respo[nsible]".
- **Evidence:** graded. `docs/how-it-works.md`: "Each supported algorithm carries an evidence strength: `completed_handshake` > `server_key_share` > `hello_retry_request` > `advertised`". "Timeouts, resets, silent closes, unexpected alerts and malformed answers are `inconclusive`, never negative. Unreachable targets are `not assessed`." "KEMtrail does not label anything 'quantum safe'".
- **Rewrite:** none. Config examples per finding.
- **Agent integration:** none seen.
- **Maturity:** very new, focused, has a limitations page.
- **QMAP overlap:** stage 2 (network source), stage 9 (non-upgrade check), rollout step R3 "prove tolerance" (the large-ClientHello probe), (c) for network evidence.

### 11. cbomkit/cbomkit

- **Metadata:** 186 stars, 70 forks, 9 watchers, 272 commits, last commit 6 Dec 2026. Apache-2.0. Java (Quarkus) backend, web front end. 10+ releases (2.3.0). CI, Helm chart, OpenAPI spec, CODEOWNERS.
- **Claim:** "A toolset for dealing with Cryptography Bill of Materials (CBOM)".
- **Does:** service that scans a git URL or package URL and produces a CycloneDX CBOM, using CBOMkit-hyperion (the `sonar-cryptography` plugin) and CBOMkit-theia. Viewer, database, REST API. Compliance check of a CBOM against a policy; a built-in "quantum-safe" check described as "proof of concept"; optional Open Policy Agent with Rego policies.
- **Detection method:** not stated in this README. From general knowledge, not from files read here: `sonar-cryptography` uses SonarQube's AST rules for Java, Python and Go. README warns it does not build the repository, which "potentially reduces completeness".
- **Method, impact analysis, rewrite, rollout:** none.
- **Evidence:** the completeness warning only.
- **Agent integration:** an `AGENTS.md` for contributors; no MCP or skill.
- **Maturity:** the only established project in the set (ex-IBM Research, real fork count, release history).
- **QMAP overlap:** stage 2 inventory and the CBOM format. A sensible upstream input for a QMAP tool, not a competitor.

### 12. 0xburn/post-quantum-pqc-audit-skill

- **Metadata:** 33 stars, 2 forks, 0 watchers, 2 commits (3 Dec 2026). MIT. Markdown skill plus `probe_tls.py`. No releases. One test file.
- **Claim:** "Agent skill (SKILL.md) and read-only OpenSSL 3.5+/4.x prober to audit any ... stack for Post-Quantum Cryptography (PQC / X25519MLKEM768) readiness."
- **Does:** `SKILL.md` (headings and search only) gives a five-step audit: inventory hostnames and surfaces, probe approved endpoints, audit every client and proxy runtime version, audit application crypto and secrets, deliver a phased report split into "what we control" and "vendor-blocked". The prober needs an explicit `--acknowledge-authorized` flag.
- **Method:** an audit procedure, TLS-centred. The useful point is that outbound client runtimes fall back silently even when the edge supports hybrid.
- **Impact analysis:** none.
- **Evidence:** "empirical" probing; an allowlist approved by the human before probing. No grading.
- **Rewrite:** none (audit only).
- **Agent integration:** `SKILL.md` for several agents; advises pinning a reviewed commit before installing.
- **Maturity:** two commits. The "real-world case study" is anonymised and unverifiable.
- **QMAP overlap:** stage 2 (runtime versions as an asset source), I14 prerequisites, remediating party (own versus vendor).

### 13. AbstractionsLab/pqc-mat

- **Metadata:** 2 stars, 1 fork, 7 commits, first 8 May 2026, last 2 Dec 2026. AGPL-3.0. Python, with Docker. No releases. Tests directory; specs and a traceability site under `docs/`.
- **Claim:** "PQC-MAT ships VECTOR — a post-quantum cryptography migration toolkit with CodeQL-based crypto discovery (Code), TLS/SSH cipher & KEM inventory (Network), CBOM quantum risk scoring ... (Score), and a browser-based scan & review interface (GUI)."
- **Does:** wraps existing tools. VECTOR-Code: CodeQL queries for Python, C, C++, SARIF converted to CBOM by `cryptobom-forge` (x86-64 only). VECTOR-Network: `testssl.sh` and ZGrab2 with custom parsers to CycloneDX 1.6 CBOM. VECTOR-Score: classifies CBOM components against a catalogue (NIST, BSI TR-02102, ANSSI) and writes a Markdown risk report. Flask GUI. A separate F* tutorial on the Extended Euclidean Algorithm.
- **Method:** the name says "Migration Assistance Theory" and the README says "methodological migration", but the manual's workflow is: scan code, scan network, score, "review ... and plan PQC migration". No method beyond inventory was found. `docs/specs/` was not read.
- **Impact analysis, rewrite, rollout, agent integration:** none.
- **Evidence:** security disclaimer that it is a research tool for lab networks.
- **Maturity:** publicly funded research project (IPCEI-CIS / CyFORT), 7 commits, 2 stars.
- **QMAP overlap:** stage 2 only.

### 14. xuxu298/PQCAnalyzer

- **Metadata:** 11 stars, 3 forks, 62 commits, last commit 4 Dec 2026. MIT. Python. 1 release (v0.4.0). CI; README says 257 tests and that the lint workflow has failed on every run.
- **Claim:** "Scan your infrastructure for quantum-vulnerable cryptography. Get a migration roadmap. Maps findings to NIST FIPS 203/204."
- **Does:** TLS probe (detects X25519MLKEM768), certificate, SSH and VPN config, web-server config and source-code scanners; PCAP flow analysis scoring `HNDL = 100 × V × S × R × E`; liboqs benchmark on local hardware; a roadmap module (`src/roadmap/` has `priority_engine.py`, `cost_estimator.py`, `timeline_generator.py`, `compliance_checker.py`; listing seen, not read). JSON output. Commercial edition holds CBOM, SARIF and remediation.
- **Method:** "4-phase migration plan with cost estimation" (README). Phases not read.
- **Impact analysis:** none found. The benchmarker measures speed, which touches I7.
- **Evidence:** unusually frank: "Every number in this repository is self-measured", the demo capture is synthetic, "A scanner that is confidently wrong on your estate is worse than no scanner".
- **Rewrite, agent integration:** none.
- **Maturity:** open-core funnel to a paid product; free edition "maintained for bug fixes". Tagline "exactly what to fix, how long it takes, and how much it costs" is stronger than a heuristic cost model can support.
- **QMAP overlap:** stage 2, stage 4 (HNDL scoring with stated factors), I7.

### 15. mvdmanish4/pq-inventory

- **Metadata:** 6 stars, 2 forks, 84 commits, last commit 6 Dec 2026 (20 newest over 3 days). Apache-2.0. Go. 5 releases (v0.2.2). CI. `docs/SCOPE.md` skimmed.
- **Claim:** "Open-source, self-hosted cryptography inventory. Finds every use of RSA and elliptic-curve cryptography, shows what must change for post-quantum, and how to fix it."
- **Does:** collectors for domains (TLS, SSH, opt-in IKEv2 probes), a GitHub organisation (read-only App, repositories read as archives in memory), Google Cloud Asset Inventory, and CSV or CBOM import. One asset list; a policy engine classifies against a versioned profile (`interim-2026-12` following the NSA advisory, `cnsa-2.0`, `nist-ir-8547`); ranking; fix text; local dashboard with SQLite and schedules; report files, SARIF, CBOM.
- **Method:** find, classify, rank, check TLS against a target, fix, track. An organisational inventory loop.
- **Impact analysis:** none.
- **Evidence:** every rule cites a source and says whether it rests on "**guidance** (a published source says so) or **inference** (an expert's reading)". Ranking factors carry their source; inferred ones are marked. A table of 86 library versions where "unverified rows report unknown". Findings carry "who fixes it"; provider-fixed findings are marked so an agent "tells you about them instead of changing code".
- **Rewrite:** none; fix text and config lines.
- **Agent integration:** read-only MCP server (5 tools including `list_changes` "to confirm a fix landed").
- **Maturity:** days old, single author, GCP only. "Finds every use" is an overclaim for any scanner.
- **QMAP overlap:** stage 2 across several asset sources; 4.3 remediating party; part of (c) (guidance versus inference is close to E2 versus E3); stage 10 (scheduled rescans, trend).

### 16. quantakrypto/pqc-tools

- **Metadata:** 19 stars, 1 fork, 298 commits, last commit 17 Aug 2026. Apache-2.0. TypeScript, zero runtime dependencies. 10+ releases (v0.12.0; Action v1.0.0). CI, tests, ADRs, REUSE compliance.
- **Claim:** "Open-source post-quantum readiness tooling by quantakrypto".
- **Does:** `qscan` (detectors for 14 language groups plus config-scope detectors for Terraform, Kubernetes, CI signing, brokers, databases; readiness score; SARIF, JSON, CBOM, OpenVEX, an "evidence" format); `sieve` (conformance battery for ML-KEM, ML-DSA, SLH-DSA implementations over a JSON protocol, including a size check against FIPS 203 Table 2); `qprobe` (TLS/SSH probes behind an ownership attestation); GitHub Action failing only on new findings; `agent` (bring-your-own-key LLM client for triage and remediation). Detection method not verified; described as "detectors", which is likely pattern-based.
- **Method:** `plan_migration` returns "a prioritized, phased plan (harvest-now-decrypt-later first, then signatures, then transport/certs), each group with its PQC target and locations". Worked example: scan, migrate, verify, gate.
- **Impact analysis:** none found. The only size check is of the implementation's own outputs in `sieve`.
- **Evidence:** findings have confidence high, medium or low (core README). LLM triage is recorded by `apply_triage`, which "Never suppresses".
- **Rewrite:** deterministic codemods (registry in `core/src/codemods/`, not read) and LLM-proposed fixes. Safeguards: "engine disposes" (the server never holds a key or calls a model; the host agent reasons); `verify_fix` re-runs detectors on the proposed code; a patch policy allowing only files with findings plus dependency manifests; an ephemeral git worktree with no auto-merge; "draft PR only". `verify_fix` only shows the classical pattern is gone, which is the weak check `pqc-anything` warns about.
- **Agent integration:** MCP server with 16 tools, stdio and HTTP, with filesystem and network gating.
- **Maturity:** well-structured commercial open-core project; 19 stars for 298 commits; quiet since August 2026.
- **QMAP overlap:** stage 2, stage 4, I11 (conformance testing), part of stage 8 safeguards.
- **Has that QMAP lacks:** a conformance harness for the replacement implementation; OpenVEX output.

### 17. StanimirTenev/qrp-mcp

- **Metadata:** 3 stars, 2 forks, 889 commits, last commit 6 Dec 2026 (20 newest within 4 hours). Apache-2.0. Python. 10+ releases (0.56.0). CI, tests, CITATION, a Zenodo paper.
- **Claim:** "Find quantum-vulnerable cryptography ... in your code, offline. A local cryptographic inventory for developers and AI agents: a CycloneDX CBOM that carries its own coverage and limits."
- **Does:** offline deterministic scanner (catalogue of "documented spellings" per operation and ecosystem: 29 pairs, 1,848 spellings in 0.53.0), reading source, config, CI, IaC, Kubernetes, certificates and key files. Outputs JSON, SARIF, CycloneDX CBOM. `prove_closure` compares two scans.
- **Method:** explicitly none: "A **free inventory tool**, not a readiness assessment. It deliberately does not do: risk scoring or prioritisation, migration planning".
- **Impact analysis:** none.
- **Evidence and coverage:** the most developed coverage statement in the set.
  - File accounting identity: every file is scanned, unreadable, skipped by type, or a link not followed, and the counts must add up to files present. If a directory cannot be listed, "the scan then says it cannot account for every file".
  - `coverage.not_examined.paths` names unread files; `coverage.claims.out_of_scope_by_design` lists what it does not judge.
  - `operation_closure` says which (operation, ecosystem) pairs the version was tested against: "It says what this version was tested against, not what your code contains."
  - `ecosystems` marks each as closed, partially closed or not closed, with "here we may miss".
  - `angles` cross-checks dependency, code and config: "declared, not seen", "seen, not declared", `not_compared`.
  - `leads` follows includes and key paths and records where each ends: `followed`, `outside_the_tree`, `not_found`, `templated`, `read_at_run_time`.
  - Planted control (`--control-seed`): copies the tree, plants known uses and non-uses, scans, and reports which were found. Stated as "**robustness on known patterns**", never as coverage.
  - Source-versus-build comparison: of K crypto-bearing packages in the build, the source scan named J.
  - Findings fingerprint (SHA-256 over normalised findings): "It says the result repeats; it says nothing about whether the result is complete."
- **Rewrite:** none.
- **Agent integration:** MCP server, Claude Code plugin with a skill, GitHub Action.
- **Maturity:** 889 commits and 56 minor versions with 3 stars indicates a single author working with heavy AI assistance. Prose is dense and self-referential (changelog facts inside the README). Blockchain framing in the tagline; feeds a paid DORA report. The coverage design itself is serious.
- **QMAP overlap:** (c), specifically section 4.4, where it goes further than QMAP in mechanism.
- **Has that QMAP lacks:** a machine-readable coverage block embedded in the CBOM; the accounting identity; planted-control recall on the user's own tree; a vocabulary for where a trace stopped.

### 18. GenericCPU/case-against-premature-pqc

- **Metadata:** 10 stars, 0 forks, 1 commit (3 Dec 2026). CC BY 4.0 per README. A paper in Markdown (`PAPER.md`, 30 KB, skimmed). No code.
- **Claim:** "Technical paper: Why premature post-quantum migration makes systems less secure today".
- **Does:** argues that replacing ECC signatures with standalone PQ signatures now is a net loss, mainly for Bitcoin and hardware wallets. Accepts hybrid key exchange for confidentiality.
- **Relevant content:** size as an attack surface. README table: "16x to 779x larger; breaks MTUs, bloats UTXO/mempool validation, overflows hardware-wallet RAM". `PAPER.md` section 5.2 "Fragmentation, Amplification, and Denial-of-Service": a hybrid ClientHello "routinely exceeds a single 1,500-byte Ethernet MTU... Fragmented handshakes break legacy middleboxes, complicate stateless retry cookies, and worsen UDP amplification ratios". Also stateful hash signatures leaking keys on backup restore, and "Dual-mode parsers, downgrade paths, and consensus-split differentials".
- **Maturity:** opinion paper, single author, not peer reviewed. Claims not checked.
- **QMAP overlap:** supports I4, I6, I8, I11, I13 and QMAP's hybrid-first position and the Accept disposition. Not a tool or method.

### 19. csnp/cryptoscan

- **Metadata:** 26 stars, 14 forks, 166 commits, last commit 2 Dec 2026. Apache-2.0. Go. 9+ releases (v1.5.0). CI, goreleaser, `PATTERNS.md`.
- **Claim:** "Cryptographic Discovery Scanner - Find every cryptographic algorithm in your codebase and know your quantum risk - part of the QRAMM Toolkit by CSNP".
- **Does:** pattern (regex) scanner over source and config; text, JSON, CSV, SARIF, CBOM; a "Migration Readiness Score" = `(Safe + Hybrid×0.8 + Partial×0.3) / Total × 100`; maps to QRAMM Dimension 1 maturity practices; baseline; CI gate.
- **Method:** none in the tool. QRAMM (qramm.org) is a maturity model, separate and not assessed here.
- **Impact analysis:** none. Findings carry "effort estimates" (per its docs; not examined).
- **Evidence:** confidence reduced for comments, logs, docs and tests. The README is candid about misses: "It does not detect DSA"; "RSA-001 and AES-001 patterns match whole words only, so a compound identifier such as `RSAPrivateKey` ... is not matched".
- **Rewrite, agent integration:** none.
- **Maturity:** steady, released, backed by a non-profit. "Find every cryptographic algorithm" contradicts its own stated gaps. Missing `RSAPrivateKey` is a large recall hole for a regex scanner.
- **QMAP overlap:** stage 2; a maturity mapping, which is the nearest thing to (g) in the set but measures the organisation's inventory practice, not the migration.

### 20. script3r/cipherscope

- **Metadata:** 7 stars, 0 forks, 111 commits, last commit 1 Dec 2026. MIT. Rust. 9+ releases (v0.3.0). CI, tests, benchmarks, fixtures.
- **Claim:** "CipherScope rapidly scans codebases to inventory cryptographic assets, identifying quantum-vulnerable algorithms (RSA, ECDSA) and quantum-safe primitives."
- **Does:** Tree-sitter AST scanning for 11 languages. Two-step: find a library "anchor" (import or include) from `patterns.toml`, then search that file for algorithm symbols and call patterns. JSONL output with file, line, column and metadata such as key size.
- **Method, impact analysis, rewrite, agent integration:** none. An `AGENTS.md` exists for contributors.
- **Evidence:** exits unsuccessfully if any file cannot be read or parsed; counts oversized files skipped.
- **Maturity:** small, focused, does what it says.
- **QMAP overlap:** stage 2 only. A plausible fast front end for a tracing tool, since it already has Tree-sitter grammars and exact positions.

---

## 1. Comparison table

Scale: **none**, **weak**, **partial**, **strong** relative to QMAP. "Text" means instructions to a human or LLM, not code.

| Repo | Inventory | Method / stages | Impact / size analysis | Evidence grading, unknowns, coverage | Auto-rewrite | Rollout / validation | Agent integration | Maturity |
|---|---|---|---|---|---|---|---|---|
| XiantingWu/PQCensus | Python AST; others token-level | Fixed template text per finding | None | Partial: confidence; abstain on unknown purpose | None | Text only | None | 1 commit; stars look inflated |
| mpaymenremora/QuantumSeal | Line text match | Scan–diff loop | None | Weak: disclaimers | None | Baseline diff | None | Released; AI-styled churn |
| DrCintas/quantum-safe | Regex script + LLM review | **11-step checklist** | **Partial (text, with numbers and limits)** | Weak: candidates, "still classical" list | By agent; test-gated by instruction | Partial: readers-first order, compat tests, TLS check | SKILL.md, plugin | 4 commits, 2 days |
| g1mn/pqproof | Rules on before/after trees | None (completion check) | None | **Strong: undecided, recomputable receipt** | None | **Strong validation** | None | Single author, heavily specified |
| TANTIRA/pqc-anything | Rules, 8 languages; probe; pcap | 4-stage flow | None | **Strong: allow/ask/deny/error, not-assessed, witnesses, approvers** | Additive codemods, pre-judged | **Strong gate; ratchet; pre/post-deploy split** | MCP, SKILL.md, plugin | 3 days, 288 commits |
| Arpan0995/pqc-migration-readiness | Java AST (JavaParser) | Research design + ordered plan | **Partial (code): sentinel buffer sizes F1; F2 columns specified, not built** | Partial: skipped files, "estimate not prediction" | None | Agility layer only | None | Released on Maven Central; Java only |
| Savaid-Khan-Official/Quantum-Migration-Toolkit | Regex + Tree-sitter | Tool pipeline | None | Weak | **Yes, local LLM; compile-check rollback** | None | None | No licence, no tests, inflated tagline |
| bjornaer/kyberpunk | 6 languages, key files, TLS | Scan–recipe–verify | **Partial (code): fixed before/after bytes + warning per rule** | Weak–partial: heuristic label, measured recall | TLS group lists only | Tests + re-scan | MCP, SKILL.md | Days old; pre-audit; fuzzing, KATs |
| cloudflare/crypto-discovery-prompts | LLM prompt | 2-stage analysis procedure | Weak (text: "Constraints: size limits") | Partial: confidence rule, "prove yourself wrong", named gaps | None | None | Prompts | 1 commit; experimental |
| Nextron-Labs/KEMtrail | Network probe | None | Weak–partial: detects large-ClientHello path failure | **Strong for probes: evidence strength, inconclusive** | None | CI gate `--require hybrid` | None | New; vendor-backed |
| cbomkit/cbomkit | AST via sonar-cryptography (not verified here) | None | None | Weak | None | Policy compliance check | None | **Established** |
| 0xburn/post-quantum-pqc-audit-skill | Probe + LLM review | 5-step audit | None | Weak | None | Re-probe quarterly | SKILL.md | 2 commits |
| AbstractionsLab/pqc-mat | CodeQL + testssl.sh + ZGrab2 | None found | None | Weak | None | None | None | Research prototype, 7 commits |
| xuxu298/PQCAnalyzer | Probes, configs, code, pcap | "4-phase" roadmap (not read) | None (benchmarks only) | Weak–partial: frank limits | None | None | None | Open-core; lint failing |
| mvdmanish4/pq-inventory | Probes, GitHub org, GCP, import | Inventory loop | None | Partial: guidance vs inference, who fixes | None | Trend, change list | MCP (read-only) | Days old |
| quantakrypto/pqc-tools | Detectors, 14 language groups + IaC; probe | Phased plan by HNDL | None | Partial: confidence | Codemods + LLM; worktree, patch policy, verify_fix | Conformance tests; CI gate on new findings | MCP (16 tools) | Structured; quiet since Aug 2026 |
| StanimirTenev/qrp-mcp | Catalogue of sourced spellings | Explicitly none | None | **Strong: coverage block, accounting identity, planted control** | None | `prove_closure` on two scans | MCP, plugin | 889 commits, 3 stars |
| GenericCPU/case-against-premature-pqc | n/a | n/a (paper) | Argument only | n/a | n/a | n/a | n/a | Opinion paper |
| csnp/cryptoscan | Regex | None (QRAMM mapping) | None | Weak–partial: context confidence | None | CI gate, baseline | None | Released; known recall gaps |
| script3r/cipherscope | Tree-sitter AST | None | None | Weak | None | None | None | Small, solid |

## 2. Closest to QMAP or to the planned tool

1. **Arpan0995/pqc-migration-readiness — closest to the planned tool.** It is the only one that looks in code for fixed sizes next to cryptography (F1, implemented) and that has specified the database-column and wire-format case (F2, not implemented). Differences from the planned tool: it matches a literal against a set of classical widths within the enclosing method; it does not trace the object, does not compute the new encoded size, and does not compare. Its purpose is effort estimation, so a hit raises a score instead of producing a finding with arithmetic. Java only.
2. **DrCintas/quantum-safe — closest to QMAP's content on impact and ordering.** It has the same example QMAP uses (ML-DSA-65 3,309 bytes, Base64 growth, `VARCHAR`/`VARBINARY` overflow, 4 KB cookie), the accept-before-produce order, algorithm identifiers on stored objects (QMAP R2), and per-finding decisions close to dispositions. All of it is delegated to an LLM, with no evidence grading, no coverage statement, no adoption gate. It shows the checklist content is becoming common knowledge; the procedure and the automation are not.
3. **bjornaer/kyberpunk — the only shipped size-impact field.** `size.rs` attaches before and after bytes to each finding. It is a lookup, with no knowledge of where the object goes. Useful as a data model and as a list of warning texts.
4. **TANTIRA/pqc-anything — closest to QMAP's evidence rules and stage 9.** "Only what is observed counts", the capable-versus-deployed split, error instead of silent pass, human approval of each raised expectation, and control files the change cannot edit. It has nothing on impact analysis.
5. **StanimirTenev/qrp-mcp and cloudflare/crypto-discovery-prompts — closest on coverage and on AI-run tracing respectively.** qrp-mcp implements a coverage statement more concretely than QMAP 4.4 specifies. The Cloudflare analysis prompt is the nearest published procedure for following one cryptographic use across boundaries and saying where the trail stopped; it asks for size constraints but gives no method for finding them.

## 3. Ideas worth borrowing

For the QMAP specification:

- **Where a trace stopped, as a fixed vocabulary** (qrp-mcp `leads`: followed, outside the tree, not found, templated, read at run time). QMAP stage 3 could require one of these on every unresolved flow, which would make E0 findings comparable.
- **Capable versus deployed** (pqc-anything). QMAP stage 9 could state outright that a pre-merge check and a post-deployment observation are separate facts and the second is never inferred from the first.
- **A ceiling on what each kind of check can prove** (pqc-anything witness kinds; KEMtrail evidence strength order). QMAP's E1 is one class; a ranked sub-scale for network observations would help.
- **Guidance versus inference on every policy rule** (pq-inventory). QMAP stage 4 priorities rest on outside guidance; marking which parts are published and which are a reading of it fits E2 versus E3.
- **Finding granularity rule** (Cloudflare): one finding per operation that would be migrated on its own; signing and verifying separate; record verifiers because they must move first. QMAP "use" could adopt this as its definition.
- **"Try to prove yourself wrong" phase** (Cloudflare) as a required step before an AI-produced E3 claim is recorded.
- **Eligibility classes for agent work** (pqc-anything: agent, agent side by side, manual only, needs classification). This would sharpen QMAP section 11.
- **Rules the change cannot edit** (pqc-anything reads control files from the merge base). Relevant to "AI cannot upgrade its own claims": the agent also must not be able to edit the policy that judges it.
- **Diff check for weakening** (pqproof `b-weakening`): a migration change must not also lower a TLS setting.
- **Conformance test of the replacement implementation** (quantakrypto `sieve`) as a concrete I11 check.

For the planned tool:

- **Sentinel constants** (Arpan0995): `32, 64, 65, 70, 72, 91, 128, 256, 294, 384, 512` as a cheap first-pass signal for classical-width assumptions, before any tracing. Extend with encoded widths (Base64 and hex of the same) and with schema lengths.
- **F2 patterns** (Arpan0995, unbuilt): JPA `@Column(length=C)`, `columnDefinition="VARBINARY(C)"`, `DataOutputStream` length-prefixed writes, fixed-offset parsing. A ready list of sinks.
- **`SizeImpact` record on each finding** (kyberpunk): what grows, before bytes, after bytes, note. Add the sink, its limit, the encoding and the computed margin.
- **Default limits table** (DrCintas): nginx 8 KB header lines, Node 16 KB total headers, 4 KB cookies, load balancer 8–32 KB, queue and gRPC message limits; kyberpunk adds the 14.6 KB initial congestion window for certificate chains.
- **Coverage block in the output** (qrp-mcp): files present, read, read in part, skipped by type with names, and an identity that must hold. Plus a **planted control**: seed known patterns into a copy of the user's tree and report recall on them. This directly answers QMAP 4.4 "measured recall if known".
- **Source-versus-build comparison** (qrp-mcp) and **declared-not-seen / seen-not-declared** as an inventory completeness estimate.
- **Recomputable evidence file with a verify command** (pqproof) as the format for E1 facts.
- **Mark tool output as untrusted** when returned to an agent (pqc-anything), since paths and matched text come from the scanned repository.
- **Large-ClientHello path probe** (KEMtrail) as the automated form of R3 "prove tolerance".
- **Existing AST front ends**: cipherscope (Tree-sitter, 11 languages, exact positions) and cbomkit (CBOM) are reasonable inputs so the tool does not rebuild detection.

Cautions drawn from the set:

- `verify_fix`-style checks (the classical pattern is gone) are common and prove little. pqc-anything states why.
- Compile-check-then-apply rewriting (Savaid-Khan) is the pattern QMAP should name as non-conformant.
- Wrapper libraries with their own hybrid formats (kyberpunk) create a new I10 and I9 problem.

## 4. What I could not verify

- **All API metadata.** Stars, forks, watchers and commit counts are from repository HTML pages on 7 December 2026. Push dates are from the commits feed. Open issue counts, creation dates, contributor counts and GitHub's language statistics were not obtained.
- **Star authenticity.** I could not inspect stargazer accounts. The PQCensus judgement rests on ratios only.
- **Tool behaviour.** Nothing was run. Recall and precision figures are the projects' own.
- **Source code.** In the second pass I read or searched the files cited with line numbers in "Second pass" above. Those claims are from source. Everything else in the per-repository notes is still from READMEs and docs.
- **Second-pass reading was targeted, not complete.** I searched for size numbers and limit terms and read the matching functions; I did not read whole code bases. A size check written without those numbers or terms (for example, computed from a library constant) would have been missed.
- **Still not read:** quantakrypto codemods and `verify.ts`; PQCAnalyzer roadmap phases; pqc-mat `docs/specs/`; QuantumSeal `src/rules.rs`; pqc-anything `fix/codemods.rs` and `fix/judge.rs` bodies and the individual gate rules; most of pqproof `DESIGN.md` and `ASSURANCE.md`; Savaid-Khan `AiRemediator.hpp` (prompting) and the paper beyond a keyword search; `GenericCPU` paper beyond section headings and 5.2.
- **cbomkit detection method** is stated from general knowledge of `sonar-cryptography`, not from files fetched here.
- **Sibling repositories** mentioned but not assessed: `g1mn/pq-proof` (the migrating agent), `csnp/qramm`, `csnp/cryptodeps`, `csnp/tls-analyzer`, `Arpan0995/pqc-readiness-action`, `cbomkit/sonar-cryptography`.
- **Absence claims** ("no impact analysis") mean a keyword search of the README and the fetched docs for size, column, buffer, overflow, cookie, header, MTU, fragment and the FIPS byte counts found nothing. Code not fetched could contain more.
- **External facts cited by the repositories** (NSA advisory PP-26-4956, RFC 10024, RFC 9964, library version support) were not checked.
