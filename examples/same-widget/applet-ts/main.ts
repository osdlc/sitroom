// Level 2, applet: with the TypeScript SDK (sitroom-plugin.ts beside this file).
//
//   sitroom plugin-check --plugin-config '{"url":"http://127.0.0.1:8099/stats"}' -- node main.ts

import { configError, liveSeries, serve, upstreamError, withDefaults } from "./sitroom-plugin.ts";

let config = { url: "", warn_at: 100 };

async function fetchStats(): Promise<Record<"at" | "waiting" | "workers" | "p99_ms", number>> {
  try {
    const response = await fetch(config.url, { signal: AbortSignal.timeout(10_000) });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const stats = await response.json();
    const numbers = [stats.waiting, stats.workers, stats.p99_ms];
    if (!Number.isInteger(stats.at) || Math.abs(stats.at) >= 9e15 || !numbers.every(Number.isFinite)) {
      throw new Error("a number is missing or wrong");
    }
    return stats;
  } catch (err) {
    console.error(err); // sitroom's log
    throw upstreamError(`can't read the queue stats from ${config.url}`);
  }
}

serve({
  manifest: {
    id: "applet-ts",
    name: "Queue",
    refresh: { mode: "poll", interval_ms: 5000, min_interval_ms: 1000 },
    layout: { size: "medium" },
  },
  init(user) {
    config = withDefaults(user, config);
    if (!/^https?:\/\//.test(config.url)) throw configError("set `url` to an http(s) URL");
    if (!Number.isFinite(config.warn_at)) throw configError("`warn_at` must be a number");
  },
  async render() {
    const { at, waiting, workers, p99_ms } = await fetchStats();
    return {
      status: waiting > config.warn_at ? "warn" : "ok",
      summary: `Waiting ${waiting} · Workers ${workers} · p99 ${p99_ms} ms`,
      root: {
        type: "column",
        children: [
          {
            type: "row",
            children: [
              { type: "stat", label: "Waiting", value: `${waiting}` },
              { type: "stat", label: "Workers", value: `${workers}` },
              { type: "stat", label: "p99", value: `${p99_ms}`, unit: "ms" },
            ],
          },
          liveSeries({ id: "waiting", label: "Waiting" }, { waiting }, at),
        ],
      },
    };
  },
});
