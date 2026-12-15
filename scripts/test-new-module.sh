#!/usr/bin/env bash
# Proves the module template still works: copy the repo to a temp folder, generate two modules
# (one a two-word name), then run fmt, clippy, the layer check and every test there.
# Postgres tests run when TEST_PSQL_URL is set.
set -euo pipefail

cd "$(dirname "$0")/.."
root=$PWD
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

git ls-files --cached --others --exclude-standard -z | tar --null -cf - -T - | tar -xf - -C "$tmp"
cd "$tmp"

scripts/new-module.sh note >/dev/null
scripts/new-module.sh line_item >/dev/null
# refusals: same name twice, bad name
! scripts/new-module.sh note 2>/dev/null || { echo "accepted a duplicate module" >&2; exit 1; }
! scripts/new-module.sh Bad-Name 2>/dev/null || { echo "accepted a bad name" >&2; exit 1; }

export CARGO_TARGET_DIR=$root/target/new-module
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
./scripts/check-layers.sh
cargo test --workspace
echo "new-module: ok"
