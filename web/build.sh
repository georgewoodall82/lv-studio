#!/usr/bin/env bash
# Build the browser version of LV Studio into web/dist.
#
#   WASI_SDK=/path/to/wasi-sdk-35.0-x86_64-linux web/build.sh
#   python3 -m http.server -d web/dist          # then open http://localhost:8000
#
# Needs: a rustc with the `wasm32-unknown-unknown` target, wasm-bindgen-cli (same version as the `wasm-bindgen` crate in
# Cargo.lock: `cargo install wasm-bindgen-cli --version <it>`), and the wasi-sdk
# (https://github.com/WebAssembly/wasi-sdk/releases), whose clang and wasi-libc build LVGL. See docs/WEB.md.
set -euo pipefail
: "${WASI_SDK:?set WASI_SDK to the unpacked wasi-sdk directory}"
SYS="$WASI_SDK/share/wasi-sysroot"
here="$(cd "$(dirname "$0")" && pwd)"
root="$here/.."
export CC_wasm32_unknown_unknown="$WASI_SDK/bin/clang"
export AR_wasm32_unknown_unknown="$WASI_SDK/bin/llvm-ar"
export CFLAGS_wasm32_unknown_unknown="-isystem $SYS/include/wasm32-wasip1 -isystem $SYS/include -D__wasi__ -O2 -mbulk-memory -mnontrapping-fptoint -msign-ext"
export BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_unknown="-isystem $SYS/include/wasm32-wasip1 -isystem $SYS/include -D__wasi__"
# wasi-libc supplies malloc, string functions, vsnprintf and libm to LVGL's C code
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=$SYS/lib/wasm32-wasip1/libc.a"
cd "$root"
cargo build --profile web --target wasm32-unknown-unknown -p lv-studio
target="${CARGO_TARGET_DIR:-$root/target}"
mkdir -p "$here/dist" && find "$here/dist" -mindepth 1 -delete
wasm-bindgen --target web --no-typescript --out-dir "$here/dist" "$target/wasm32-unknown-unknown/web/lv-studio.wasm"
# wasm-bindgen turns the few WASI imports of wasi-libc (stdio, sleep: never reached by the editor) into bare module
# imports a browser cannot resolve. Replace them with a stub that returns 0.
python3 - "$here/dist/lv-studio.js" <<'PY'
import re, sys
p = sys.argv[1]
s = open(p).read()
s = re.sub(r'^import \* as import\d+ from "wasi_snapshot_preview1"\n', '', s, flags=re.M)
stub = '"wasi_snapshot_preview1": new Proxy({}, { get: () => () => 0 }),'
first = True
def repl(m):
    global first
    if first:
        first = False
        return stub
    return ''
s = re.sub(r'"wasi_snapshot_preview1": import\d+,', repl, s)
assert 'from "wasi_snapshot_preview1"' not in s
open(p, 'w').write(s)
PY
cp "$here/index.html" "$here/dist/"
mkdir -p "$here/dist/examples" && cp "$root"/examples/*.lvstudio "$here/dist/examples/"
ls -la "$here/dist"
