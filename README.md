# FOLYARI

**We create the laws. Players create the world and its value.**

FOLYARI is an open-ended science-fiction civilization simulator focused on engineering, industry, science, and a player-driven economy.

Rather than providing a fixed catalog of technologies, FOLYARI aims to establish fundamental laws, finite local resources, and composable primitives. Players invent their own tools, machines, software, organizations, and economies. Value emerges from utility, creativity, and market demand, not from predetermined item prices or repetitive grinding.

The vision is a persistent shared universe without a prescribed final goal, where physical systems and programmable contracts enable technological and social complexity to emerge from the actions of players.

## Development

FOLYARI is currently in pre-release development. The first milestone is an independent terminal-based engine built with Rust and Ratatui. The world simulation, contract language, economy, and Solana integration are future development goals, not implemented features.

All development takes place on the `dev` branch until the first release. The `main` branch is reserved for releases. Development is agent-driven, with automated testing and acceptance through GitHub Actions CI.

### Engine v0.0.5

The Cargo workspace contains an independent `engine` library and a `folyari` application. The engine provides terminal lifecycle, input events, scene management, rendering, reusable text fields, buttons, panels, focus and a semantic theme. FOLYARI uses these to implement a local Login and a minimal post-login session.

Synthetic credentials: Operator ID `operator`, Access Key `demo`. These are public development fixtures, not real authentication. The key is masked and cleared after submission; no credential storage or logging is implemented. Tab / Shift+Tab cycles focus, Backspace edits a field, Enter submits, and left click selects a field or activates the button. Escape returns from the session or exits from Login. Layouts below 34x16 cells show a small-window message.

The engine now exposes a procedural Canvas renderer for points, clipped lines, circle outlines, labels and ordered layers. Braille is the default Login background marker; HalfBlock and Block are covered by automated buffer comparisons. The Login background is a deterministic 180-point star field with staggered brightness animation, with the panel drawn above it. Geometry uses an initial nominal terminal cell height-to-width ratio of 2:1, configurable in the viewport. This is a geometric approximation, not measured font compatibility. Marker comparisons check cell encoding, not physical glyph appearance; visual performance and compatibility experiments continue in later milestones.

The engine exposes a generic Camera for panning, bounded zoom (0.125x–64x), aspect-correct viewport fitting and reversible world/cell projection. Mouse coordinates map to terminal-cell samples, not individual Braille dots. A Clock tracks real elapsed time and independently scaled simulation time (0.125x–16x, pause/resume). Periodic animation is sampled from elapsed time rather than frame count. Login twinkle uses real interface time; camera navigation and simulation controls will be connected to the Atlas in the next milestone. These initial limits are technical defaults, not canonical game parameters.

Rust 1.92.0 is selected by `rust-toolchain.toml`. Direct dependencies are Ratatui 0.29.0 and Crossterm 0.28.1, under their respective third-party licenses.

```sh
cargo build --workspace
cargo run -p folyari
```

These commands describe development usage; technical acceptance is exclusively automated in GitHub Actions. The initial CI configuration uses Ubuntu 24.04 and a Linux PTY harness for keyboard and mouse login, failed and successful login, resize, normal exit, error, unwinding panic, and partial initialization failure. Other platforms and physical terminal/font compatibility remain unverified. Restoration cannot be guaranteed when the process is forcibly terminated or the output device fails.

This is a development milestone, not a game release. Stellar Atlas, its camera controls and world simulation are not implemented at this stage. CI results for the current commit determine its acceptance.

## License

The source code is publicly available under the [FOLYARI Source Available License (FSAL v1.0)](LICENSE). Unauthorized independent game servers and alternative operational game networks based on the licensed code are not permitted. See the license for the full terms.

**Public Source. Reserved Rights. One Universe.**
