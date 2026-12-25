# Level 1: the `http` built-in

**What you get:** a tile from a URL that returns JSON, with config only. `fields` picks each number out
with a JSON Pointer, a path such as `/queue/waiting`.

**What it costs:** no process and no code. `fields` shows numbers side by side and nothing else: no
chart, and the tile stays green however long the queue is. If you can change what the URL returns, have
it return a whole view and drop `fields`; then it can show anything.

When the URL can't be read, the tile keeps its last numbers, marked stale.

[All versions compared](../README.md)
