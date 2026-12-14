# Orbit — Product Definition

## 1. Product summary

Orbit is a local-first Linux observability tool for developers and power users. Its first deliverable is a command-line interface that brings common system-inspection information into one consistent, understandable experience.

Orbit should help answer practical questions:

- What is happening on my machine right now?
- Is CPU or memory usage unusually high?
- Which processes are consuming resources?
- What information is unavailable, and why?
- What evidence should I inspect next?

Orbit reports observations. It does not claim to diagnose every performance problem or automatically fix the system.

## 2. Problem statement

Linux provides powerful tools for inspecting system state, but users often need to combine multiple commands and understand different output formats. Some metrics also have important caveats: CPU percentages require sampling, memory values have distinct meanings, and process details may be hidden by permissions.

Orbit aims to offer a consistent interface with explicit units, clear availability states, and trustworthy explanations.

## 3. Intended users

Primary:
- Linux developers.
- Terminal-oriented power users.
- Users investigating resource usage on desktop or laptop systems.

Not an initial target:
- Enterprise fleet administrators.
- Cloud monitoring teams.
- Users seeking a remote monitoring SaaS.
- Users expecting automatic system tuning or remediation.

## 4. Product principles

1. **Local-first:** no account or cloud backend.
2. **Privacy-conscious:** no telemetry or data transmission by default.
3. **Read-only by default:** observation must not unexpectedly change system state.
4. **Evidence-based:** show the source and limitations of observations where useful.
5. **Honest availability:** unavailable is not zero.
6. **Low overhead:** monitoring should not become a significant workload itself.
7. **Progressive complexity:** deliver a useful CLI before adding interactive or graphical interfaces.
8. **Reusable core:** future interfaces should reuse domain models and collection logic.

## 5. First release scope

The first CLI release should focus on:

- System overview.
- CPU utilization and available CPU information.
- Memory and swap overview.
- Process listing with useful sorting/filtering.
- Inspection of a process by PID.
- Helpful errors and documented metric semantics.

The initial command interface is limited to `orbit system`, `orbit cpu`, `orbit memory`, `orbit processes`, and `orbit process inspect <PID>`. Command options, defaults, validation, output rules, and exit codes are specified in [`CLI_CONTRACT.md`](CLI_CONTRACT.md).

## 6. Non-goals for the first release

- Process killing, signaling, or modification.
- Automatic remediation.
- Root daemon or privileged helper.
- GPU, fan, and temperature monitoring without a separately approved reliable provider.
- Persistent history or database.
- Remote monitoring, accounts, synchronization, or telemetry.
- AI-generated diagnosis.
- BuildPulse workload launching.
- PressureMap diagnosis beyond future exploratory work.
- TUI or desktop GUI.

## 7. User experience requirements

- Commands should be easy to discover through help output.
- Output should be readable in a normal terminal.
- Units and definitions should be explicit.
- Errors should explain what failed and, where possible, what the user can do.
- A missing metric should not make unrelated metrics disappear.
- Commands should not require root for ordinary inspection.
- The CLI should not unexpectedly print sensitive process information.

## 8. Success criteria

The first release is successful when:

- A new user can understand and run the documented commands.
- System overview values are collected using correct methods.
- CPU percentages are based on valid counter deltas.
- Memory definitions and units are documented.
- Process listing handles normal permission and process-race conditions.
- The tool remains read-only.
- Tests cover core parsing and calculation logic.
- Runtime overhead is measured and reasonable for a CLI utility.
- Unsupported metrics are reported honestly.

## 9. Future product directions

These are possible future modules, not commitments for the initial CLI release.

### PressureMap

Explain resource pressure using Linux PSI and cgroup v2 evidence. Findings should include the observed data, interpretation, confidence/limitations, and possible next checks. It must not overstate causation.

### BuildPulse

Help developers observe build and other development workloads, including duration, process/resource use, and exit status. Any workload launching must use safe executable/argument handling and a separate security review.

### Orbit TUI / Desktop

Provide richer continuous monitoring while reusing the same collection and domain layers. UI technology should be selected after a measured prototype, not by assumption.

## 10. Product boundaries

Orbit is an observability utility, not a replacement for the Linux kernel, system service manager, or specialist diagnostic tools. It may point users toward established tools for deeper investigation. It should prioritize trustworthy information over trying to display every possible sensor.
