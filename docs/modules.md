# Built-in modules

> **Stability:** each built-in module and its `config:` is **experimental**: it can change or be
> removed in any release before 1.0, with a CHANGELOG entry. The `Module` trait, the renderer feed
> and the Rust crates are **internal**. See the [stability tiers](roadmap.md#stability-tiers).

Built-in modules are Rust modules compiled into the `sitroom` binary. They run in the
sitroom's own process, with no plugin to start. (Modules in other languages are plugins; see
[plugins.md](plugins.md).)

Like every module, a built-in one only runs when the config names it, under `modules:` or as a
screen tile. Leaving a module out of the build only changes what the config *can* name.

## Bundles

Built-in modules are grouped into bundles, one folder per bundle in the `sitroom-modules`
crate (`crates/modules`):

| Bundle | Folder | Modules |
|---|---|---|
| system | `crates/modules/src/system/` | cpu, memory, gpu, network, disk, processes, process, log, uptime, textfile, note, battery, cmdrunner, security, http, file, screensaver |
| dev | `crates/modules/src/dev/` | github-prs, github-issues, jira, linear, forgejo, git |
| fun | `crates/modules/src/fun/` | demo, clock, hackernews, feedreader, subreddit, devto, mempool, crypto, scores |
| agents | `crates/modules/src/agents/` | codex, copilot, cursor, antigravity, gemini, opencode, pi, and the bundled cswap plugin |
| ops | `crates/modules/src/ops/` | docker, kubernetes, ipinfo, pihole, transmission |
| personal | `crates/modules/src/personal/` | weather, todo, lunar, calendar, org-agenda, markdown-tasks, todo-txt, taskwarrior, sdlc |

Beside them in the same crate:

- `common/`: the `Builtin` registration type,
  catalog entry helpers (`entry`, `schema`, `strings`), `manifest`, times (`time::ago`,
  `time::demo_time`), tokens from the environment or a command (`secret::Secret`) and,
  behind the `http` feature, an HTTP client (`http::client`, `http::check`).
- `lib.rs`: what the rest of the workspace uses. It gathers the modules of every bundle in
  the build: `all()`, `ids()`, `builtin(id)` and `catalog()`.
- `runtime/`: runs the modules the config names, and restarts only what a config change
  touches.

## Choosing what goes in the binary

Each bundle is a cargo feature, `bundle-<name>`, and each module is a feature,
`module-<id>`. A bundle feature turns on all of its modules. The default build has every
bundle. The same features exist on `sitroom-modules` and on the `sitroom` binary.

```sh
cargo build -p sitroom                                              # every bundle
cargo build -p sitroom --no-default-features --features bundle-system
cargo build -p sitroom --no-default-features --features bundle-system,module-github-prs
cargo build -p sitroom --no-default-features                        # no built-in modules
```

`sitroom widgets` and the web palette list only the modules in the build. A screen tile that
names a module the build left out makes the config fail to load, with an error that names the
module. A `modules:` entry for a left-out module is ignored: the module does not run.

The order in the catalog and palette is: the core modules (system and GitHub) first, then the
rest in bundle order (system, dev, ops, fun, agents, personal).

Heavy dependencies sit only in the bundles (and modules) that need them: `sysinfo` in the
system modules that read it, and `reqwest` only in modules that call a web API (it comes from
the `http` feature).

`scripts/check-features.sh` builds the binary with no modules, with each bundle alone and with
each module alone, with warnings as errors. For no modules and for each bundle it also runs the
tests of the `sitroom` and `sitroom-modules` crates. Run it after changing a bundle
(`scripts/check-features.sh --bundles` skips the per-module builds).

