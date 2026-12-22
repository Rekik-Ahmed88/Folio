#!/bin/sh
# Packages the app: ./package.sh linux|android|windows [--release] [options of nsh package]
#
# Without --release the compiler uses every core and skips the whole-program
# optimization of nsh's own settings, so a rebuild takes seconds, not minutes.
# Use --release for what you publish: smaller, and optimized as nsh intends.
set -eu
cd "$(dirname "$0")"
# A copy of the nsh CLI in .tools, which git ignores, goes first.
[ -x .tools/nsh/bin/nsh ] && PATH="$PWD/.tools/nsh/bin:$PATH"

system=${1:-}
[ $# -gt 0 ] && shift
if [ "${1:-}" = --release ]; then
    shift
else
    export CARGO_PROFILE_RUNNER_LTO=off CARGO_PROFILE_RUNNER_CODEGEN_UNITS=16
fi
case "$system" in
    linux) exec nsh package --target linux --format appimage "$@" ;;
    android) exec nsh package --target android --abi arm64-v8a "$@" ;;
    windows) exec nsh package --target windows "$@" ;;
    *) echo "usage: $0 linux|android|windows [--release] [options of nsh package]" >&2; exit 2 ;;
esac
