# AGENTS.md

Guidance for AI coding agents working in this repository.

## Project summary

An interactive 3D web portfolio written in Rust. The scene is a beach with a lone fisherman and a sun in the background. The fisherman fishes up objects, each one standing for a section of the owner's portfolio. A preload animation designed in Figma is shown while the game loads.

See [`README.md`](README.md) for the full overview.

## Current state

- Phase 0 (setup) is done; Phase 1 (scene) is mostly done. The app shows the sky, a faceted sand terrain with a diagonal shore, the water, the sun and the fisherman (looping the idle animation, standing on a point) from a fixed camera. See `docs/TASKS.md`.
- **Exporting `fisherman.glb`:** export from the `Export_Clean` scene of `assets/blender/fisherman.blend` with *Include > Limit to > Active Scene* and *Animation mode: NLA Tracks*. Without the first, the file gets an empty second scene that Bevy's loader rejects. Without the second, leftover rig actions are exported as extra animations.
- Assets so far: fisherman and sun models (`.glb`, plus Blender sources). The fisherman's FBX source and the three preload SVGs (`boat`, `hourglass`, `sun`) live in the git-ignored `assets/.ignore/`, so they exist only on the owner's machine.
- **Preloader (Phase 2):** built in `index.html` from the Figma file "Portfolio Loading Animation" (file key `ZMxs9pGihpON62hy5QlNf4`, frame `2:2` "Reloj de arena · animación", 855 × 960, 8 s loop). `preloader.js` draws it into a canvas from a Web Worker (`OffscreenCanvas`), so it keeps animating while the game's startup blocks the page's main thread; without `OffscreenCanvas` the same file runs on the page. Its coordinates and timings are the frame's. The Figma SVG art stays inlined in `index.html` inside a `<template>`; the page rasterizes it at screen resolution and sends it to the worker. Progress comes in stages through `window.preloader`: `setDownloadProgress(p)` from `initializer.mjs` (70 % of the hourglass), `setAssetProgress(p)` from `src/loading.rs` (25 %), and `finish()` from `src/loading.rs` once the game has drawn its first frames, which drains the rest and fades out. Register any asset the first view needs with `LoadingAssets::track`, or the preloader may finish before it's loaded. The sky color `#2413B1` is the preloader's background too; keep them in sync. Don't move the animation back to SVG/CSS on the page: those animations run on the main thread and freeze while the game starts. The ~35 s freeze on a first visit (shader compiling) blocks the browser's GPU process, so even the worker stalls there; that one has to be fixed on the game side. What was pulled from Figma (SVG exports, the raw motion data, a reference render) is in `assets/.ignore/figma/`. The owner's Figma seat (Starter, View) allows only a few MCP calls a month, so use those files instead of asking Figma again.
- Runtime assets reach the web build through `copy-file` links in `index.html`. When adding a runtime asset, add a link for it there too; don't copy the whole `assets/` folder (it would publish the Blender sources).
- **Engine: Bevy 0.20** (decided by the owner). Web build: `trunk`, Rust-only with a small `index.html` shell, WebGL2 first with WebGPU opt-in, desktop first. See "Resolved" in [`docs/QUESTIONS.md`](docs/QUESTIONS.md).
- Bevy has `default-features = false`. When a feature is needed, add only that Bevy feature in `Cargo.toml`, with a short comment; don't switch defaults back on.
- A clean Bevy build takes around 30 minutes. Avoid `cargo clean`, and avoid changes that invalidate the dependency cache (features, profiles) unless needed.

## Design decisions (from the owner)

Full list in the "Resolved" section of [`docs/QUESTIONS.md`](docs/QUESTIONS.md). The essentials:

- Low-poly style, fixed third-person camera, fisherman fishing from the shore. Fisherman animations: idle and catch.
- Sections and objects: Who am I? (ID card), Curriculum Vitae (manuscript), Projects (trophy), Contact (message in a bottle).
- Controls: `A` / `D` select, `Enter` fishes. A welcome screen blurs the scene until the user gives input.
- After a catch, the object sits center-left and the section text appears beside it.
- Preload animation: an hourglass whose falling sand is the real progress bar.
- Content in English, Spanish and Catalan. A plain HTML fallback page is required.
- Colors: the owner provides the palette (`src/palette.rs`: sand, water, sky, arrow, water glow, text). Don't invent colors; ask for new ones.
- Hosting: GitHub Pages. No CI.

