# Orbit CLI --- Complete Development Roadmap

**Project:** Orbit\
**First deliverable:** A reliable, local-first Linux system-monitoring
CLI\
**Primary language:** Rust\
**Initial platform:** Linux (Pop!\_OS 24.04 / Ubuntu 24.04, x86_64)\
**Audience:** Linux developers and power users\
**Status:** Planning baseline --- implementation details should be
validated against the target Linux systems.

------------------------------------------------------------------------

## 1. Product vision

Orbit is a local-first Linux performance observatory. Its purpose is not
merely to print CPU and RAM percentages. It should help a user
understand what their machine is doing, inspect the processes
responsible, and eventually identify resource pressure and measure
development workloads.

Orbit will grow in stages:

1.  **Orbit CLI** --- reliable commands for inspecting the system and
    its processes.
2.  **Orbit TUI** --- an interactive terminal dashboard built on the
    same monitoring engine.
3.  **Orbit Desktop** --- a graphical interface reusing the same engine
    and domain model.
4.  **PressureMap** --- evidence-based diagnosis of CPU, memory, and I/O
    pressure.
5.  **BuildPulse** --- monitoring and comparing development workloads
    such as builds and tests.

This roadmap covers the first stage: **Orbit CLI**. The CLI must be a
useful standalone tool, not a throwaway prototype. Its architecture
should allow later interfaces to reuse its monitoring logic without
requiring a rewrite.

### Product principles

-   **Local-first:** collect and process data on the user's machine.
-   **Privacy-first:** no telemetry, accounts, cloud service, or network
    connection required.
-   **Non-invasive:** read system information without root privileges
    wherever possible.
-   **Honest metrics:** unavailable data must never be represented as
    zero.
-   **Lightweight:** bounded memory use, sensible sampling, and no
    unnecessary background work.
-   **Reliable:** one failed collector should not crash unrelated
    commands.
-   **Understandable:** output should explain units, scope, and
    limitations.
-   **Composable:** support human-readable output and machine-readable
    JSON.
-   **Safe:** process termination is explicit, confirmed, and narrowly
    scoped.

------------------------------------------------------------------------

## 2. Goals and non-goals

### 2.1 Goals for the CLI release

The first useful release should allow a user to:

-   See a concise system overview.
-   Inspect CPU usage and per-core usage when available.
-   Inspect memory and swap usage.
-   View disk capacity and mounted filesystems.
-   View disk and network activity rates where supported.
-   List processes, sort them, filter them, and inspect a process.
-   See process CPU and memory usage with clearly documented semantics.
-   Refresh live information at a configurable interval.
-   Export output as JSON for scripts and debugging.
-   Handle missing permissions, unsupported metrics, and disappearing
    processes gracefully.
-   Run without root privileges for normal functionality.
-   Install and run on the initial supported Linux distributions.

### 2.2 Explicit non-goals for the first CLI release

Do not add these to the initial scope:

-   Desktop graphical interface.
-   Interactive TUI.
-   Remote monitoring or client/server architecture.
-   Cloud accounts, synchronization, or telemetry.
-   AI-generated diagnosis.
-   Automatic process killing or automatic optimization.
-   Kernel modules, custom kernel patches, or a privileged daemon.
-   Container orchestration or Kubernetes monitoring.
-   Full GPU monitoring across every vendor.
-   Hardware fan control or overclocking.
-   BuildPulse workload orchestration.
-   Plugin marketplace.
-   Windows or macOS support.
-   Persistent historical database.

These can be reconsidered after the CLI is stable and real usage reveals
a need.

------------------------------------------------------------------------

## 3. Target users and primary use cases

### Primary user

A Linux developer or power user who wants a fast way to answer questions
such as:

-   Is my machine under CPU or memory pressure?
-   Which processes are consuming the most resources?
-   Is swap being used?
-   Which filesystem is running out of space?
-   Is the machine actively reading/writing to disk or transferring
    network data?
-   What is a process doing, and how much memory does it occupy?
-   Can I capture the current system state in JSON?

### Main use cases

  ------------------------------------------------------------------------------
  Use case                User action                    Expected result
  ----------------------- ------------------------------ -----------------------
  Quick health check      `orbit system`                 Concise system snapshot

  CPU inspection          `orbit cpu`                    Total and per-core CPU
                                                         usage

  Memory inspection       `orbit memory`                 RAM and swap breakdown

  Process investigation   `orbit processes`              Sorted process list

  Process details         `orbit process inspect 1234`   Details for PID 1234

  Storage check           `orbit disk`                   Filesystem capacity and
                                                         usage

  Network activity        `orbit network`                Interface counters and
                                                         rates

  Live observation        `orbit watch`                  Periodically refreshed
                                                         snapshot

  Script integration      `orbit system --json`          Stable machine-readable
                                                         output
  ------------------------------------------------------------------------------

------------------------------------------------------------------------

## 4. Scope and release definition

Use explicit release gates. A stage is not complete merely because the
command works once on the developer's machine.

### Release 0 --- Engineering foundation

-   Cargo workspace and crate boundaries established.
-   CLI starts and displays help/version information.
-   Error handling and logging conventions established.
-   CI checks formatting, linting, and tests.
-   Documentation explains the architecture and development workflow.

### Release 1 --- First useful CLI

-   `orbit system`
-   `orbit cpu`
-   `orbit memory`
-   Human-readable output.
-   JSON output for these commands.
-   Core collectors tested against fixtures and the host system.
-   Graceful handling of unsupported metrics.

### Release 2 --- Process explorer

-   `orbit processes`
-   `orbit process inspect <PID>`
-   Sorting and filtering.
-   Correct process CPU sampling.
-   Process disappearance and permission errors handled.

### Release 3 --- Disk and network visibility

