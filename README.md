# QuantumSchema

A method and a tool for migrating software to post-quantum cryptography without breaking it.

- **PQ-Trace** is the method: ten stages, from scoping to sustaining, built around tracing every key and signature to the limits it meets. Current draft: [`docs/PQ-Trace-v0.4.md`](docs/PQ-Trace-v0.4.md).
- **QuantumSchema** is the engine that automates the mechanical parts of PQ-Trace. Plan: [`docs/engine-implementation-plan.md`](docs/engine-implementation-plan.md). Formats: [`quantumschema/`](quantumschema/).

## Status

Working draft. The method has been applied once, through stage 6, to one small system, from source code only. No engine code exists yet. Nothing here is a recognised standard.

## Layout

| Path | Contents |
|---|---|
| `docs/` | The method, by version, and the engine plan |
| `quantumschema/` | Output formats, document templates, acceptance tests |
| `reports/`, `research_notes/` | Survey of existing migration guidance that the method was compared against |

## Licence

MIT. See [`LICENSE`](LICENSE).
