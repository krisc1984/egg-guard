# Egg Guard

A small dino charges the monsters that come for her nest, for children of about
five to eight. Setup, controls and key files are in [README.md](README.md).

## Commands

Run these from the repository root. `./scripts/dev.sh test` must pass before each
commit. Also run `./scripts/dev.sh package` after changing the build, packaging,
assets, or `gizlet.toml`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the game in a resizable window, keyboard and controller |
| `./scripts/dev.sh build` | Builds the local executable with the committed lockfile |
| `./scripts/dev.sh test` | Runs the rules' unit tests without a display |
| `./scripts/dev.sh web` | Builds the browser page into `dist/web` |
| `./scripts/dev.sh test-web` | Plays a round in a browser, on the page's own and in a sandboxed player frame |
| `./scripts/dev.sh package` | Writes the `.gzl` packages declared in `gizlet.toml` to `dist/` |

## Gizlet rules

- `gizlet.toml` describes the app for the Store and devices, as the [format specification](https://github.com/gizlet/gizlet/blob/main/docs/gizlet-toml.md) defines. Keep `id`, the package targets, and the save layout compatible with released versions.
- This is a **GitHub-published gizlet**: `.github/workflows/store-ci.yml` calls `gizlet/.github`'s `store-channels.yml`, so every push to `main` publishes a development release and the tag `v<version>` publishes the stable one. Do not add `hosted` to `gizlet.toml` or a `hosted-build.yml`; a gizlet takes one route, and the Store has registered this `id` on the GitHub one. Device packages are built only by that CI: zig and Gizlet OS runtime 1's `libraylib.so` are not available on a developer machine.
- Design for the R36S's D-pad, A, and B on every screen, with keyboard equivalents on desktop. Lay out from the screen's actual size, never a fixed resolution: the same package runs on the R36S (640×480), the R36MAX2 (1024×768) and desktop windows of any size, so check at least 640×480, 1024×768 and a resized desktop window. Confirm and back follow the Launcher's A/B setting in `GIZLET_SWAP_AB`.
- Read the keyboard and controllers through gizlet/device-input, which applies the player's mapping everywhere. Do not add a key table of the app's own, and do not read keys in a browser build. The browser page in `web/` takes them from gizlet-input, and the game learns whether it is in front from `gizletInput.active()`.
- Keep saves and app state under `GIZLET_SAVE_DIR`, and in a browser through `web/saves.js`, which mirrors `/save` in gizlet-input's storage. Choose localized text from `GIZLET_LANG`, from `navigator.language` in a browser, and fall back to English when no face can draw Chinese.
- Ship only code and assets the project may redistribute. Record each third-party asset in `ASSETS.md` and keep the license notices of copied code.
- Keep the rules in `src/logic.rs` free of drawing and platform code, so `./scripts/dev.sh test` covers gameplay without a display.
- Keep `README.md` and this file current when commands, controls, structure, or rules change.

Started with [gizlet/skill](https://github.com/gizlet/skill) at cc8d1f6ba316bc6563e582870f44966fee30549c. Use its migration guide to adopt newer conventions.