-   `orbit disk`
-   `orbit network`
-   Capacity, counters, and rates where supported.
-   Clear distinction between cumulative counters and per-second rates.

### Release 4 --- Live CLI and release hardening

-   `orbit watch`
-   Configurable refresh interval.
-   Bounded sampling history.
-   Stable JSON schema and exit codes.
-   Performance, packaging, and documentation complete.

**MVP recommendation:** Treat Release 2 as the minimum public MVP.
Release 1 is the first usable internal milestone; Release 2 makes Orbit
meaningfully useful for everyday troubleshooting.

------------------------------------------------------------------------

## 5. Proposed user experience and command design

Use a consistent command grammar. Keep command names predictable and
avoid adding aliases until there is a demonstrated need.

### 5.1 Command tree

``` text
orbit
├── system
├── cpu
├── memory
├── processes
├── process
│   └── inspect <PID>
├── disk
├── network
├── watch
├── version
└── completion
```

### 5.2 Initial command examples

``` bash
# Show a concise overview
orbit system

# Show CPU details
orbit cpu

# Show memory and swap
orbit memory

# List processes, default sort by CPU
orbit processes

# Sort by memory
orbit processes --sort memory

# Search by process name
orbit processes --filter firefox

# Inspect a process
orbit process inspect 1234

# Show mounted filesystem usage
orbit disk

# Show network interfaces and activity
orbit network

# Refresh the system overview every second
orbit watch --interval 1s

# JSON output
orbit system --json
orbit processes --json

# Help
orbit --help
orbit processes --help
```

### 5.3 Shared CLI options

Use shared options only when they have consistent meaning:

-   `--json`: emit JSON instead of human-readable output.
-   `--no-color`: disable ANSI colors.
-   `--interval <DURATION>`: sampling interval for commands that sample
    repeatedly.
-   `--sort <FIELD>`: command-specific sort field.
-   `--filter <TEXT>`: command-specific text filter.
-   `--limit <N>`: maximum number of displayed rows.

Do not add global flags that some commands silently ignore. If an option
is not valid for a command, Clap should reject it.

### 5.4 Output conventions

Human-readable output should:

-   Include units (`MiB`, `GiB`, `%`, `B/s`).
-   Align columns.
-   Use consistent rounding.
-   Avoid excessive decoration.
-   Show the collection time or clearly indicate that values are current
    snapshots.
-   Show warnings separately from normal values.
-   Never label an unavailable metric as `0`.

JSON output should:

-   Be valid JSON on stdout, with no banners or debug messages mixed in.
-   Send diagnostics to stderr.
-   Include a schema version.
-   Use explicit units in field names or documented structures.
-   Represent unavailable values explicitly, for example with `null`
    plus a status/reason field.
-   Keep field names stable within a schema version.

Example shape (illustrative, not a frozen schema):

``` json
{
  "schema_version": 1,
  "collected_at": "2026-12-14T12:00:00Z",
  "system": {
    "cpu": {
      "usage_percent": 18.4,
      "status": "available"
    },
    "memory": {
      "total_bytes": 17179869184,
      "used_bytes": 8589934592,
      "available_bytes": 8589934592,
      "status": "available"
    }
  }
}
```

Do not promise that this exact schema is final until it has been
reviewed and tested.

------------------------------------------------------------------------

## 6. Technical architecture

### 6.1 Architecture rule

The most important architectural decision is to separate **what a metric
means** from **how Linux provides it** and **how the CLI prints it**.

The CLI must not parse `/proc` directly inside command handlers. Command
handlers should call application services, which use collectors and
return domain-level snapshots.

### 6.2 Suggested Cargo workspace

Start with a small workspace. Do not create a crate for every module
before there is a real need.

``` text
orbit/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── .gitignore
├── README.md
├── LICENSE
├── CONTRIBUTING.md
├── docs/
│   ├── PRODUCT_SPEC.md
│   ├── ARCHITECTURE.md
│   ├── ROADMAP.md
│   ├── METRICS.md
│   ├── SECURITY.md
│   ├── TESTING.md
│   └── decisions/
│       ├── 0001-workspace-structure.md
│       ├── 0002-linux-data-sources.md
│       └── 0003-json-output-contract.md
├── crates/
│   ├── orbit-cli/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── cli.rs
│   │       ├── commands/
│   │       ├── output/
│   │       └── error.rs
│   ├── orbit-domain/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── system.rs
│   │       ├── cpu.rs
│   │       ├── memory.rs
│   │       ├── process.rs
│   │       ├── disk.rs
│   │       ├── network.rs
│   │       └── availability.rs
│   ├── orbit-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── services/
│   │       ├── collectors/
│   │       ├── sampling/
│   │       └── errors.rs
│   └── orbit-linux/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── procfs/
│           ├── sysfs/
│           ├── processes/
│           ├── disks/
│           └── network/
├── tests/
│   ├── cli/
│   └── fixtures/
└── .github/
    └── workflows/
        └── ci.yml
```

The structure is a starting point, not a reason to over-engineer. If a
crate is mostly forwarding functions, merge it until it has a meaningful
boundary.

### 6.3 Responsibilities

#### `orbit-domain`

Contains platform-independent data types and domain rules:

-   CPU snapshot.
-   Memory snapshot.
-   Process information.
-   Disk/filesystem information.
-   Network interface information.
-   Metric availability and status.
-   Units and validated value types where useful.

It must not depend on Linux file paths, terminal formatting, Clap, or a
particular UI.

#### `orbit-linux`

Contains Linux-specific collection code:

-   `/proc/stat`
-   `/proc/meminfo`
-   `/proc/<pid>/stat`
-   `/proc/<pid>/status`
-   `/proc/net/dev`
-   `/proc/diskstats`
-   `/proc/mounts` or `/proc/self/mounts`
-   `/sys` data when required.

