# Assets

Everything the app draws or plays, where it came from and under what licence.

## Art

All of it is drawn from primitives in `src/art.rs` and `src/main.rs` at the size
the screen gives. No image files, no third-party sprite packs, nothing to
attribute. `store/icon.png`, `store/cover.png` and `store/shot-*.png` are frames
of the running game, captured with `--shot` (see the README), so they carry the
same provenance.

## Sound

`assets/audio/*.wav` are synthesised by `scripts/gen-audio.py` in this
repository: square and noise tones with a short envelope, written as 22 kHz mono
PCM. They are original work under the project's MIT licence, with no samples.

| File | Sound | Used when |
| --- | --- | --- |
| `charge.wav` | a short rising blip | a monster is knocked out |
| `hurt.wav` | a falling thud | an egg is lost |
| `roar.wav` | a low sweep | B clears the monsters around her |
| `start.wav` | a rising two-note call | a run begins |
| `wave.wav` | a soft click-chime | the wave number goes up |

## Fonts

None are bundled. On Gizlet OS the app loads `GizletSans-Regular.ttf` from
`GIZLET_FONT_DIR`, which the Runtime provides, and that face covers Latin and
Chinese. Desktop builds fall back to raylib's built-in face, which has no
Chinese, so the interface shows English there (see `src/text.rs`). Bundling a
CJK face would mean shipping several megabytes and repeating its licence in
`licenses/`; the Runtime font is the documented path, so this project does not
duplicate it.
