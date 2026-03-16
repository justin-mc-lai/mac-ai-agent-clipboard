#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$repo_root"

echo "==> v0.2.1 contract tests"
node --test tests/v020-contract.test.mjs tests/v021-contract.test.mjs

echo

echo "==> TypeScript typecheck"
pnpm exec tsc --noEmit

echo

echo "==> Rust unit tests"
cargo test --manifest-path src-tauri/Cargo.toml

echo

echo "==> Frontend build"
pnpm build


echo
echo "==> Tauri release build"
pnpm tauri build
