# Orbit CLI Contract

- **Status:** Accepted — authoritative specification for the initial CLI interface
- **Date:** 2026-12-14
- **Related:** Issue #4 (Define Initial CLI Contract)
- **Applies to:** the first Orbit CLI release on Linux

This document specifies the observable interface of the Orbit CLI: the command hierarchy, the responsibility of each command, accepted arguments and options, defaults, validation rules, human-readable output behavior, metric availability and error behavior, and exit codes.

It is a specification, not an implementation guide. Architecture boundaries remain as described in [`ARCHITECTURE.md`](ARCHITECTURE.md): commands must not parse `/proc` directly, and presentation must not own metric calculations.

The key words **must**, **must not**, **should**, and **may** are used normatively.

---

## 1. Scope and authority

The initial CLI contract consists of exactly these commands:

- `orbit --help`
- `orbit --version`
- `orbit system`
- `orbit cpu`
- `orbit memory`
- `orbit processes [OPTIONS]`
- `orbit process inspect <PID>`

No other command, option, or output mode is part of the initial contract. Help for individual commands (for example, `orbit processes --help`) is part of help behavior, not an additional command or option.

This document is authoritative where other planning documents differ. In particular, it supersedes illustrative examples in `Orbit_CLI_Roadmap.md` that:

- use `--filter` instead of `--name`;
- show CPU as the default process sort field;
- place JSON output, `orbit watch`, `orbit disk`, `orbit network`, or a dedicated "not found" exit code within the initial CLI scope.

Those roadmap items remain candidates for later milestones; they are not approved interface here. Changing a command name, default, validation rule, or exit code requires updating this document. Material product or architectural changes must also be recorded in [`DECISIONS.md`](DECISIONS.md).

## 2. Command hierarchy

```text
orbit
├── --help
├── --version
├── system
├── cpu
├── memory
├── processes [OPTIONS]
└── process
    └── inspect <PID>
```

| Command | Purpose |
|---|---|
| `orbit --help` | Print top-level help and the command hierarchy to stdout. |
| `orbit --version` | Print the Orbit version to stdout. |
| `orbit system` | Show a system overview: CPU, memory, swap, uptime, and load average. |
| `orbit cpu` | Show CPU utilization, logical CPU count, and per-core utilization where supported. |
| `orbit memory` | Show RAM and swap information with explicit units. |
| `orbit processes` | List processes with sorting, filtering, and a display limit. |
| `orbit process inspect <PID>` | Show detailed, read-only information about one process. |

Commands are read-only. They must not signal, terminate, or modify processes, files, or system configuration.

## 3. Global behavior

### 3.1 Help

- `orbit --help` writes help text to stdout and exits with code `0`.
- Help must list the documented commands and options and must not advertise commands or options outside this contract as if they were available.
- Help for individual commands (for example, `orbit processes --help`) must be available for discoverability, must write to stdout, and must exit with code `0`.

### 3.2 Version

- `orbit --version` writes a single version line to stdout and exits with code `0`.
- The reported version must match the package version.

### 3.3 Invocation errors

- Running `orbit` with no command is a usage error: a short message and usage hint go to stderr, and the exit code is `2`.
- An unknown command, an unknown option, a missing required value, an extra argument, or an invalid option value is a usage error with exit code `2`.
- Usage errors must identify the offending argument and, where applicable, the accepted values.
- Commands must never panic for ordinary invalid input.

### 3.4 Streams

- The requested report goes to stdout.
- Errors, warnings, and usage diagnostics go to stderr.
- stdout must not contain banners, progress messages, warnings, or other diagnostics that are not part of the report.

## 4. Command responsibilities

### 4.1 `orbit system`

Collects and displays a one-shot system overview containing:

- CPU utilization.
- Memory summary.
- Swap summary.
- Uptime.
- Load average.

CPU utilization is sampled as described in section 8.1. The overview must label each section and each unit, and must mark any metric that could not be collected instead of omitting it silently.

