# Stage 1 — Scope: {{R.system.name}}

Revision `{{R.system.revision}}` · PQ-Trace {{R.method.version}} · {{R.tool.name}} {{R.tool.version}} · from static sources only

## Boundary

{{D.scope.boundary_notes}}

**Outside parties:** {{D.scope.external_parties}}

## Planning inputs

| Input | Value |
|---|---|
| Planning year Z | {{D.scope.planning_year | "not set: reduced path"}} |
| Mandated deadline D | {{D.scope.deadline | "none applies"}} |
| Target for analysis | {{R.target.algorithm}}; also {{R.target.also}} |
| Read-everything threshold | {{D.scope.read_all_threshold_files}} files |
| Miss-rate threshold | {{D.scope.miss_rate_threshold}} |

## Files inside the boundary

| In scope | Read in full | Read in part | Searched only | Skipped | Not examined |
|---|---|---|---|---|---|
| {{R.ledger.totals.in_scope}} | {{…read_full}} | {{…read_part}} | {{…searched}} | {{…skipped}} | {{…not_examined}} |

{{#each R.ledger.files where examined in (skipped, not_examined)}}
- `{{path}}` — {{examined}}: {{reason}}
{{/each}}

## Exit criteria

Boundary recorded: {{yes/no}}. Planning year or reduced path recorded: {{yes/no}}.

Sign-off (system owner): {{D.signoff.stage_1 | "not yet signed"}}
