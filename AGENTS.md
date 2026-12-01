# taskman — Repository Instructions

## Build & Verify via CI, not locally

- **We do not run builds or tests locally.** No `cargo build`, `cargo check`, `cargo test`, `cargo run`, or Rune headless `--snap`/`--tree` for verification. CI is the source of truth.
- After making changes: commit, push to the feature branch, open the PR, then **watch CI on GitHub** (`gh pr checks --watch`).
- **When CI fails:** fix the root cause, push, and poll CI until green. Use the **rinse-and-repeat** pattern for CI loops.
- CI runs fmt, clippy (`-D warnings`), check, test, and Rune GUI headless scene snapshots on Linux.

## Workspace & crates

- Workspace root is a Cargo workspace + the `taskman` CLI/TUI package.
- `crates/taskman-core` — shared model, storage, and sysinfo monitor logic. No UI deps.
- `crates/taskman-cli` is not separate; the root package is the CLI/TUI (`taskman` bin).
- `crates/taskman-gui` — native Rune GPU GUI (`taskman-gui` bin).
- Keep core logic UI-agnostic; TUI and GUI both consume `taskman-core`.

## Rune rules

- Rune is pre-release. Pin an exact `dev` rev in `crates/taskman-gui/Cargo.toml`.
- All eight `[patch.crates-io]` entries in the workspace root `Cargo.toml` must use the **same rev** as the Rune dependency. When bumping Rune, update deps and all patches together.
- No webview/Tauri/npm frontend. GUI is pure Rust + Rune/rune-kit.
- Do not accept local build/snap verification; CI renders headless scenes and uploads artifacts.

## Conventions

- Version is maintained in workspace/root `Cargo.toml` (`workspace.package.version` + root package). Keep crate versions in sync.
- Feature commits carry the version bump, e.g. `feat: add rune gui (v0.5.0)`.
- Merge manually with a regular merge commit via `gh pr merge` (no squash/auto-merge).

## Release & R2 Mirroring

- **Trigger:** Bump `version` in `Cargo.toml` and land on `main`. `release.yml` is idempotent and skips existing versions.
- **Build:** Linux TUI binary and GUI packages (Linux `.deb`, Windows NSIS `.exe`, macOS `.dmg`) built in CI. GUI packaging bundles the Rune binary; no Tauri bundler.
- **R2 mirror:** Release assets uploaded to Cloudflare R2 under `taskman-releases/v<VERSION>/`.
- **Mirror URLs:** `https://releases.xyruscode.com/taskman/v<VERSION>/<asset>`
- **Auth:** `${{ secrets.CLOUDFLARE_API_TOKEN }}` passed to `wrangler r2 object put` with `--remote` flag.

## Design principles (task manager philosophy)

- Minimal footprint: small binary, instant startup, no heavy runtime or web view.
- Timer-driven refresh (1s tick), no busy polling; skip work when nothing changed.
- Process refresh only runs when needed/visible.
- Two-pass CPU accounting via sysinfo; keep history bounded.
- JSON persistence (`serde_json`) — no SQL engine, no migrations, human-readable.
- Linux first; cross-platform path via `sysinfo` + Rune.
