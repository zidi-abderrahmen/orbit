# Orbit — Architecture Decision Log

This file records accepted decisions that materially affect Orbit's product, architecture, security, or maintenance.

A proposal is not an accepted decision. Do not add an item here until the maintainer has approved it.

## Decision status vocabulary

- **Accepted:** approved and currently in force.
- **Proposed:** under discussion; not permission to implement.
- **Superseded:** replaced by a later decision.
- **Rejected:** considered and not selected.

---

## D-001 — Start with a Linux CLI

- **Status:** Accepted
- **Date:** 2026-12-14
- **Context:** Orbit's longer-term direction may include interactive and graphical interfaces, but starting with a UI would add complexity before the monitoring data model and collectors are proven.
- **Decision:** Build Orbit CLI as the first deliverable. Establish correct domain models and Linux collection boundaries before adding a TUI or desktop interface.
- **Consequences:**
  - Initial work focuses on command-line inspection.
  - The CLI is not required to contain continuous dashboard behavior.
  - Future interfaces should reuse the core/domain and collection logic.
  - UI technology remains undecided.

## D-002 — Local-first and no telemetry by default

- **Status:** Accepted
- **Date:** 2026-12-14
- **Context:** Orbit inspects potentially sensitive local system and process information. A remote service is not needed for the initial product.
- **Decision:** Initial Orbit CLI operates locally and does not transmit system information or include telemetry.
- **Consequences:**
  - No accounts, cloud backend, or network dependency in the initial CLI.
  - Any future network feature requires explicit product approval and a privacy/security review.

## D-003 — Read-only initial CLI

- **Status:** Accepted
- **Date:** 2026-12-14
- **Context:** Inspection is the first product capability. Process-control actions introduce additional risk and are not required to establish the monitoring foundation.
- **Decision:** Initial CLI commands are read-only. Do not signal, terminate, or modify processes or system configuration.
- **Consequences:**
  - Process inspection is allowed.
  - Process termination and automatic remediation are out of scope for the first CLI release.
  - Future process-control functionality requires a separate decision.

## D-004 — Explicitly represent unavailable metrics

- **Status:** Accepted
- **Date:** 2026-12-14
- **Context:** Linux metric sources vary by kernel, hardware, permissions, and environment. Treating missing data as zero would mislead users.
- **Decision:** Orbit must distinguish valid zero values from unsupported, unavailable, permission-denied, stale, and failed observations where relevant.
- **Consequences:**
  - Domain and presentation models must preserve availability information.
  - Collectors must not silently substitute zero for missing data.
  - Tests must cover missing and malformed sources.

## D-005 — Avoid premature architecture and dependencies

- **Status:** Accepted
- **Date:** 2026-12-14
- **Context:** A future modular product does not require a large multi-crate workspace or async runtime on day one.
- **Decision:** Start with the simplest Rust project structure that preserves clear module boundaries. Add crates and dependencies only when a concrete need is demonstrated.
- **Consequences:**
  - Single-crate modules are acceptable for the initial foundation.
  - Workspace conversion is allowed when justified and documented.
  - Do not add async, database, UI, or workload dependencies for hypothetical future features.

## D-006 — Initial CLI interface limited to read-only system and process inspection

- **Status:** Accepted
- **Date:** 2026-12-14
- **Context:** Issue #4 required the first official CLI contract. Roadmap examples predate the approved interface: they showed CPU as the default process sort field, `--filter` for name filtering, JSON output in the first release, and a broader command tree that includes watch, disk, and network commands. Defining all of that now would require metric behavior that has not been designed or validated.
- **Decision:** The initial CLI contract is limited to `orbit system`, `orbit cpu`, `orbit memory`, `orbit processes`, and `orbit process inspect <PID>`, plus `--help` and `--version`. [`CLI_CONTRACT.md`](CLI_CONTRACT.md) is the authoritative interface specification. JSON output, watch mode, disk and network commands, process CPU percentage, CPU-based process sorting, and process control are excluded. Exit codes are `0` (success, including partial results), `1` (runtime or collection failure, including a missing PID), and `2` (usage error).
- **Alternatives considered:** Implementing the roadmap's full initial command tree and JSON output before metric semantics were validated; leaving the interface undocumented until collectors existed. Both risked locking in unvalidated behavior.
- **Consequences:**
  - `README.md` and `PRODUCT.md` reference the contract instead of deferring command names.
  - `orbit processes` defaults to memory sorting with 20 rows.
  - Later features require their own approved specification and remain roadmap candidates.
  - Roadmap examples that conflict with the contract are superseded, not rewritten.
- **References:** Issue #4; [`CLI_CONTRACT.md`](CLI_CONTRACT.md).

## D-007 — Use Clap's derive API for CLI argument parsing