This crate translates operating-system data into domain-level values. It
must not print to stdout.

#### `orbit-core`

Coordinates collectors and exposes application-level operations:

-   Collect system snapshot.
-   Collect CPU snapshot.
-   Collect memory snapshot.
-   List and inspect processes.
-   Collect disk and network information.
-   Calculate rates from counter deltas.
-   Manage sampling state and bounded history.

Keep the core independent of the terminal UI.

#### `orbit-cli`

Responsible for:

-   Argument parsing.
-   Command dispatch.
-   Calling application services.
-   Human-readable output.
-   JSON serialization.
-   Exit codes and user-facing error messages.

It should contain as little metric logic as possible.

### 6.4 Dependency direction

``` text
orbit-cli
   |
   v
orbit-core
   |       \
   v        v
orbit-domain  orbit-linux
```

More precisely:

-   `orbit-domain` should have no dependency on the other Orbit crates.
-   `orbit-linux` may depend on `orbit-domain`.
-   `orbit-core` may depend on `orbit-domain` and define collector
    interfaces.
-   `orbit-cli` depends on `orbit-core` and `orbit-domain`, and wires in
    the Linux implementation.
-   `orbit-core` should not depend on the CLI.
-   No lower-level crate should know about terminal colors or
    command-line arguments.

The exact interface arrangement should be decided in an architecture
decision record before the implementation becomes large.

------------------------------------------------------------------------

## 7. Rust and dependency strategy

Use stable Rust and the Rust 2024 edition unless a concrete
compatibility issue requires otherwise. Pin the minimum supported Rust
version only after the selected dependencies and CI environment are
known.

### Likely dependencies

  -----------------------------------------------------------------------
  Need                    Candidate               Reason / caution
  ----------------------- ----------------------- -----------------------
  CLI parsing             `clap` with derive      Typed command
                                                  definitions and
                                                  generated help

  Serialization           `serde`                 Shared serialization
                                                  model

  JSON                    `serde_json`            JSON output

  Errors                  `thiserror`             Errors in library
                                                  crates

  Logging                 `tracing`               Structured diagnostic
                                                  events

  Log formatting          `tracing-subscriber`    Optional diagnostic
                                                  output

  Linux system data       `procfs` and/or         Evaluate coverage and
                          targeted parsers        maintenance

  Process/system          `sysinfo`               Useful baseline; verify
  abstraction                                     metric semantics and
                                                  Linux coverage

  Filesystem information  `nix` or `rustix`, or a Prefer safe maintained
                          suitable library        APIs

  Tests                   Rust built-in test      Unit and integration
                          framework               tests

  CLI integration tests   `assert_cmd` and        Verify real command
                          `predicates`            behavior
  -----------------------------------------------------------------------

### Dependency policy

-   Do not add a crate just because it is popular.
-   Check maintenance, license, platform support, and recent releases
    before adoption.
-   Avoid depending on two libraries that collect the same metric unless
    there is a clear reason.
-   Prefer a maintained library for standard system data, but use
    targeted parsers when the library cannot expose a required Linux
    metric correctly.
-   Keep parsing and calculations testable without requiring a live
    Linux machine.
-   Commit `Cargo.lock` for the application workspace.
-   Review dependency changes made by the coding agent.

### Async policy

Do not introduce Tokio in the first CLI milestone.

A synchronous design is sufficient for one-shot snapshots and a simple
sampling loop. Use standard threads/channels only if collectors need
isolation or parallel collection. Reconsider async only when a real
requirement justifies it, such as concurrent external integrations or a
future service.

------------------------------------------------------------------------

## 8. Metric definitions and correctness requirements

Metrics are the product. A polished CLI with misleading metrics is worse
than a plain CLI with correct metrics.

Create and maintain `docs/METRICS.md`. For every metric document:

-   Definition.
-   Source file or system API.
-   Unit.
-   Formula.
-   Sampling requirements.
-   Permission requirements.
-   Known limitations.
-   Test strategy.

### 8.1 CPU

**Initial source:** `/proc/stat`.

CPU usage is calculated from differences between cumulative CPU time
counters across two samples. A single read cannot provide a meaningful
instantaneous percentage.

Requirements:

-   Take an initial sample.
-   Wait for the sampling interval.
-   Take a second sample.
-   Calculate usage from counter deltas.
-   Handle counter resets or invalid deltas safely.
-   Support total CPU usage first.
-   Add per-core usage after total CPU is validated.
-   Document whether percentages are normalized across cores.

Do not confuse CPU utilization with CPU pressure. Pressure metrics
belong to the later PressureMap phase.

### 8.2 Memory

**Initial source:** `/proc/meminfo`.

Expose, where available:

-   Total RAM.
-   Available RAM.
-   Used RAM, with a documented formula.
-   Free RAM as a separate value, not as a synonym for available RAM.
-   Buffers/cache where useful.
-   Swap total, used, and free.

Prefer `MemAvailable` for estimating memory available to new
applications. Do not calculate used memory as `total - free` and call it
application usage without explanation.

### 8.3 Processes

Potential sources:

-   `/proc/<pid>/stat`
-   `/proc/<pid>/status`
-   `/proc/<pid>/cmdline`
-   `/proc/<pid>/comm`

Expose a safe initial set:

-   PID.
-   Process name.
-   State.
-   Parent PID.
-   User when available.
-   CPU usage.
-   Resident memory (RSS).
-   Command line, optionally and with careful truncation.

Important correctness rules:

-   Process CPU usage also requires deltas between samples.
-   A process may exit between directory enumeration and file reads.
-   Access to some process details may be restricted.
-   RSS is not equivalent to unique physical memory; shared pages can be
    counted in multiple processes.
-   Command lines can contain sensitive data. Do not persist them by
    default.
