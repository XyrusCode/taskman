# taskman

Lightweight task manager — TUI + native Rune GPU GUI — built in Rust.

Aim: a task manager that doesn't increase your load just by being opened. Small
footprint, instant startup, timer-driven refresh (no busy polling), and JSON
persistence with no SQL engine or migrations.

## What's included

- **`taskman` (TUI)**: terminal UI built with ratatui/crossterm.
- **`taskman-gui` (GUI)**: native GPU-rendered desktop GUI built with [Anomaly Rune](https://github.com/anomalyco/rune), no webview.

Both share `taskman-core` for model, storage, and sysinfo monitoring.

## Features

- **Summary**: CPU, MEM, SWAP gauges, load avg, uptime, process/task counts, task list
- **CPU**: overall CPU utilization + per-core utilization
- **Processes**: grouped Applications/Background list with cmdlines, sorting, kill
- **Tasks**: add, complete, delete (Summary view)
- **● / ○ markers**: Application vs Background process grouping
- **Timer-driven refresh**: 1s tick, no busy polling; process refresh only when needed/visible
- **JSON persistence**: `~/.local/share/taskman/data.json`

## Keyboard shortcuts

| Key | Action |
|-----|--------|
| `1` / `2` / `3` | Switch Summary / CPU / Processes |
| `Tab` | Cycle views |
| `j` / `k` or arrows | Move selection |
| `a` | Add task (Summary) |
| `c` / `Enter` | Complete / reopen task (Summary) |
| `d` / `x` | Delete task (Summary) / kill process (Processes) |
| `s` | Cycle process sort (CPU → MEM → NAME) |
| `r` | Refresh |
| `q` | Quit |

## Build & verification

**No local builds/tests/snaps.** CI is the source of truth. Push a branch, open a PR, and watch GitHub Actions.

CI runs:
- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo check --workspace`
- `cargo test --workspace`
- Headless Rune GUI scene snapshots (`--snap`/`--tree`) uploaded as artifacts

## Release

Bump `version` in `Cargo.toml` (`workspace.package.version`) and land on `main`. GitHub Actions builds:

- Linux TUI binary: `taskman-<version>-linux-x86_64`
- Linux GUI: `taskman-gui_<version>_amd64.deb`
- Windows GUI: `taskman-gui_<version>_x64-setup.exe`
- macOS GUI: `taskman-gui_<version>_x64.dmg`

Artifacts are published to GitHub Releases and mirrored to Cloudflare R2 under `taskman-releases/v<VERSION>/`.

## Rules

- See [AGENTS.md](AGENTS.md) for repo rules, Rune pin/patch policy, and CI-only workflow.

## License

MIT
