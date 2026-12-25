#!/bin/sh
# Writes the queue view to a file once. Run it from cron, a timer or a CI step:
#
#   queue.sh <url> <file> [warn_at]
#
# Needs curl and jq.
set -eu
url=$1 out=$2 warn_at=${3:-100}
tmp=$out.$$.tmp
trap 'rm -f "$tmp"' EXIT

# Written beside the file and renamed, so sitroom never reads half a view.
if curl -fsSL --max-time 10 -- "$url" | jq -ce --argjson warn_at "$warn_at" '
    if all(.at, .waiting, .workers, .p99_ms; type == "number" and (isinfinite | not)) and .at == (.at | floor) and (.at | fabs) < 9e15
    then . else error("not queue stats") end
    | map_values(if type == "number" then . + 0 else . end) # 14.0 as 14
    | { status: (if .waiting > $warn_at then "warn" else "ok" end),
        summary: "Waiting \(.waiting) · Workers \(.workers) · p99 \(.p99_ms) ms",
        root: { type: "column", children: [
          { type: "row", children: [
            { type: "stat", label: "Waiting", value: "\(.waiting)" },
            { type: "stat", label: "Workers", value: "\(.workers)" },
            { type: "stat", label: "p99", value: "\(.p99_ms)", unit: "ms" } ] },
          { type: "series", id: "waiting", label: "Waiting",
            series: [{ name: "waiting", points: [[.at, .waiting]] }] } ] } }' >"$tmp"
then
    mv "$tmp" "$out"
else
    # The host can't know that a script failed, so the script says it in the view.
    jq -cn --arg text "can't read the queue stats from $url" \
        '{ status: "error", summary: $text, root: { type: "text", text: $text } }' >"$tmp"
    mv "$tmp" "$out"
    exit 1
fi
