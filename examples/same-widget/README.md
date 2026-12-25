# The same widget, several ways

One widget, written at each [API level](../../docs/api-levels.md) and in several languages. Put them
side by side and start from the lowest one that does your job.

The widget shows a job queue: how many jobs wait, how many workers run, and the p99 latency (99 of
100 jobs finish faster). It turns yellow when more than `warn_at` jobs wait, draws the waiting jobs
over time, and says so when the queue can't be read. Its data is a URL that returns:

```json
{"at": 1793000000000, "waiting": 14, "workers": 4, "p99_ms": 182}
```

`at` is the time in Unix milliseconds.

## Compared

| Version | Level | Lines | Needs | What it adds |
|---|---|---|---|---|
| [declarative-http](declarative-http/) | 1 | 15 of config | nothing | The numbers, with no code. No chart, and no yellow. |
| [declarative-file](declarative-file/) | 1 | 23 | sh, curl, jq, and cron or a timer | The whole view. Something else has to run the script. |
| [applet-sh](applet-sh/) | 2 | 57 | sh, curl, jq | The host runs it, on its own schedule, with settings and error codes |
| [applet-ruby](applet-ruby/) | 2 | 70 | Ruby | A real language; no packages |
| [applet-go](applet-go/) | 2 | 151 | Go to build, then nothing | One compiled program; no packages |
| [applet-ts](applet-ts/) | 2, with the SDK | 50 | Node 24 or Bun | The SDK runs the protocol, and types check the view as you write |
| [applet-py](applet-py/) | 2, with the SDK | 57 | Python 3.9 | The same, in the language that takes the least memory of the two |
| [applet-rust](applet-rust/) | 2, with `sitroom-contract` | 207 | Rust to build, then nothing | A view that breaks the contract doesn't compile |
| [builtin-rust](builtin-rust/) | Built-in module | 121 | a change to sitroom | No process at all. Internal: no stability promise. |

Lines leave out blanks, comments, the SDK file and `sitroom-plugin.yaml`. There is no level 3 version:
[that level isn't built yet](../../docs/api-levels.md#level-3-interactive).

## Try them

From the repository root, in two terminals:

```sh
python3 examples/same-widget/server.py         # a made-up queue on 127.0.0.1:8099
```

```sh
cargo build --release -p queue-applet          # the Rust version
cargo run -p sitroom -- --config examples/same-widget/config.yaml tui
```

Check one the way sitroom runs it (`plugin-check` takes applets, so levels 1 and built-in don't
apply):

```sh
cd examples/same-widget/applet-py
sitroom plugin-check --plugin-config '{"url":"http://127.0.0.1:8099/stats"}' -- python3 main.py
```

## They stay the same

[`applet-rust/tests/same_view.rs`](applet-rust/tests/same_view.rs) runs every version against the same
stats and checks that they show the same view, turn yellow at the same point, and say the same when
the queue can't be read: `cargo test -p queue-applet`. The applets also refuse bad settings with the same
messages; the built-in's come from serde, as every built-in's do. The `declarative-http` version is checked to be the others' row
of numbers.