-   PID reuse is possible. Do not assume a PID always refers to the same
    process over time.

For the first release, process inspection should be read-only. Do not
add process termination until a separate safety review and explicit user
requirement.

### 8.4 Disk and filesystem

Keep two concepts separate:

1.  **Filesystem capacity:** total, used, and available space for
    mounted filesystems.
2.  **Disk I/O activity:** read/write counters and rates.

Filesystem capacity is not the same as disk I/O throughput.

Requirements:

-   Identify mount point and filesystem/device when available.
-   Avoid duplicate or pseudo-filesystem noise by default.
-   Provide an option to include all filesystems later.
-   Use bytes internally.
-   Calculate I/O rates from counter deltas.
-   Handle device removal and counter resets.

### 8.5 Network

Potential source: `/proc/net/dev`.

Expose:

-   Interface name.
-   Received bytes and packets.
-   Transmitted bytes and packets.
-   Receive/transmit rates calculated from deltas.

Do not claim that interface counters represent internet traffic
specifically. They are interface-level counters and may include local,
virtual, or container interfaces.

### 8.6 Availability model

Represent availability explicitly. A metric should be able to
communicate states such as:

``` rust
enum MetricStatus {
    Available,
    Unsupported,
    PermissionDenied,
    TemporarilyUnavailable,
    Stale,
}
```

The actual domain design may include a reason or timestamp. Avoid
turning every missing value into `Option<f64>` with no explanation.

A missing metric must never silently become `0`.

------------------------------------------------------------------------

## 9. Detailed implementation phases

Each phase below has a goal, tasks, acceptance criteria, and Rust
concepts to learn. The AI coding agent may implement the code, but each
phase must be reviewed and tested before moving forward.

### Phase 0 --- Repository and project foundation

**Goal:** Establish a clean, buildable Rust workspace and a repeatable
development workflow.

Tasks:

1.  Create the Git repository.
2.  Initialize the Cargo workspace.
3.  Add the initial crates only when their responsibilities are clear.
4.  Set the Rust edition and toolchain policy.
5.  Add `.gitignore`.
6.  Add a basic README with project purpose and current status.
7.  Add formatting and linting commands to the contribution guide.
8.  Add CI for formatting, Clippy, tests, and build.
9.  Add a minimal `orbit --help` and `orbit --version`.
10. Add an initial architecture decision record describing the workspace
    boundaries.

Acceptance criteria:

-   `cargo build --workspace` succeeds.
-   `cargo test --workspace` succeeds.
-   `cargo fmt --all -- --check` succeeds.
-   `cargo clippy --workspace --all-targets -- -D warnings` succeeds, or
    any exception is documented.
-   `orbit --help` works.
-   `orbit --version` works.
-   CI runs on every pull request.
-   No collector or UI logic is implemented in this phase.

Rust concepts:

-   Cargo packages and workspaces.
-   Modules and visibility.
-   `main` versus library code.
-   Dependency declarations.
-   Basic compiler diagnostics.

### Phase 1 --- CLI skeleton and command contract

**Goal:** Create the final command structure before implementing all
metrics.

Tasks:

1.  Define top-level CLI parsing using Clap.
2.  Add subcommands: `system`, `cpu`, `memory`, `processes`,
    `process inspect`, `disk`, `network`, and `watch`.
3.  Add shared output selection (`human` or JSON).
4.  Add typed command arguments and validation.
5.  Add a centralized error-to-exit-code mapping.
6.  Add placeholder command handlers that clearly report "not
    implemented yet".
7.  Verify help output for every command.
8.  Add integration tests for valid and invalid arguments.

Acceptance criteria:

-   All planned commands appear in help.
-   Invalid arguments return a useful message and non-zero exit code.
-   No command panics for normal invalid input.
-   JSON mode does not emit human-readable banners.
-   Command parsing is isolated from metric collection.

Rust concepts:

-   Structs and enums.
-   Derive macros.
-   Pattern matching.
-   `Result` and `?`.
-   Module boundaries.
-   Ownership when passing parsed arguments to handlers.

### Phase 2 --- Domain model and error strategy

**Goal:** Define stable internal types before Linux-specific parsing
grows.

Tasks:

1.  Define CPU, memory, process, disk, and network domain structures.
2.  Define timestamp and sampling metadata.
3.  Define metric availability/status.
4.  Decide whether byte values use `u64` and percentages use a validated
    numeric representation.
5.  Define domain-level errors only where callers need to distinguish
    failure categories.
6.  Keep OS-specific error details at the platform boundary.
7.  Add serialization tests for the public JSON representation.
8.  Document units and naming conventions.

Acceptance criteria:

-   Domain types do not depend on Linux paths or Clap.
-   Units are explicit in field names or type documentation.
-   Unavailable and unsupported metrics are representable.
-   Serialization is deterministic enough for integration tests.
-   Invalid values are not silently accepted.

Rust concepts:

-   Structs and enums in a real domain.
-   Newtypes where they improve correctness.
-   `Option<T>` versus `Result<T, E>`.
-   Traits and deriving.
-   Borrowing versus ownership.
-   Serialization and deserialization.

### Phase 3 --- Linux collector foundation

**Goal:** Read Linux system information safely and test parsers
independently.

Tasks:

1.  Add a Linux platform module.
2.  Implement small parsers for selected `/proc` files.
3.  Keep file reading separate from parsing.
4.  Return typed errors for missing files, malformed input, and
    permission problems.
5.  Use fixture files in tests.
6.  Add integration tests that run on Linux.
7.  Verify behavior when a file disappears or a process exits.
8.  Avoid `unwrap()` and `expect()` in production paths unless an
    invariant is documented and truly guaranteed.

Acceptance criteria:

