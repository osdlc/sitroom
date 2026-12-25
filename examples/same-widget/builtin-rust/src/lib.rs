//! Built-in module: the queue widget as a Rust [`Module`], which runs inside
//! sitroom's own process.
//!
//! This one is an example and is in no bundle, so the `sitroom` binary doesn't
//! have it. A real one is a file in `crates/modules/src/<bundle>/`, registered
//! as docs/modules.md describes ("Adding a module to a bundle").

use anyhow::{Context, Result, bail, ensure};
use schemars::JsonSchema;
use serde::Deserialize;
use sitroom_contract::{CatalogEntry, Manifest, SeriesData, Size, Status, View, Widget};
use sitroom_core::host::Module;
use sitroom_modules::common::http::{self, Client};
use sitroom_modules::common::{entry, manifest, schema, strings};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct Config {
    /// The URL that returns the queue's stats.
    url: String,
    /// More jobs waiting than this is a warning.
    warn_at: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            url: String::new(),
            warn_at: 100.0,
        }
    }
}

#[derive(Deserialize)]
struct Stats {
    at: f64,
    waiting: f64,
    workers: f64,
    p99_ms: f64,
}

/// Shows a job queue's length, workers and p99 latency.
#[derive(Default)]
pub struct Queue {
    config: Config,
    client: Option<Client>,
}

impl Queue {
    async fn fetch(&self) -> Result<Stats> {
        let client = self.client.as_ref().context("not started")?;
        let response = client.get(&self.config.url).send().await?;
        let stats: Stats = http::check(response).await?.json().await?;
        ensure!(
            stats.at.fract() == 0.0 && stats.at.abs() < 9e15,
            "`at` is not a time in whole milliseconds"
        );
        Ok(stats)
    }
}

#[async_trait::async_trait]
impl Module for Queue {
    async fn init(&mut self, config: serde_json::Value) -> Result<Manifest> {
        if !config.is_null() {
            self.config = serde_json::from_value(config)?;
        }
        if !self.config.url.starts_with("http://") && !self.config.url.starts_with("https://") {
            bail!("set `url` to an http(s) URL");
        }
        self.client = Some(http::client()?);
        Ok(manifest("queue", "Queue", 5000, 1000, Size::Medium, 0))
    }

    async fn render(&mut self) -> Result<View> {
        let stats = self
            .fetch()
            .await
            .with_context(|| format!("can't read the queue stats from {}", self.config.url))?;
        Ok(view(&stats, self.config.warn_at))
    }
}

fn view(stats: &Stats, warn_at: f64) -> View {
    let stat = |label: &str, value: f64, unit: Option<&str>| Widget::Stat {
        label: label.into(),
        value: value.to_string(),
        unit: unit.map(Into::into),
        delta: None,
        status: None,
    };
    let Stats {
        at,
        waiting,
        workers,
        p99_ms,
    } = *stats;
    View {
        status: if waiting > warn_at {
            Status::Warn
        } else {
            Status::Ok
        },
        summary: format!("Waiting {waiting} · Workers {workers} · p99 {p99_ms} ms"),
        root: Widget::Column {
            children: vec![
                Widget::Row {
                    children: vec![
                        stat("Waiting", waiting, None),
                        stat("Workers", workers, None),
                        stat("p99", p99_ms, Some("ms")),
                    ],
                },
                Widget::Series {
                    label: "Waiting".into(),
                    unit: None,
                    y_max: None,
                    y_min: None,
                    fit: false,
                    id: Some("waiting".into()),
                    history: None,
                    style: Default::default(),
                    color: Default::default(),
                    mirrored: false,
                    format: Default::default(),
                    series: vec![SeriesData {
                        name: "waiting".into(),
                        points: vec![(at as i64, waiting)],
                        tone: None,
                    }],
                },
            ],
        },
    }
}

/// Catalog entry for this module. The demo goes through the code `render` uses.
pub fn catalog() -> CatalogEntry {
    let demo = Stats {
        at: 1_793_000_000_000.0,
        waiting: 14.0,
        workers: 4.0,
        p99_ms: 182.0,
    };
    CatalogEntry {
        description: "A job queue's length, workers and p99 latency.".into(),
        tags: strings(&["example", "queue"]),
        config_schema: schema::<Config>(),
        ..entry("queue", "Queue", Size::Medium, view(&demo, 100.0))
    }
}
