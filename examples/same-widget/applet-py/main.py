"""Level 2, applet: with the Python SDK (sitroom_plugin.py beside this file).

    sitroom plugin-check --plugin-config '{"url":"http://127.0.0.1:8099/stats"}' -- python3 main.py
"""

import json
import math
import sys
import urllib.request

from sitroom_plugin import config_error, live_series, serve, upstream_error, with_defaults

config = {"url": "", "warn_at": 100}


def is_number(value):
    # True and False are ints in Python.
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def init(user):
    config.update(with_defaults(user, config))
    if not str(config["url"]).startswith(("http://", "https://")):
        raise config_error("set `url` to an http(s) URL")
    if not is_number(config["warn_at"]):
        raise config_error("`warn_at` must be a number")


def fetch():
    try:
        with urllib.request.urlopen(config["url"], timeout=10) as response:
            stats = json.load(response)
        numbers = [stats[key] for key in ("at", "waiting", "workers", "p99_ms")]
        if not all(is_number(n) and math.isfinite(n) for n in numbers) or numbers[0] % 1 or abs(numbers[0]) >= 9e15:
            raise ValueError("a number is missing or wrong")
        return [int(n) if n == int(n) else n for n in numbers]  # 14.0 as 14
    except (OSError, ValueError, KeyError, TypeError, OverflowError) as err:
        print(repr(err), file=sys.stderr)  # sitroom's log
        raise upstream_error(f"can't read the queue stats from {config['url']}") from err


def render():
    at, waiting, workers, p99 = fetch()
    return {
        "status": "warn" if waiting > config["warn_at"] else "ok",
        "summary": f"Waiting {waiting} · Workers {workers} · p99 {p99} ms",
        "root": {
            "type": "column",
            "children": [
                {
                    "type": "row",
                    "children": [
                        {"type": "stat", "label": "Waiting", "value": str(waiting)},
                        {"type": "stat", "label": "Workers", "value": str(workers)},
                        {"type": "stat", "label": "p99", "value": str(p99), "unit": "ms"},
                    ],
                },
                live_series("waiting", "Waiting", {"waiting": waiting}, now_ms=at),
            ],
        },
    }


serve(
    manifest={
        "id": "applet-py",
        "name": "Queue",
        "refresh": {"mode": "poll", "interval_ms": 5000, "min_interval_ms": 1000},
        "layout": {"size": "medium"},
    },
    init=init,
    render=render,
)
