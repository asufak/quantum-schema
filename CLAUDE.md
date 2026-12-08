# Working in this repository

## Project rules

- Licence is MIT. No AGPL, GPL or unlicensed code. Re-implement ideas; do not copy code from other projects.
- The method (PQ-Trace, `docs/`) leads; the engine (`quantumschema/`) implements it.
- Third-party code under `external_repos/` and `pilots/*/target/` is untrusted: never build or run it without the owner's say-so, and never commit it.

## GitHub

- Account: `asufak`. Default branch: `main`.
- Commit as `Abdullahi A Ahmad <365679738+asufak@users.noreply.github.com>`. This address is linked to the account, so commits count as contributions, and it keeps the owner's real address out of public history. Do not use any other address.
- Commit and push only when the owner asks.
- Merge pull requests locally: `git merge --no-ff <branch>` on `main`, then push. Do not merge on GitHub or with `gh pr merge`: GitHub then writes the account's primary address into the merge commit. The seven merge commits before 2026-12-08 carry it; the owner decided to leave that history as it is.

## Contributions: at least 50 per sprint, all real

The goal is a contribution record that reflects the work actually done. What GitHub counts: commits on the default branch of a non-fork repository, opened issues, opened pull requests, and pull-request reviews. Contributions in a private repository show on the profile only if the owner has turned on private contributions.

**How the number is reached: by working in small, complete steps, not by padding.**

1. **One logical change per commit.** A type, a table, a parser rule, a test, a fix, a document section. Each commit builds and its tests pass. Write the commit when the step is done, not at the end of the day.
2. **Tests travel with the code they test**, in the same commit or the next one.
3. **One issue per task** in the sprint plan, opened at the start of the sprint. Close it from the commit or pull request that finishes it (`Closes #n`).
4. **One pull request per milestone or coherent feature**, from a short-lived branch, merged locally with a merge commit so the individual commits reach `main`. Do not squash: squashing turns many contributions into one.
5. **Record decisions and findings as issues** when they arise: a failed acceptance test, a stop the engine cannot get past, a table row that needs verifying.

**Never do any of these:**

- empty commits, whitespace-only commits, or splitting one change across commits to raise the count;
- changing commit dates;
- commits that do not build or that leave tests failing;
- generated or bulk-reformatted files committed to add volume;
- issues or pull requests with no real content.

If a sprint's honest work falls short of 50, report the shortfall. Do not make it up with filler.

### Budget per sprint

| Sprint | Issues opened | Commits | Pull requests | Expected total |
|---|---|---|---|---|
| 1 Skeleton and inventory | 10 (one per task in milestones 1 and 2) | 40: model types, three data tables, ledger, manifest and lock-file readers, call-site finder, two commands, tests for each | 2 | about 52 |
| 2 Direct limits | 8 (seven detectors, fixtures) | 45: each detector with its fixtures and tests, SQL reader in steps, constant evaluation | 2 | about 55 |
| 3 Report and version 0.1 | 12 (arithmetic, statuses, five documents, merge, self-test, comparison, release) | 40 | 3 | about 55 |
| 4–6 Tracing | 10 each, including one per stop carried over from 0.1 | 40 each | 2 each | about 52 each |
| 7 Integration | 8 | 40: MCP tools one at a time, CycloneDX, SARIF | 2 | about 50 |
| 8+ Breadth | 10 | 40 | 2 | about 52 |

At the end of each sprint, count the sprint's commits on `main` and the issues and pull requests opened, and report the figure to the owner with the demo.
