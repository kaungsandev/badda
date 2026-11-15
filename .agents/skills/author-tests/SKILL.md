---
name: author-tests
description: Write unit, integration, fixture, mock or harness files in the project's test locations when the User explicitly asks for tests, without executing them, without reporting a result and without touching CI. Use only when the brief mentions tests, fixtures, mocks or test scaffolding. Do not use to validate code, to check behaviour, or on your own initiative.
---

# Author tests (never run them)

Quality is human-owned (`AGENTS.md` §8). This skill produces test artifacts; the User runs them.

## When to use

- The User asks for tests, fixtures, mocks, a test harness or test scaffolding.
- A feature brief contains an "Acceptance" section and the User asks to encode it.

## When not to use

- Any task that does not explicitly mention tests.
- "Make sure it works", "verify", "check" — those are refusals, not test requests. Ask what artifact is wanted.

## Locations

| Artifact | Location |
| --- | --- |
| UI unit/component test | `src/features/<f>/__tests__/<name>.test.tsx` |
| UI shared test | `src/lib/<area>/__tests__/<name>.test.ts` |
| Rust unit test | `#[cfg(test)] mod tests` at the bottom of the file under test |
| Rust integration test | `src-tauri/tests/<feature>_<behaviour>.rs` |
| Fixture / builder | next to the test, or `src-tauri/tests/fixtures/` |
| Mock of a port | implement the domain trait in the test module |

Never place tests inside `src/features/_template/`. Never add a test dependency to a manifest unless the User assigned that dependency.

## Procedure

1. **Restate the acceptance criterion** the User gave, verbatim, at the top of the test file as a comment.
2. **Choose one location** from the table. No test outside these locations.
3. **Write the Arrange/Act/Assert body** against the public surface of the feature (`index.ts`, `mod.rs`) or against a domain trait — never against a private helper.
4. **Name it** `<behaviour>_<condition>_<expectation>` (Rust) or `it('<behaviour> when <condition>')` (TS).
5. **Add fixtures as explicit builders**, not shared mutable state.
6. **For UI tests, mock the gateway** (`api/client.ts`) — never mock `invoke` directly, never mock React internals.
7. **For Rust, use the repository trait** with an in-memory implementation — never a real database file.
8. **Do not add a test runner, config or script** unless the User assigned it. If none exists, say so in the report as a blocker.
9. **Report the files only.** No pass/fail, no coverage, no output.

## Forbidden

- Running the test, the runner, the compiler or any command.
- Installing a test dependency.
- Snapshotting rendered UI.
- Writing a test that asserts on another feature's internals.
- Reporting "all tests pass" or any equivalent claim.
- Writing tests as a substitute for asking the User what behaviour matters.

## Checklist

- [ ] the brief explicitly asked for tests
- [ ] each test maps to a stated acceptance criterion
- [ ] located per the table
- [ ] asserts only through the public surface or a domain trait
- [ ] no dependency added
- [ ] nothing executed
- [ ] report lists files only
