#!/usr/bin/env bash
set -euo pipefail

export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! command -v rustup >/dev/null; then
  curl -fsSL --retry 3 https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none --no-modify-path
fi

export RUSTUP_TOOLCHAIN=stable
rustup toolchain install stable --profile minimal --target wasm32-unknown-unknown

tools=$(mktemp -d)
trap 'rm -f "$tools/trunk.tar.gz" "$tools/trunk"; rmdir "$tools"' EXIT
curl -fsSL --retry 3 https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-unknown-linux-musl.tar.gz -o "$tools/trunk.tar.gz"
echo "4a90216d93c553f3d8b7401fce0dee588e0fb1eb1c6a379ebac81fabe820f25b  $tools/trunk.tar.gz" | sha256sum -c -
tar -xzf "$tools/trunk.tar.gz" -C "$tools" trunk
"$tools/trunk" build --release --locked --dist dist
test -s dist/index.html
test -s dist/*_bg.wasm
