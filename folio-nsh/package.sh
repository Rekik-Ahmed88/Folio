#!/bin/sh
# Packages the app: ./package.sh linux|android [--release]
#
# Without --release the compiler uses every core and skips the whole-program
# optimization of nsh's own settings, so a rebuild takes seconds, not minutes.
# Use --release for what you publish: smaller, and optimized as nsh intends.
set -eu
cd "$(dirname "$0")"
[ -x .tools/nsh/bin/nsh ] && PATH="$PWD/.tools/nsh/bin:$PATH"

case "${1:-}" in
    linux) set -- "${2:-}" --target linux --format appimage ;;
    android) set -- "${2:-}" --target android --abi arm64-v8a ;;
    *) echo "usage: $0 linux|android [--release]" >&2; exit 2 ;;
esac
case "$1" in
    --release) ;;
    "") export CARGO_PROFILE_RUNNER_LTO=off CARGO_PROFILE_RUNNER_CODEGEN_UNITS=16 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
esac
shift
exec nsh package "$@"