A failure in one collector must not prevent the other sections from being displayed. See section 7.4 for the exit code when no section can be collected.

### 4.2 `orbit cpu`

Collects and displays:

- Total CPU utilization as a percentage.
- The number of logical CPUs.
- Per-core utilization where the underlying source supports it, identified by core index.

Rules:

- Utilization must be derived from at least two valid counter samples.
- The logical CPU count must be derived from a reliable source. If it cannot be determined, it is reported as unavailable rather than guessed.
- If per-core data is unsupported or unavailable, total utilization and the logical CPU count are still displayed, and per-core output is marked accordingly.
- CPU utilization must not be presented as CPU pressure, and load average must not be presented as CPU utilization.
- Values must remain within the valid percentage range; invalid deltas must not produce negative values, `NaN`, or infinity.

### 4.3 `orbit memory`

Collects and displays RAM and swap values with explicit units, including where available:

- Total RAM.
- Available RAM (`MemAvailable`).
- Free RAM (`MemFree`).
- Buffers and cached memory.
- Swap total, swap free, and swap used.

Rules:

- `MemFree` and `MemAvailable` are distinct values and must be labelled distinctly.
- A derived "used" value must state its formula in the output or its documentation. `total - free` must not be labelled as application memory usage.
- If `MemAvailable` is missing, the value is reported as unavailable; it must not be replaced by `MemFree`.
- A swap total of zero is a real value and may be described as "none configured". It must not be confused with an unavailable metric.
- Missing optional fields must not abort the report.

### 4.4 `orbit processes [OPTIONS]`

Lists processes with useful read-only metadata.

Default columns must include:

- PID.
- Process name.
- State.
- Resident set size (RSS).

The user (owner) may be included where it can be resolved. Process CPU percentage is not part of this contract; see section 11.

Rules:

- Processes that disappear during collection are skipped normally; they must not abort the listing.
- Individual processes that cannot be read (for example because of permissions) are skipped and counted in a warning on stderr. They must not abort the listing either.
- RSS must be labelled as resident memory, not as private or unique memory.
- The command must not display process command-line arguments or environment variables by default.
- When the limit hides processes, the report must state how many processes are shown and how many were available in total.
- If no process matches an explicit `--name` filter, the command exits successfully and reports that no processes matched.

### 4.5 `orbit process inspect <PID>`

Displays detailed, read-only information about a single process identified by PID.

Required fields where available:

- PID.
- Process name.
- State.
- Parent PID.
- Owner (resolved user name, or a clearly marked numeric UID when no name can be resolved).
- RSS, labelled as resident memory.

Additional fields such as virtual memory size, thread count, executable path, or start time may be shown when they can be collected reliably. Any additional field must follow the same availability and unit rules.

Rules:

- The PID must be a positive decimal integer.
- Invalid PID input is a usage error: exit code `2`, message on stderr.
- A PID that does not correspond to a running process is a runtime error: exit code `1`, with a clear message naming the PID.
- Permission restrictions must be reported explicitly, not as "not found" and not as zero. If the process exists but cannot be inspected, the message must say that access was denied and identify the PID.
- Optional fields that are individually unreadable are displayed with their availability state; the command still exits `0` if the process itself was identified.
- Command-line arguments and environment variables must not be displayed by default.
- No signaling, termination, or modification is performed.

## 5. Arguments, options, defaults, and validation

### 5.1 `orbit processes` options

| Option | Value | Default | Validation |
|---|---|---|---|
| `--sort <FIELD>` | `memory` or `pid` | `memory` | Any other value is a usage error (exit `2`). |
| `--limit <N>` | Positive integer | `20` | `0`, negative numbers, non-numeric values, and values that cannot be represented as a row count are usage errors (exit `2`). |
| `--name <TEXT>` | Non-empty text | No filter | Case-insensitive substring match on the process name. An empty value is a usage error (exit `2`). |

Semantics:

