#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$repo_root"

echo "==> Docs contract"
node --test tests/v020-contract.test.mjs

echo
echo "==> Rust unit tests"
cargo test --manifest-path src-tauri/Cargo.toml

echo
echo "==> Frontend build"
pnpm build

echo
echo "==> Tauri release build"
pnpm tauri build
