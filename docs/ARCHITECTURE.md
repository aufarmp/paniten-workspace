# PANITEN — Tactical Telemetry & Post-Match Review Desk

## 1. Identity & Team Split
- **Brand:** `PANITEN` (Javanese: empirical observation & pattern recognition). Pure uppercase wordmark; never append `.gg`, `.com`, or `.io`.
- **Co-Project Workflow:** Frontend UI/UX is being designed in Figma by the design partner. Keep `crates/web-desk` frozen at its minimal skeleton until Figma design tokens and layouts are ready for handoff; focus active engineering on `telemetry-core` and `game-mlbb`.
- **Dual Review Modes:**
  1. **Pro & Livestream VOD Mode:** Embeds public YouTube VODs via the client-side YouTube IFrame Player API (`video_id` + `match_start_sec`) synced with timestamped `ReviewPin` notes. Never download or scrape YouTube streams on the server.
  2. **Private Scrim & Ranked Mode:** Runs Rust CV/OCR locally on the user's machine ($0 cloud GPU/bandwidth cost) over post-match screenshots and screen-recorded `.mp4` replays, emitting a compact ~50–150 KB JSON `MatchRecord`.
- **Multi-Game Architecture, MLBB-First Execution:** Core schemas, spatial canvas configs, and solo/team review threads are 100% game-agnostic (`telemetry-core`). Game-specific rules live strictly inside isolated adapter crates (`game-mlbb` first).

## 2. Crate Responsibilities
- `crates/telemetry-core`:
  - `MatchRecord`: Universal match envelope (`schema_version`, `game_id`, `match_id`, `duration_sec`, `media_ref`, `teams`, `participants`, `timeline_events`, `map_config`).
  - `MediaReference`: Enum supporting `YouTube { video_id, match_start_sec }`, `LocalVideo { filename }`, or `ScreenshotsOnly`.
  - `Participant`: Universal K/D/A, primary economy, primary damage, plus `BTreeMap<String, MetricValue>` for game-specific stats.
  - `ReviewPin`: Timestamped (`game_sec`) and optional spatial (`SpatialPoint`) notes supporting `ReviewScope::Solo` and `ReviewScope::TeamWorkspace`, plus a zero-cost `to_ai_coach_brief()` prompt serializer.
  - Traits: `MatchParser` and `DiagnosticRule`.
- `crates/game-mlbb`:
  - `HudProfile` enum (`InGameReplay`, `PlayerStreamPov`, `EsportsBroadcast`) isolating UI crop and calibration logic.
  - **Pipeline A (Must Have):** Parses post-match Scoreboard + Data screenshots into `MatchRecord`.
  - **Pipeline B (Should Have):** Samples local `.mp4` replays at 2 FPS with Dual-Clock sync (`video_sec <-> game_clock` across `1x`/`2x`/`4x` playback speeds), minimap portrait tracking, and deterministic macro rules (`T-30s` Turtle/Lord setup, `8–12s` pre-death isolation).
- `crates/web-desk`:
  - Server-rendered `Axum` + `Askama` + `HTMX` + HTML5 `<canvas>` UI backed by external `static/app.css`.

## 3. MoSCoW Scope Summary
- **Must Have (V1):** `telemetry-core` contracts (`MediaReference`, `ReviewPin`, `MatchRecord`), `game-mlbb` Pipeline A (screenshot parser -> JSON), stateless `web-desk` observer HUD (`static/app.css`) with YouTube IFrame timestamp sync, local JSON import/export, and "Copy AI Coach Brief".
- **Should Have (V2):** `game-mlbb` Pipeline B (`.mp4` Dual-Clock probe + minimap tracker for `HudProfile::InGameReplay`), generic 2D `<canvas>` spatial scrubber, Discord OAuth2 + `sqlx` private analyst vault, and 2–3 pre-parsed pro benchmark JSONs.
- **Could Have (V3):** Pure-Rust `typst` single-page vector PDF coaching briefing, Motion / Instant-Snap toggle (`prefers-reduced-motion`), `HudProfile::EsportsBroadcast` / `PlayerStreamPov`, Discord bot (`poise`), and second game adapter (`game-dota2`).
- **Won't Have:** Server-side `yt-dlp` scraping, cloud `.mp4` processing, live Overwolf-style overlays, XP/badge gamification, public hero builds/tier lists, or headless Chromium PDF rendering.
