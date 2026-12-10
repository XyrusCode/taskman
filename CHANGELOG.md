# Changelog

## [0.5.0-dev.3]
- Dark terminal-inspired Rune GUI redesign with light/dark palettes, bundled Geist fonts, and numeric typography

## [0.5.0-dev.2]
- Fix Windows release build by committing Cargo.lock for deterministic dependency resolution

## [0.5.0-dev.1]
- Native Rune GPU GUI (`taskman-gui`) alongside the existing TUI (`taskman`)
- Workspace refactor: shared `taskman-core` (model, storage, sysinfo monitor) used by TUI and GUI
- GUI views: Summary (CPU/MEM/SWAP gauges, system info, task list), CPU (overall + per-core utilization), Processes (grouped Applications/Background table, sort, kill)
- Timer-driven 1s refresh with process refresh skipped when Processes view is not active
- CI: workspace fmt/clippy/check/test on Linux with Rune deps; headless Rune scene snapshots uploaded as artifacts
- Release: cross-platform GUI packaging (Linux .deb, Windows NSIS .exe, macOS .dmg) + TUI Linux binary, R2 mirror
- No local builds/tests/snaps: CI is the source of truth

## [0.4.0]
- TMOG-style views: Summary, CPU, Processes (1/2/3, Tab to cycle)
- Summary: CPU, MEM, SWAP gauges + load avg, process count, uptime, tasks
- CPU: overall sparkline + per-core sparklines (up to 4 shown, 2-col after)
- d/x delete on Summary (like the original Processes behavior)

## [0.3.0]
- Process grouping: Applications vs Background (like TMOG)
- Show cmdline + exe per process so sessions like `ai.opencode` are identifiable
- ● / ○ group markers on each process row
- Group-aware sort: apps sorted together, background sorted together

## [0.2.0]
- CLI subcommands: `taskman add <title>` and `taskman list` (TUI remains default)
- Unit tests for AppData add / toggle / delete
- Version bumped to 0.2.0

## [0.1.0]
- Initial release: task list + process monitor TUI
- JSON persistence (~/.local/share/taskman/data.json)
- Timer-driven process refresh (1s tick, only when Processes view active)
- Sort processes by CPU / memory / name
- Kill selected process
- Rolling snapshot history (last 60 samples)
- Linux first
