#!/usr/bin/env bash
# Fails when the binary outgrows its budget in bench/size-budget.tsv.
#
#   bench/check-size.sh              no modules, each bundle, every module (CI on main)
#   bench/check-size.sh ends         no modules and every module (CI on pull requests)
#   bench/check-size.sh modules      each module alone: over 50 builds
#   MODULES="clock git" bench/check-size.sh modules     only those
#
# Budgets are for x86-64 Linux with SITROOM_SKIP_UI_BUILD=1, which this script
# sets: the web view's files are not counted. Every size is of the
# small-profile binary. bench/README.md says how to change a budget.
set -euo pipefail
cd "$(dirname "$0")/.."

budget=${BUDGET:-bench/size-budget.tsv} # another file only in check-size-test.sh
part=${1:-bundles}
case $part in
    bundles | ends | modules) ;;
    *) sed -n '2,11s/^# \{0,1\}//p' "$0" >&2; exit 2 ;;
esac
if [[ $(uname -sm) != "Linux x86_64" ]]; then
    echo "the budgets are for x86-64 Linux, not $(uname -sm)" >&2
    exit 2
fi

# Every bundle and module in Cargo.toml has a budget, and every budget names one
# that exists. Needs no build, so CI catches a new module without its line.
features=$(sed -n 's/^\(bundle\|module\)-\([a-z0-9-]*\) = .*/\1.\2/p' crates/cli/Cargo.toml)
named=$(awk -F'\t' '!/^#/ && NF { print $1 }' "$budget")
twice=$(sort <<<"$named" | uniq -d)
if [[ -n $twice ]]; then
    sed 's/^/TWICE       /' <<<"$twice"
    echo "$budget has more than one line for these"
    exit 1
fi
unmatched=$(diff <(printf '%s\n' bundle.none bundle.all "$features" | sort) <(sort <<<"$named") || true)
if [[ -n $unmatched ]]; then
    sed -n 's/^< /NO BUDGET   /p; s/^> /NO FEATURE  /p' <<<"$unmatched"
    echo "$budget and crates/cli/Cargo.toml disagree: see \"Size budget\" in bench/README.md"
    exit 1
fi

# SIZES names results measured already, to check without building.
sizes=${SIZES:-}
if [[ -z $sizes ]]; then
    sizes=$(mktemp)
    trap 'rm -f "$sizes"' EXIT
    SITROOM_SKIP_UI_BUILD=1 BENCH_OUT=$sizes bench/build.sh "$part" >&2
fi

kind=bundle
[[ $part == modules ]] && kind=module
awk -F'\t' -v kind="$kind" '
    # The budget: name, most bytes.
    NR == FNR { if ($0 !~ /^#/ && NF) max[$1] = $2; next }
    index($1, "size." kind ".") == 1 {
        name = substr($1, 6); n++
        if (!(name in max)) { printf "NO BUDGET  %-28s %10d\n", name, $2; bad = 1; next }
        if ($2 !~ /^[0-9]+$/) { printf "NO SIZE    %s\n", name; bad = 1; next }
        over = $2 + 0 > max[name]; bad = bad || over
        printf "%-10s %-28s %10d of %10d  (%.0f%%)\n", over ? "OVER" : "ok", name, $2, max[name], 100 * $2 / max[name]
    }
    END {
        if (!n) { print "nothing was measured"; exit 1 }
        if (bad) print "\nOver budget, no budget, or no size: see \"Size budget\" in bench/README.md"
        exit bad
    }' "$budget" "$sizes"