## Ground rules

1. **Do not assume details.** If a requirement, design detail, or technical choice is not stated by the owner or clear from the repo, do not invent it. Add the question to [`docs/QUESTIONS.md`](docs/QUESTIONS.md) and either ask or move on with work that doesn't depend on the answer.
2. **Keep `docs/TASKS.md` ticked off as you go.** Check off each task as soon as it's done, with a short note if it was done differently than planned.
3. **Keep `docs/QUESTIONS.md` current.** When a question is answered, move it to the "Resolved" section with the answer and the date, and update `README.md` / `AGENTS.md` if the answer changes something documented there.
4. **Don't touch source assets without being asked.** Files in `assets/` (`.blend`, `.fbx`, `.png`, `.glb`, `.svg`) are authored by hand in Blender and Figma. Don't modify, re-export, rename, or delete them unless the owner asks. `assets/` is committed; `assets/.ignore/` is git-ignored.
5. **Ask before adding dependencies.** Any new crate, wasm toolchain, bundler, or JS tooling needs the owner's approval.
6. **Commits.** Only commit when asked. The default branch is `main`. There is no CI.
7. **Attribution.** The fisherman model requires CC Attribution credit; keep the credit in place once the details are known.

## Conventions

- Rust edition 2024 (see `Cargo.toml`).
- Format with `cargo fmt` and keep `cargo clippy` warnings clean before handing work back.
- Load runtime 3D models from the `.glb` files in `assets/`. The `.blend` and `.fbx` files are sources, not runtime assets.
- One Bevy plugin per module (`ScenePlugin`, `FishermanPlugin`, ...), registered in `main.rs`. Tunable values such as positions and scales are `const`s at the top of their module.
- Look glTF animations up by name (`Gltf::named_animations`), not by index; the owner may add animations to the models.
- Code that must not run on the web goes behind `#[cfg(not(target_arch = "wasm32"))]`.
- Tonemapping is off and the light levels in `src/scene.rs` are balanced so lit surfaces show the palette colors as given. If you change lights, re-check the rendered colors against `src/palette.rs`.

## Checking visuals

To see the scene without watching the window, save a screenshot (native only):

```sh
PORTFOLIO_SCREENSHOT=shot.png cargo run   # waits 4 s, saves the frame, exits
```

On PowerShell: `$env:PORTFOLIO_SCREENSHOT="shot.png"; cargo run`. Don't commit screenshots.

## Commands

```sh
cargo build
cargo run
cargo fmt
cargo clippy
```

Web:

```sh
trunk serve                                          # dev server with auto-reload, http://127.0.0.1:8080
trunk build --release --cargo-profile wasm-release   # size-optimized build into dist/
```

## Layout

| Path | Purpose |
| --- | --- |
| `src/main.rs` | App setup: window, asset settings, plugins |
| `src/scene.rs` | Camera, lights, sky, sun |
| `src/beach.rs` | Procedural low-poly sand terrain (diagonal shore, the point he stands on) and the water plane |
| `src/palette.rs` | The owner's scene colors |
| `src/fisherman.rs` | Fisherman model, animation graph, idle loop |
| `src/loading.rs` | Reports asset loading and "ready" to the preloader (`wasm-bindgen`, web only) |
| `src/screenshot.rs` | Native-only screenshot helper (see "Checking visuals") |
| `index.html` | Web page shell; trunk builds from it. Holds the preloader's art (`<template>`) and starts `preloader.js` |
| `preloader.js` | Hourglass preloader renderer; runs in a Web Worker |
| `initializer.mjs` | trunk initializer: reports the wasm download progress to the preloader |
| `Trunk.toml` | trunk config |
| `rust-toolchain.toml` | Pinned toolchain (stable + wasm target) |
| `assets/*.glb` | Runtime 3D models (exported from Blender) |
| `assets/blender/` | Blender source files (`.blend`; `.blend1` files are Blender auto-backups) |
| `assets/.ignore/` | Git-ignored local files: fisherman source (`.fbx` + `.png`), the preload SVGs, and `figma/` (what was pulled from the Figma file). Don't reference these from code or build config. |
| `docs/QUESTIONS.md` | Open and resolved questions |
| `docs/TASKS.md` | Phased task list; check items off as they are done |
