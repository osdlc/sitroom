# Native vs plugin benchmark

Measures what a widget costs built into the `sitroom` binary versus run as a plugin
(TypeScript, Python, or Rust compiled to WASM). The rule it led to is in
[docs/modules.md](../docs/modules.md#built-in-or-plugin).

The eight widgets: clock, textfile, git, docker, hackernews, weather, feedreader, battery. Each
is a built-in module (feature `module-<id>`) and a plugin in `plugins/ext/<id>-ts` and
`plugins/ext/<id>-py`. Clock and textfile are also built for WASI, in `bench/wasm`.

Run on a quiet machine: other load moves every number here, build times most.

## The recorded run

[`results/`](results/) holds one run, which the docs quote: commit `1731846`, 2026-12-25, a 4-core
cloud machine (Intel Xeon at 2.1 GHz) with Linux, Rust 1.98.0, Node 24.24.0 and Python 3.13.18.
Each file names its own machine and commit.

| File | Holds | Left out |
|---|---|---|
| `runtime.json` | The eight widgets, built in and as TypeScript and Python plugins | WASM. The machine has no battery, so `battery` measures finding none. |
| `build.tsv` | The binary with no modules, each bundle, every module, and each module alone | Build times: the machine was running four builds at once |
| `scale.json` | Screens of 50 and 100 tiles | The time from a module's update to a view |

Memory is resident memory, so what processes share is counted once for each. Expect other numbers on
other machines: earlier macOS figures were 4 to 20 MB for a Python plugin and 45 to 140 MB for Node,
where this run has 14 to 27 MB and 80 to 129 MB (from `rss_kb`; 1 MB is 1,024 KB
here). A new run replaces the files; run it from a clean checkout, and update the numbers in [docs/modules.md](../docs/modules.md) with it.

## Runtime: startup, render, memory, CPU

```sh
bench/wasm/build.sh                       # the WASI plugins (needs wasm32-wasip1 and wasmtime)
cargo run --release -p sitroom-bench    # all widgets, all implementations, about 25 minutes
cargo run --release -p sitroom-bench -- --only clock,git --impls native,py --idle 5 --live 0
```

It writes `bench/results/runtime.json` and prints a markdown table. For each widget and
implementation:

| Measure | How |
|---|---|
| Startup | Plugin: spawn to the `initialize` reply, p50 of 10 cold starts. Native: the `init` call. |
| Render | 100 `view/render` calls back to back, after one first render; p50 and p95. A plugin's time includes the JSON round trip over stdio. |
| Memory | Plugin: resident memory (RSS) of its process after the renders. Native: how much sitroom's own RSS grew after `init` and the renders. |
| CPU per render | CPU time the process used over the renders, divided by their number. Commands a widget runs (git, docker, pmset) count. |
| Idle CPU | CPU time used while left alone for 20 s after start. |
| CPU per hour | Idle CPU × 3600 + CPU per render × renders per hour at the widget's own refresh. Widgets that refresh every 5 s or faster also run at that refresh for 60 s, as a check (the "live" column). |

A built-in module runs in a fresh child process of the benchmark (`sitroom-bench
native-child`), on a multi-threaded tokio runtime like sitroom's, so each is measured on
its own.

No widget calls the internet. Weather and the feed reader fetch from a small HTTP server the
benchmark runs on 127.0.0.1, serving the recorded samples from the tests. Hacker News reads its
sample file (its `sample` setting), so it measures parsing, not HTTP. Docker runs the fake docker
program from the tests (`crates/modules/testdata/docker/docker`). Git reads this repository.
Battery reads the real machine.

## Build: size and build time

```sh
bench/build.sh                 # every part but clean-sccache: over two hours
bench/build.sh bundles         # or one part: bundles, modules, sizes, clean, incremental, clean-sccache
```

It writes `bench/results/build.tsv` (name, value) and prints the same.

- **Bundles** (`--profile small`): no modules, each bundle alone, and every module.
- **Modules:** each module alone, over 50 builds. `MODULES="clock git"` picks some.
- **Sizes**, for the eight widgets: no modules; each widget alone; the three HTTP widgets together
  and each one left out of that set; every module; and every module but one, for each widget.
- **Clean build:** `cargo build --profile small -p sitroom` and `cargo build -p sitroom` in an
  empty target dir (`target/bench-clean`, removed after).
- **Incremental build:** touch one module file (clock, textfile, git), rebuild, in the dev,
  release and small profiles; and clock again in a build with only the fun bundle.

## Size budget

```sh
bench/check-size.sh            # 8 builds, as CI runs it on main (the `size` job)
bench/check-size.sh ends       # no modules and every module, as CI runs it on a pull request
bench/check-size.sh modules    # each module alone; MODULES="tides" for one
```

[`size-budget.tsv`](size-budget.tsv) has the most bytes each build may have. Size is the number to
hold a pull request to, because the same commit and compiler give the same size each time; timings
on shared runners don't. A bundle has 300 KB of room over the recorded size, about one module
that calls a web API, and a module has 100 KB. The budgets are for x86-64 Linux.

A pull request can pass and still put one bundle over its budget, which then fails on `main`. Run
the first command before you merge a change that adds to a bundle.

When the check fails, look at what grew first: a new dependency is the usual cause, and
[docs/modules.md](../docs/modules.md#built-in-or-plugin) says when one is worth it. If the growth is
right, raise the line in the same pull request and say why. A new module needs a `module.<id>` line
and a new bundle a `bundle.<id>` line; the check fails without them, before it builds anything. A
compiler update can move every size, and then the budgets are measured again.
`bench/check-size-test.sh` tests the check itself.

## Many tiles at once

```sh
cargo build --release -p sitroom
bench/scale.py                 # Linux, about 9 minutes
```

Runs `sitroom serve` with 50 and then 100 tiles and no browser attached. In the mixed screens one
tile in five is a Python plugin (`clock-py`); the rest are `clock`, `cpu`, `memory` and `textfile`.
CPU is percent of one core over 60 s.

| Tiles | Plugins | Host CPU | Host memory | Plugins' CPU | Plugins' memory |
|---|---|---|---|---|---|
| 0 | 0 | 0.0% | 13 MB | | |
| 50, mixed | 10 | 0.2% | 18 MB | 0.0% | 162 MB |
| 100, mixed | 20 | 0.4% | 18 MB | 0.0% | 324 MB |
| 100, all built in | 0 | 0.3% | 18 MB | | |
| 100, all plugins | 100 | 0.1% | 17 MB | 0.3% | 1.6 GB |

The host is not the limit: a hundred tiles cost it 5 MB and under half a percent of a core. Plugins
cost their own memory, about 16 MB each here. These are light widgets; ones that run commands or
fetch URLs cost what those do.

## WASM

`bench/wasm` builds the real clock and textfile module source for `wasm32-wasip1`, each as a
stdio plugin, against two stand-ins: `host` (the `Module` trait without tokio, which does not
build for WASI with the features the host uses) and `common` (sitroom-modules's own
source, built against that stand-in). `build.sh` also precompiles them for wasmtime
(`.cwasm`); the benchmark runs both (`wasm` and `wasm-aot`).

The host size cost of embedding wasmtime was measured once, in a throwaway crate outside the
repository; the method and numbers are in the report.
