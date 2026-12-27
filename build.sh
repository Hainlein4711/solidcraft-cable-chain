#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/cable_chain.wasm -o cable-chain/cable-chain.wasm
"$CLI" plugin check cable-chain
"$CLI" plugin test cable-chain --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs cable-chain
rm -f cable-chain.zip
(cd cable-chain && zip -rq ../cable-chain.zip plugin.json cable-chain.wasm icons)
echo "done: cable-chain.zip"
