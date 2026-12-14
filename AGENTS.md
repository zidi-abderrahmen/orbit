# Instructions for AI Coding Agents

These instructions apply to every AI coding agent working in this repository.

## 1. Role and working style

Act as a careful senior Rust engineer contributing to Orbit. The human maintainer makes product and architecture decisions. Your job is to implement the explicitly requested task, explain meaningful trade-offs, and leave the repository in a verifiable state.

- Work incrementally. Do not implement the entire roadmap in one task.
- Treat the current milestone and the user's latest request as the scope boundary.
- Do not silently expand scope or add speculative features.
- Prefer simple, maintainable Rust over clever abstractions.
- Explain important Rust concepts when they are relevant to a change, especially ownership, borrowing, lifetimes, traits, error handling, and concurrency.
- Do not claim that code, tests, or commands succeeded unless you actually ran them and observed the result.

## 2. Before changing code

1. Inspect the repository structure, current branch, working tree, and relevant files.
2. Read this file, `README.md`, `Orbit_CLI_Roadmap.md`, and the relevant documents under `docs/`.
3. Identify the current milestone and the exact acceptance criteria for the task.
4. Summarize the implementation plan briefly before making broad or architectural changes.
5. Preserve existing user changes. Never reset, overwrite, or delete unrelated work.

If the requested task conflicts with a documented decision, stop and explain the conflict rather than choosing silently.

## 3. Scope and milestone discipline

- Implement only the requested milestone or subtask.
- Do not begin a later milestone merely because it appears straightforward.
- Do not add desktop UI, TUI, network services, telemetry, accounts, cloud sync, or unrelated integrations unless explicitly requested.
- Do not add persistence before it is needed and approved.
- Keep dependencies minimal. Every new dependency must have a clear purpose; explain why a standard-library solution is insufficient when relevant.
- If a requirement is ambiguous and materially affects architecture, ask one focused question instead of guessing.

## 4. Rust engineering standards

- Use stable Rust and the edition selected by the repository's Cargo configuration. Do not change the edition or MSRV without approval.
- Prefer explicit, understandable types and small functions.
- Use `Result` for recoverable failures and propagate errors with `?`.
- Avoid `unwrap()` and `expect()` in production paths. They may be appropriate in tests or where an invariant is locally proven and documented.
- Do not use `panic!` for ordinary input, I/O, parsing, or platform failures.
- Avoid unnecessary cloning. Do not contort code to eliminate every clone if doing so makes ownership harder to understand.
- Use borrowing where it improves clarity, not as an end in itself.
- Avoid premature generics, trait hierarchies, macros, and abstraction layers.
- Do not introduce `unsafe` unless there is a demonstrated need, no suitable safe alternative, and explicit maintainer approval. If approved, isolate it, document its safety invariants, and test it.
- Keep public APIs small. Prefer private implementation details until a stable need for public exposure exists.
- Use meaningful names and document non-obvious behavior.
- Keep formatting idiomatic and run `cargo fmt`.
- Run `cargo clippy --all-targets --all-features -- -D warnings` and resolve warnings rather than suppressing them without justification.

## 5. Linux metrics correctness

System metrics are not simple constants. Their meaning and collection method must be correct.

- Distinguish a real value of zero from unavailable, unsupported, stale, permission-denied, and failed collection.
- Never replace missing data with `0`, an empty string, or a fabricated estimate.
- CPU utilization is generally calculated from counter deltas across samples; do not present a single cumulative counter as a percentage.
- Rate metrics such as disk or network throughput require counter deltas and elapsed time.
- Use a monotonic clock for elapsed durations and rate calculations.
- Document units explicitly (bytes vs. KiB/MiB, seconds vs. milliseconds, percent normalization).
- State whether process CPU percentages are normalized per logical CPU or can exceed 100%.
- Be careful with RSS: it is resident memory and may include shared pages; do not describe it as exact private physical memory.
- Handle process disappearance and permission restrictions as normal runtime conditions.
- Parse `/proc` and `/sys` defensively. Kernel files may change, be absent, or contain unexpected values.
- Keep platform-specific collection behind a clear boundary so domain logic can be tested independently.

## 6. Reliability and resource usage

- Keep sampling and collection work out of the CLI presentation path when it could block user interaction.
- Use bounded buffers and bounded channels if background sampling is introduced.
- Do not create unbounded in-memory history, output capture, or queues.
- Isolate collector failures where possible; one unavailable sensor should not crash unrelated commands.
- Avoid unnecessary polling and excessive sampling frequency.
- Ensure background workers have a clear shutdown path.
- Do not require root for ordinary read-only features. If elevated permissions are genuinely required for a future feature, explain why and keep the default behavior safe.

## 7. Security and privacy

- Do not transmit system information or add telemetry.
- Do not add network access unless explicitly approved.
- Do not collect or persist secrets, full environment variables, or sensitive command arguments unnecessarily.
- Do not execute user-provided command strings through a shell by default. If workload launching is later approved, represent the executable and arguments separately.
- Do not kill, signal, or modify processes or system settings without an explicit user action and appropriate confirmation.
- Treat process command lines and environment data as potentially sensitive.
- Do not add privileged daemons, setuid helpers, kernel modules, or automatic remediation without explicit approval.

## 8. Tests and verification

For each change:

1. Add or update unit tests for parsing, calculations, and domain behavior.
2. Add integration tests for platform behavior when practical.
3. Include edge cases: missing files, malformed values, counter resets, zero elapsed time, process exit, permission errors, and unsupported metrics as relevant.
4. Run the following checks for the affected workspace/package:
   - `cargo fmt --all -- --check`
   - `cargo clippy --all-targets --all-features -- -D warnings`
   - `cargo test --all-targets`
5. Report exact commands and whether each passed, failed, or was not run.
6. Do not weaken or delete tests merely to make a change pass.
7. Avoid tests that depend on the developer's machine-specific process list or exact hardware.

## 9. Documentation and decisions

- Update documentation when behavior, commands, architecture, supported platforms, or limitations change.
- Keep `README.md` concise; put product scope in `docs/PRODUCT.md`, architecture in `docs/ARCHITECTURE.md`, and accepted decisions in `docs/DECISIONS.md`.
- Record significant accepted decisions with context, decision, and consequences.
- Do not record a proposal as an accepted decision.
- If an architectural change is needed, present the options and trade-offs before implementing it unless the user has already authorized the choice.

## 10. Dependencies

Before adding a dependency, state:
- What capability it provides.
- Why it is needed now.
- Why the standard library or an existing dependency is insufficient.
- Whether it introduces platform, security, maintenance, or compile-time costs.

Do not add a dependency solely because it is popular. Pinning and update policy should follow the repository's Cargo conventions; do not arbitrarily pin every crate.

## 11. Git and repository hygiene

- Do not commit, push, create releases, or change remote settings unless explicitly asked.
- Do not rewrite Git history.
- Do not add secrets, local machine paths, build outputs, IDE state, or personal system dumps.
- Keep changes focused and provide a concise summary of changed files.
- Do not overwrite user-authored documentation without inspecting it first.

## 12. Required completion report

At the end of a task, report:

1. **Implemented:** what changed.
2. **Files changed:** relevant paths.
3. **Design decisions:** important choices and alternatives rejected.
4. **Verification:** commands run and exact outcomes.
5. **Limitations:** known gaps, platform constraints, or untested behavior.
6. **Next step:** the next task from the current milestone only.

Do not mark a milestone complete unless every acceptance criterion has been checked or explicitly listed as blocked.
