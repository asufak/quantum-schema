# Stage 6 — Impact report: {{R.system.name}}

Revision `{{R.system.revision}}` · PQ-Trace {{R.method.version}} · {{R.tool.name}} {{R.tool.version}} · **from static sources only**

Target {{R.target.algorithm}}; also {{R.target.also}}. Sizes from table `{{R.tool.data_tables.pq_sizes}}`.

## Findings

| ID | Use | Class | Location | Object, encoding | Constraint | Target | Before | After | Margin | Status | Who fixes |
|---|---|---|---|---|---|---|---|---|---|---|---|
{{#each R.findings, one row per sizes entry}}
| {{id}} | {{use}} | {{impact_class}} | {{site.location}} | {{site.object}}, {{site.encoding}} | {{operator}} {{value}} {{unit}} | {{target}} | {{before}} | {{after}} | {{margin, signed}} | {{status, or "established" if D.check agrees}} | {{remediating_party}} |
{{/each}}

For a finding about a list under a size limit, Before and After are the cost of one entry ("N per entry") and Margin is how many entries fit ("N fit").

### Detail

{{#each R.findings}}
**{{id}}** — {{summary}}
Arithmetic: {{arithmetic}}
{{if provisional}}To check, read: {{lines_to_read}}{{/if}}
{{if conditional}}Rests on: {{assumptions}}{{/if}}
{{if contradictory}}Both sides: {{constraint A value}} at {{location A}}; {{constraint B value}} at {{location B}}{{/if}}
{{if D.check for this id}}Checked by {{reader}} on {{date}}: {{agrees}}. {{note}}{{/if}}
{{/each}}

## Incidental findings

Not about migration. Passed to the system owner.

| ID | Location | Description |
|---|---|---|
{{#each R.incidental}}
| {{id}} | {{location}} | {{description}} |
{{/each}}

## Impact classes

| Class | State | Reason |
|---|---|---|
{{#each R.impact_classes}}
| {{class}} | {{state}} | {{reason}} |
{{/each}}

## Coverage statement

| Item | Value |
|---|---|
| Revision | `{{R.system.revision}}` |
| Method | PQ-Trace {{R.method.version}} |
| Observed sources examined | None: static only |
| Files | {{in_scope}} in scope = {{read_full}} read in full + {{read_part}} in part + {{searched}} searched + {{skipped}} skipped + {{not_examined}} not examined |
| Findings | {{established}} established · {{provisional}} provisional · {{conditional}} conditional · {{unresolved}} unresolved · {{contradictory}} contradictory · {{no_impact_found}} no impact found |
| Incidental findings | {{incidental_count}} |
| Stops | {{count of R.stops}} |
| Tool, version, miss rate | {{each tool}} |
| Blind spots | {{each tool's blind_spots}} |
| Data tables | {{R.tool.data_tables}} |
| Completeness | {{estimate}} — {{basis}} |

## Exit criteria

All fourteen classes checked, not applicable or deferred: {{yes/no}}. Every provisional finding lists lines to read: {{yes/no}}. Every conditional finding lists assumptions: {{yes/no}}. Challenge recorded for each provisional finding: **no — a challenge is a person's task and is recorded in decisions.toml**.

Sign-off (reviewer): {{D.signoff.stage_6 | "not yet signed"}}
