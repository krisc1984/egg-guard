#!/usr/bin/env bash
# scripts/package.sh [TARGET...]: builds the app for each target and writes its
# .gzl to dist/. With no target it builds the Gizlet OS package.
#
#   aarch64-unknown-linux-gnu    Gizlet OS handhelds: needs the Rust target, zig
#                                (a C compiler and linker for ARM64 Gizlet OS) and
#                                GIZLET_RAYLIB_LIB, the folder holding runtime 1's
#                                libraylib.so
#   x86_64-pc-windows-msvc       Windows x64: needs Windows with Visual Studio's
#                                C++ tools and CMake
#   aarch64-apple-darwin         macOS on Apple silicon, built on macOS
#   x86_64-apple-darwin          macOS on Intel, built on macOS
#   wasm32-unknown-emscripten    the browser package: needs the Emscripten SDK
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
PYTHON=${PYTHON:-python3}
"$PYTHON" -c 'import tomllib' 2>/dev/null || {
    echo "package.sh needs Python 3.11 or newer; set PYTHON to one" >&2
    exit 1
}
version=$("$PYTHON" -c 'import tomllib; print(tomllib.load(open("gizlet.toml", "rb"))["version"])')

if [ "$#" -eq 0 ]; then
    set -- aarch64-unknown-linux-gnu
fi

host=$(uname -s)
assemble() { # assemble TARGET BIN_DIR ENTRY
    target=$1
    bindir=$2
    entry=$3
    out=$root/dist/egg-guard-$target
    rm -rf "$out"
    mkdir -p "$out/bin" "$out/licenses" "$out/assets"
    cp "$bindir" "$out/$entry"
    if [ -d assets/fonts ]; then cp -R assets/fonts "$out/assets/"; fi
    if [ -d assets/audio ]; then cp -R assets/audio "$out/assets/"; fi
    cp LICENSE "$out/licenses/egg-guard-MIT.txt"
    if [ -d licenses ]; then cp -R licenses/. "$out/licenses/"; fi
    # Bundled third-party notices, when a face or a sound ships one.
    for notice in assets/fonts/*.txt assets/audio/*.txt; do
        if [ -f "$notice" ]; then cp "$notice" "$out/licenses/$(basename "$notice")"; fi
    done
    GIZLET_APP_VERSION=$version "$PYTHON" scripts/pack.py "$out" "$target"
}

for target in "$@"; do
    case "$target" in
        aarch64-unknown-linux-gnu)
            : "${GIZLET_RAYLIB_LIB:?set GIZLET_RAYLIB_LIB to the folder holding the Gizlet runtime libraylib.so}"
            [ -f "$GIZLET_RAYLIB_LIB/libraylib.so" ] || {
                echo "no libraylib.so in $GIZLET_RAYLIB_LIB" >&2
                exit 1
            }
            command -v zig >/dev/null || {
                echo "the Gizlet OS build needs zig on PATH" >&2
                exit 1
            }
            zig_lib=$(zig env | sed -n -e 's/.*\.lib_dir = "\(.*\)".*/\1/p' -e 's/.*"lib_dir": *"\([^"]*\)".*/\1/p')
            inc=$zig_lib/libc/include
            [ -d "$inc/generic-glibc" ] || {
                echo "zig's glibc headers are missing under $inc" >&2
                exit 1
            }
            CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=$root/scripts/zig-cc \
            CC_aarch64_unknown_linux_gnu=$root/scripts/zig-cc \
            BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu="-isystem $inc/aarch64-linux-gnu -isystem $inc/generic-glibc -isystem $inc/any-linux-any" \
            GIZLET_APP_VERSION=$version \
                cargo build --release --locked --target "$target" --features gizlet-os
            assemble "$target" "target/$target/release/eggguard" "bin/eggguard"
            ;;
        x86_64-pc-windows-msvc)
            case "$host" in
                MINGW*|MSYS*|CYGWIN*) ;;
                *)
                    echo "the Windows package must be built on Windows; copy its .gzl into dist/ from a Windows host" >&2
                    exit 1
                    ;;
            esac
            GIZLET_APP_VERSION=$version cargo build --release --locked --target "$target"
            assemble "$target" "target/$target/release/eggguard.exe" "bin/eggguard.exe"
            ;;
        aarch64-apple-darwin|x86_64-apple-darwin)
            case "$host" in
                Darwin) ;;
                *)
                    echo "the macOS packages must be built on macOS" >&2
                    exit 1
                    ;;
            esac
            GIZLET_APP_VERSION=$version cargo build --release --locked --target "$target"
            assemble "$target" "target/$target/release/eggguard" "bin/eggguard"
            ;;
        wasm32-unknown-emscripten)
            command -v emcc >/dev/null || {
                echo "the web package needs the Emscripten SDK on PATH (emcc)" >&2
                exit 1
            }
            bash scripts/web.sh
            out=$root/dist/egg-guard-web
            GIZLET_APP_VERSION=$version "$PYTHON" scripts/pack.py "$out" "$target"
            ;;
        *)
            echo "unknown target $target; this project ships aarch64-unknown-linux-gnu, x86_64-pc-windows-msvc and wasm32-unknown-emscripten" >&2
            exit 1
            ;;
    esac
done
