# Portfolio

An interactive 3D web portfolio written in Rust.

Instead of a traditional page, the portfolio is presented as a small 3D scene: a beach with a lone fisherman and a sun in the background. The fisherman fishes up objects, and each object corresponds to a section of the portfolio.

> **Status:** early development. The beach, sea, sky, sun and the fisherman render from a fixed camera, natively and in the browser. A welcome screen leads into the fishing view: `A` / `D` choose one of the four glowing spots, `Enter` fishes up a placeholder object with its section panel, `Esc` / `Enter` goes back. Section texts are placeholders in English, Spanish and Catalan, and `fallback.html` is the plain HTML version.

## Scene concept

- **Setting:** a beach, low-poly style, with a fixed third-person camera behind the fisherman.
- **Fisherman:** the single character, fishing from the shore, with two animations: idle and catch.
- **Sun:** sits in the background.
- **Preload animation:** designed in Figma, an hourglass with falling sand that doubles as the progress bar while the game loads.
- **Languages:** English, Spanish and Catalan.
- **Fallback:** a plain HTML version of the portfolio will exist for accessibility, SEO and devices that can't run the 3D scene.

### Sections and objects

| Section | Object |
| --- | --- |
| Who am I? | ID card |
| Curriculum Vitae | Manuscript |
| Projects | Trophy |
| Contact | Message in a bottle |

The objects are not modeled yet; they will be `.glb` files made in Blender.

### How it plays

1. A welcome screen blurs the scene and waits for input.
2. The fisherman stands with the rod cast into the water. Each object appears as a circular glow on the water.
3. `A` / `D` move the selection left / right; a downward arrow marks the selected glow.
4. `Enter` fishes it up. The catch animation plays and the object jumps to the center-left of the screen, with the section's text beside it like a menu.

## Tech stack

| Area | Choice |
| --- | --- |
| Language | Rust (edition 2024) |
| Target | Web browser |
| Engine | [Bevy](https://bevyengine.org/) |
| Browser backend | WebGL2 first, WebGPU opt-in |
| Web build | [`trunk`](https://trunkrs.dev/), Rust-only, with a small `index.html` shell |
| Platforms | Desktop first; mobile not blocked but not a goal yet |
| 3D models | Blender, exported as glTF binary (`.glb`) |
| Preload animation | Figma SVGs, drawn into a canvas from a Web Worker (`preloader.js`) |
| Hosting | GitHub Pages (to be validated) |

## Project structure

```
.
├── Cargo.toml               # Bevy with trimmed features, build profiles
├── rust-toolchain.toml      # stable + wasm32-unknown-unknown
├── Trunk.toml               # web build config
├── index.html               # web page shell: <canvas id="game"> for Bevy, plus the hourglass preloader
├── fallback.html            # plain HTML version of the portfolio (copied into the web build)
├── preloader.js             # draws the preloader in a Web Worker, so it keeps moving while the game starts
├── initializer.mjs          # trunk initializer: reports the wasm download to the preloader
├── src/
│   ├── main.rs              # app setup
│   ├── scene.rs             # camera, lights, sky, sun
│   ├── beach.rs             # low-poly sand terrain and water
│   ├── palette.rs           # scene colors
│   ├── fisherman.rs         # fisherman model and animations
│   ├── content.rs           # section text in English, Spanish and Catalan
│   ├── sections.rs          # the four sections and their placeholder objects
│   ├── game.rs              # fishing view, selection, catch, section panel
│   ├── welcome.rs           # welcome overlay, language switcher, direct links
│   ├── loading.rs           # reports loading progress to the preloader
│   └── screenshot.rs        # native-only screenshot helper for development
├── assets/
│   ├── fisherman.glb        # fisherman model (exported)
│   ├── sun.glb              # sun model (exported)
│   ├── blender/             # Blender source files (.blend)
│   └── .ignore/             # git-ignored, local only:
│       ├── fisherman/       #   fisherman source files (.fbx model + .png texture)
│       ├── boat.svg         #   preload animation pieces, exported from Figma
│       ├── hourglass.svg
│       ├── sun.svg
│       └── figma/           #   pulled from the Figma file: SVG exports, motion data, reference render
└── docs/
    ├── QUESTIONS.md         # open questions and pending decisions
    └── TASKS.md             # phased task list
```

## Writing the content

Each section has one Markdown file per language:

```
assets/content/
├── en/
│   ├── about.md      # Who am I?
│   ├── cv.md         # Curriculum Vitae
│   ├── projects.md   # Projects
│   └── contact.md    # Contact
├── es/               # same four files, in Spanish
└── ca/               # same four files, in Catalan
```

- Plain text files in UTF-8 (accents, `ñ`, `ç`, `l·l` are fine).
- The first line is the section title as shown in that language, e.g. `# Who am I?`, `# ¿Quién soy?`, `# Qui soc?`.
- Supported: paragraphs (separated by a blank line), `##` and `###` subheadings, `**bold**`, `*italic*`, bullet lists (`- item`) and links (`[text](https://...)`, `[email](mailto:...)`).
- Not supported for now: images, tables, raw HTML, code blocks.
- Suggested structure: in `projects.md`, one `## Project name` per project; in `cv.md`, `##` per part (experience, education, ...) and `###` per entry; in `contact.md`, a list of links.

The same files feed the in-game text panels and the plain HTML fallback page.

## Getting started

Requirements:

- [rustup](https://rustup.rs/). `rust-toolchain.toml` selects stable and installs the `wasm32-unknown-unknown` target automatically. Bevy 0.20 needs Rust 1.97.1 or newer.
- [trunk](https://trunkrs.dev/) for web builds: `cargo install trunk --locked`.

The first build compiles all of Bevy and can take a long time (around 30 minutes). Later builds are incremental.

```sh
# Native window (fastest for development)
cargo run

# Browser, with auto-reload at http://127.0.0.1:8080
trunk serve

# Release build for the web, optimized for size, output in dist/
trunk build --release --cargo-profile wasm-release
```

## Roadmap and open questions

The step-by-step plan is in [`docs/TASKS.md`](docs/TASKS.md). Pending decisions and unknowns are listed in [`docs/QUESTIONS.md`](docs/QUESTIONS.md).

## Credits

The fisherman is an adaptation of an open source model licensed under CC Attribution. Author and license details are pending (see [`docs/QUESTIONS.md`](docs/QUESTIONS.md), #29).

## License

Not decided yet. See [`docs/QUESTIONS.md`](docs/QUESTIONS.md), #24.
