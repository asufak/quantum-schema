# pqtrace

A method for moving software to post-quantum cryptography without breaking it, and the tools that help carry it out.

Post-quantum keys and signatures are much larger than the ones used today. pqtrace follows each key and signature through a system, compares its new size with every limit it meets, and says what will break, what is uncertain and what was not looked at.

- **pqtrace** is the method: ten stages, from scoping to sustaining. Current draft: [`docs/pqtrace-v0.4.md`](docs/pqtrace-v0.4.md).
- **The method server** gives the method to an AI assistant over the Model Context Protocol (MCP), for a system in any language. The decisions stay with people. Specification: [`docs/method-server.md`](docs/method-server.md). How to use it: [`quantumschema/README.md`](quantumschema/README.md).
- **QuantumSchema** is the engine that automates the mechanical parts for Rust systems: [`quantumschema/`](quantumschema/).

## Status

Working draft. Not a recognised standard, and not independently reviewed.

- The method has been tried on a few small systems, by AI assistants reading source code. No finding has been confirmed by running a system.
- The method server was [tested on three public projects](docs/fair-test/RESULTS.md) and did not pass. An assistant using it found 42 of 45 known breaks and made no wrong claim, but the same assistant without it found 44, in about a fifth of the time. It leaves a fuller record; that it finds more has not been shown.
- The engine on its own finds little on a system it has not seen. In its last such test it found [none of 29 known impacts](docs/ground-truth/heartwood-grading.md).

## Research it draws on

pqtrace was compared with published research and official guidance while it was being written. **A paper listed here supports or informed one part of pqtrace. None of them tested or reviewed pqtrace, and no endorsement by the authors is implied.**

### Papers that informed the method

