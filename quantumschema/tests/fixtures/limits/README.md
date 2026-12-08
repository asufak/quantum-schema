# Fixture: a made-up relay

Not a real program and never compiled. It exists so that every detector has
one planted case it must find and at least one near-miss it must not report.

- A line marked `PLANT:name` must be reported.
- A line marked `NEAR:name` looks similar and must not be.

The tests in `crates/qs-cli/tests/fixture.rs` look the markers up by name, so
lines can move without the tests changing. Written for this project; MIT.