-   Parsers can be tested using fixture strings/files.
-   Malformed input returns a useful error rather than panicking.
-   Missing or inaccessible sources are represented accurately.
-   Linux-specific code is isolated from the domain model.
-   No root privileges are required for ordinary collectors.

Rust concepts:

-   File I/O.
-   String parsing.
-   Iterators.
-   Error conversion.
-   Lifetimes at normal API boundaries.
-   Testing private parsing helpers through module tests.

### Phase 4 --- CPU collector

**Goal:** Deliver trustworthy total CPU usage, then per-core usage.

Tasks:

1.  Read CPU counters from `/proc/stat`.
2.  Parse the aggregate CPU line.
3.  Represent raw counters as a snapshot.
4.  Implement a pure calculation function using two snapshots.
5.  Handle zero/invalid deltas.
6.  Add a sampling service that waits between samples.
7.  Add per-core parsing and calculations.
8.  Verify output against established Linux tools under comparable
    sampling conditions.
9.  Add `orbit cpu` human-readable output.
10. Add `orbit cpu --json`.

Acceptance criteria:

-   CPU usage is calculated from at least two samples.
-   First-sample behavior is explicit (for example, report
    warming-up/unavailable rather than inventing a value).
-   Total CPU and per-core values are clearly labeled.
-   Invalid counter deltas do not produce NaN, infinity, or negative
    usage.
-   Unit tests cover normal, idle, busy, and invalid counter cases.
-   CLI integration tests verify output shape.

Rust concepts:

-   Pure functions.
-   Numeric types and conversions.
-   `Duration` and time handling.
-   State between samples.
-   Testing calculations independently from file I/O.

### Phase 5 --- Memory and swap collector

**Goal:** Add a useful memory report with correct Linux semantics.

Tasks:

1.  Parse relevant `/proc/meminfo` fields.
2.  Convert values to bytes at the platform boundary.
3.  Expose total, available, free, and used memory.
4.  Document the used-memory formula.
5.  Parse swap total/free and calculate used swap.
6.  Handle missing optional fields.
7.  Add human-readable and JSON output.
8.  Compare values with `free` while accounting for differences in
    definitions.

Acceptance criteria:

-   RAM and swap values use consistent units.
-   `MemAvailable` is preferred when present.
-   Missing fields do not crash the command.
-   Used memory formula is documented.
-   Tests cover missing fields, malformed values, and realistic
    fixtures.

Rust concepts:

-   Parsing key-value data.
-   Maps and optional values.
-   Checked arithmetic.
-   Formatting values for humans.

### Phase 6 --- System overview

**Goal:** Combine the first collectors into one useful summary.

Tasks:

1.  Add an application service that collects CPU and memory snapshots.
2.  Define partial-success behavior: one collector failure should not
    hide all other data.
3.  Add hostname, uptime, and load average if they can be collected
    reliably.
4.  Add `orbit system`.
5.  Add a compact human-readable layout.
6.  Add JSON output with schema version and collection timestamp.
7.  Add warnings for unavailable fields.
8.  Test partial failures.

Acceptance criteria:

-   `orbit system` returns useful information even if an optional metric
    is unavailable.
-   CPU and memory labels are consistent with their dedicated commands.
-   JSON is valid and has no extra stdout text.
-   Collection failures are visible but do not unnecessarily abort the
    whole report.
-   Command output remains readable on a normal terminal width.

Rust concepts:

-   Combining multiple results.
-   Application service design.
-   Error boundaries.
-   Serialization of nested domain models.

### Phase 7 --- Process listing and inspection

**Goal:** Make Orbit useful for investigating resource usage.

Tasks:

1.  Enumerate numeric PID directories under `/proc`.
2.  Parse process metadata.
3.  Read process name, state, parent PID, and RSS.
4.  Read user information when practical.
5.  Add command-line information as optional and truncated output.
6.  Implement process CPU sampling using process CPU counters and
    elapsed time.
7.  Sort by CPU and memory.
8.  Add text filtering.
9.  Add `orbit processes`.
10. Add `orbit process inspect <PID>`.
11. Handle process exit races and permission errors.
12. Add tests with parser fixtures and mocked/isolated service inputs.

Acceptance criteria:

-   A process disappearing during collection does not crash the command.
-   Permission failures do not abort the entire process list.
-   CPU usage is based on deltas and has documented normalization.
-   RSS is labeled as resident memory, not unique memory.
-   Sorting and filtering work deterministically.
-   Inspecting an invalid or vanished PID returns a clear error.
-   No process modification or termination is performed.

Rust concepts:

-   Iterating directories.
-   Parsing process-specific files.
-   `Result` in collection loops.
-   Sorting with comparator functions.
-   Filtering with iterators.
-   Handling concurrent changes in OS state.

### Phase 8 --- Disk and filesystem information

**Goal:** Show filesystem capacity without confusing it with I/O
activity.

Tasks:

1.  Select a maintained source/API for mounted filesystem capacity.
2.  Enumerate mounted filesystems.
3.  Collect total, used, and available bytes.
4.  Filter pseudo-filesystems from default output where appropriate.
5.  Add a flag to include additional filesystems if needed.
6.  Add `orbit disk`.
7.  Add JSON output.
8.  Test duplicate mounts, inaccessible mounts, and removable devices.

Acceptance criteria:

-   Capacity values are labeled as filesystem capacity.
-   Pseudo-filesystems do not overwhelm default output.
-   Errors for individual mounts do not abort all output.
-   Units and percentages are correct.
-   Tests cover full, empty, and inaccessible filesystem cases.

Rust concepts:

-   Platform APIs and FFI boundaries if required.
-   Collections and sorting.
-   Filtering.
-   Handling per-item failures.

### Phase 9 --- Network interface statistics

**Goal:** Show interface counters and sampled traffic rates.

Tasks:

