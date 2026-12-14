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

---

## Proposed decisions / questions to resolve later

These are not approved implementation choices.

| ID | Question | Resolve when |
|---|---|---|
| P-001 | Which CLI parser should be used? | When command structure is implemented. |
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