- **Status:** Accepted
- **Date:** 2026-12-15
- **Context:** M1 needs a parser for the command interface in `CLI_CONTRACT.md`. The parser must model nested subcommands, validate options and PIDs, generate help and version output, write usage errors to stderr with exit code `2`, and be testable without exiting the process. Orbit has no dependencies today and its only Rust-version constraint is the edition 2024 requirement.
- **Decision:** Adopt `clap` 4.6.x with the derive API and this minimal feature set: `clap = { version = "4.6", default-features = false, features = ["std", "derive", "help", "usage", "error-context"] }`. Declare only the commands and options approved in [`CLI_CONTRACT.md`](CLI_CONTRACT.md), using enums and `value_parser`/`ValueEnum` for typed validation. Disable Clap defaults that are outside the contract: the implicit `help` subcommand and the `-h`/`-V` short aliases, exposing only the documented `--help` and `--version`. Do not enable `color`, `suggestions`, `wrap_help`, `env`, `unicode`, `string`, `cargo`, `debug`, `deprecated`, or unstable features.
- **Alternatives considered:**
  - **Clap builder API:** Same parser runtime and contract behavior, but a static command tree would be built imperatively and values read through string-keyed matches. More boilerplate and more opportunity for help/parsing drift; no functional gain for this fixed command set.
  - **Standard-library parser:** Removes the dependency, but requires implementing subcommand dispatch, option/value parsing, duplicate detection, validation messages, usage/help/version output, and exit mapping. That is more code and more risk than the contract warrants, and it would grow with later milestones.
- **Consequences:**
  - When implemented, `Cargo.toml` gains one direct dependency and `Cargo.lock` records the resolved graph. This is allowed by D-005 because the need is concrete; it is not a precedent for speculative dependencies.
  - Clap 4.6.10 (verified current stable) declares Rust 1.85 and edition 2024 for `clap`, `clap_builder`, and `clap_derive`. This matches the edition-2024 floor; no edition or MSRV change is proposed. Re-check the declared `rust-version` before updating Clap.
  - Clap's `Error::exit_code()` returns `0` for help/version on stdout and `2` for usage errors on stderr, matching the contract. Runtime and collection failures remain Orbit's responsibility and map to exit `1`.
  - `ArgAction::Set` rejects repeated `--sort`, `--limit`, and `--name` as usage errors, matching the contract.
  - `clap_derive` adds build-time proc-macro dependencies (`proc-macro2`, `quote`, `syn`, `heck`). Normal dependencies are `clap_builder`, `anstyle`, and `clap_lex`; there is no async runtime, network access, or system library dependency. Omitting `color` avoids `anstream`; omitting `suggestions` avoids `strsim`; omitting `wrap_help` avoids `terminal_size`.
  - Parser unit tests must use `try_parse_from` and assert parsed values plus `ErrorKind`/`exit_code`; tests must not call process-exiting helpers.
  - Help and error text is plain until a separate color decision; Orbit's report coloring remains independent of the parser.
- **References:**
  - Issue #6 (M1 — Select and Approve the CLI Argument Parser)
  - [`CLI_CONTRACT.md`](CLI_CONTRACT.md)
  - [Clap on crates.io](https://crates.io/crates/clap?utm_source=chatgpt.com)
  - [Clap on GitHub](https://github.com/clap-rs/clap?utm_source=chatgpt.com)
  - [Clap documentation](https://docs.rs/clap/latest/clap/?utm_source=chatgpt.com)
  - Clap source for `Error::exit_code`, `ArgAction::Set`, and `disable_help_subcommand`

---

## Resolved questions

| ID | Question | Resolution |
|---|---|---|
| P-001 | Which CLI parser should be used? | Resolved by D-007: Clap 4.6 derive API. |

## Proposed decisions / questions to resolve later

These are not approved implementation choices.

| ID | Question | Resolve when |
|---|---|---|
| P-002 | Should output formatting use a table crate or a small custom renderer? | When the first human-readable output is implemented. |
| P-003 | Should system metrics use a helper crate, custom Linux parsers, or a combination? | Before the Linux collector implementation. |
| P-004 | Single crate or workspace? | During Milestone 0, based on actual boundaries. |
| P-005 | Which Linux distributions/architectures are officially supported? | Before the first release. |
| P-006 | Should JSON output be part of the first release? | Deferred by D-006 for the initial CLI contract; revisit when a machine-readable output milestone is planned. |
| P-007 | What sampling intervals are appropriate? | After measurement and performance testing. |

## Adding a decision

Use this template:

```markdown
## D-XXX — Short decision title

- **Status:** Proposed / Accepted / Superseded / Rejected
- **Date:** YYYY-MM-DD
- **Context:** What problem or choice prompted this decision?
- **Decision:** What was selected?
- **Alternatives considered:** What else was considered and why was it not selected?
- **Consequences:** What becomes easier, harder, or constrained?
- **References:** Related issues, pull requests, benchmarks, or documentation.
```

When a decision is superseded, keep the old entry and link it to the newer decision. Do not silently erase project history.
