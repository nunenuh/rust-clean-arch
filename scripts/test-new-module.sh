#!/usr/bin/env bash
# Proves the module template still works: copy the repo to a temp folder, generate five modules
# (some with long two-word names), then run fmt, clippy, the layer check and every test there.
# Postgres tests run when TEST_PSQL_URL is set.
set -euo pipefail

cd "$(dirname "$0")/.."
root=$PWD
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

git ls-files --cached --others --exclude-standard -z | tar --null -cf - -T - | tar -xf - -C "$tmp"
cd "$tmp"

# long names make rustfmt wrap the `use crate::modules::{...}` lines; later modules must still be wired
for m in note line_item inventory_adjustment_record shipment_tracking_event customer_feedback_entry; do
    scripts/new-module.sh "$m" >/dev/null
done
# refusals: same name twice, bad name, a crate name
for bad in note Bad-Name uuid; do
    ! scripts/new-module.sh "$bad" 2>/dev/null || { echo "accepted '$bad'" >&2; exit 1; }
done

export CARGO_TARGET_DIR=$root/target/new-module
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
./scripts/check-layers.sh
cargo test --workspace
echo "new-module: ok"
