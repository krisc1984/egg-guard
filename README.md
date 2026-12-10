# Egg Guard · 护蛋小恐龙

A small dino circles the nest in the middle of the arena and charges the little
monsters that come for the eggs. Walk with the D-pad, charge with A, and keep the
roar for the moment they crowd in.

Made for children of about five to eight, in runs of one or two minutes. Started
with [gizlet/skill](https://github.com/gizlet/skill).

## The goal this repository was built to

Agreed before any code was written, and kept here so later sessions do not
reopen it:

- **What.** A 2D top-down game: one dino, one nest, monsters walking in from the
  rim. The signature mechanic is walking the ring around the nest to intercept
  them: the more hits in a row, the faster the roar meter fills, and B roars a
  whole circle of monsters away.
- **For whom, and when.** Children of about five to eight, one or two minutes at
  a time. Each wave is a little faster; a lost egg leaves room to recover; a run
  ends after three lost eggs, and the best score stays.
- **First scope.** One arena, one nest, three kinds of monster, waves, three eggs
  (hearts), score and combo, best score kept, pause, English and Simplified
  Chinese. **Not in this version:** more arenas, bosses, shops, story.
- **Target and stack.** The R36S at 640×480 first, then 1024×768 and any desktop
  window; the layout comes from the screen's real size every frame. Rust with
  raylib, D-pad with A and B, keyboard equivalents on desktop.
  `GIZLET_SWAP_AB` swaps A and B, `GIZLET_LANG` picks the language,
  `GIZLET_SAVE_DIR` holds the best score.
- **Done when.** A full run plays on the desktop with all three monsters and the
  egg rules correct; the rules pass automated tests (waves, eggs, score, combo,
  roar); `package` writes the `.gzl` packages; the Store art is complete and
  `check-project.py` reports no errors; and the Store page is played once.
  Physical buttons, legibility on the real screen, sound and saves still need a
  real handheld to check.
- **Publication.** With GitHub, the route chosen once and never re-chosen: the
  code lives in this repository, every push to `main` publishes a development
  release, and the tag `v<version>` publishes the stable one. The Store registers
  the gizlet's `id` on this route, so it cannot move to the local one later.

## Controls

| Gizlet control | Handheld | Keyboard |
| --- | --- | --- |
| D-pad | D-pad | Arrows or W A S D |
| A | A | Space, Enter or K |
| B | B | Backspace or J |
| Start | Start | P (pause) |

The buttons come from [gizlet/device-input](https://github.com/gizlet/device-input),
so the player's own key and controller mapping applies, including the Launchers'
`GIZLET_INPUT_CONFIG` and Gizlet OS's A/B setting.

Walking into a monster costs the dino her footing, not an egg. A or B end every
screen: A starts, resumes and retries; B goes back to the title.

## Toolchain

| Host | Needs |
| --- | --- |
| Any | Rust 1.93 with the target being built, Python 3.11 or newer |
| Gizlet OS package | `aarch64-unknown-linux-gnu` target, [zig](https://ziglang.org/download/), and `GIZLET_RAYLIB_LIB` pointing at the folder holding Gizlet runtime 1's `libraylib.so` (gizlet/os builds it with `bazel build --config=r36s //runtime:raylib`) |
| Windows package | Windows with Visual Studio's C++ tools and CMake; `bindgen` needs `LIBCLANG_PATH` when libclang is not on PATH |
| Browser package | Emscripten 7.0.1 (`$EMSDK`) and the `wasm32-unknown-emscripten` target; `npm ci --prefix web` for the playtests |

## Commands

Run from the repository root.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the game in a window with the keyboard and any controller |
| `./scripts/dev.sh build` | Builds the local executable |
| `./scripts/dev.sh test` | Runs the rules' tests, without a display |
| `./scripts/dev.sh package [TARGET...]` | Builds the named packages and writes their `.gzl` to `dist/`; with no target, the Gizlet OS one |
| `./scripts/dev.sh web` | Builds the browser page into `dist/web` (needs Emscripten) |
| `./scripts/dev.sh test-web` | Plays a round in a browser, on the page's own and inside a sandboxed player frame (needs `dist/web` and Playwright) |

`./scripts/dev.sh package` needs the environment above; with `GIZLET_RAYLIB_LIB`
unset it stops with a message naming what is missing.

The Store's screenshots and key art are frames of the running game:

```sh
target/release/eggguard --shot play 1024 768 store/shot-play.png
target/release/eggguard --shot roar 1024 768 store/shot-roar.png
target/release/eggguard --shot title 1024 768 store/shot-title.png
target/release/eggguard --shot over 1024 768 store/shot-over.png
target/release/eggguard --shot cover 1920 1080 store/cover.png
target/release/eggguard --shot icon 512 512 store/icon.png
```

## Platforms

- **Gizlet OS** (`aarch64-unknown-linux-gnu`, `lite`) — the handheld package.
- **Windows x64** (`x86_64-pc-windows-msvc`, `full`) — built on Windows and run by
  Gizlet for Windows.
- **macOS** (`aarch64-apple-darwin`, `x86_64-apple-darwin`, `full`) — built by
  the macOS job in the Store CI.
- **Browser** (`wasm32-unknown-emscripten`, `full`) — the package behind the
  Store's **Play online**, at gizlet.io/play/github.com/krisc1984/egg-guard. The
  page is `web/`: the handheld case, the keys from gizlet-input, and the saves
  the player keeps. A round runs there before every release, on the page's own
  and inside a sandboxed player frame (`web/playtest.mjs`,
  `web/playtest-hosted.mjs`).

## Publishing

`.github/workflows/store-ci.yml` is the Store CI: it builds every package on
GitHub's runners (Gizlet OS on an arm64 Ubuntu runner with zig and Gizlet OS's
own raylib from `bazel build --config=r36s //runtime:raylib`), runs the tests,
and hands the packages to `gizlet/.github`'s `store-channels.yml`.

| Run | Version | Publishes |
| --- | --- | --- |
| Pull request | `0.1.1-dev.<run>` | Nothing; tests and packages only |
| Push to `main` | `0.1.1-dev.<run>` | A development release on the dev channel |
| Tag `v0.1.1` on `main` | `0.1.1` | The stable release |

So a device package is never built on a developer's machine: it needs zig and
Gizlet OS runtime 1's `libraylib.so`, and the runtime image is not published for
download on its own.

## Key files

| Path | Holds |
| --- | --- |
| `src/logic.rs` | The rules: monsters, waves, eggs, score, combo, roar. No drawing, so the tests run without a display |
| `src/main.rs` | The window, the controls, the screens and the screenshot modes |
| `src/art.rs` | The arena, the nest, the dino and the monsters, drawn from shapes |
| `src/gfx.rs` | Colours, shapes and text over raylib |
| `src/audio.rs` | The five sounds, silent when the host has no audio device |
| `gizlet.toml` | What the Store and the devices read |
| `store/` | Icon, cover, screenshots and the about pages |
| `web/` | The browser page: the case, the keys, the saves, and the two playtests |

## Saves

The best score is written to `egg-guard-best.txt` in `GIZLET_SAVE_DIR`, or beside
the executable when that is unset. In a browser the page keeps it through
gizlet-input's storage — the gizlet.io player holds it for the sandboxed game,
and on the page's own it is `localStorage` under
`io.gizlet.egg-guard.best.v1`.

## License

MIT, see [LICENSE](LICENSE). The text face is the runtime's Gizlet Sans
(Atkinson Hyperlegible Next and Noto Sans CJK SC, both OFL, plus Phosphor Icons,
MIT), with `assets/fonts/NotoSansSC-Medium-subset.ttf` as the fallback wherever
the runtime is not there — a 64 KB subset of Noto Sans SC, built by
`scripts/subset-font.py`; `scripts/zig-cc` is adapted from gizlet/overeaten
(MIT). Every notice is in `licenses/` inside each package.
