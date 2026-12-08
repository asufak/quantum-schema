# Stages 4 and 5 — Priorities and dispositions: {{R.system.name}}

Revision `{{R.system.revision}}` · PQ-Trace {{R.method.version}}

Everything on this page comes from `decisions.toml`. The engine supplies only the list of uses.

## Stage 4 — Priority register

| ID | Use | X | Basis | Y | Basis | Exposure | Class |
|---|---|---|---|---|---|---|---|
{{#each R.uses}}
| {{id}} | {{operation}} | {{D.x}} | {{D.x_basis}} | {{D.y}} | {{D.y_basis}} | {{D.exposure}} | {{D.class}} |
{{/each}}

Ranked within each class by X.

## Stage 5 — Disposition register

| ID | Disposition | Target or candidate | Hybrid | Fallback | Awaited condition and watcher | Preparatory steps | Review date | Approved by |
|---|---|---|---|---|---|---|---|---|
{{#each R.uses}}
| {{id}} | {{D.disposition}} | {{D.target | D.candidate_target}} | {{D.hybrid}} | {{D.fallback}} | {{D.awaited}} — {{D.watcher}} | {{D.preparatory_steps}} | {{D.review_date}} | {{D.approved_by}} |
{{/each}}

## Not decided

{{list of use ids with a blank class or disposition}}

Sign-off stage 4 (system owner): {{D.signoff.stage_4 | "not yet signed"}}
Sign-off stage 5 (system owner): {{D.signoff.stage_5 | "not yet signed"}}