1.  Parse interface counters.
2.  Identify receive and transmit counters.
3.  Implement pure rate calculations from two samples.
4.  Handle new, removed, or reset interfaces.
5.  Add `orbit network`.
6.  Label virtual interfaces without assuming they are internet
    connections.
7.  Add JSON output.
8.  Compare selected values with standard Linux tools.

Acceptance criteria:

-   Cumulative byte counters and rates are distinct fields.
-   Rate calculation handles elapsed time correctly.
-   Interface changes do not crash the command.
-   Units are clear (`B/s`, `KiB/s`, or `MiB/s`).
-   Tests cover counter increases, resets, and missing interfaces.

Rust concepts:

-   Maps keyed by interface name.
-   Counter-delta calculations.
-   Time measurement.
-   Handling changing collections.

### Phase 10 --- Live watch mode

**Goal:** Provide a useful live CLI without introducing an interactive
terminal UI.

Tasks:

1.  Implement `orbit watch`.
2.  Add configurable sampling interval.
3.  Reuse the same application services and collectors.
4.  Keep only bounded recent history if history is needed.
5.  Handle Ctrl+C and clean shutdown.
6.  Avoid unbounded output or memory growth.
7.  Decide whether the initial watch mode redraws the screen or prints
    timestamped snapshots.
8.  Keep JSON streaming behavior explicit if supported.

Acceptance criteria:

-   Sampling interval is validated and has a safe minimum.
-   Memory use remains bounded during a long run.
-   Ctrl+C exits cleanly.
-   A failed collector does not terminate unrelated sampling.
-   The command does not spawn unbounded threads or tasks.
-   CPU usage is calculated correctly across successive samples.

Rust concepts:

-   Loops and state.
-   `std::time::Instant`.
-   Graceful shutdown.
-   Threads/channels only if justified.
-   Bounded collections such as `VecDeque`.

### Phase 11 --- JSON contract, scripting, and exit behavior

**Goal:** Make Orbit dependable in shell scripts and other tools.

Tasks:

1.  Review JSON schema for all implemented commands.
2.  Add schema version.
3.  Ensure stdout contains only requested output.
4.  Send diagnostics to stderr.
5.  Define stable exit-code categories.
6.  Add tests that parse emitted JSON.
7.  Document examples using `jq`.
8.  Define behavior for partial data and unavailable metrics.

Suggested exit-code categories:

    Code Meaning
  ------ ---------------------------------------------------
       0 Command completed successfully
       1 General runtime or collection failure
       2 Invalid CLI arguments (normally handled by Clap)
       3 Requested target not found, such as a missing PID
       4 Output or serialization failure

The final mapping may change, but it must be documented and tested.

Acceptance criteria:

-   JSON output can be parsed by `jq`.
-   No diagnostic text contaminates JSON stdout.
-   Exit codes are documented.
-   Partial collection results have a predictable representation.
-   Schema changes are intentional and documented.

### Phase 12 --- Performance, reliability, and security review

**Goal:** Verify that Orbit is lightweight, safe, and resilient.

Tasks:

1.  Measure startup time.
2.  Measure CPU and memory overhead during idle and watch mode.
3.  Test with a large number of processes.
4.  Test on low-resource hardware.
5.  Check for unbounded allocations and histories.
6.  Review command-line data exposure.
7.  Confirm no telemetry or unexpected network access.
8.  Review permissions and privilege assumptions.
9.  Test malformed and partially readable `/proc` data.
10. Test long-running watch mode.
11. Run dependency and license review.
12. Document known limitations.

Acceptance criteria:

-   No unexplained high idle CPU usage.
-   Memory use stays bounded during watch mode.
-   No root requirement for ordinary functionality.
-   No secret or command-line data is persisted by default.
-   Collector failures are handled safely.
-   Known limitations are documented honestly.

### Phase 13 --- Packaging and first release

**Goal:** Make Orbit straightforward to install and maintain.

Tasks:

1.  Build optimized release binaries.
2.  Verify target architecture and dynamic dependencies.
3.  Produce a `.deb` package for the initial Ubuntu/Pop!\_OS target.
4.  Document manual installation and removal.
5.  Add versioned GitHub releases.
6.  Publish checksums.
7.  Add release notes.
8.  Test installation on a clean supported environment.
9.  Document upgrade behavior.
10. Decide later whether AppImage or Flatpak is worth supporting.

Acceptance criteria:

-   Release binary runs on the documented supported platform.
-   Package installs and uninstalls cleanly.
-   Version information matches the release.
-   Checksums are published.
-   README installation steps are tested.
-   No claim of universal Linux support is made unless verified.

------------------------------------------------------------------------

## 10. Testing strategy

Testing must be designed alongside each collector, not postponed until
the end.

### 10.1 Unit tests

Test pure functions:

-   `/proc` parsing.
-   CPU counter-delta calculations.
-   Process CPU calculations.
-   Memory calculations.
-   Disk and network rate calculations.
-   Sorting and filtering.
-   Unit formatting.
-   Availability-state conversion.

Use fixtures representing real Linux file formats. Include malformed and
incomplete fixtures.

### 10.2 Integration tests

Test:

-   Actual CLI argument parsing.
-   Human-readable output.
-   JSON output.
-   Exit codes.
-   Missing PID behavior.
-   Partial collector failure.
-   Command help and version.

Avoid brittle tests that assert exact spacing or dynamic live metric
values.

### 10.3 Manual verification

Compare relevant output with standard tools:

  Orbit area    Useful comparison tools
  ------------- --------------------------------------
  CPU           `top`, `htop`, `mpstat` if installed
  Memory        `free`, `top`
  Processes     `ps`, `top`, `htop`
  Filesystems   `df`
  Disk I/O      `iostat` if installed
  Network       `ip -s link`, `ifstat` if installed

