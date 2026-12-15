# Orbit — Initial Architecture

> Status: initial design direction. This document records boundaries and principles, not a finalized crate layout. Implementation experience may change the design; significant changes must be recorded in `DECISIONS.md`.

## 1. Architectural goals

- Keep Linux collection separate from product/domain logic.
- Keep CLI argument parsing and rendering separate from collection.
- Make calculations and parsers testable without reading the host machine.
- Represent missing and restricted data explicitly.
- Avoid premature complexity and unnecessary crates.
- Leave a path for future TUI, desktop, PressureMap, and BuildPulse modules without implementing them now.

## 2. Conceptual layers

```text
+------------------------------+
| CLI / Presentation           |
| args, help, formatting       |
+------------------------------+
               |
+------------------------------+
| Application                  |
| command use-cases, workflow  |
+------------------------------+
               |
+------------------------------+
| Domain                       |
| models, units, calculations  |
+------------------------------+
               |
+------------------------------+
| Platform                     |
| Linux /proc, /sys, APIs      |
+------------------------------+
```

### CLI / presentation

Responsibilities:
- Parse arguments and options.
- Call application use-cases.
- Render domain results for humans.
- Map errors to useful messages and exit codes.

Must not:
- Parse `/proc` files directly.
- Contain metric calculation logic.
- Own Linux-specific assumptions.

### Application

Responsibilities:
- Coordinate the work needed by a command.
- Decide which collectors are required.
- Assemble command-level results.
- Apply timeouts or sampling policy if later required.

Must not:
- Format terminal tables.
- Depend on raw Linux file formats.

### Domain

Responsibilities:
- Represent CPU, memory, process, and system observations.
- Represent units and availability states.
- Contain pure calculations such as counter deltas and derived percentages.
- Define behavior that can be tested without the host OS.

Must not:
- Read files.
- Call Linux system interfaces.
- Depend on the CLI framework.

### Platform

Responsibilities:
- Read Linux data sources such as `/proc` and `/sys`.
- Handle file permissions, process races, and source-specific parsing.
- Convert raw platform data into domain-friendly values.
- Isolate Linux-specific code behind a clear boundary.

Must not:
- Decide terminal presentation.
- Silently fabricate values when a source is missing.

## 3. Initial project structure

Choose the simplest structure that supports the boundaries. A single Cargo package with modules is acceptable for the first milestones. Split into multiple crates only when there is a concrete benefit, such as independently reusable domain logic or a clear compile-time boundary.

A possible single-crate layout:

```text
orbit/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── main.rs
│   ├── cli/
│   ├── application/
│   ├── domain/
│   └── platform/
│       └── linux/
├── tests/
└── docs/
```

If a workspace is justified later, a possible direction is:

```text
crates/
├── orbit-domain/
├── orbit-platform-linux/
└── orbit-cli/
```

Do not create empty crates solely for future ideas. The exact structure must be chosen in Milestone 0 and documented.

## 4. Data flow

Example: `orbit system`

1. CLI parses the `system` command.
2. CLI invokes the system-overview application use-case.
3. Application requests observations from the platform collectors.
4. Platform collectors read supported Linux sources and parse them.
5. Domain calculations derive values where required (for example, CPU utilization from two counter samples).
6. Application returns a structured result.
7. CLI renders the result with units and availability information.

This flow should remain testable at each boundary.

## 5. Metric availability model

The implementation should distinguish at least these states:

- Available: a valid value was collected.
- Unsupported: this system or hardware does not expose the metric.
- Permission denied: the source exists but cannot be read.
- Unavailable: the expected source is absent or temporarily inaccessible.
- Error: collection or parsing failed.

A stale state may be added when continuous sampling exists and stale data can be identified meaningfully.

Do not collapse these states into `Option<T>` if doing so loses information needed by the CLI. The exact Rust representation is an implementation decision.

## 6. Collection and sampling

- Static information and sampled rates should be treated differently.
- Counter-derived rates require at least two observations and a measured elapsed duration.
- Use a monotonic clock for elapsed time.
- Detect counter reset, wraparound, or inconsistent samples where applicable.
- Keep the first CLI commands simple; do not introduce background workers until continuous sampling is needed.
- If background sampling is introduced, use bounded channels and bounded history.
- Collector failure should be isolated where possible.

## 7. Linux data sources

Potential sources include:

| Information | Candidate source | Important caveat |
|---|---|---|
| CPU counters | `/proc/stat` | Percentages require deltas between samples. |
| Memory | `/proc/meminfo` | `MemFree` and `MemAvailable` are not interchangeable. |
| Load average | `/proc/loadavg` | Load average is not CPU utilization. |
| Uptime | `/proc/uptime` | Parse defensively. |
| Process metadata | `/proc/<pid>/` | Processes may exit; permissions vary. |
| Process CPU | `/proc/<pid>/stat` | Parsing must account for process names containing spaces/parentheses. |
| Process memory | `/proc/<pid>/status` or `statm` | RSS semantics and source differences must be documented. |
| CPU topology/model | `/proc/cpuinfo` and other system sources | Availability and format vary by architecture/kernel. |

These are candidate sources, not a guarantee that every field will be implemented. Verify source semantics against current Linux documentation and test with fixtures.

## 8. Error handling

- Use typed errors at boundaries where callers need to distinguish failure classes.
- Preserve useful context such as the source path and operation.
- Avoid exposing noisy low-level details as the only user-facing message.
- Do not panic for ordinary environmental conditions.
- Keep parse errors distinguishable from unavailable sources.

## 9. Dependencies

No dependency is mandatory merely because it appears in this document. Evaluate each dependency when needed.

Potential categories:
- CLI argument parsing.
- Human-readable table/output formatting.
- Error context or typed error derivation.
- Logging/diagnostics for development.
- Linux system information helpers.

Before adding a dependency, document why it is needed now and whether an existing dependency or the standard library is sufficient. Avoid adding async runtimes, databases, UI frameworks, or large abstractions to the initial CLI without a concrete requirement.

## 10. Security and privacy boundaries

- Ordinary commands are read-only.
- No root requirement by default.
- No telemetry or network requests.
- Treat command lines and process metadata as potentially sensitive.
- Do not collect all environment variables.
- Do not execute shell command strings.
- Any future process-control or workload-launching feature requires explicit product and security review.

## 11. Testing boundaries

- Domain calculations: unit tests with fixed inputs.
- Platform parsers: fixture-based unit tests.
- Linux collectors: integration tests that tolerate machine differences.
- CLI: argument and output behavior tests.
- Performance: measure sampling and command overhead.
- Never make tests depend on a specific PID, hardware model, or exact live resource value.

## 12. Open architecture questions

The CLI parser question is resolved by [D-007](DECISIONS.md). The remaining questions are intentionally unresolved until evidence is available:

- Single crate or multi-crate workspace?
- Which output formatting dependency provides enough value, if any?
- Use a system-information crate, custom Linux parsing, or a measured combination?
- How should JSON output represent unavailable values and errors?
- What sampling interval is appropriate for each metric?
- Which Linux distributions and architectures should be officially supported first?

Resolve each question when it becomes necessary, then record accepted decisions in `DECISIONS.md`.
