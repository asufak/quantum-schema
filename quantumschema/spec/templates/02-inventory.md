# Stage 2 — Cryptographic inventory: {{R.system.name}}

Revision `{{R.system.revision}}` · PQ-Trace {{R.method.version}} · from static sources only. Every use is **capable**; none is observed.

## Asset sources

| Source | State | Note |
|---|---|---|
{{#each R.coverage.asset_sources}}
| {{source}} | {{state}} | {{note}} |
{{/each}}

## Uses

| ID | Operation | Side | Algorithm | Role | Negotiated | Package | Brought in by | Built | Location | Protects, and for how long (X) | Class | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
{{#each R.uses}}
| {{id}} | {{operation}} | {{side}} | {{algorithm}} | {{role}} | {{negotiated}} | {{package.name}} {{package.version}} | {{package.parents}} | {{package.built}} | {{locations}} | {{D.use[id].x_basis}} — {{D.use[id].x}} | {{D.use[id].class}} | text {{evidence.text}}, meaning {{evidence.meaning}} |
{{/each}}

## Packages present but not built

{{#each R.uses where package.built != built}}
- {{package.name}} {{package.version}}, brought in by {{package.parents}}: {{package.built}}
{{/each}}

## Tools and miss rate

| Tool | Version | Known blind spots | Planted | Missed | Self-graded |
|---|---|---|---|---|---|
{{#each R.coverage.tools}}
| {{name}} | {{version}} | {{blind_spots}} | {{miss_rate.planted | "not measured"}} | {{miss_rate.missed}} | {{miss_rate.self_graded}} |
{{/each}}

## Completeness

{{R.coverage.completeness.estimate}} Basis: {{R.coverage.completeness.basis}}

## Exit criteria

Every use has role, negotiated flag, lifetime, class and evidence: {{yes/no — lists ids with blanks}}. Every asset source marked: {{yes/no}}.

Sign-off (assessor): {{D.signoff.stage_2 | "not yet signed"}}
