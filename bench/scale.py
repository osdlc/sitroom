#!/usr/bin/env python3
"""Many modules at once: what a screen of 50 and of 100 tiles costs the host.

    cargo build --release -p sitroom
    bench/scale.py [--tiles 50,100] [--seconds 60] [--out bench/results/scale.json]

Runs `sitroom serve` with no browser attached, on a made-up config: of every
five tiles four are built-ins (clock, cpu, memory, textfile) and one is a
Python plugin (clock-py), each at its own default refresh. A run of none is the
baseline, and runs of only built-ins and only plugins split the cost. Reads CPU
time and resident memory from /proc, so Linux only.
"""

import argparse
import json
import os
import pathlib
import platform
import signal
import subprocess
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
TICKS = os.sysconf("SC_CLK_TCK")
PAGE = os.sysconf("SC_PAGE_SIZE")
NOTES = ROOT / "crates/modules/testdata/textfile/notes.md"
PLUGIN = ROOT / "plugins/ext/clock-py/main.py"
BUILTINS = ["clock", "cpu", "memory", "textfile"]


def config(tiles, mix):
    modules = {}
    for i in range(tiles):
        if mix == "plugins" or (mix == "mixed" and i % 5 == 4):
            modules[f"p{i}"] = {"plugin": ["python3", str(PLUGIN)]}
        else:
            name = BUILTINS[(i - i // 5 if mix == "mixed" else i) % len(BUILTINS)]
            modules[f"b{i}"] = {"builtin": name}
            if name == "textfile":
                modules[f"b{i}"]["config"] = {"path": str(NOTES)}
    screen = {"name": "scale", "tiles": [{"module": m, "size": "small"} for m in modules]}
    return {"modules": modules, "screens": [screen]}


def tree(pid):
    """pid, then every process under it."""
    children = {}
    for p in pathlib.Path("/proc").iterdir():
        if p.name.isdigit():
            try:
                parent = int((p / "stat").read_text().rsplit(")", 1)[1].split()[1])
            except (OSError, IndexError):
                continue
            children.setdefault(parent, []).append(int(p.name))
    out = [pid]
    for p in out:
        out += children.get(p, [])
    return out


def cpu(pid):
    fields = pathlib.Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / TICKS


def rss_mb(pid):
    return int(pathlib.Path(f"/proc/{pid}/statm").read_text().split()[1]) * PAGE / 1e6


def measure(binary, tiles, mix, seconds):
    with tempfile.TemporaryDirectory() as home:
        path = pathlib.Path(home) / "config.yaml"
        path.write_text(json.dumps(config(tiles, mix)))  # JSON is YAML
        env = {**os.environ, "HOME": home, "XDG_CONFIG_HOME": home, "XDG_DATA_HOME": home, "XDG_STATE_HOME": home}
        log = open(pathlib.Path(home) / "log", "w+")
        host = subprocess.Popen(
            [binary, "--config", str(path), "serve", "--no-open", "--port", "7979"],
            cwd=home, env=env, stdout=log, stderr=log,
        )
        try:
            time.sleep(10)  # every plugin started, first renders done
            wanted = sum("plugin" in m for m in config(tiles, mix)["modules"].values())
            pids = tree(host.pid)
            if host.poll() is not None or len(pids) - 1 < wanted:
                log.seek(0)
                raise SystemExit(f"{tiles} {mix}: {len(pids) - 1} of {wanted} plugins running\n{log.read()}")
            before = {p: cpu(p) for p in pids}
            time.sleep(seconds)
            after = {p: cpu(p) for p in pids}
            used = {p: (after[p] - before[p]) / seconds * 100 for p in pids}
            rest = pids[1:]
            return {
                "tiles": tiles, "mix": mix, "plugins": wanted,
                "host_cpu_percent": round(used[host.pid], 2),
                "host_rss_mb": round(rss_mb(host.pid), 1),
                "plugins_cpu_percent": round(sum(used[p] for p in rest), 2),
                "plugins_rss_mb": round(sum(rss_mb(p) for p in rest), 1),
            }
        finally:
            host.send_signal(signal.SIGINT)
            try:
                host.wait(10)
            except subprocess.TimeoutExpired:
                host.kill()


def output(*argv):
    return subprocess.run(argv, cwd=ROOT, capture_output=True, text=True).stdout.strip()


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--tiles", default="50,100")
    args.add_argument("--seconds", type=float, default=60)
    args.add_argument("--binary", default=str(ROOT / "target/release/sitroom"))
    args.add_argument("--out", default=str(ROOT / "bench/results/scale.json"))
    o = args.parse_args()
    runs = [(0, "mixed")] + [(int(n), mix) for n in o.tiles.split(",") for mix in ("mixed", "builtins", "plugins")]
    rows = []
    print("| Tiles | Mix | Plugins | Host CPU % | Host MB | Plugins CPU % | Plugins MB |\n|---|---|---|---|---|---|---|")
    for tiles, mix in runs:
        row = measure(o.binary, tiles, mix, o.seconds)
        rows.append(row)
        print("| " + " | ".join(str(v) for v in row.values()) + " |", flush=True)
    cpuinfo = pathlib.Path("/proc/cpuinfo").read_text().splitlines()
    report = {
        "machine": {
            "uname": platform.platform(),
            "cpu": next((l.split(": ")[1] for l in cpuinfo if l.startswith("model name")), ""),
            "cores": os.cpu_count(),
            "load": pathlib.Path("/proc/loadavg").read_text().strip(),
            "commit": output("git", "rev-parse", "HEAD"),
            "rustc": output("rustc", "--version"),
            "python": platform.python_version(),
        },
        "seconds": o.seconds,
        "rows": rows,
    }
    pathlib.Path(o.out).parent.mkdir(parents=True, exist_ok=True)
    pathlib.Path(o.out).write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
