//! Packs one built folder into a `.gzl` for the target `gizlet.toml` declares.
//!
//! Usage: pack.py APP_DIR TARGET    (or: pack.py APP_DIR TARGET --preview)
//!
//! `--preview` only checks the metadata and prints what the package would hold,
//! without writing a file, so a build can validate the listing early.

import hashlib
import json
import shutil
import sys
import tomllib
import zipfile
from pathlib import Path

if sys.version_info < (3, 11):
    sys.exit("pack.py needs Python 3.11 or newer for tomllib.")

app = Path(sys.argv[1]).resolve()
target = sys.argv[2]
preview = "--preview" in sys.argv[3:]
spec = tomllib.loads(Path("gizlet.toml").read_text(encoding="utf-8"))

package = next((entry for entry in spec["packages"] if entry["target"] == target), None)
if package is None:
    sys.exit(f"gizlet.toml declares no package for {target}")

manifest = {"schema": 1}
for key in ("id", "name", "names", "version", "description", "descriptions", "runtime", "color"):
    if key in spec:
        manifest[key] = spec[key]
for key in ("target", "tier", "entry"):
    manifest[key] = package[key]
manifest["icon"] = "icon.png"

if preview:
    print(json.dumps(manifest, ensure_ascii=False, indent=2))
    sys.exit(0)

icon = Path(spec["icon"])
if not icon.is_file():
    sys.exit(f"the icon {icon} is missing")
shutil.copyfile(icon, app / manifest["icon"])

(app / "manifest.json").write_text(
    json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n"
)

output = app.parent / "{id}-{version}-{target}-{tier}.gzl".format(**manifest)
checksum_path = app / "CHECKSUMS"
paths = sorted(path for path in app.rglob("*") if path.is_file() and path != checksum_path)
lines = []
for path in paths:
    with path.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    lines.append(f"{digest}  {path.relative_to(app).as_posix()}\n")
checksum_path.write_text("".join(lines), encoding="utf-8", newline="\n")

with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED, allowZip64=False) as archive:
    for path in [*paths, checksum_path]:
        archive.write(path, path.relative_to(app).as_posix())
print(output)
