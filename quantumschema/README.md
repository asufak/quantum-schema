# QuantumSchema

Engine for PQ-Trace (`../docs/PQ-Trace-v0.4.md`). Plan: `../docs/engine-implementation-plan.md`.

State: sprint 0 done (formats). No engine code yet.

| Path | What |
|---|---|
| `spec/record.schema.json` | Format of `record.json`, the engine's single output |
| `spec/decisions.example.toml` | Layout of the file a person fills in |
| `spec/templates/` | The five PQ-Trace documents as templates |
| `spec/example/` | A worked example: three relay findings as a record, and one document rendered by hand |
| `spec/tools/validate.py` | Stand-in validator until the engine's `check` command exists |
| `spec/tools/build_example.py` | How the example record was produced |
| `tests/relay/expected.toml` | Acceptance tests for version 0.1 as data |

Check the example:

```
python3 -I spec/tools/validate.py spec/record.schema.json spec/example/record.json
```
