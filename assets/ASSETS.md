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

| File | Where it is used | Licence |
| --- | --- | --- |
| `GizletSans-Regular.ttf` from `GIZLET_FONT_DIR` | On Gizlet OS, where the Runtime provides it; Latin and Chinese in one face | The Runtime's (Atkinson Hyperlegible Next and Noto Sans CJK SC, OFL; Phosphor Icons, MIT) |
| `assets/fonts/NotoSansSC-Medium-subset.ttf` | Everywhere else: desktop, the Launchers, the browser | Noto Sans SC, OFL 1.1, notice in `assets/fonts/NotoSansSC-OFL.txt` |

The bundled face is a Modified Version of Noto Sans SC: `scripts/subset-font.py`
pins the variable font to one weight and keeps only the characters `src/text.rs`
draws, which makes it 64 KB instead of 18 MB. Re-run that script after changing a
message, or the new characters have no glyphs. The Runtime font is tried first,
so Gizlet OS keeps its own face; raylib's built-in face is the last resort and
has no Chinese, which is why the words fall back to English without a face.
