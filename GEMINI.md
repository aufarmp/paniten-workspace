# Antigravity Workspace Rules — PANITEN

## Quota & Scope Discipline
- Read `docs/ARCHITECTURE.md` before writing or modifying code.
- Modify **only one target file per prompt** unless explicitly instructed otherwise.
- Do NOT modify `crates/web-desk` templates or CSS unless explicitly asked; UI layout is currently in Figma design phase.
- Keep `crates/telemetry-core` and `crates/web-desk` 100% game-agnostic; put all MLBB logic inside `crates/game-mlbb`.
- Never write server-side YouTube downloading/scraping code; use client-side YouTube IFrame embedding only.

## Rust Code Standards
- Never use `.unwrap()`, `.expect()`, or `panic!()` in non-test code; propagate errors with `thiserror` (`telemetry-core`, `game-mlbb`) or `anyhow` / HTTP error responses (`web-desk`).
- Avoid `.clone()` unless justified by ownership boundaries; prefer borrowing (`&str`, slices) or `Arc` for shared immutable data.
- Verify changes with `cargo clippy --workspace --all-targets -- -D warnings`.

## Frontend & Anti-SaaS HUD Standards (For Future Figma Implementation)
- Brand wordmark: `PANITEN` (pure uppercase name; never add `.gg`, `.com`, or `.io`).
- Stack: Server-rendered `Askama` HTML + external `crates/web-desk/static/app.css` + `HTMX` + vanilla JS `<canvas>` + YouTube IFrame API. Never introduce Node.js, React, Tailwind, or inline `<style>` blocks in `.html` files.
- Visual style: High-density broadcast observer desk (`#080B10` background, `#0F141D` panels, `1px solid #1E293B` hairlines, `2px` max border-radius, `ui-monospace` with `font-variant-numeric: tabular-nums` for clocks, gold, K/D/A, and coordinates).
