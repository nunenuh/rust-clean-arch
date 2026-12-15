#!/usr/bin/env bash
# Fails if core code (domain, usecases) imports framework or storage crates,
# or if a module reaches into another module's private parts.
# See specs/architecture/dependency-rules.md.
set -euo pipefail
cd "$(dirname "$0")/.."

fail=0
report() { echo "layer rule broken: $1"; echo "$2"; fail=1; }

# 1. Core must not import axum, sea-orm, clap, root plumbing (http, cli) or DB models.
core_paths=$(ls -d src/modules/*/domain* src/modules/*/usecases* src/shared/domain 2>/dev/null || true)
if [ -n "$core_paths" ]; then
  hits=$(grep -rnE '\b(axum|sea_orm|tower|tower_http|clap)::|crate::(http|cli|worker|dbase|startup)\b' $core_paths | grep -v '/tests/' || true)
  [ -n "$hits" ] && report "core (domain/usecases) must not import axum, sea-orm, clap, http, cli, worker, dbase or startup" "$hits"
fi

# 2. shared must not import modules or root plumbing.
hits=$(grep -rnE 'crate::(modules|http|cli|worker|startup)\b' src/shared --include=*.rs | grep -v '/tests/' || true)
[ -n "$hits" ] && report "shared must not import modules, http, cli, worker or startup" "$hits"

# 3. platform imports nothing of ours (except itself).
hits=$(grep -rnE 'crate::(modules|http|cli|worker|shared|dbase|startup)\b' src/platform --include=*.rs | grep -v '/tests/' || true)
[ -n "$hits" ] && report "platform must not import other parts of the app" "$hits"

# 4. Modules may use another module's public API only: never its repositories, services or apiv1.
hits=$(grep -rnE 'crate::modules::[a-z_]+::(repositories|services|apiv1)\b' src/modules --include=*.rs | while IFS= read -r line; do
  file=${line%%:*}; own=$(echo "$file" | cut -d/ -f3)
  used=$(echo "$line" | grep -oE 'crate::modules::[a-z_]+' | head -1 | cut -d: -f5)
  [ "$own" != "$used" ] && echo "$line"
done || true)
[ -n "$hits" ] && report "a module may only use another module's public API" "$hits"

# 6. Inputs (apiv1, cli, jobs, events) talk to usecases only: never repositories, services or DB models.
input_paths=$(ls -d src/modules/*/apiv1 src/modules/*/cli src/modules/*/jobs src/modules/*/events 2>/dev/null || true)
if [ -n "$input_paths" ]; then
  hits=$(grep -rnE '(super::)+(repositories|services)\b|crate::modules::[a-z_]+::(repositories|services)\b|crate::dbase\b|sea_orm::' $input_paths --include=*.rs | grep -v '/tests/' || true)
  [ -n "$hits" ] && report "inputs must call usecases, not repositories, services or dbase" "$hits"
fi

# 7. Outputs (repositories, services) never call usecases (except ADR 0006 adapters in services.rs
#    calling another module's public usecase) and never know about HTTP.
out_paths=$(ls -d src/modules/*/repositories* src/modules/*/services* 2>/dev/null || true)
if [ -n "$out_paths" ]; then
  hits=$(grep -rnE 'super::(super::)?usecases\b|\baxum::|crate::http\b' $out_paths | grep -v '/tests/' || true)
  [ -n "$hits" ] && report "repositories/services must not use their own usecases or axum/http" "$hits"
fi

# 5. No inline unit tests in source files (ADR 0011 Unit tests in a tests/ folder per unit).
hits=$(grep -rnE 'mod tests\s*\{' src --include=*.rs || true)
[ -n "$hits" ] && report "unit tests go in the unit's tests/ folder, not inline" "$hits"

[ "$fail" -eq 0 ] && echo "layer check: ok"
exit "$fail"
