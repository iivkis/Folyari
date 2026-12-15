# FOLYARI

**We create the laws. Players create the world and its value.**

FOLYARI is an open-ended science-fiction civilization simulator focused on engineering, industry, science, and a player-driven economy.

Rather than providing a fixed catalog of technologies, FOLYARI aims to establish fundamental laws, finite local resources, and composable primitives. Players invent their own tools, machines, software, organizations, and economies. Value emerges from utility, creativity, and market demand, not from predetermined item prices or repetitive grinding.

The vision is a persistent shared universe without a prescribed final goal, where physical systems and programmable contracts enable technological and social complexity to emerge from the actions of players.

## Development

FOLYARI is currently in pre-release development. The first milestone is an independent terminal-based engine built with Rust and Ratatui. The world simulation, contract language, economy, and Solana integration are future development goals, not implemented features.

All development takes place on the `dev` branch until the first release. The `main` branch is reserved for releases. Development is agent-driven, with automated testing and acceptance through GitHub Actions CI.

### Engine v0.0.7

The Cargo workspace contains an independent `engine` library and a `folyari` application. The engine provides terminal lifecycle, input events, scene management, rendering, reusable text fields, buttons, panels, focus and a semantic theme. FOLYARI uses these to implement a local Login and an interactive Stellar Atlas.

Synthetic credentials: Operator ID `operator`, Access Key `demo`. These are public development fixtures, not real authentication. The key is masked and cleared after submission; no credential storage or logging is implemented. Tab / Shift+Tab cycles focus, Backspace edits a field, Enter submits, and left click selects a field or activates the button. Escape returns from the Atlas to a fresh Login or exits from Login. Layouts below 34x16 cells show a small-window message.

The engine now exposes a procedural Canvas renderer for points, clipped lines, circle outlines, labels and ordered layers. Braille is the default Login background marker; HalfBlock and Block are covered by automated buffer comparisons. The Login background is a deterministic 180-point star field with staggered brightness animation, with the panel drawn above it. Geometry uses an initial nominal terminal cell height-to-width ratio of 2:1, configurable in the viewport. This is a geometric approximation, not measured font compatibility. Marker comparisons check cell encoding, not physical glyph appearance; the release-mode comparison below measures synthetic buffer rendering, not real terminal throughput.

The engine exposes a generic Camera for panning, bounded zoom (0.125x–64x), aspect-correct viewport fitting and reversible world/cell projection. Mouse coordinates map to terminal-cell samples, not individual Braille dots. A Clock tracks real elapsed time and independently scaled simulation time (0.125x–16x, pause/resume). Periodic animation is sampled from elapsed time rather than frame count. Login twinkle uses real interface time; the Atlas now uses the camera and local simulation clock. These initial limits are technical defaults, not canonical game parameters.

The Atlas displays Fol, Yari and Hano-Folyari using illustrative circular orbits. The binary stars share a 24-second test period and orbit radii 2.4 / 3.6 arbitrary units; the planet uses radius 7.5 and period 75 seconds. Colors, apparent sizes, orbital parameters and the illustrative 3:2 binary mass ratio are not canon or a physics simulation. The scene uses ordered star, grid, orbit, body, highlight and label layers. At widths below 72 cells the information panel moves below the map.

Atlas controls: WASD / arrows pan; + / - and wheel zoom; Tab or map click selects a body; G and O or panel clicks toggle grid and orbits; Space pauses or resumes; [ and ] or panel slower/faster controls change local simulation speed. Escape returns to Login and clears the test session. These controls affect only the isolated offline technical demonstration, never global multiplayer world time. No real authentication, network or authoritative world clock is implemented.

F3 toggles engine diagnostics in either scene: instantaneous FPS from the preceding full frame interval (including waiting), frame/update/render durations, terminal dimensions, scene, object count, camera zoom, Canvas marker and target FPS. Unavailable values are N/A; render includes terminal drawing and the overlay, update measures the scene update. Default target is 60 FPS; engine consumers can configure a nonzero target via `run_with_fps`. The overlay intercepts mouse input within its bounds; F3 closes it.

The CI renderer comparison runs in release mode on TestBackend with 12 warmup frames and 120 measured frames per configuration: 80x24 and 160x48 cells, 180 and 1800 moving background points, three orbit outlines, a clipped line, a sampled disk and a label. It prints preparation mean, render mean and p95 (milliseconds), and occupied cells for Braille, HalfBlock and Block. It does not measure terminal I/O, font quality, or end-to-end FPS; timing varies by runner and is not used as a pass/fail threshold. Run automatically in CI with:

```sh
cargo test -p engine --release --locked render::experiments::marker_comparison -- --ignored --nocapture
```

Rust 1.92.0 is selected by `rust-toolchain.toml`. Direct dependencies are Ratatui 0.29.0 and Crossterm 0.28.1, under their respective third-party licenses.

```sh
cargo build --workspace
cargo run -p folyari
```

These commands describe development usage; technical acceptance is exclusively automated in GitHub Actions. The initial CI configuration uses Ubuntu 24.04 and a Linux PTY harness for keyboard and mouse login, failed and successful login, Atlas pause, session clearing, resize, normal exit, error, unwinding panic, and partial initialization failure. Other platforms and physical terminal/font compatibility remain unverified. Restoration cannot be guaranteed when the process is forcibly terminated or the output device fails.

This is a development milestone, not a game release. Authoritative world simulation is not implemented at this stage. CI results for the current commit determine its acceptance.

## License

The source code is publicly available under the [FOLYARI Source Available License (FSAL v1.0)](LICENSE). Unauthorized independent game servers and alternative operational game networks based on the licensed code are not permitted. See the license for the full terms.

**Public Source. Reserved Rights. One Universe.**
