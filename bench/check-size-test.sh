#!/usr/bin/env bash
# Tests bench/check-size.sh on made-up sizes and budgets. Builds nothing.
set -euo pipefail
cd "$(dirname "$0")/.."

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sizes=$tmp/sizes budget=$tmp/budget
failed=0

# expect <exit code> <text in the output> <what is tested>
expect() {
    local code=0 out
    out=$(SIZES=$sizes BUDGET=$budget bench/check-size.sh 2>&1) || code=$?
    if [[ $code == "$1" && $out == *"$2"* ]]; then
        echo "ok    $3"
    else
        printf 'FAIL  %s: exit %s, wanted %s and "%s"\n%s\n' "$3" "$code" "$1" "$2" "$out"
        failed=1
    fi
}
reset() {
    cp bench/size-budget.tsv "$budget"
    printf 'run.os\tLinux\nsize.bundle.none\t100\nsize.bundle.all\t200\n' >"$sizes"
}

reset; expect 0 "ok         bundle.all" "sizes within budget pass"
reset; printf 'size.bundle.dev\t99999999\n' >>"$sizes"
expect 1 "OVER       bundle.dev" "a size over its budget"
reset; printf 'size.bundle.new\t5\n' >>"$sizes"
expect 1 "NO BUDGET  bundle.new" "a measured build with no budget"
reset; printf 'size.bundle.dev\t\n' >>"$sizes"
expect 1 "NO SIZE    bundle.dev" "an empty size"
reset; : >"$sizes"
expect 1 "nothing was measured" "no sizes"
reset; sed -i '/^module.clock\t/d' "$budget"
expect 1 "NO BUDGET   module.clock" "a module in Cargo.toml with no budget"
reset; sed -i '/^bundle.dev\t/d' "$budget"
expect 1 "NO BUDGET   bundle.dev" "a bundle in Cargo.toml with no budget"
reset; printf 'module.gone\t5\n' >>"$budget"
expect 1 "NO FEATURE  module.gone" "a budget for a module that is gone"
reset; printf 'bundle.dev\t5\n' >>"$budget"
expect 1 "TWICE       bundle.dev" "two budgets for one build"

exit "$failed"
