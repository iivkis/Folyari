# FOLYARI

**We create the laws. Players create the world and its value.**

FOLYARI is an open-ended science-fiction civilization simulator focused on engineering, industry, science, and a player-driven economy.

Rather than providing a fixed catalog of technologies, FOLYARI aims to establish fundamental laws, finite local resources, and composable primitives. Players invent their own tools, machines, software, organizations, and economies. Value emerges from utility, creativity, and market demand, not from predetermined item prices or repetitive grinding.

The vision is a persistent shared universe without a prescribed final goal, where physical systems and programmable contracts enable technological and social complexity to emerge from the actions of players.

## Development

FOLYARI is currently in pre-release development. The first milestone is an independent terminal-based engine built with Rust and Ratatui. The world simulation, contract language, economy, and Solana integration are future development goals, not implemented features.

All development takes place on the `dev` branch until the first release. The `main` branch is reserved for releases. Development is agent-driven, with automated testing and acceptance through GitHub Actions CI.

### Engine v0.0.2

The Cargo workspace contains an independent `engine` library and a `folyari` application. The engine owns terminal initialization, cleanup, input polling, mouse capture, scene lifecycle, rendering and frame pacing. The application provides two minimal scenes through the engine API. Enter or left click opens Details; Escape returns to Home, and Escape on Home exits. Resize is routed to the active scene; the current window size is displayed. The scene API replaces the initial text-only runtime API.

Rust 1.92.0 is selected by `rust-toolchain.toml`. Direct dependencies are Ratatui 0.29.0 and Crossterm 0.28.1, under their respective third-party licenses.

```sh
cargo build --workspace
cargo run -p folyari
```

These commands describe development usage; technical acceptance is exclusively automated in GitHub Actions. The initial CI configuration uses Ubuntu 24.04 and a Linux PTY harness for keyboard and mouse navigation, resize, normal exit, error, unwinding panic, and partial initialization failure. Other platforms and physical terminal/font compatibility remain unverified. Restoration cannot be guaranteed when the process is forcibly terminated or the output device fails.

This is a development milestone, not a game release. Login, Canvas, camera, animation, and world simulation are not implemented at this stage. CI results for the current commit determine its acceptance.

## License

The source code is publicly available under the [FOLYARI Source Available License (FSAL v1.0)](LICENSE). Unauthorized independent game servers and alternative operational game networks based on the licensed code are not permitted. See the license for the full terms.

**Public Source. Reserved Rights. One Universe.**
