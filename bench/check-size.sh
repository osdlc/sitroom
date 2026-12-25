#!/usr/bin/env bash
# Fails when the binary outgrows its budget in bench/size-budget.tsv.
#
#   bench/check-size.sh              no modules, each bundle, every module (CI)
#   bench/check-size.sh modules      each module alone: over 50 builds
#   MODULES="clock git" bench/check-size.sh modules     only those
#
# Budgets are for x86-64 Linux with SITROOM_SKIP_UI_BUILD=1, which this script
# sets: the web view's files are not counted. Every size is of the
# small-profile binary. bench/README.md says how to change a budget.
set -euo pipefail
cd "$(dirname "$0")/.."

budget=bench/size-budget.tsv
part=${1:-bundles}
case $part in
    bundles | modules) ;;
    *) sed -n '2,10s/^# \{0,1\}//p' "$0" >&2; exit 2 ;;
esac
if [[ $(uname -sm) != "Linux x86_64" ]]; then
    echo "the budgets are for x86-64 Linux, not $(uname -sm)" >&2
    exit 2
fi

# SIZES names results measured already, to check without building.
sizes=${SIZES:-}
if [[ -z $sizes ]]; then
    sizes=$(mktemp)
    trap 'rm -f "$sizes"' EXIT
    SITROOM_SKIP_UI_BUILD=1 BENCH_OUT=$sizes bench/build.sh "$part" >&2
fi

awk -F'\t' -v part="${part%s}" '
    # The budget: name, most bytes.
    NR == FNR { if ($0 !~ /^#/ && NF) max[$1] = $2; next }
    index($1, "size." part ".") == 1 {
        name = substr($1, 6); n++
        if (!(name in max)) { printf "NO BUDGET  %-28s %10d\n", name, $2; bad = 1; next }
        over = $2 > max[name]; bad = bad || over
        printf "%-10s %-28s %10d of %10d  (%.0f%%)\n", over ? "OVER" : "ok", name, $2, max[name], 100 * $2 / max[name]
    }
    END {
        if (!n) { print "nothing was measured"; exit 1 }
        if (bad) print "\nOver budget, or no budget set: see \"Size budget\" in bench/README.md"
        exit bad
    }' "$budget" "$sizes"