Comparisons must account for sampling interval and differences in metric
definitions. Two tools can legitimately show different values if they
use different sampling windows or definitions.

### 10.4 Test environments

At minimum:

-   Current Pop!\_OS environment.
-   Ubuntu-based clean test environment.
-   System with few processes.
-   System with many processes.
-   User without elevated privileges.
-   A process that exits during collection.
-   A machine or VM with unavailable optional metrics.

------------------------------------------------------------------------

## 11. CI and development workflow

### Pull request checks

Run:

``` bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

Add a release build check when practical:

``` bash
cargo build --workspace --release
```

### Agent implementation workflow

Use the AI coding agent in small, reviewable tasks.

For each task:

1.  Give the agent one phase or one clearly bounded feature.
2.  Ask it to inspect the existing repository before changing files.
3.  Require a short implementation plan before substantial edits.
4.  Require it to list files changed and explain why.
5.  Require tests for parsing and calculations.
6.  Require formatting, Clippy, tests, and build to run.
7.  Ask for exact command output and any failures.
8.  Review the diff before accepting the work.
9.  Run the command yourself on the target machine.
10. Update roadmap checkboxes only after verification.

Do not ask an agent to implement the entire roadmap in one prompt. That
makes architectural drift, unreviewed assumptions, and hidden defects
much harder to detect.

### Definition of done for every feature

A feature is complete only when:

-   It meets the acceptance criteria.
-   It has tests appropriate to its behavior.
-   Errors are handled.
-   Output is understandable.
-   Documentation is updated.
-   Formatting, Clippy, tests, and build pass.
-   The diff has been reviewed.
-   It has been manually exercised on Linux when it interacts with the
    OS.

------------------------------------------------------------------------

## 12. Documentation deliverables

Keep documentation useful and current. It should describe decisions that
affect implementation, not become a substitute for implementation.

  -----------------------------------------------------------------------
  Document                Purpose                 When
  ----------------------- ----------------------- -----------------------
  `README.md`             What Orbit does,        Phase 0, updated
                          status, installation,   continuously
                          quick start             

  `PRODUCT_SPEC.md`       Product goals,          Phase 0
                          audience, scope,        
                          non-goals               

  `ARCHITECTURE.md`       Crates,                 Phase 0--2
                          responsibilities,       
                          dependency direction    

  `ROADMAP.md`            Milestones and          From the start
                          acceptance status       

  `METRICS.md`            Definitions, sources,   Phase 2 onward
                          formulas, limitations   

  `SECURITY.md`           Permissions, privacy,   Before process features
                          command-line data       
                          handling                

  `TESTING.md`            Test approach and       Phase 0 onward
                          manual verification     

  `CONTRIBUTING.md`       Local development and   Phase 0
                          PR checks               

  ADRs                    Important technical     As decisions arise
                          decisions and           
                          alternatives            
  -----------------------------------------------------------------------

Do not spend days writing exhaustive documents before the first working
command. Create concise baselines and update them when implementation
teaches something new.

------------------------------------------------------------------------

## 13. Risks and mitigation

  -----------------------------------------------------------------------
  Risk                    Why it matters          Mitigation
  ----------------------- ----------------------- -----------------------
  Incorrect metric        Users may trust         Document formulas; test
  formulas                misleading data         pure calculations;
                                                  compare with Linux
                                                  tools

  `/proc` races           Processes can disappear Treat per-process
                          while being read        failures as normal, not
                                                  fatal

  Permission differences  Some process fields may Explicit availability
                          be unavailable          states and partial
                                                  results

  Overengineering         Delays the first useful Keep workspace small;
                          release                 defer TUI, database,
                                                  async

  Dependency overlap      More complexity and     Evaluate one source per
                          inconsistent metrics    metric and document
                                                  choices

  AI-generated            Inconsistent            Small tasks, ADRs, code
  architecture drift      abstractions accumulate review, CI

  Too many features       MVP becomes endless     Enforce release gates
                                                  and non-goals

  High sampling overhead  Monitoring tool affects Benchmark intervals and
                          the system              bound work/history

  JSON instability        Scripts break between   Version schema and test
                          releases                output

  Sensitive command lines Arguments may contain   Do not persist command
                          secrets                 lines; truncate
                                                  display; document
                                                  exposure
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 14. Initial implementation backlog

Use this as the first actionable checklist. Do not start later phases
until the earlier gate passes.

### Milestone A --- Workspace

-   [ ] Create Git repository.
-   [ ] Create Cargo workspace.
-   [ ] Add `orbit-cli`.
-   [ ] Add `orbit-domain`.
-   [ ] Add `orbit-core`.
-   [ ] Add `orbit-linux`.
-   [ ] Add `README.md`.
-   [ ] Add `.gitignore`.
-   [ ] Add `rust-toolchain.toml` or document stable toolchain policy.
-   [ ] Add CI workflow.
-   [ ] Verify format, lint, test, and build commands.

### Milestone B --- CLI skeleton

-   [ ] Add Clap.
-   [ ] Implement `orbit --help`.
-   [ ] Implement `orbit --version`.
-   [ ] Define planned subcommands.
-   [ ] Add placeholder handlers.
-   [ ] Add invalid-argument tests.
-   [ ] Define error and exit-code policy.

### Milestone C --- Domain model

-   [ ] Define metric status.
-   [ ] Define CPU snapshot.
-   [ ] Define memory snapshot.
-   [ ] Define process model.
-   [ ] Define disk model.
-   [ ] Define network model.
-   [ ] Define collection timestamp.
-   [ ] Add serialization tests.
-   [ ] Document units.

### Milestone D --- First live metrics

-   [ ] Implement `/proc/stat` parser.
-   [ ] Test CPU parser with fixtures.
-   [ ] Implement CPU delta calculation.
-   [ ] Implement `orbit cpu`.
-   [ ] Implement `/proc/meminfo` parser.
-   [ ] Test memory parser with fixtures.
-   [ ] Implement `orbit memory`.
-   [ ] Implement `orbit system`.
-   [ ] Add JSON output.
-   [ ] Verify against `top` and `free`.

### Milestone E --- Process explorer

-   [ ] Enumerate PIDs.
-   [ ] Parse process metadata.
-   [ ] Collect RSS.
-   [ ] Collect process CPU counters.
-   [ ] Calculate process CPU usage.
-   [ ] Implement sorting.
-   [ ] Implement filtering.
-   [ ] Implement `orbit processes`.
-   [ ] Implement `orbit process inspect`.
-   [ ] Test process-exit races and permission errors.

### Milestone F --- Disk and network

-   [ ] Select filesystem-capacity source.
-   [ ] Implement `orbit disk`.
-   [ ] Implement disk I/O counters if included in this release.
-   [ ] Implement network interface parser.
-   [ ] Implement network rate calculation.
-   [ ] Implement `orbit network`.
-   [ ] Add fixtures and integration tests.

### Milestone G --- Watch and release

-   [ ] Implement `orbit watch`.
-   [ ] Validate sampling interval.
-   [ ] Bound history and memory usage.
-   [ ] Handle Ctrl+C.
-   [ ] Finalize JSON schema.
-   [ ] Finalize exit codes.
-   [ ] Benchmark startup and watch mode.
-   [ ] Review security and privacy.
-   [ ] Write installation instructions.
-   [ ] Build and test `.deb`.
-   [ ] Publish first release.

------------------------------------------------------------------------

## 15. What should be postponed until after the CLI?

Once the CLI is stable and useful, use the same domain and core layers
for future interfaces.

### Orbit TUI

Likely direction: Ratatui.

Reuse:

-   Domain models.
-   Linux collectors.
-   Sampling services.
-   CPU and memory calculations.
-   Process listing and inspection.

Add only TUI-specific concerns:

-   Keyboard navigation.
-   Table selection.
-   Terminal resizing.
-   Interactive sorting/filtering.
-   Graph rendering.
-   Terminal event handling.

### Orbit Desktop

Choose the UI framework after a small proof-of-concept comparing visual
quality, resource usage, Linux integration, maintainability, and reuse
of the core.

Do not let the first CLI architecture depend on a future UI framework.

### PressureMap

Add Linux PSI collection:

-   `/proc/pressure/cpu`
-   `/proc/pressure/memory`
-   `/proc/pressure/io`

Then add carefully explained diagnostic rules. A diagnosis must cite the
observed metrics and avoid claiming a root cause that the data cannot
establish.

### BuildPulse

Add a workload runner that launches an executable with an explicit
argument vector and working directory. Track duration, exit status,
resource usage, and pressure. Avoid passing arbitrary user input through
a shell command string by default. Protect environment variables and
captured output from accidental secret exposure.

------------------------------------------------------------------------

## 16. Recommended first coding-agent task

Start with **Milestone A only**. Do not ask the agent to implement CPU
collection yet.

Copy this prompt into your coding agent after creating an empty
repository:

> You are the senior Rust engineer implementing the foundation of Orbit,
> a local-first Linux system-monitoring CLI.
>
> The project is intended to grow into a CLI, then a TUI and desktop
> application. Its monitoring engine and domain model must remain
> independent of presentation.
>
> For this task, implement **Milestone A --- Workspace only** from
> `ROADMAP.md`.
>
> Requirements:
>
> 1.  Inspect the repository before making changes.
> 2.  Use stable Rust and the Rust 2024 edition, unless the installed
>     toolchain makes that impossible; report any compatibility issue.
> 3.  Create a small Cargo workspace with `orbit-cli`, `orbit-domain`,
>     `orbit-core`, and `orbit-linux`.
> 4.  Keep dependencies minimal. Do not add system-monitoring, async,
>     database, or UI dependencies yet.
> 5.  Establish the dependency direction:
>     -   `orbit-domain` has no dependency on other Orbit crates.
>     -   `orbit-linux` may depend on `orbit-domain`.
>     -   `orbit-core` may depend on `orbit-domain`.
>     -   `orbit-cli` may depend on the core and domain crates and will
>         later wire in the Linux implementation.
> 6.  Add a concise README, `.gitignore`, and CI workflow for
>     formatting, Clippy, tests, and build.
> 7.  Add only the minimal crate entry points needed for the workspace
>     to compile.
> 8.  Do not implement collectors, metrics, commands beyond a minimal
>     application entry point, or future features.
> 9.  Run `cargo fmt --all -- --check`,
>     `cargo clippy --workspace --all-targets -- -D warnings`,
>     `cargo test --workspace`, and `cargo build --workspace`.
> 10. Report the final directory tree, dependency graph, files changed,
>     commands executed, exact results, and any unresolved issues.
>
> Do not silently expand the scope. If a requirement conflicts with the
> current repository or toolchain, stop and explain the conflict before
> making an architectural compromise.

After the agent finishes, review the diff and run the commands yourself.
Only then move to Milestone B.

------------------------------------------------------------------------

## 17. Final direction

Build Orbit as a sequence of working, testable capabilities:

**Workspace → CLI skeleton → domain model → Linux collectors → CPU/RAM →
system overview → processes → disk/network → watch → hardening →
release.**

The priority is not to write the most sophisticated Rust architecture on
day one. The priority is to build a correct and useful tool while
keeping the boundaries clean enough that the future TUI, desktop
application, PressureMap, and BuildPulse can reuse the work.

**The first success condition is simple:** `orbit system` should give
trustworthy information, explain what it cannot read, and never crash
because one optional Linux metric is unavailable.
