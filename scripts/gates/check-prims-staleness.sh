#!/usr/bin/env bash
# Prims generated-artifact staleness gate.
#
# Regenerates all 6 ggen-managed files under crates/bcinr-logic/ from
# ggen/prims/ inside an isolated temp directory (since [FM-WRITE-002] emits
# under $tmp/ggen/prims/crates/bcinr-logic/...) and diff -u compares each
# against the working tree. Exits non-zero immediately if any file differs
# or is missing.
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"

if ! command -v ggen >/dev/null 2>&1; then
    echo "STALE: ggen executable not found in PATH" >&2
    exit 1
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/ggen"
cp -R "$repo_root/ggen/prims" "$tmp/ggen/prims"

if ! ggen_out="$(cd "$tmp/ggen/prims" && ggen sync run --skip-ea-admission 2>&1)"; then
    echo "STALE: ggen sync run --skip-ea-admission failed" >&2
    printf '%s\n' "$ggen_out" >&2
    exit 1
fi

files=(
    "crates/bcinr-logic/src/prims/chase_lev.rs"
    "crates/bcinr-logic/src/prims/continuation.rs"
    "crates/bcinr-logic/src/prims/simd_neon.rs"
    "crates/bcinr-logic/src/prims/simd_portable.rs"
    "crates/bcinr-logic/src/prims/spsc_ring.rs"
    "crates/bcinr-logic/tests/ct_leakage.rs"
)

for f in "${files[@]}"; do
    gen_file="$tmp/ggen/prims/$f"
    repo_file="$repo_root/$f"

    if [[ ! -f "$gen_file" ]]; then
        echo "STALE: missing regenerated file $f"
        exit 1
    fi
    if [[ ! -f "$repo_file" ]]; then
        echo "STALE: missing repo file $f"
        exit 1
    fi

    if ! diff_out="$(diff -u "$gen_file" "$repo_file")"; then
        echo "STALE: $f does not match regeneration from ggen/prims"
        printf '%s\n' "$diff_out" | head -n 20
        exit 1
    else
        echo "OK: $f in sync with ggen/prims"
    fi
done
