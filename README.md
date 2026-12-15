# FOLYARI

**We create the laws. Players create the world and its value.**

FOLYARI is an open-ended science-fiction civilization simulator focused on engineering, industry, science, and a player-driven economy.

Rather than providing a fixed catalog of technologies, FOLYARI aims to establish fundamental laws, finite local resources, and composable primitives. Players invent their own tools, machines, software, organizations, and economies. Value emerges from utility, creativity, and market demand, not from predetermined item prices or repetitive grinding.

The vision is a persistent shared universe without a prescribed final goal, where physical systems and programmable contracts enable technological and social complexity to emerge from the actions of players.

## Development

FOLYARI is currently in pre-release development. The first milestone is an independent terminal-based engine built with Rust and Ratatui. The world simulation, contract language, economy, and Solana integration are future development goals, not implemented features.

All development takes place on the `dev` branch until the first release. The `main` branch is reserved for releases. Development is agent-driven, with automated testing and acceptance through GitHub Actions CI.

### Windows development preview

After the required Linux quality and secret-scanning jobs succeed on a push to `dev`, the Windows x64 job runs the workspace tests and builds an optimized MSVC executable with a static C runtime. Download the `FOLYARI-windows-x64-dev-<commit>` artifact from the successful [Engine CI run](https://github.com/iivkis/Folyari/actions/workflows/ci.yml?query=branch%3Adev). Sign in to GitHub, extract the ZIP, and run `.\\folyari.exe` from Windows Terminal or PowerShell. No Rust installation is required. The package includes build provenance, SHA-256, license notices and startup instructions. Artifacts expire after 30 days. The unsigned executable is for viewing the offline development prototype, not an official game release or a substitute for automated acceptance. Physical Windows terminal compatibility remains unverified even when Windows unit tests and compilation pass.

### Engine v0.1.0 — technical prototype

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

#### Recorded comparison (v0.0.7)

Source: [GitHub Actions run 49636256450](https://github.com/iivkis/Folyari/actions/runs/49636256450), commit `bafa4ff`, Ubuntu 24.04, Rust 1.92.0, release TestBackend. Each row represents 120 measured frames after 12 warmup frames.

| Marker | Cells | Background points | Prepare mean (ms) | Render mean (ms) | Render p95 (ms) | Occupied cells (last frame) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Braille | 80x24 | 180 | 0.001213 | 0.108585 | 0.119597 | 422 |
| HalfBlock | 80x24 | 180 | 0.001252 | 0.112552 | 0.148180 | 423 |
| Block | 80x24 | 180 | 0.001130 | 0.088815 | 0.094971 | 431 |
| Braille | 80x24 | 1800 | 0.005642 | 0.140468 | 0.153197 | 1368 |
| HalfBlock | 80x24 | 1800 | 0.005546 | 0.150515 | 0.156673 | 1372 |
| Block | 80x24 | 1800 | 0.005641 | 0.125261 | 0.131936 | 1361 |
| Braille | 160x48 | 180 | 0.001416 | 0.319511 | 0.518910 | 701 |
| HalfBlock | 160x48 | 180 | 0.001407 | 0.320848 | 0.333094 | 693 |
| Block | 160x48 | 180 | 0.001334 | 0.244747 | 0.252083 | 707 |
| Braille | 160x48 | 1800 | 0.005994 | 0.355656 | 0.373985 | 2195 |
| HalfBlock | 160x48 | 1800 | 0.005751 | 0.386412 | 0.396057 | 2185 |
| Block | 160x48 | 1800 | 0.005727 | 0.304444 | 0.312503 | 2191 |

In this run Block had the lowest mean render time in each tested configuration. Braille retains up to eight dots per cell versus two for HalfBlock and one for Block; it remains the default for detail. Occupied cells are not a measure of subcell detail. The largest observed render p95 was 0.519 ms, well below the nominal 16.67 ms frame budget for this synthetic buffer workload only. This does not establish real-terminal FPS: terminal I/O, font appearance, scheduling, complete scene costs, Windows/macOS and physical displays remain unverified. No custom renderer is justified by these limited measurements; further evidence would be required to replace Ratatui Canvas.

Rust 1.92.0 is selected by `rust-toolchain.toml`. Direct dependencies are Ratatui 0.29.0 and Crossterm 0.28.1, under their respective third-party licenses.

```sh
cargo build --workspace
cargo run -p folyari
```

These commands describe development usage; technical acceptance is exclusively automated in GitHub Actions. CI uses Ubuntu 24.04, TestBackend and a Linux PTY harness executed in an isolated network namespace. The harness covers keyboard and mouse login, failed and successful login, Atlas labels and F3, pause, session clearing, small resize, input during overloaded frames, normal exit, error, unwinding panic, and partial initialization failure. A dependency-contract check records third-party license metadata and verifies the two workspace packages and their direct dependency boundaries. Other platforms and physical terminal/font compatibility remain unverified. Restoration cannot be guaranteed when the process is forcibly terminated or the output device fails.

The runtime performs a bounded input phase before update and rendering, including nonblocking input polls if a frame exceeds its budget. The project still uses the shared Engine API, with game-specific state in FOLYARI. The project-level license has not been modified; a separate owner decision on the published license text remains necessary if not already recorded in Engineering Standards. The automated license metadata check does not establish legal compatibility or absence of known vulnerabilities.

This is a technical prototype milestone, not a game release. Authoritative world simulation is not implemented at this stage. CI results for the current commit determine its acceptance.

## License

The source code is publicly available under the [FOLYARI Source Available License (FSAL v1.0)](LICENSE). Unauthorized independent game servers and alternative operational game networks based on the licensed code are not permitted. See the license for the full terms.

**Public Source. Reserved Rights. One Universe.**
