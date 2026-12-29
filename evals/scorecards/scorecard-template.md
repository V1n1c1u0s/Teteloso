# Scorecard: <Short Milestone / Task / Audit Title>

## Metadata
- **Date:** YYYY-MM-DD
- **Branch / Commit:** `<branch>` @ `<short-sha>`
- **Scope / PR:** `<Task XX / PR #N / Audit>`
- **Execution Mode:** `<Scoped Write Pass | Read-Only Audit>`

## Observed Facts & Verification Commands
Record only directly executed commands and verified outputs. Mark any unexecuted check `UNVERIFIED`.

| Check | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | `<Pass / Fail / UNVERIFIED>` |
| Rust clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | `<Pass / Fail / UNVERIFIED>` |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | `<N passed, M ignored / UNVERIFIED>` |
| TS typecheck | `npm --prefix src run typecheck` | `<Pass / Fail / UNVERIFIED>` |
| TS unit tests | `npm --prefix src test` | `<N passed / UNVERIFIED>` |
| Frontend build | `npm --prefix src run build` | `<Pass / Fail / UNVERIFIED>` |
| E2E / Visual | `npm --prefix src run test:e2e` | `<N passed / UNVERIFIED>` |
| Brand SVG eval | `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v` | `<N passed / UNVERIFIED>` |

- **Evidence paths:** `<evals/traces/... or changed files>`

## Inferred Causes & Decisions
Separate root-cause analysis, trade-offs, and design rationale from raw observations.

## Open Risks & Active Debt
List unresolved vulnerabilities, platform caveats (macOS/Linux/Windows), skipped tests, or deferred items honestly.

## Next Actions
1. Ordered, concrete follow-up action.
