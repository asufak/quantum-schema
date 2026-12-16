# Sprint 13: the method server run by hand

**Date:** 16 December 2026. **Not a measurement.** The system is `quantumschema/examples/token-service`, eight small files of Python, SQL and nginx configuration. It was written for this run by the session that wrote the server, which therefore knew what was in it. No person took part. The run was made to see whether `method-server.md` works on a system that is not Rust, and where it lets something through that the method does not.

Driven one call at a time with `quantumschema method call`.

## How far it went

| Stage | Reached |
|---|---|
| 1 Scope | The assistant's part recorded. Waits for a person: five programme inputs, the threat assumption, the planning horizon, deadlines |
| 2 Inventory | Complete, unsigned. Five uses: token signing, token checking, TLS key exchange, TLS certificate, a SHA-256 digest. Eight files read in full. Nine of fourteen asset sources marked not examined |
| 3 Trace | Finished for token signing (three steps, four limits) and for TLS key exchange (no flow map: the handshake is inside nginx, recorded as a stop). Not started for the other two |
| 4, 5 | Wait for a person. A question on the disposition was recorded with a proposal |
| 6 Impact | Finished for token signing, on a working assumption of ML-DSA-44 |
| 7 to 10 | Not reached |

Nothing is signed, so the result is a draft with no conformance level, and every document says so.

## What it found for token signing

All conditional, because the target is an assumption and not a decision. The sizes and sums are the server's.

| Place | Limit | After | Margin |
|---|---|---|---|
| `sessions.token` | 512 characters | 3,327 | −2,815 |
| The cookie, in one request header line through nginx | 2,048 bytes | 3,343 | −1,295 |
| The cookie in a browser (a default, not stated by the system) | 4,096 bytes | 3,343 | 753 |

Also: partners that check tokens themselves would refuse an algorithm they do not know (I9). Apart from migration: the session token is written to the log in clear.

## What was refused, as it should be

- A citation one line off: the refusal gave what the line does read.
- A disposition with no person named: the refusal said to record a question and ask.
- Impact analysis before the trace was finished, and finishing it with two unchallenged "no impact" results.

## What the run changed

1. **A trace was accepted as finished with no limit at any step.** The limits had been refused, for naming the wrong step, and nothing asked for them again. Each step now needs a limit, or the statement that none was found and where one was looked for; and every limit must be compared with the new size before stage 6 is finished.
2. The schedules of stage 10 were asked for at the first call. They now wait until something is planned.
3. The condition under which a limit applies was recorded and not shown beside the sum.
4. A defect noted for a use was printed twice.

## What it does not show

- That an assistant that did not write the server follows it, or finds what a careful reader finds. That needs a fresh assistant on a system neither has seen, against a sheet written first (#156).
- That a person finds the questions and the sign-off workable. Stages 4, 5 and 7 to 9 have been taken to a signature only in the tests.
- That what is recorded is right. The server checks that a quotation is on its lines, not that it means what is said of it.
