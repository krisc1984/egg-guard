"""Cut the Chinese face down to the characters the game draws.

Usage: subset-font.py SRC_FONT OUT_FONT

The game's words live in `src/text.rs`, so the subset follows them: change a
message there, run this again, and the face still covers every glyph.
"""

import re
import subprocess
import sys
from pathlib import Path

text = Path("src/text.rs").read_text(encoding="utf-8")
drawn = set(re.findall(r"'(.)' as i32", text))
for literal in re.findall(r'"([^"]*)"', text):
    drawn.update(literal)
drawn.update("0123456789 x·/+-.,:!?ABCDEFGIKLNOPRSTUVWYabcdefghijklmnopqrstuvwxyz×")
drawn.discard("\u3000")

out = Path(sys.argv[2])
out.parent.mkdir(parents=True, exist_ok=True)
scratch = out.with_suffix(".instanced.ttf")
# A variable font rasterizes at its default instance; pin the weight the game
# draws with so the file holds one set of outlines.
subprocess.run(
    [sys.executable, "-m", "fontTools.varLib.instancer", sys.argv[1], "wght=500", "-o", str(scratch)],
    check=True,
)
subprocess.run(
    [
        sys.executable,
        "-m",
        "fontTools.subset",
        str(scratch),
        f"--output-file={out}",
        "--text=" + "".join(sorted(drawn)),
        "--layout-features=*",
        "--no-hinting",
        "--desubroutinize",
        "--name-IDs=*",
        "--drop-tables+=DSIG",
    ],
    check=True,
)
scratch.unlink()
print(f"{out} covers {len(drawn)} characters, {out.stat().st_size} bytes")