| Paper | Published in | What it bears on in pqtrace |
|---|---|---|
| M. Mosca, [Cybersecurity in an Era with Quantum Computers: Will We Be Ready?](https://doi.org/10.1109/MSP.2018.3761723) ([preprint](https://eprint.iacr.org/2015/1075)) | *IEEE Security & Privacy* 16(5), 38–41, 2018 | Stage 4. The urgency test: how long something must stay protected, plus how long migrating takes, against the time left |
| C. Ma, L. Colon, J. Dera, B. Rashidi, V. Garg, [CARAF: Crypto Agility Risk Assessment Framework](https://doi.org/10.1093/cybsec/tyab013) | *Journal of Cybersecurity* 7(1), 2021 | Stages 4 and 5. Migration effort counts when setting priorities; accepting a risk or phasing a system out are valid outcomes |
| C. Näther, D. Herzinger, S.-L. Gazdag, J.-P. Steghöfer, S. Daum, D. Loebenberger, [Migrating Software Systems Toward Post-Quantum Cryptography: A Systematic Literature Review](https://doi.org/10.1109/ACCESS.2024.3450306) ([preprint](https://arxiv.org/abs/2404.12854)) | *IEEE Access* 12, 132107–132126, 2024 | The overall order of stages. Its finding that the approaches it reviewed lack exit criteria and leave execution unstructured is a gap that pqtrace's exit criteria and rollout steps R0–R8 try to fill |
| K. F. Hasan, L. Simpson, M. A. R. Baee, C. Islam, Z. Rahman, W. Armstrong, P. Gauravaram, M. McKague, [A Framework for Migrating to Post-Quantum Cryptography: Security Dependency Analysis and Case Studies](https://doi.org/10.1109/ACCESS.2024.3360412) ([preprint](https://arxiv.org/abs/2307.06520)) | *IEEE Access* 12, 23427–23450, 2024 | Stages 2 and 3, by comparison. It maps dependencies between assets; pqtrace follows each key and signature instead |
| C. Näther, D. Herzinger, J.-P. Steghöfer, S.-L. Gazdag, E. Hirsch, D. Loebenberger, [Toward a Common Understanding of Cryptographic Agility: A Systematic Review](https://doi.org/10.1109/ACCESS.2026.3728196) ([preprint](https://arxiv.org/abs/2411.08781)) | *IEEE Access* 14, 133743–133763, 2026 | Rollout step R2. More negotiation between algorithms can open the way to downgrade attacks |
| J. Hohm, A. Heinemann, A. Wiesmaier, [Towards a Maturity Model for Crypto-Agility Assessment](https://doi.org/10.1007/978-3-031-30122-3_7) (CAMM) ([preprint](https://arxiv.org/abs/2202.07645)) | *Foundations and Practice of Security* (FPS 2022), LNCS 13877, 104–119, 2023 | Stage 10. The questions of the agility check |
| L. Wolf, S. Umezulike, G. Öndarö, S. Schinzel, F. Ising, [Practical Evaluation of the Crypto-Agility Maturity Model](https://doi.org/10.1007/978-3-032-20018-1_24) ([preprint](https://arxiv.org/abs/2604.12428)) | FPS 2025, LNCS, 448–466, 2026 | Stage 10. It found CAMM's criteria hard to verify, so pqtrace asks concrete questions and grades the evidence for each answer |
| L. Wolf, R. L. Schröder, S. Schinzel, F. Ising, [Maturity²: Assessing the Maturity of Crypto Agility Maturity Models](https://arxiv.org/abs/2611.17003) | FPS 2026, read as a preprint | The same need for criteria that others can check and repeat |
| P. Kampanakis, W. Childs-Klein, [The Impact of Data-Heavy, Post-Quantum TLS 1.3 on the Time-To-Last-Byte of Real-World Connections](https://eprint.iacr.org/2024/176) | MADweb workshop, 2024 | Impact classes I7 and I13, and stage 9. Measure the whole transaction, on poor networks too, not only the handshake |
| M. Nawrocki, P. F. Tehrani, R. Hiesgen, J. Mücke, T. C. Schmidt, M. Wählisch, [On the Interplay between TLS Certificates and QUIC Performance](https://doi.org/10.1145/3555050.3569123) ([preprint](https://arxiv.org/abs/2211.02421)) | ACM CoNEXT 2022, 204–213 | Impact class I13. Some limits are ratios, not fixed sizes: today's certificates already exceed QUIC's for 35% of the servers studied |

### Papers showing that the problem is real

| Paper | Published in | What it shows |
|---|---|---|
| N. Bindel, U. Herath, M. McKague, D. Stebila, [Transitioning to a Quantum-Resistant Public Key Infrastructure](https://doi.org/10.1007/978-3-319-59879-6_22) ([preprint](https://eprint.iacr.org/2017/460)) | PQCrypto 2017, LNCS, 384–405 | Some existing software could not handle larger certificates |
| D. Sikeridis, P. Kampanakis, M. Devetsikiotis, [Post-Quantum Authentication in TLS 1.3: A Performance Study](https://doi.org/10.14722/ndss.2020.24203) ([preprint](https://eprint.iacr.org/2020/071)) | NDSS 2020 | The cost of longer signatures depends on the algorithm and the network; at least two candidates were workable |
| M. Müller, J. de Jong, M. van Heesch, B. Overeinder, R. van Rijswijk-Deij, [Retrofitting Post-Quantum Cryptography in Internet Protocols: A Case Study of DNSSEC](https://doi.org/10.1145/3431832.3431838) | *ACM SIGCOMM Computer Communication Review* 50(4), 49–57, 2020 | A protocol built for small signatures and keys has to change before it can carry new ones |
| C. Näther, E. Hirsch, [Hidden Ciphers and Where to Find Them: Static Discovery and Assessment of Cryptographic Assets in Software](https://arxiv.org/abs/2608.04857) | Accepted at ICICS 2026, read as a preprint | Tools that search code for cryptography are useful but miss things (F1 score 0.75 on the authors' benchmark) |

Titles, authors and places of publication were checked on 17 December 2026 against the publishers' index (Crossref), arXiv or the IACR archive. Most were read in part, and several only as an abstract, so check a paper yourself before relying on what is said about it here.

### What has no published support

These parts are pqtrace's own and have not been independently tested:

- following every key and signature through a system to each limit it meets (stage 3);
- the 14 impact classes (section 5);
- the rollout order R0–R8 (section 7);
- the conformance levels (section 8) and the rules on what an AI may do (section 3.1).

The official guidance it was compared with (NIST, IETF, ETSI, the Dutch handbook and others) and the open-source tools that gave it ideas are listed in [section 10 of the method](docs/pqtrace-v0.4.md#10-relationship-to-existing-guidance). The full comparison is in [`reports/`](reports/).

## Layout

| Path | Contents |
|---|---|
| `docs/` | The method, by version; the method server; the engine plan; answer sheets and test results |
| `quantumschema/` | The engine and the method server, output formats, document templates, tests |
| `reports/`, `research_notes/` | Survey of existing migration guidance that the method was compared against |

Documents written before 17 December 2026 may use the method's earlier names, QMAP and PQ-Trace.

## Licence

MIT. See [`LICENSE`](LICENSE).
