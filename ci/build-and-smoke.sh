#!/usr/bin/env bash
# One-shot build + smoke test for cpuopt. Runs inside the nix dev shell:
#   nix-shell --run ./ci/build-and-smoke.sh
# On non-Nix systems, any Rust toolchain >= 1.99 works:
#   ./ci/build-and-smoke.sh
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --manifest-path rust/Cargo.toml --workspace --release

bin=rust/target/release/cpuopt

"$bin" --version
"$bin" --list
"$bin" --compiler gcc
"$bin" --compiler llvm --march-only

if "$bin" --bogus-option 2>/dev/null; then
  echo "bogus option was accepted" >&2
  exit 1
fi

echo "OK: cpuopt build + smoke passed"
