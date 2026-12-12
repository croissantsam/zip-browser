#!/usr/bin/env bash
# Builds the native Zip shell against the Rust C ABI.
#
#   ./build.sh            builds target/debug/ZipShell
#   ./build.sh --release  builds target/release/ZipShell
#   ./build.sh --smoke    builds debug, then runs the headless ABI check
#
# Run the app with target/debug/ZipShell.
set -euo pipefail

shell_dir=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$shell_dir/../.." && pwd)

if [ "${1:-}" = "--release" ]; then
    cargo build --manifest-path "$root/Cargo.toml" -p zip-ffi --release
    out="$root/target/release"
    optimization=(-O)
else
    cargo build --manifest-path "$root/Cargo.toml" -p zip-ffi
    out="$root/target/debug"
    optimization=(-Onone)
fi

# SwiftUI builds slowly with whole-module optimization, so debug builds skip it.
swiftc "${optimization[@]}" -g \
    -I "$shell_dir/Sources/CZip" \
    -L "$out" -lzip_ffi \
    -framework AppKit -framework Metal -framework QuartzCore \
    -o "$out/ZipShell" \
    "$shell_dir"/Sources/*.swift

echo "built $out/ZipShell"

if [ "${1:-}" = "--smoke" ]; then
    "$out/ZipShell" --smoke
fi
