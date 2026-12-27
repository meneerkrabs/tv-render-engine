#!/usr/bin/env bash
set -euo pipefail
cargo test --locked
cargo package --locked
cp target/package/*.crate "$OUT/"
cargo build --release --locked
rustc -Vv > "$OUT/toolchain.txt"
cp target/release/*.rlib "$OUT/"
