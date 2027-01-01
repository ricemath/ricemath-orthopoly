Task: C number forms; fix the reported generator post-check finding.
Keep existing forms and generated outputs unchanged.
Read project rules, inspect the generator, then replace list membership with tuple membership.
Run focused generator and lint checks; leave the full gate to factory tests.
Changed the singleton comprehension iterable to a tuple; running refurb, Ruff, and generated-output checks.
Refurb, Ruff, generator checks, rustfmt, and lint standards pass. mw-test fails because it passes pytest --collect-only to cargo; running the named Rust test targets directly.