- `--sort memory` sorts by RSS, descending.
- `--sort pid` sorts by PID, ascending.
- Ties in the memory sort are broken by PID ascending so that output is deterministic.
- `--name` matches the process name (the kernel-reported command name), not the full command line. This avoids exposing or matching on potentially sensitive arguments.
- Filtering is applied before sorting and limiting.
- Options may appear in any order. Repeating a single-valued option (`--sort`, `--limit`, or `--name`) is a usage error with exit code `2`.
- The default invocation is equivalent to `orbit processes --sort memory --limit 20`.

### 5.2 `orbit process inspect` argument

| Argument | Value | Validation |
|---|---|---|
| `<PID>` | Positive decimal integer | `0`, negative numbers, non-numeric text, extra positional arguments, and values outside the platform PID range are usage errors (exit `2`). |

The PID refers to the process at collection time. PIDs may be reused, so the contract does not guarantee that a PID refers to the same process across separate invocations.

### 5.3 Shared options

No shared options are part of this contract. In particular, `--json`, `--no-color`, `--interval`, and `--filter` are not accepted. Color capability is detected, not configured (section 6.4).

## 6. Human-readable output contract

Human-readable output is the default and the only output format in this contract.

### 6.1 General rules

- Every metric must have an explicit unit where the metric has one.
- Byte values are stored as bytes internally and displayed in binary units: `B`, `KiB`, `MiB`, `GiB`, based on powers of 1024. Decimal `MB`/`GB` must not be used.
- Percentages are displayed with a `%` suffix and at most one decimal place.
- CPU counts and PIDs are displayed as integers without a unit.
- Columns should be aligned, and rounding must be consistent within a report.
- Output must remain readable at a normal terminal width (about 80 columns) with default options. Numeric columns must not be truncated; long process names may be truncated with a visible ellipsis.
- Excessive decoration must be avoided. Separation lines and headings are acceptable; large ASCII art is not.
- Each report must include a clearly labelled collection time (a snapshot timestamp) with an explicit timezone (`Z` or a numeric offset). The timestamp describes when the observation was collected, not when it was printed.

### 6.2 Units and labels

- Memory, swap, and RSS values use binary units.
- Uptime uses explicit day/hour/minute units rather than a bare number of seconds.
- Load average is displayed over 1, 5, and 15 minute intervals, labelled as load average. It is a unitless task-count average and must not be labelled as a percentage of CPU capacity.
- CPU utilization percentages state whether they describe total capacity or an individual logical CPU.

### 6.3 Unavailable values

Unavailable data must be rendered with an explicit state, using these labels:

| State | Display label |
|---|---|
| Available | The formatted value with unit |
| Unsupported | `unsupported` |
| Permission denied | `permission denied` |
| Unavailable | `unavailable` |
| Failed | `failed` |

A missing, unsupported, restricted, or failed metric must never be rendered as `0`, an empty cell, or a fabricated estimate.

### 6.4 Color

- Color may be used only for emphasis such as headings, labels, or state words.
- Color must not be the only way to convey a state; the text label must remain readable without color.
- Color must be disabled when stdout is not a terminal, when `NO_COLOR` is set, or when `TERM` is `dumb`.
- stderr diagnostics follow the same rule.

### 6.5 Warnings and partial results

- A metric that cannot be collected is marked inline and must not remove unrelated metrics from the report.
- Additional context that does not fit inline (for example, "3 processes could not be read: permission denied") may be printed as a warning on stderr after the report.
- Warnings must not be mixed into stdout.
- Partial success exits with code `0`; see section 9.

## 7. Metric availability and error behavior

### 7.1 Availability must be preserved

The CLI must keep these situations distinguishable wherever they can occur:

- A real value of zero.
- Unsupported metric or source.
- Unavailable source (absent, temporarily inaccessible, or insufficient samples).
- Permission denied.
- Collection or parsing failure.

A value must not be invented, estimated, or substituted when the source does not provide it.

### 7.2 First-sample and rate limitations

