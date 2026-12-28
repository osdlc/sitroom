#!/usr/bin/env bash
# Builds sitroom binary with no built-in modules, with each bundle on
# its own, and with each module on its own, so a bundle never depends on
# another by accident, and runs the tests for no modules and for each bundle.
# Run from anywhere: scripts/check-features.sh
# Pass --bundles to skip the per-module builds (faster).
# SHARD=1/2 runs every second build, from the first; SHARD=2/2 the others.
set -euo pipefail
cd "$(dirname "$0")/.."

bundles=(system dev ops fun agents personal)
# Module features, read from crates/cli/Cargo.toml.
modules=$(sed -n 's/^\(module-[a-z0-9-]*\) = .*/\1/p' crates/cli/Cargo.toml)

# Its own target dir: the changed RUSTFLAGS would otherwise rebuild target/ from scratch.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target/check-features}"

build() {
    echo "== ${*:-no modules}"
    # -D warnings: a combination that leaves helpers unused should still build clean.
    RUSTFLAGS="${RUSTFLAGS:-} -D warnings" cargo build --quiet -p sitroom --no-default-features "$@"
}

# Also runs the tests that depend on which modules are in the build.
test_build() {
    echo "== test ${*:-no modules}"
    RUSTFLAGS="${RUSTFLAGS:-} -D warnings" cargo test --quiet -p sitroom -p sitroom-modules --no-default-features "$@"
}

shard=${SHARD:-1/1}
if [[ ! $shard =~ ^([1-9][0-9]*)/([1-9][0-9]*)$ ]] || ((BASH_REMATCH[1] > BASH_REMATCH[2])); then
    echo "SHARD is <part>/<parts>, such as 1/2, not $shard" >&2
    exit 2
fi
part=${BASH_REMATCH[1]} parts=${BASH_REMATCH[2]}
n=0
# Whether the next build is in this shard. Counts the build either way.
mine() { ((n++ % parts == part - 1)); }

if mine; then
    build
    test_build
fi
for b in "${bundles[@]}"; do
    mine || continue
    build --features "bundle-$b"
    test_build --features "bundle-$b"
done
if [[ "${1:-}" != "--bundles" ]]; then
    for m in $modules; do
        mine || continue
        build --features "$m"
    done
fi
echo "every feature build in shard $shard passed"
