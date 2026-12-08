# Document templates

One template per PQ-Trace artefact. `{{name}}` is a value from `record.json` (R) or `decisions.toml` (D). `{{#each list}} … {{/each}}` repeats a row. A blank decision renders as **not decided**.

Rules for every document:

1. First line under the title states the revision, the method version and, for engine runs, "from static sources only".
2. Tables only for enumerable facts; one row per item; no merged findings.
3. Locations are written `file:line`.
4. Numbers carry units. Margins carry a sign.
5. Nothing appears in a document that is not in the record or the decisions file.
6. Each document ends with its exit criteria and its sign-off line.

The templates are a specification for the renderer in `qs-report`; they are not processed by a template engine.
