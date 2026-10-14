# AGENTS.md

Guidance for AI coding agents working in this repository.

## Project summary

An interactive 3D web portfolio written in Rust. The scene is a beach with a lone fisherman and a sun in the background. The fisherman fishes up objects, each one standing for a section of the owner's portfolio. A preload animation designed in Figma is shown while the game loads.

See [`README.md`](README.md) for the full overview.

## Current state

- Phase 0 (setup) is done. `src/main.rs` opens an empty Bevy window with a 3D camera; on the web it renders into `<canvas id="game">` in `index.html`.
- Assets so far: fisherman and sun models (`.glb`, plus Blender sources). The fisherman's FBX source and the three preload SVGs (`boat`, `hourglass`, `sun`) live in the git-ignored `assets/.ignore/`, so they exist only on the owner's machine. Assets are not yet copied into the web build (see Phase 1 in `docs/TASKS.md`).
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
- Colors: the owner provides the palette when needed. Don't invent colors.
- Hosting: GitHub Pages. No CI.

## Ground rules

1. **Do not assume details.** If a requirement, design detail, or technical choice is not stated by the owner or clear from the repo, do not invent it. Add the question to [`docs/QUESTIONS.md`](docs/QUESTIONS.md) and either ask or move on with work that doesn't depend on the answer.
2. **Keep `docs/QUESTIONS.md` current.** When a question is answered, move it to the "Resolved" section with the answer and the date, and update `README.md` / `AGENTS.md` if the answer changes something documented there.
3. **Don't touch source assets without being asked.** Files in `assets/` (`.blend`, `.fbx`, `.png`, `.glb`, `.svg`) are authored by hand in Blender and Figma. Don't modify, re-export, rename, or delete them unless the owner asks. `assets/` is committed; `assets/.ignore/` is git-ignored.
4. **Ask before adding dependencies.** Any new crate, wasm toolchain, bundler, or JS tooling needs the owner's approval.
5. **Commits.** Only commit when asked. The default branch is `main`. There is no CI.
6. **Attribution.** The fisherman model requires CC Attribution credit; keep the credit in place once the details are known.

## Conventions

- Rust edition 2024 (see `Cargo.toml`).
- Format with `cargo fmt` and keep `cargo clippy` warnings clean before handing work back.
- Load runtime 3D models from the `.glb` files in `assets/`. The `.blend` and `.fbx` files are sources, not runtime assets.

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
| `src/` | Rust source |
| `index.html` | Web page shell; trunk builds from it. Will host the preload animation |
| `Trunk.toml` | trunk config |
| `rust-toolchain.toml` | Pinned toolchain (stable + wasm target) |
| `assets/*.glb` | Runtime 3D models (exported from Blender) |
| `assets/blender/` | Blender source files (`.blend`; `.blend1` files are Blender auto-backups) |
| `assets/.ignore/` | Git-ignored local files: fisherman source (`.fbx` + `.png`) and the preload SVGs from Figma. Don't reference these from code or build config. |
| `docs/QUESTIONS.md` | Open and resolved questions |
| `docs/TASKS.md` | Phased task list; check items off as they are done |
