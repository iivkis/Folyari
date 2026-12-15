# FOLYARI

**We create the laws. Players create the world and its value.**

FOLYARI is an open-ended science-fiction civilization simulator focused on engineering, industry, science, and a player-driven economy.

Rather than providing a fixed catalog of technologies, FOLYARI aims to establish fundamental laws, finite local resources, and composable primitives. Players invent their own tools, machines, software, organizations, and economies. Value emerges from utility, creativity, and market demand, not from predetermined item prices or repetitive grinding.

The vision is a persistent shared universe without a prescribed final goal, where physical systems and programmable contracts enable technological and social complexity to emerge from the actions of players.

## Development

The accepted TUI prototype v0.1.0 is historical: [source and final acceptance](https://github.com/iivkis/Folyari/tree/3e76fbf381a94ca89b108bf7302240340e847f53). The terminal renderer, runtime, dependencies and PTY CI have been removed from the active branch at the project owner's request. The independent camera mathematics, time, animation and noncanonical orbit fixture remain.

The current development milestone is Diagnostics and Hardening v0.1.4, under automated acceptance. Windows previews are built independently in build/dev. Rust engine → FOLYARI domain → Tauri host (dependency direction is host to domain to engine); Svelte 5/SvelteKit/TypeScript provides the bundled frontend. The frontend implements the first FOLYARI UI Kit components (Button, Field, Panel, Status), a local test Login, and a deterministic animated high-density WebGL 2 starfield. The Rust domain owns the in-memory session; no real authentication, credentials persistence, or networking. Operator ID: operator; Access Key: demo. Escape ends the session or closes Login. Stellar Atlas uses right-handed XYZ coordinates (Z up, XY orbital plane), a Rust orthographic oblique camera (initial azimuth 35°, elevation 50°), depth-sorted sphere silhouettes, fine pixel WebGL 2 rasterization and accessible object controls. Angles, palette and world parameters are provisional; the model is noncanonical. WASD/arrows, +/- or wheel, Q/E, G/O, Space and [ ] control the view or local clock; Esc ends the session. Snapshots carry bounded projected vertices and model state at up to approximately 30 requests/s; requestAnimationFrame interpolates a bounded receive-time snapshot buffer (80 ms presentation delay, no extrapolation) independently without advancing authoritative time; camera, clock transitions and long gaps reset the interpolation segment. Picking and labels use the displayed frame. This first version uses center-depth painter ordering for disjoint spheres, not a general mesh depth buffer. Procedural body art draws Fol as blue-white granular plasma, Yari as a red-orange dwarf, and Hano-Folyari as a shaded rocky/water-bearing sphere with atmospheric rim and illustrative surface patterns. A presentation-only phase and projected Fol direction animate the textures; no physical rotation, geography, illumination model or orbit parameters are inferred. Up to four cached GPU textures per body/context; bounded CPU pixel-art source generation, GPU temporal and directional blending, fractional placement with linear filtering near native raster size, nearest-neighbor LOD capped at 512 pixels for very large zoom. Static projected grid/orbits use cached vertex buffers. Stars draw in a single points batch with shader-based twinkling; HTML labels follow the interpolated positions. WebGL 2 is the only scene renderer; context loss is handled by recreating resources. Hardware acceleration depends on the reported adapter and runtime; CI may use a software implementation. Reduced-motion mode freezes decorative phases. Node and native smoke check deterministic pixels, distinct palettes and directional lighting.

Development only on `dev`. The service branch `build/dev` is a fast-forward snapshot of a selected dev commit, not a second development branch. Windows x64 preview requires WebView2 Runtime. It is an unsigned development artifact, not an official release. No terminal, Node or Rust is needed to run it. The lightweight Desktop CI runs on dev pushes and PRs. Windows tests, Clippy, unoptimized debug compilation, native IPC smoke and packaging run separately on pushes to build/dev. The Windows workflow requires successful dev CI for the exact source SHA. The GUI uses static local assets; no server or blockchain. Future milestone v0.2.0 retains high-density 2D pixel art on WebGL 2 with a modern UI Kit.

### Development preview workflow

- Develop and commit exclusively on `dev`; wait for its base CI to pass for the selected SHA.
- To request a downloadable Windows preview, advance `build/dev` to that SHA without a merge commit or force push. For example, after fetching the repository and verifying CI: `git push origin <verified-dev-sha>:refs/heads/build/dev`.
- Download the ZIP from [Windows Development Build](https://github.com/iivkis/Folyari/actions/workflows/build-windows.yml?query=branch%3Abuild%2Fdev). Development can continue on dev independently.
- Technical milestone acceptance requires both successful dev CI and Windows build/test/smoke for the same SHA. A green dev-only run does not imply Windows acceptance.

### Fast development builds

The preview uses Cargo's dev profile (opt-level=0, debug assertions on) with the bundled static frontend and the existing default custom-protocol feature. Windows CI reuses the unoptimized dependency objects compiled for tests instead of compiling the Tauri dependency tree again in release. CI sets CARGO_PROFILE_DEV_DEBUG=0 (no debug symbol files) and CARGO_INCREMENTAL=0 (bounded reusable cache size); neither disables assertions. The GUI remains a Windows-subsystem executable, with no separate console. No release optimization, LTO or stripped-debug-assertion profile is used for preview builds.

Cargo registry and unoptimized target objects are cached by OS, architecture, toolchain, locked dependencies and workflow configuration. Workspace objects are cleaned after restore so the selected source and generated frontend are rebuilt. The pinned RustSec executable is cached on dev pushes, but the advisory database is not cached; audits remain mandatory. No compiler outputs or audit results substitute for a fresh test on the exact commit. Performance figures from these previews are debug-profile observations, not optimized release benchmarks.

### Build prerequisites and commands

Rust 1.92.0, Windows MSVC, Node 24.12.0 with npm, Python 3 and WebView2. Cargo.lock and package-lock.json were generated in the one-time CI bootstrap and committed; CI now uses locked installs.

```powershell
cd apps/desktop
npm ci
npm run check
npm test
npm run build
cd ../..
python scripts/desktop_icon.py
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build -p folyari-desktop --locked --target x86_64-pc-windows-msvc
```

All official acceptance is automated in GitHub Actions. The native smoke loads the actual unoptimized debug-preview WebView, exercises valid/invalid synthetic login through the DOM and Rust IPC, session clearing, focus, a semantic UI component snapshot, fixed-time WebGL pixel invariants and invalid receipt rejection. The Node tests verify deterministic stars, DPI and backing-store bounds, label positioning, interpolation and visible silhouette selection. Rust tests verify nonplanar projection, ray/plane and ray/sphere intersections, camera transforms, depth order, immutable snapshots and local time. F3 in Atlas displays measured frame intervals, snapshot rate/interval/age, presentation delay, long RAF interval percentage, JS preparation and WebGL submission, IPC round trips and Rust update/projection times, with mean/p95 over up to 120 samples. Canvas submission is not full GPU or compositor timing. The native smoke additionally attempts scoped outbound firewall isolation for the executable and installed WebView2 processes and a 12-scenario detached WebGL performance matrix (1280x720 / 1920x1080 CSS pixels, DPR 1/2, 180/1800/10000 stars, 4 warmup + 20 samples per cached/reuploaded geometry mode with synthetic fractional motion, plus 60 live RAF intervals). Results require successful Windows CI. Dependency audits (npm and RustSec) are mandatory; patched SvelteKit 3.5.3, adapter-static 4.0.1 and compatible build tools replace the vulnerable frontend dependency set; Svelte remains 5. The approved Flat Grid UI direction uses zero-radius controls, flat rectangular panels, joined borders, semantic property tables and a compact workbench layout across Login, Atlas and F3. The owner-approved Night & Solar Light UI direction uses nearly black, distinctly blue night-sky surfaces without green or teal undertones, with luminous, distinctly saturated golden-yellow sunlight accents, avoiding beige, cream and aggressive red-orange. Solar gold marks primary actions, brighter yellow-gold hover, warm solar yellow active selection and telemetry, luminous yellow keyboard focus, and soft coral errors. Success uses a cool light tone and paused simulation a warm gold status, both with explicit text. All panels remain rectangular and flat, without decorative shadows or gradients. The token contrast test covers normal text combinations; body art retains its separate lore-based colors. Exact HEX values, font stack and dimensions remain subject to visual review. The native tests check computed control radius and panel shadow, semantic property cells and absence of inspector horizontal overflow; external screenshot baselines still require acceptance. An additional external WebDriver E2E runs the same native debug-preview executable in normal mode. It obtains the signed Microsoft Edge WebDriver matching the installed WebView2, checks native keyboard/pointer interactions, window resize, F3 and normal process exit, and uploads PNG screenshots as CI evidence. No WebDriver server or test privileges are added to the shipped app. New WebGL screenshots, adapter identification and native GPU-path acceptance remain required. See https://learn.microsoft.com/microsoft-edge/webview2/how-to/webdriver.

### License

FOLYARI is source available under the [FOLYARI Source Available License (FSAL v1.0)](LICENSE), not an OSI open-source license. Third-party dependencies retain their own licenses. The public game world, authoritative global time, contract language, economy and Solana integration are future goals.
