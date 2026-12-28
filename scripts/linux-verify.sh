#!/usr/bin/env bash
# Run from any directory. Build artifacts and smoke-test profiles stay under the workspace.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
root="$PWD"
base="$root/.local/linux"
mkdir -p "$base"/{home,tmp,target,cache,data,config}
export TMPDIR="$base/tmp" CARGO_TARGET_DIR="$base/target"
export XDG_CACHE_HOME="$base/cache" XDG_DATA_HOME="$base/data" XDG_CONFIG_HOME="$base/config"
if [[ -x "$base/cargo/bin/cargo" && -d "$base/rustup/toolchains" ]]; then
    export CARGO_HOME="$base/cargo" RUSTUP_HOME="$base/rustup" HOME="$base/home"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
export CARGO_BUILD_JOBS=3
local_lib="$base/runtime/usr/lib/$(gcc -dumpmachine)"
if [[ -d "$local_lib" ]]; then
    export LD_LIBRARY_PATH="$local_lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    export PATH="$base/runtime/usr/bin:$PATH"
    export LIBRARY_PATH="$local_lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
    export PKG_CONFIG_PATH="$local_lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi
bin="$base/target/release/sentrix-app"

build() {
    nice -n 10 cargo build --release --locked -j 3 -p sentrix-app
    file "$bin"
}

smoke() {
    local display="$1" profile status
    [[ -x "$bin" ]] || { echo "Build the Linux executable first." >&2; return 1; }
    if [[ "$display" == x11 ]]; then
        [[ -n "${DISPLAY:-}" ]] || { echo "DISPLAY is unset" >&2; return 1; }
    else
        [[ -n "${WAYLAND_DISPLAY:-}" ]] || { echo "WAYLAND_DISPLAY is unset" >&2; return 1; }
        # Slint 1.19.1 forces X11 on WSL even if WAYLAND_DISPLAY exists.
        if [[ -e /run/WSL || -e /proc/sys/fs/binfmt_misc/WSLInterop ]]; then
            echo "Native Wayland unverified: Slint forces X11 on WSL. Re-run on a native Wayland session." >&2
            return 77
        fi
    fi
    profile="$(mktemp -d "$base/data/${display}.XXXXXXXX")"
    echo "Smoke $display -> $profile"
    (
        export HOME="$base/home" SENTRIX_DATA_DIR="$profile" SLINT_BACKEND=winit-software
        if [[ "$display" == x11 ]]; then
            unset WAYLAND_DISPLAY WAYLAND_SOCKET
        else
            unset DISPLAY
        fi
        timeout --kill-after=3s 30s "$bin" --smoke
    ) >"$profile/app.log" 2>&1 || { status=$?; cat "$profile/app.log" >&2; return "$status"; }
    # A zero exit alone is insufficient (e.g. a binary which ignores --smoke).
    [[ -n "$(find "$profile" -type f ! -name app.log -size +0c -print -quit)" ]] ||
        { echo "The isolated app profile is empty." >&2; return 1; }
    echo "$display software-renderer smoke passed"
}

case "${1:-build}" in
    build) build ;;
    test) nice -n 10 cargo test --locked -j 3 --workspace --release ;;
    x11|wayland) smoke "$1" ;;
    all) build; smoke x11; smoke wayland ;;
    *) echo "Usage: bash scripts/linux-verify.sh [build|test|x11|wayland|all]" >&2; exit 2 ;;
esac