- CPU utilization requires at least two valid counter samples separated by a measured interval. A single cumulative counter must not be presented as an instantaneous percentage.
- If a second valid sample cannot be obtained, utilization is reported as unavailable with an explanation on stderr; it must not be reported as `0%`.
- Zero elapsed time, counter resets, and inconsistent or decreasing counters are handled as invalid samples rather than producing negative or infinite rates.
- Rate metrics require counter deltas and elapsed time, and elapsed durations must use a monotonic clock. No rate metric is part of this contract.
- The sampling interval used by `orbit cpu` and `orbit system` is an implementation choice, is not user-configurable in this contract, and must be short enough to keep a one-shot command responsive. The chosen interval must be documented when it is implemented.

### 7.3 Errors

- Errors go to stderr.
- An error message must state what failed and include the relevant target (command, PID, or metric) where useful.
- Low-level OS error codes must not be the only user-facing explanation.
- Ordinary conditions such as a vanished process, an unreadable optional field, or an unsupported metric must be handled without panicking.
- Errors must not be converted into zero values or silently dropped.

### 7.4 Primary results and failure

A command exits `1` only when it cannot produce the primary result it was asked for. Otherwise it exits `0` and marks unavailable metrics.

| Command | Primary result | Exit `1` when |
|---|---|---|
| `orbit system` | A system overview with at least one collected section | Every collector for the overview fails |
| `orbit cpu` | Total CPU utilization from valid samples | Valid utilization cannot be derived, or the CPU source cannot be read |
| `orbit memory` | Total RAM | `/proc/meminfo` cannot be read |
| `orbit processes` | A process listing | `/proc` cannot be enumerated, or no process could be read at all |
| `orbit process inspect <PID>` | Identification of the requested process | The PID does not exist, exists but is not accessible, or its core fields cannot be read |

## 8. Metric semantics

These requirements are part of the interface contract because they determine what the displayed values mean.

### 8.1 CPU utilization

- Derived from cumulative CPU time counters in `/proc/stat` using at least two samples.
- The sampling duration is measured with a monotonic clock.
- Total utilization is computed first; per-core values follow the same method.
- Percentages describe the share of CPU time that was busy during the sampling window, not a cumulative counter.
- Per-core percentages are per logical CPU and are not normalized against total capacity. Total utilization is normalized against all logical CPUs.
- Invalid busy/total deltas produce an unavailable value, not a clamp to `0%` or `100%`.

### 8.2 Rates

Any future rate metric must be computed as a counter delta divided by elapsed monotonic time. Cumulative counters must be labelled as cumulative and must not be displayed as per-second rates.

### 8.3 Memory

- `MemTotal`, `MemFree`, `MemAvailable`, `Buffers`, and `Cached` come from `/proc/meminfo` and are converted to bytes at the platform boundary.
- `MemFree` is the amount of completely unused RAM. `MemAvailable` is an estimate of memory available for new workloads, including reclaimable memory. They are not interchangeable.
- A derived `used` value must be documented; it must not be presented as exact application memory.
- Swap used is derived from swap total and swap free only when both are available.
- A genuinely zero value (for example, zero swap configured) is displayed as zero, not as unavailable.

### 8.4 Load average

- Read from `/proc/loadavg` and displayed over 1, 5, and 15 minute windows.
- Load average counts runnable and uninterruptible tasks and is not a percentage of CPU capacity. It must not be used as a substitute for CPU utilization.

### 8.5 Process memory

- RSS is resident set size from the process status source.
- RSS may include shared pages that are also counted in other processes. It must be described as resident memory, not exact private physical memory.
- Sorting by memory sorts by RSS.

### 8.6 Process identity and availability

- Process names use the kernel-reported name. Long names may be truncated by the kernel and by the display; the display truncation must be visible.
- A process may exit between enumeration and reading its details; this is a normal condition.
- Access to process details may be restricted by permissions or mount options such as `hidepid`. This must be reported as permission denial, not as a missing process.
- PID reuse is possible; a PID is not a stable identity across invocations.