Binary size, `--profile small` on x86-64 Linux, without the web view's files (the
[recorded run](../bench/README.md#the-recorded-run)):

| Build | Size | Over no bundles |
|---|---|---|
| every bundle (default) | 12.0 MB (12,041,704 bytes) | 2.6 MB |
| `bundle-fun` only | 10.4 MB (10,400,736 bytes) | 918 KB |
| `bundle-personal` only | 10.4 MB (10,355,000 bytes) | 872 KB |
| `bundle-system` only | 10.2 MB (10,227,888 bytes) | 745 KB |
| `bundle-agents` only | 10.0 MB (9,991,176 bytes) | 508 KB |
| `bundle-ops` only | 9.9 MB (9,940,664 bytes) | 458 KB |
| `bundle-dev` only | 9.9 MB (9,882,920 bytes) | 400 KB |
| no bundles | 9.5 MB (9,482,728 bytes) | |

Most of the binary is there with no modules at all. One module alone adds 16 KB (`memory`) to
559 KB (`calendar`); one that calls a web API typically adds 230 to 320 KB. Every module's size is
in [`bench/results/build.tsv`](../bench/results/build.tsv). CI fails when a build outgrows its
[budget](../bench/README.md#size-budget).

macOS and Windows sizes, from an older and smaller version: [windows.md](windows.md#size).

## Built in or plugin?

The rule comes from measuring the eight benchmark widgets three ways (built in, TypeScript plugin,
Python plugin). `bench/` has the harness and one
[recorded run](../bench/README.md#the-recorded-run), which the numbers below quote unless they say
otherwise.

1. **Build a widget in when it needs no account:** local data, a command on the machine, or a
   public API with no key. Built in is the cheapest on memory and startup: 26 to 284 KB of binary
   for each of the eight, 1 to 6 MB of extra memory and under 3 ms to start. CPU is close to a Python
   plugin's, and most of it is the command the widget runs, if it runs one.
2. **A new heavy dependency is the exception.** If a widget needs a dependency over about 500 KB
   that the binary doesn't have yet, build it in only when at least three built-in widgets would
   use it. Until then, ship it as a plugin.
3. **Ship a widget as a plugin when** it needs an account or token and nobody has run it live
   (marked "untested live"), few people will use it, it depends on one company's fast-changing
   API, it needs a library from another language, or someone outside this repository writes it.
   Write it in **Python** when it runs all the time (14 to 27 MB per process, and more while a
   command it started runs: `git` peaked at 40 MB); a Node plugin takes 80 to 129 MB.
4. **Compile time is not a reason to keep a widget out:** rebuilding after touching a module
   takes a few seconds.
5. **WASM is not worth it yet.** Most widgets need subprocesses or networking, which WASI
   doesn't give them, and embedding wasmtime adds 1 to 6 MB (an earlier
   measurement, not in the recorded run). It may be used later to sandbox
   untrusted third-party plugins.

## Adding a module to a bundle

Say the new module is `tides` (there is none yet) and it goes in the `personal` bundle. A new bundle is a new
folder in `crates/modules/src/`: copy `fun/` (the smallest), add a marker feature for it in
`crates/modules/Cargo.toml` (`fun = []`), declare it in `lib.rs` behind that feature, and add
it to `bundles()`. Add `bundle-<name>` to both `crates/modules/Cargo.toml` and
`crates/cli/Cargo.toml`, and to `default` in each.

1. **File.** Write `crates/modules/src/<bundle>/tides.rs`: a struct that implements
   `sitroom_core::host::Module` (`init` reads the `config:` block and returns a manifest, `render`
   returns a `View`). Copy the shape of a module close to yours: `uptime.rs` for a command or
   URL check, `jira.rs` for a token API, `cpu.rs` for a graph.
2. **Feature.** In `crates/modules/Cargo.toml`, add `module-tides` with the bundle's
   marker and the module's own dependencies (`module-tides = ["personal", "dep:x"]`, or
   `"http"` for reqwest), and add it to `bundle-personal`. In `crates/cli/Cargo.toml` add
   `module-tides = ["sitroom-modules/module-tides"]`, and add `"module-tides"` to that file's
   `bundle-personal` too (its tests check `cfg(feature = "module-tides")`).
3. **Registration.** In the bundle's `mod.rs`, declare the file behind its feature
   (`#[cfg(feature = "module-tides")] pub mod tides;`) and add a `Builtin` to `MODULES`:

   ```rust
   #[cfg(feature = "module-tides")]
   Builtin {
       id: "tides",
       core: false, // true only for the system and GitHub tiles, listed first
       new: || Box::new(tides::Tides::default()),
       catalog: tides::catalog,
   },
   ```

4. **Catalog entry and demo view.** Add `pub fn catalog() -> CatalogEntry` to the file. Start
   from `super::entry(id, name, size, demo)` and fill in `description`, `tags`,
   `config_schema` (`super::schema::<Config>()`) and `requirements` (binaries, environment
   variables, hosts). The `demo` view is what the palette shows before the module is set up:
   build it with the same code `render` uses, fed with made-up data, so it can't drift from
   the real tile. For demo times use `time::demo_time(secs_ago)` so ages read the same
   whenever it is shown. A module for a token API that was never called live says
   "untested live" in its description.
5. **Tests.** Add a `#[cfg(test)] mod tests` to the file that parses a hand-written sample of
   the command output or API response and checks the view. Add the id to
   `default_build_has_every_module` in `crates/modules/src/lib.rs`; the other facade tests
   then check that the entry is complete and its demo view is valid.
6. **Check.** `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and
   `scripts/check-features.sh`.

Tokens never go in the config file or the code: read them through `token_env` /
`token_command` (see `Secret` in `crates/modules/src/common/secret.rs`).

A setting that is a file or folder path gets `#[schemars(extend("x-path" = true))]` on its field
(a string or a list of strings). Before the module starts, the runtime makes relative paths in it
start from the folder of the config file that set them, so the module only expands `~/` with
`expand_home`. `path_settings_are_marked` in `crates/modules/src/lib.rs` checks the usual names.
