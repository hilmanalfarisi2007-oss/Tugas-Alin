#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT_DIR"

echo "==> [1/3] Menjalankan seluruh unit test Cargo..."
cargo test --workspace

echo "==> [2/3] Mengompilasi 5 modul WASM (Stage 1 - Stage 5)..."
for pair in \
  "stage1_firewall:stage1" \
  "stage2_chasm:stage2" \
  "stage3_plaza:stage3" \
  "stage4_vault:stage4" \
  "stage5_citadel:stage5"
do
  crate="${pair%%:*}"
  out="${pair##*:}"
  echo "   -> Building $crate -> public/pkg/$out"
  (cd "crates/$crate" && wasm-pack build --target web --out-dir "../../public/pkg/$out")
done

echo "==> [3/3] Menjalankan Server Utama NEO-JTK: PROTOCOL EIGEN (http://localhost:43100)..."
cd server
cargo run
