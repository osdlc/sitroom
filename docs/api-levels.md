# API levels

> **Stability: experimental.** Every level can change in any release before 1.0, with a CHANGELOG
> entry. See the [stability tiers](roadmap.md#stability-tiers).

The ways to put a tile on the dashboard, what each one promises you, and when it becomes stable.
Pick the lowest level that does the job: each one adds to the one before it, and each costs more
to write and to run. All of them show the same `View` JSON ([contract.md](contract.md)), so a tile
can move up a level without looking different.

```mermaid
flowchart TD
  A{Does something already<br>write the data?} -->|"yes: a URL or a file"| L1["Level 1: declarative<br>config only"]
  A -->|"no, it needs a program"| B{Must it react to clicks<br>or push updates?}
  B -->|no| L2["Level 2: applet<br>any language, polled"]
  B -->|yes| L3["Level 3: interactive<br>not built yet"]
```

Terms used below:

- **Host:** the sitroom process. It starts modules, keeps their latest views and sends them to the
  terminal and web views.
- **Applet:** a plugin, a separate program that answers the host's requests over stdin and stdout.
- **Contract version:** `MAJOR.MINOR` of the `View` JSON and the stdio protocol, now `0.1`. It is
  separate from sitroom's own version.
- **Stale:** the tile still shows its last good view, marked as out of date.

## At a glance

| Level | You write | Status | Stable from (planned) |
|---|---|---|---|
| [1. Declarative](#level-1-declarative) | Config, and a file or URL with the data | Works | Contract 1.0, with sitroom 1.0.0 |
| [2. Applet](#level-2-applet) | A program, with or without an SDK | Works, polled only | Contract 1.0, with sitroom 1.0.0 |
| [3. Interactive](#level-3-interactive) | An applet that also pushes views and gets events | Not built | Not set: 1.0.0 if [M-0007](planning/milestones/M-0007-refine.md) finds nothing left to change |
| [Sandboxed (WASM)](#sandboxed-wasm) | A WASM component | Not a level yet | Not set |
| [Built-in module](#built-in-module) | A Rust `Module` in this repository | Works, internal | Never: it has no stability promise |

What stable means: from then on a level changes only in backward-compatible ways within a major
contract version. Something is removed only in a new major version, after it has been deprecated
for at least one minor release: the CHANGELOG says so, and `sitroom config` and
`sitroom plugin-check` warn where it is used. The [roadmap](roadmap.md#stability-tiers) has the
full policy.

## The same widget at every level

[`examples/same-widget/`](../examples/same-widget/README.md) has one widget, a job queue's length,
workers and latency with a chart, written at each level and in several languages. A test checks
that they all show the same view.

## Level 1: declarative

The `file` built-in shows a file and the `http` built-in shows what a URL returns: a view or a
widget in the contract's JSON, values picked out of any JSON with `fields`, or text.

**The host guarantees**

- *Process:* nothing of yours runs, except a `token_command` if you set one.
- *Refresh:* `http` fetches every minute, or at `refresh:` (2 s at the fastest). `file` is shown
  again when it changes.
- *Limits:* a fetch times out after 20 s (`timeout_secs`). A file or a reply over 1 MB is refused.
- *History:* a `series` widget with an `id` keeps its last 300 points (or `history`), so the data
  only needs the newest one.
- *Errors:* an unreadable file, a failed fetch or, with `format: view`, a view that breaks the
  contract marks the tile stale. Before the first good view the tile shows the error.

**You must** write a whole file at once (write another file, then rename it), and put a problem of
your own in the view, since the host can't know that a script behind a file has stopped.

**It costs** no process. `fields` shows values side by side and nothing else: a status, a chart or
a table needs a source that writes a view.

**To become stable** it needs the `View` JSON to settle ([M-0007](planning/milestones/M-0007-refine.md)).

## Level 2: applet

A program in any language that speaks JSON-RPC 2.0, one message per line ([plugins.md](plugins.md)).
The TypeScript and Python SDKs and the `sitroom-contract` crate for Rust are helpers over this level,
not levels of their own: an applet can drop or adopt one without the host noticing.

**The host guarantees**

- *Process:* one process for each tile, started in the config file's folder, or in its own folder
  for a package. Everything it started is killed when the module stops, its settings change or
  sitroom exits.
- *Handshake:* `initialize` comes once per process and before anything else. An applet with
  another major contract version is refused.
- *Requests:* one at a time, never overlapping. `view/render` comes every `interval_ms`, or at the
  config's `refresh:`, but never faster than `min_interval_ms` or 100 ms.
- *Timeouts:* a request that takes over 30 s has failed.
- *Failures:* when a request fails, times out or the process exits, the process is stopped and a
  new one is started at the next refresh. The tile goes stale, or shows the error if it never had a
  good view. If the first `initialize` fails, the module does not start: the settings screen shows
  why, and it is tried again when the config changes or sitroom restarts.
- *Error codes:* `-32001` (something the applet needs is unavailable) and `-32002` (bad config),
  beside JSON-RPC's own. The host treats every code the same way: before the first good view the
  tile shows the message and code, and after that they go to sitroom's log.
- *History:* as at level 1. It is kept in memory: a changed setting or a restart of sitroom clears it.
- *Logs:* `log` notifications and stderr go to sitroom's log.

**You must** answer `initialize` with a manifest and `view/render` with a view, write nothing but
protocol messages to stdout, flush after each line, and ignore fields you don't know. `shutdown` and
`exit` are optional: the host doesn't send them yet, it kills the process.

**It costs** a process per tile: 4 to 20 MB of memory in Python and 45 to 140 MB in Node, from the
benchmark behind [modules.md](modules.md#built-in-or-plugin). That run is not in the repository, so
treat the numbers as a guide until [M-0002](planning/milestones/M-0002-core-and-plugins.md) records
one.

**To become stable** it needs the plugins in `plugins/ext` moved to the lowest level that does
their job and run for a while, and whatever that teaches changed first
([M-0007](planning/milestones/M-0007-refine.md)).

## Level 3: interactive

Not built. An applet will also be able to send a view when it wants (`view/update`), get events back
when the user picks an item, and declare commands that the user approves before the host runs them.
Today the host refuses an applet that asks for push mode, and shows declared commands without
running them.

It arrives as experimental in sitroom 0.12.0
([M-0004](planning/milestones/M-0004-interactive.md)). The planned messages and the approval rules
are in [contract.md](contract.md#commands-execution-and-approval).

## Sandboxed (WASM)

An experiment, not a level: untrusted plugins that can only do what the host lets them. The contract
would be mirrored in a WIT file, the interface format of WASM components.

It waits on WASI, the system interface for WASM: most widgets need networking or subprocesses, which
WASI doesn't give them, and embedding a runtime adds 1 to 6 MB to the binary
([modules.md](modules.md#built-in-or-plugin)). It moves forward when both are measured again and
worth it, and after the contract is stable.

## Built-in module

A Rust `Module` compiled into sitroom ([modules.md](modules.md)). It is **internal**: the trait and
the crates change without notice, so only code in this repository should use it. What a user sees of
a built-in, its ID and its `config:`, is experimental like the rest. A built-in can push views (the
`file` module does), and costs no process.

## Not built yet

The one list of what the docs mention and the host doesn't do. Other pages link here.

| What | Where it is planned |
|---|---|
| Push mode: an applet sending `view/update` on its own schedule | [M-0004](planning/milestones/M-0004-interactive.md) |
| Running declared commands, with approval, and the `run_command` action | [M-0004](planning/milestones/M-0004-interactive.md) |
| Events sent back to the applet, such as a picked item | [M-0004](planning/milestones/M-0004-interactive.md) |
| `shutdown` and `exit` sent before the process is killed | No milestone |
| WASM plugins | An [experiment](roadmap.md#experiments) |
| Data passed between modules | No milestone |
| Per-size rendering: a different view for each size class. `view/render` has no size, so the renderer fits the view to the tile ([how](contract.md#when-a-view-doesnt-fit)) | No milestone |
| The shared marketplace index (`osdlc/sitroom-registry`), where "approved" means a reviewed pull request to it | No milestone |
| An install button in the web catalog | No milestone |
| Checking a runtime's version, not only that the program is on `PATH` | No milestone |
