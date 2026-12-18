#!/bin/sh
# Builds the JoF Launcher in release mode and packs it into dist/.
#   sh build.sh          build and pack
#   sh build.sh --test   run the tests first
# Safe to run again: it only replaces its own dist/jof-launcher-<os>-<arch> files.
set -eu
cd "$(dirname "$0")"

if [ "${1:-}" = "--test" ]; then
    cargo test --locked
fi

case "$(uname -s)" in Darwin) os=macos ;; *) os=linux ;; esac
case "$(uname -m)" in arm64 | aarch64) arch=arm64 ;; *) arch=x64 ;; esac

program=jof-launcher
cargo build --locked --release
name="$program-$os-$arch"
stage="dist/$name"
rm -rf "$stage" "dist/$name.tar.gz"
mkdir -p "$stage"
# The fonts are built into the binary; their licence asks to travel with them.
cp "target/release/$program" "$stage/$program"
cp assets/fonts/*-OFL.txt "$stage/"
tar -czf "dist/$name.tar.gz" -C "$stage" "$program" Exo2-OFL.txt Rajdhani-OFL.txt
echo "Built dist/$name.tar.gz"
