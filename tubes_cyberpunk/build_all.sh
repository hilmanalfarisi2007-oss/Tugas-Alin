#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT_DIR"

MODE="${1:-run}"

echo "======================================================"
echo "  NEO-JTK: PROTOCOL EIGEN — Build & Test Pipeline"
echo "======================================================"

echo "==> [1/3] Menjalankan unit test seluruh workspace..."
cargo test --workspace --locked

echo "==> [2/3] Mengompilasi 5 modul WASM (Sektor 1 s/d Sektor 5)..."
for pair in \
  "stage1_firewall:stage1" \
  "stage2_chasm:stage2" \
  "stage3_plaza:stage3" \
  "stage4_vault:stage4" \
  "stage5_citadel:stage5"
do
  crate="${pair%%:*}"
  out="${pair##*:}"
  echo "   -> Building crates/$crate -> public/pkg/$out"
  wasm-pack build "crates/$crate" --target web --out-dir "../../public/pkg/$out"
done

if [[ "$MODE" == "--build-only" ]]; then
  echo "==> [3/3] Mode --build-only selesai! Seluruh tes & WASM siap."
  exit 0
fi

echo "==> [3/3] Menjalankan Server Utama di http://localhost:43100 ..."
cargo run -p server --locked
