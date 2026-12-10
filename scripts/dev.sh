#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
mode=${1:-}
if [[ $# -gt 0 ]]; then
    shift
fi

case "$mode" in
    run) exec cargo run --locked "$@" ;;
    build) exec cargo build --locked "$@" ;;
    test) exec cargo test --locked "$@" ;;
    web) exec bash scripts/web.sh ;;
    test-web)
        target=wasm32-unknown-emscripten
        sdk=$(dirname "$(cargo metadata --locked --format-version=1 --filter-platform "$target" | python3 -c \
            'import json, sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "gizlet-device-input"))')")/web/src
        for playtest in web/playtest.mjs web/playtest-hosted.mjs; do
            GIZLET_INPUT_SDK="$sdk" node "$playtest"
        done
        ;;
    package) exec bash scripts/package.sh "$@" ;;
    *)
        printf '%s\n' 'Usage: scripts/dev.sh {run|build|test|web|test-web|package} [arguments]' >&2
        exit 2
        ;;
esac
