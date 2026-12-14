# Orbit

**Orbit is a local-first Linux system observability CLI for developers and power users.**

It aims to make it easy to inspect system health, understand resource usage, and investigate performance problems directly from the terminal. Orbit starts as a CLI so its data model and monitoring engine can be developed and tested independently of any graphical interface.

> **Project status:** Planning / initial implementation  
> **Initial target:** Linux desktop systems, starting with Pop!_OS and Ubuntu-based distributions  
> **Primary language:** Rust  
> **Current scope:** Orbit CLI foundation and read-only system inspection

## Why Orbit?

Existing system tools are useful, but their information is often spread across several commands and interfaces. Orbit aims to provide a consistent, structured view of system metrics and processes, with a foundation that can later support pressure diagnosis and developer-workload monitoring.

Orbit is intended to be:

- **Local-first:** system information stays on the machine.
- **Privacy-conscious:** no accounts, cloud service, or telemetry by default.
- **Read-only by default:** inspection should never unexpectedly modify system state.
- **Evidence-based:** unavailable metrics must be identified as unavailable, never represented as zero.
- **Modular:** collectors, domain models, analysis, and presentation should remain separate.
- **Resource-conscious:** monitoring should have bounded memory use and low overhead.
- **Linux-aware:** use Linux facilities where they provide accurate information, while handling unsupported environments gracefully.

## Planned capabilities

### Orbit CLI — first deliverable

The initial CLI contract defines a small, read-only command set:

```bash
orbit --help
orbit --version

orbit system
orbit cpu
orbit memory

orbit processes [OPTIONS]
orbit process inspect <PID>
```

- `orbit system`: system overview with CPU, memory, swap, uptime, and load average.
- `orbit cpu`: CPU utilization, logical CPU count, and per-core usage where supported.
- `orbit memory`: RAM and swap details with explicit units.
- `orbit processes`: process listing. Supports `--sort memory|pid`, `--limit <N>`, and `--name <TEXT>`; defaults to memory order and 20 rows.
- `orbit process inspect <PID>`: read-only details for one process.

Unavailable, unsupported, and permission-restricted metrics are reported explicitly, never as zero.

The authoritative interface specification — including defaults, validation, human-readable output rules, metric availability behavior, and exit codes — is [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md).

### Future modules

These are later extensions, not requirements for the first CLI milestone:

- **PressureMap:** interpret Linux Pressure Stall Information (PSI), cgroup limits, and related evidence to help explain resource contention.
- **BuildPulse:** observe developer workloads such as Cargo, Gradle, Maven, and npm builds, including duration, resource use, and exit status.
- **Orbit Desktop:** a possible graphical interface that reuses the same domain models and monitoring engine.

## Project principles

1. Correctness before feature count.
2. Small milestones with reviewable changes.
3. No root requirement for ordinary monitoring.
4. No automatic process termination or system modification.
5. No shell-string execution for future workload launching; use executable plus argument vector.
6. No unbounded history, queues, or log capture.
7. Tests for parsers, calculations, and important platform behavior.
8. Document meaningful architectural decisions.

## Development status

The project is being built incrementally. Do not assume that planned features already exist. See [`Orbit_CLI_Roadmap.md`](Orbit_CLI_Roadmap.md) for the implementation sequence and [`docs/PRODUCT.md`](docs/PRODUCT.md) for scope.

## Development environment

The first supported development and test environment is a modern Linux desktop using stable Rust. The project should avoid distro-specific assumptions where possible.

Once the Rust project is initialized, the expected local checks will include:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

These commands may be adjusted as the workspace evolves. Do not add placeholder commands that do not yet work.

## Contributing / AI-assisted development

Orbit is developed with AI coding assistance, but generated code must still be reviewed and understood. Read [`AGENTS.md`](AGENTS.md) before making changes. Work only on the currently authorized milestone, explain important decisions, run relevant checks, and report limitations honestly.

## License

Distributed under the **MIT License**. See the [`LICENSE`](./LICENSE) file for the full license text.
Copyright (c) 2026 **Zidi Abderrahmen**

## Author

**Zidi Abderrahmen** — Full-stack developer.

- 🎓 Computer science student
- 💼 Available for **freelance work**
- 📩 Contact: `zd.abderrahmen@gmail.com`

Whether you're looking for a developer for your next project or a collaborator for an open-source idea, feel free to reach out.

---

*If you find this project useful, consider starring the repository. It helps a freelance student developer keep building.* ⭐