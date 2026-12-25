#!/bin/sh
# Level 2, applet: the raw protocol in a shell. Needs curl and jq.
#
#   sitroom plugin-check --plugin-config '{"url":"http://127.0.0.1:8099/stats"}' -- sh queue.sh

url= warn_at=100

reply() { # id result
    jq -cn --argjson id "$1" --argjson result "$2" '{ jsonrpc: "2.0", $id, $result }'
}

fail() { # id code message
    jq -cn --argjson id "$1" --argjson code "$2" --arg message "$3" \
        '{ jsonrpc: "2.0", $id, error: { $code, $message } }'
}

initialize() { # id request
    problem=$(printf '%s' "$2" | jq -r '
        (if .params.config == null then {} else .params.config end) as $c
        | if ($c | type) != "object" then "the config must be a mapping"
          elif $c | keys - ["url", "warn_at"] != [] then
            "unknown settings: \($c | keys - ["url", "warn_at"] | join(", "))"
          elif ($c.url | type != "string" or (test("^https?://") | not)) then "set `url` to an http(s) URL"
          elif ($c | has("warn_at")) and ($c.warn_at | type != "number") then "`warn_at` must be a number"
          else "" end')
    if [ -n "$problem" ]; then
        fail "$1" -32002 "$problem"
        return
    fi
    url=$(printf '%s' "$2" | jq -r .params.config.url)
    warn_at=$(printf '%s' "$2" | jq '.params.config.warn_at // 100')
    reply "$1" '{ "manifest": {
        "id": "applet-sh", "name": "Queue", "contract_version": "0.1",
        "refresh": { "mode": "poll", "interval_ms": 5000, "min_interval_ms": 1000 },
        "layout": { "size": "medium" }, "commands": [] } }'
}

render() { # id
    if view=$(curl -fsSL --max-time 10 -- "$url" | jq -ce --argjson warn_at "$warn_at" '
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
                series: [{ name: "waiting", points: [[.at, .waiting]] }] } ] } }'); then
        reply "$1" "$view"
    else
        fail "$1" -32001 "can't read the queue stats from $url"
    fi
}

while IFS= read -r line; do
    id=$(printf '%s' "$line" | jq -c '.id // empty')
    method=$(printf '%s' "$line" | jq -r .method)
    [ "$method" = exit ] && exit 0
    [ -z "$id" ] && continue # a notification
    case $method in
        initialize) initialize "$id" "$line" ;;
        view/render) render "$id" ;;
        shutdown) reply "$id" null ;;
        *) fail "$id" -32601 "unknown method $method" ;;
    esac
done
