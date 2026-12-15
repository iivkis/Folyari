# FOLYARI

**We create the laws. Players create the world and its value.**

FOLYARI is an open-ended science-fiction civilization simulator focused on engineering, industry, science, and a player-driven economy.

Rather than providing a fixed catalog of technologies, FOLYARI aims to establish fundamental laws, finite local resources, and composable primitives. Players invent their own tools, machines, software, organizations, and economies. Value emerges from utility, creativity, and market demand, not from predetermined item prices or repetitive grinding.

The vision is a persistent shared universe without a prescribed final goal, where physical systems and programmable contracts enable technological and social complexity to emerge from the actions of players.

## Development

The accepted TUI prototype v0.1.0 is historical: [source and final acceptance](https://github.com/iivkis/Folyari/tree/3e76fbf381a94ca89b108bf7302240340e847f53). The terminal renderer, runtime, dependencies and PTY CI have been removed from the active branch at the project owner's request. The independent camera mathematics, time, animation and noncanonical orbit fixture remain.

The current milestone is Desktop Foundation v0.1.1, under automated acceptance. Rust engine → FOLYARI domain → Tauri host (dependency direction is host to domain to engine); Svelte 5/SvelteKit/TypeScript provides the bundled frontend. Only local foundation IPC is implemented. No Login, UI Kit, pixel renderer or Atlas in this initial desktop milestone.

Development only on `dev`. The service branch `build/dev` is a fast-forward snapshot of a selected dev commit, not a second development branch. Windows x64 preview requires WebView2 Runtime. It is an unsigned development artifact, not an official release. No terminal, Node or Rust is needed to run it. The lightweight Desktop CI runs on dev pushes and PRs. Windows tests, Clippy, release compilation, native IPC smoke and packaging run separately on pushes to build/dev. The Windows workflow requires successful dev CI for the exact source SHA. The GUI uses static local assets; no server or blockchain. Future milestone v0.2.0 retains high-density 2D pixel art on Canvas with a modern UI Kit.

### Development preview workflow

- Develop and commit exclusively on `dev`; wait for its base CI to pass for the selected SHA.
- To request a downloadable Windows preview, advance `build/dev` to that SHA without a merge commit or force push. For example, after fetching the repository and verifying CI: `git push origin <verified-dev-sha>:refs/heads/build/dev`.
- Download the ZIP from [Windows Development Build](https://github.com/iivkis/Folyari/actions/workflows/build-windows.yml?query=branch%3Abuild%2Fdev). Development can continue on dev independently.
- Technical milestone acceptance requires both successful dev CI and Windows build/test/smoke for the same SHA. A green dev-only run does not imply Windows acceptance.

### Build prerequisites and commands

Rust 1.92.0, Windows MSVC, Node 24.12.0 with npm, Python 3 and WebView2. Cargo.lock and package-lock.json were generated in the one-time CI bootstrap and committed; CI now uses locked installs.

```powershell
cd apps/desktop
npm ci
npm run check
npm run build
cd ../..
python scripts/desktop_icon.py
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build -p folyari-desktop --release --locked --target x86_64-pc-windows-msvc
```

All official acceptance is automated in GitHub Actions. The native smoke launches the actual release executable, loads the Svelte bundle, exercises valid and invalid IPC receipts, and verifies the distinctive successful exit code. This is not a full desktop E2E suite or an offline-network isolation test. Those remain later acceptance work.

### License

FOLYARI is source available under the [FOLYARI Source Available License (FSAL v1.0)](LICENSE), not an OSI open-source license. Third-party dependencies retain their own licenses. The public game world, authoritative global time, contract language, economy and Solana integration are future goals.
