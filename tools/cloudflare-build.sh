#!/usr/bin/env bash
# Cloudflare's build command for the web app (W0B-1 WIRING1, docs/architecture/equation/w0b1-wiring1-spec.md §1).
# Cloudflare's build image has no Rust, and `npm run build` builds the input binder's WebAssembly module, so this
# installs rustup when cargo is missing, then the toolchain pinned in crates/rust-toolchain.toml (with its wasm32
# target), then builds. Set the Cloudflare project's build command to: bash tools/cloudflare-build.sh
set -euo pipefail

cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
  if ! command -v rustup >/dev/null 2>&1; then
    # rustup-init straight from static.rust-lang.org (what https://sh.rustup.rs downloads), for this machine's arch.
    init="$(mktemp -d)/rustup-init"
    curl --proto '=https' --tlsv1.2 -sSf -o "$init" "https://static.rust-lang.org/rustup/dist/$(uname -m)-unknown-linux-gnu/rustup-init"
    chmod +x "$init"
    "$init" -y --profile minimal --default-toolchain none --no-modify-path
  fi
  # shellcheck disable=SC1091
  . "${CARGO_HOME:-$HOME/.cargo}/env"
fi

(cd crates && rustup toolchain install)

npm run build
