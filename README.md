# PANITEN

Local-first tactical telemetry and post-match review workstation built in Rust.

## Workspace Layout
- `crates/telemetry-core` — Game-agnostic match schemas, spatial map configs, and solo/team review pins.
- `crates/game-mlbb` — First concrete adapter for MLBB post-match screenshot OCR and replay analysis.
- `crates/web-desk` — Server-rendered `Axum` + `Askama` + `HTMX` observer desk UI.
- `docs/ARCHITECTURE.md` — System blueprint, crate boundaries, and MoSCoW scope matrix.

## Local Quickstart
```powershell
# 1. Run linter and start the local web desk at [http://127.0.0.1:3000](http://127.0.0.1:3000)
cargo clippy --workspace --all-targets -- -D warnings; if ($?) { cargo run -p web-desk }

# 2. (Optional) Restore local agent skills tracked in skills-lock.json
npx -y skills experimental_install
