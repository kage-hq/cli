#!/usr/bin/env bash
# Build kage for a Mac, on Linux: build-mac.sh aarch64-apple-darwin
set -euo pipefail
target="$1"
frameworks="$(mktemp -d)"
pip install --quiet --break-system-packages ziglang==0.17.1 cargo-zigbuild==0.25.1
rustup target add "$target"
python3 .github/mac-frameworks.py "$frameworks"
# Big Sur, the first for Apple silicon.
export MACOSX_DEPLOYMENT_TARGET=11.0
RUSTFLAGS="-Clink-arg=-F$frameworks" cargo zigbuild --locked --release --target "$target"
