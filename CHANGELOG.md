# Changelog

Sitroom is pre-1.0: the config format, the module contract and the CLI can still change
between minor versions. 0.4.0 is the first public release. The earlier versions were not
released on their own; they record the stages the project was built in.

## Unreleased

- **API levels written down.** [docs/api-levels.md](docs/api-levels.md) says, for each way to add a
  tile, what the host guarantees, what you must do, what it costs and when it is planned to become
  stable. It also has the one list of what is not built yet.
- **One widget at every level.** [examples/same-widget](examples/same-widget/README.md) has the same
  job queue widget as config only, in shell, Go, Ruby, TypeScript, Python and Rust, and as a
  built-in module, with a table comparing them.
- **A plugin with another major contract version is refused**, as the contract always said. Before,
  the host ran it anyway and only `sitroom plugin-check` reported it.
- **Stability tiers shown.** Each doc for something you can depend on (the contract, plugins,
  the CLI, config and dashboards, the marketplace, the desktop app, the SDKs) opens with its tier
  from the [roadmap](docs/roadmap.md#stability-tiers); before 1.0 that is experimental.
  Catalog entries have a `stability` field (`published`, `experimental` or `internal`;
  `experimental` when left out), shown by `sitroom widgets` (a new column), the web view's
  "Add component" list and add dialog, and the native app's add dialog. Search by tier with
  `sitroom widgets --stability <tier>`, `GET /api/catalog?stability=<tier>` or the web list's
  tier buttons. The site explains the tiers on its home page, shows each widget's tier and
  filters the widget registry by tier (`?tier=`).
- **A first screen that says what to do.** The built-in demo (no config file yet, and the
  starter template for a new dashboard) opens on "start here": the keys, the terminal and
  browser views, and how to make your own. The second screen, "system", shows this machine:
  CPU, memory, network, disks, GPU, processes and uptime checks. The showcase screens follow;
  the "live" and "github" screens are gone (their tiles are on "system" and "agents").
- **`note`: fixed text from the config.** A built-in module in the system bundle:
  `config: { text: ..., title: ... }`, in markdown.
- **Markdown in text widgets is full markdown.** Was `**bold**` and `` `code` `` only; now
  CommonMark and GFM (headings, lists, task lists, quotes, tables, links), with Obsidian's
  wikilinks, callouts and `==highlights==`. Single line breaks are kept, as before. The web view
  renders it with `@osdlc/markdown-render`, loaded with the first markdown tile; the terminal
  view and the native app read it with comrak and show a link's URL after its text. A module
  whose text has `#`, `-` or `1.` at the start of a line now gets a heading or a list, and
  HTML tags are hidden in every view (`Vec<String>` shows as `Vec`: put it in backticks). When
  `textfile`, `http` or `file` cut a markdown text short, the `…` goes after a blank line, so it
  isn't joined to the last list item.

- **Linux packages and static builds.** The release adds static `-linux-musl` archives, which run
  on any Linux (Alpine and old glibc included), and `.deb`, `.rpm` and Alpine `.apk` packages
  made from them. The install script picks the static build when the system has no glibc 2.35
  or later. `cargo binstall sitroom` downloads the release archive instead of compiling.
- **Choose a dashboard at startup.** With no `--dashboard`, the saved dashboard named `default`
  is opened when there is one (`--no-dashboard` skips it). `sitroom` with no command, in a
  terminal, lists the saved dashboards and opens your choice in the TUI; `tui --pick` and
  `serve --pick` do the same. In the list, `e` opens the screen editor in the browser
  (`serve`) or the file in `$EDITOR` (`tui`), and **+ new dashboard** makes one. The TUI lists them on `d` to switch while it runs, and
  `sitroom dashboards list --json` prints them for scripts. Before, `sitroom` with no command
  printed the usage and exited 2; without a terminal it still exits 2.
- **Starter template.** A new dashboard can start from the starter template (the demo's
  screens for now), as well as blank or a copy: in the list above and in **+ New** in the web
  view and the apps. In the module contract, `create_dashboard` takes `from: "blank" | "copy" |
  "starter"` instead of `copy: bool`.
- **Install script.** `curl -fsSL https://osdlc.github.io/sitroom/install.sh | sh` installs `sitroom` and `sit`
  from the latest release into `~/.local/bin`, after checking `SHA256SUMS` (`--version`, `--to`).
- **No more moving the old folders.** 0.9.0 moved `~/.config/dashboard` and the data folder to
  `sitroom/` on first run. That is gone: sitroom keeps no code for names or formats it no
  longer uses. Move them yourself if you skipped 0.9.0.
- **Recorded benchmarks and a size limit.** `bench/results/` has one full run, with its machine and
  commit, and the docs quote it. CI fails when the binary outgrows `bench/size-budget.tsv`, and
  `bench/scale.py` measures 50 and 100 tiles at once.

## 0.9.0

- **Renamed to sitroom** (was `dashboard`): the command, the crates, the repository
  (osdlc/sitroom), the `SITROOM_*` environment variables (were `DASHBOARD_*`), `.sitroom.yaml`
  (was `.dashboard.yaml`), `sitroom-plugin.yaml` (was `dashboard-plugin.yaml`) and the SDK files.
  The config and data folders move to `sitroom/` on first run; rename project files, plugin
  packages and environment variables yourself.
- **On crates.io.** `cargo install sitroom` installs `sitroom` and `sit`. The six crates are
  published together at the same version (docs/releasing.md).
- **Prebuilt binaries and Homebrew.** The GitHub Release has `sitroom` and `sit` for macOS and
  Linux (arm64 and x86-64) as `.tar.gz` archives with `SHA256SUMS`; `brew install
  osdlc/tap/sitroom` installs them. The macOS binaries are not signed or notarized.
- **Six crates instead of nineteen.** `sitroom-core` is the config, the host and the CLI
  conventions (was `sitroom-config`, `sitroom-host`, `sitroom-cli-kit`). `sitroom-modules` holds
  every bundle, the runtime and the cswap plugin (was `sitroom-modules-*`, `sitroom-runtime`,
  `sitroom-cswap`), each bundle a folder in `crates/modules/src/`. The `bundle-*` and `module-*`
  features are unchanged; cswap is now `module-cswap`, in the agents bundle.
- **`sit`, the short command.** `cargo install` now puts `sit` beside `sitroom`; it runs
  `sitroom` with the same arguments, so `sit serve` is `sitroom serve`.
- **Clock face and display widgets:** `clock_face` is an analog dial (hour, minute and optional
  second hand) and `display` is one value as large as the tile allows, with a block font in the
  TUI. Any module can use them; the clock uses both in its new styles.
- **Clock styles:** `style: column | table | analog | digital` beside the default `row`. `table` is
  a world clock with each zone's UTC offset, hours from the first zone, and working hours, day or
  night; `analog` draws a dial per zone and `digital` shows each time as big text. Native only: the
  `clock-ts` and `clock-py` benchmark copies keep the `row` style.
- **New dashboard and Save as.** **+ New** and **Save as…** next to the title (web view and
  desktop app) save a new dashboard file and open it: **Blank** starts with one empty screen in
  the screen editor, **Copy of current** copies the file in use, comments included. A name in use
  is refused.
- **Native app (experimental).** `sitroom-native` (`apps/native`) draws the dashboard with
  GPUI, with no web server or webview, as a window, `--ambient`, wallpaper or screensaver. New
  `native:` settings: `fps` (default 30) caps how often it draws, and `animations: false` shows
  new values without motion. See `docs/desktop.md` and `docs/planning/decisions/D-0001-native-renderer.md`.
- **`series` takes negative values and a fitted scale.** The chart no longer clamps to 0: the
  bottom is `y_min`, else 0 or the lowest value, and a faint zero line shows when the scale spans
  zero (`area` fills to it, `bars` grow from it). `fit: true` scales to the data's own range, for
  prices. Several lines are named in the legend in their colors, and small percentages keep one
  decimal ("-1.2%"). Charts with no negative values draw as before.

## 0.8.0

- **Layout that fits the tile.** A tile's size sets its rows in the TUI and its height in the web
  view, and the view is fitted to it. Text is cut with "…" at the edge (wide characters count as
  two cells). Tables drop columns by an optional `priority` when they're too narrow. A list that
  would only show "+N more" is left out, and its heading gives its room to the section.
- **Pie widget:** slices with label, value and status; pie or donut, with a legend. In the TUI and
  the web view, and inline in table cells.
- **Color themes:** one token set in the contract, used by both the TUI and the web view. Widgets
  take a `tone` for a fixed color.
- **Building blocks:** an example view for every widget type, and some that combine them, checked
  by a test.
- **`http` built-in:** polls a URL and shows a view, picked JSON values (JSON Pointer) or text.
  Sends `If-None-Match` and reuses the last view on a 304. Tokens come from an env var or a
  command, never from the config file.
- **`file` built-in:** the same for a local file. Watches the file by default and falls back to
  polling when watching isn't available.
- **Push modules can report errors;** the tile keeps its last good view, marked stale.
- **A hands-on tutorial** (`docs/tutorial.md`), from the demo to a dashboard and a widget of your
  own.
- **CLI:** `sitroom --version`; `--help` lists every exit code; config errors name the file the
  mistake is in; built-in module paths are relative to the config file that set them.
- **Fixes:**
  - a tile that has never loaded shows its error, not "stale";
  - a column inside a column gets the rows its children need;
  - plugin install and remove say "cancelled" when the answer is no.

## 0.7.0

- **Desktop app** (`apps/desktop`, Tauri 2): window, wallpaper and screensaver modes and a tray
  icon. On macOS the screensaver window sits above the menu bar and Dock. There is also an
  experimental macOS `.saver`.
- **Ambient mode** in the web view (`?mode=ambient`): no header or editor, large type, every
  screen rotating, nothing to click.
- **The config runtime moved into its own crate** (`sitroom-runtime`), shared by the CLI and the
  desktop app.
- **Processes and signals:**
  - plugins and the codex app-server run in their own process group on Unix, and stopping one
    stops the whole group;
  - `token_command` gets 30 s and is killed if it hangs;
  - stop cleanly on SIGHUP, and on signals during start-up.
- **Modules start at the same time** on start and reload.
- **Fixes:**
  - disk rates count each device once;
  - network totals leave out VPN tunnels and container bridges;
  - a stopped tile's last view is sent once more, marked stale;
  - an empty `modules:` or `screens:` in a config layer changes nothing;
  - Todoist due times in a fixed time zone show in local time.

## 0.6.0

- **Catalog in the web editor:** the add list is a searchable catalog (built-ins, installed
  packages and a cached marketplace index) with tag filters. Picking an entry shows its demo view
  and the settings it needs.
- **Keyboard focus** on tiles and their items in the TUI and the web view; Enter opens links.
- **Marketplace, local first:** `sitroom plugin install`, `list`, `update`, `remove` and `pack`.
- **Saved dashboards and config layers:** `--dashboard`, `dashboards list`, `import`, `export`,
  and a project `.sitroom.yaml`. A project file must be trusted with `sitroom trust` before it
  is used. `trust` and `import` list the programs a config would run.
- **Web dashboard switcher,** and config layers shown in settings.
- **CLI conventions:**
  - fixed exit codes (2 usage, 22 missing tool, 23–25 service errors);
  - a single `sitroom: message` error line with a hint;
  - `--json` documents for every command.
- **Safer config writes:**
  - writes from the web view and the TUI are compare-and-swap, so a change based on an older file
    is refused;
  - the trust list and the serve record are written atomically.
- **Web sign-in:** a one-time boot token in the opened URL is traded for a session token. The
  server checks the Host header as well as the Origin.
- **Windows support:**
  - plugin programs are resolved through PATHEXT, `.cmd` shims and `py -3`;
  - process trees end with job objects;
  - cmdrunner and codex work on Windows;
  - `docs/windows.md` covers what differs.

## 0.5.0

A large set of widgets, most of them built in and grouped in feature-gated bundles.

- **System:** gpu, battery, textfile, cmdrunner, security.
- **Dev:** git (branch, ahead/behind, changes per repository).
- **Ops:**
  - built in: docker, kubernetes, ipinfo, Pi-hole, Transmission;
  - Python plugin packages: Datadog, New Relic, PagerDuty, Opsgenie, Sentry, Rollbar, Airbrake,
    UptimeRobot, DigitalOcean, Zendesk and Healthchecks.io.
- **Fun:** clock, hackernews, feedreader (RSS and Atom), subreddit, dev.to, mempool, crypto prices,
  sports scores.
- **Personal:** weather (Open-Meteo), calendar (ICS feeds with recurrence rules), todo, lunar,
  org-agenda, markdown-tasks (Obsidian Tasks and Dataview formats), todo-txt, taskwarrior, sdlc.
- **Agents:** cursor, antigravity, gemini, opencode and pi usage.
- **Dev plugin packages:** GitLab, GitLab to-dos, Gerrit, Azure DevOps, CircleCI, Buildkite,
  Jenkins, Asana, Todoist and Trello.
- **Shared token helper:** token-API plugins share one helper (`apitoken.py`). It runs
  `token_command` once with no stdin and never puts command output in errors.
- **Native and plugin versions side by side:** clock, textfile, git, docker, hackernews, weather,
  feedreader and battery also come as TypeScript and Python plugins in `plugins/ext`. Tests check
  that all three give the same view. There is a harness in `bench/` to compare them.
- **Example configs** in `examples/widgets/`, and `examples/try.yaml` with every bundle.

## 0.4.0

First public release.

- **Catalog entries:** every built-in module has metadata (description, tags, settings) and a demo
  view. `sitroom widgets` lists them.
- **Plugin packages** (`sitroom-plugin.yaml`): `package:` in the config runs one, and
  `sitroom config` reports missing or broken packages.
- **Only the modules the config names run;** built-ins are no longer on by default.
- **TypeScript and Python plugin SDKs,** with contract types generated from the Rust types.
  `sitroom plugin new --lang ts|py` scaffolds a plugin.
- **Feature-gated bundles:** built-in modules are split into bundle crates, so a binary can
  include only what it needs.
- **`demo: true`** on a module shows its catalog demo view instead of running it.
- **`serve`** opens the browser by default; `serve --detach` runs it in the background, with `stop`
  and `status`.
- **License:** MIT OR Apache-2.0.

## 0.3.0

- **Stdio plugins** (JSON-RPC 2.0, newline-delimited); cswap is bundled as
  `sitroom plugin cswap`.
- **GitHub PR and issue modules** (via `gh`); Jira, Linear and Forgejo modules. Tokens come from
  env vars or a `token_command`.
- **A demo module** with `examples/demo.yaml`, shown by default when there is no config file.
- **TUI:**
  - mouse support;
  - double-click a tile for fullscreen;
  - the page scrolls when tiles don't fit.
- **Web:**
  - screen editor (create, rename and delete screens; add, resize, reorder and remove tiles);
  - smooth transitions;
  - compact density.
- **Hover** outlines the tile and the clickable row in both renderers.
- **Log widget,** and a log module that tails a file.
- **Uptime checks** with a status strip.
- **Agent usage:** codex (live limits from the codex app-server) and copilot.
- **Builds and tooling:**
  - a size-optimized build profile (`cargo build --profile small`);
  - `sitroom plugin-check` runs a plugin like the host does and checks what it sends;
  - example plugins in several languages.

## 0.2.0

- **Refresh:** config can override a module's refresh period, down to the module's minimum.
- **Multiple screens** with tabs, and a help screen, in the TUI and the web view.
- **The host keeps series history;** modules send only new samples.
- **Richer charts:**
  - area, heat and mirrored graphs and braille charts;
  - meter grid and bar list.
- **The system tile split** into cpu, memory, network, disk and processes modules.
- **Automatic screen rotation.**
- **Hot reload:** config changes restart only the modules that changed.
- **Settings screen;** the theme can be changed from the UI, and the config opened in `$EDITOR`.

## 0.1.0

- **The module contract:**
  - typed views of semantic widgets (stat, gauge, series, list, table, text and more);
  - declared commands that only run after the user approves them.
- **The host,** a sysperf module, a terminal UI (ratatui) and a web view (Vue, embedded in the
  binary).
- **YAML config;** light, dark and auto themes.
- **cswap as the first plugin.**