## 9. Exit codes

| Exit code | Meaning |
|---|---|
| `0` | The command completed successfully, including partial results where optional metrics were unavailable. |
| `1` | A runtime or collection failure. |
| `2` | Invalid arguments or a CLI usage error. |

Details:

- `0` includes reports where some fields are `unsupported`, `unavailable`, `permission denied`, or `failed`, as long as the primary result was produced.
- `1` includes an unreadable system source, a missing process, a process that exists but cannot be inspected, and sample invalidation that prevents CPU utilization.
- `2` includes unknown commands, unknown options, invalid option values, non-positive `--limit`, empty `--name`, invalid PIDs, and missing required arguments.
- A dedicated exit code for "target not found" (previously suggested during planning) is not part of this contract. A missing PID exits `1`.
- Exit codes must not be derived from partial metric values.

## 10. Examples

The following invocations are valid under this contract:

```bash
orbit --help
orbit --version

orbit system
orbit cpu
orbit memory

orbit processes
orbit processes --sort memory
orbit processes --sort pid
orbit processes --limit 20
orbit processes --name firefox

orbit process inspect 1234
```

Invalid invocations and their exit codes:

| Invocation | Result |
|---|---|
| `orbit` | Usage error, exit `2` |
| `orbit cpu --json` | Unknown option, exit `2` |
| `orbit processes --sort cpu` | Invalid sort field, exit `2` |
| `orbit processes --limit 0` | Invalid limit, exit `2` |
| `orbit processes --name ""` | Empty filter, exit `2` |
| `orbit process inspect abc` | Invalid PID, exit `2` |
| `orbit process inspect 0` | Invalid PID, exit `2` |
| `orbit process inspect 999999` | No such process, exit `1` |

The PID used for the "no such process" example is environment-dependent; any PID not in use at collection time behaves the same way.

The output below illustrates the required shape and labels only. It is not real measurement data.

```text
$ orbit processes --sort memory --limit 3
orbit processes — collected at 2026-12-14T12:00:00+01:00

  PID  USER    STATE        RSS  NAME
 4821  user    S      512.0 MiB  firefox
 3902  user    S       88.3 MiB  gnome-shell
 5210  user    R       12.9 MiB  orbit
Showing 3 of 214 processes. Use --limit to display more.
```

```text
$ orbit process inspect 1234
orbit process inspect — collected at 2026-12-14T12:00:00+01:00

PID:           1234
Name:          firefox
State:         S
Parent PID:    1
User:          user
RSS:           512.0 MiB
```

## 11. Non-goals for this contract

The following are explicitly out of scope for this contract (not for the project as a whole) and must not be added under it:

- JSON or any machine-readable output.
- Continuous monitoring or watch mode.
- Process termination, signaling, or any modification.
- Disk, filesystem, and network commands.
- GPU, temperature, and fan monitoring.
- A TUI or desktop interface.
- New Rust dependencies.
- A CLI parser implementation.
- Process CPU percentage or CPU-based process sorting, until process CPU calculation is designed and validated.
- Environment-variable or command-line-argument display by default.
- Aliases, configuration files, persistent history, telemetry, and network access.

These exclusions are scope boundaries, not permanent prohibitions. Later milestones may add features or dependencies through their own approved decisions. In particular, the CLI parser and its dependency are selected in [D-007](DECISIONS.md); this contract constrains only the CLI's observable behavior, not its internal parser implementation.

## 12. Deferred questions

The following details are intentionally left open by this contract:

- The exact sampling interval used for one-shot CPU utilization.
- The exact column widths, spacing, and truncation limits used by the human-readable renderer.
- The mechanism used to resolve UIDs to user names when the local account database cannot answer.
- Whether process CPU utilization and CPU-based sorting will be specified in a later milestone.
- The JSON schema and machine-readable availability representation, if JSON is approved later.

Resolving any of these must not contradict the rules above. Material decisions are recorded in [`DECISIONS.md`](DECISIONS.md).
