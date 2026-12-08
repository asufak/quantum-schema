# Stage 3 — Flow map: {{R.system.name}}

Revision `{{R.system.revision}}` · PQ-Trace {{R.method.version}} · from static sources only

{{#each R.uses that have sites}}
## {{id}} — {{operation}}

| Site | Object | Action | Location | Encoding | Per item | Collection | Bounded by | Embedded in | Constraint | Fixed or bound | Source | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
{{#each sites of this use, one row per constraint; a site with none has an empty constraint}}
| {{site.id}} | {{object}} | {{action}} | {{location}} | {{encoding}} | {{multiplicity.per_item}} | {{multiplicity.collection}} | {{multiplicity.bounded_by}} | {{enclosing}} | {{operator}} {{value}} {{unit}} | {{kind}} | {{source}} {{table_row}} | text {{evidence.text}}, meaning {{evidence.meaning}} |
{{/each}}

{{#if any site of this use has a basis}}
Reached by tracing:

{{#each sites of this use that have a basis}}
- {{id}}: {{basis}}
{{/each}}
{{/if}}
{{/each}}

## Sites found by name

Tied to no use: nothing was traced to them. Same columns as above.

{{#each R.sites that have no use}}
| {{site.id}} | … |
{{/each}}
{{#each R.sites that have no use}}
- {{id}}: {{basis}}
{{/each}}

## Stops

| ID | Use | Location | Reason | Note |
|---|---|---|---|---|
{{#each R.stops}}
| {{id}} | {{use}} | {{location}} | {{reason}} | {{note}} |
{{/each}}

## Leads not tied to a cryptographic object

| ID | Location | Value | Note |
|---|---|---|---|
{{#each R.leads}}
| {{id}} | {{location}} | {{value}} {{unit}} | {{note}} |
{{/each}}

## Exit criteria

Every quantum-vulnerable use has a flow map or a stop: {{yes/no}}. Every stop has a reason: {{yes/no}}.

Sign-off (assessor): {{D.signoff.stage_3 | "not yet signed"}}
