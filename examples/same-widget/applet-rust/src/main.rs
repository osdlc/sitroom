//! Level 2, applet: Rust with the contract's own types, so a view that
//! doesn't match the contract doesn't compile.
//!
//! ```sh
//! cargo build --release -p queue-applet
//! sitroom plugin-check --plugin-config '{"url":"http://127.0.0.1:8099/stats"}' -- target/release/queue-applet
//! ```

use std::io::{BufRead, Write};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use sitroom_contract::rpc::{
    InitializeParams, InitializeResult, Message, Request, Response, RpcError, error_code, method,
};
use sitroom_contract::{
    CONTRACT_VERSION, LayoutHints, Manifest, Refresh, SeriesData, Size, Status, View, Widget,
};

struct Config {
    url: String,
    warn_at: f64,
}

/// Read by hand, not with `#[derive(Deserialize)]`, so the messages are ones
/// to show a user.
fn read_config(config: serde_json::Value) -> Result<Config, String> {
    let user = match config {
        serde_json::Value::Null => Default::default(),
        serde_json::Value::Object(user) => user,
        _ => return Err("the config must be a mapping".into()),
    };
    let unknown: Vec<&str> = user
        .keys()
        .map(String::as_str)
        .filter(|k| !["url", "warn_at"].contains(k))
        .collect();
    if !unknown.is_empty() {
        return Err(format!("unknown settings: {}", unknown.join(", ")));
    }
    let url = user.get("url").and_then(|v| v.as_str()).unwrap_or("");
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("set `url` to an http(s) URL".into());
    }
    let warn_at = match user.get("warn_at") {
        None => 100.0,
        Some(v) => v.as_f64().ok_or("`warn_at` must be a number")?,
    };
    Ok(Config {
        url: url.into(),
        warn_at,
    })
}

#[derive(Deserialize)]
struct Stats {
    at: f64,
    waiting: f64,
    workers: f64,
    p99_ms: f64,
}

struct Queue {
    config: Config,
    client: reqwest::blocking::Client,
}

fn error(code: i64, message: String) -> RpcError {
    RpcError {
        code,
        message,
        data: None,
    }
}

fn initialize(params: Option<serde_json::Value>) -> Result<Queue, RpcError> {
    let invalid = |message: String| error(error_code::CONFIG_INVALID, message);
    let params: InitializeParams =
        serde_json::from_value(params.unwrap_or_default()).map_err(|e| invalid(e.to_string()))?;
    let config = read_config(params.config).map_err(invalid)?;
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| invalid(e.to_string()))?;
    Ok(Queue { config, client })
}

fn manifest() -> Manifest {
    Manifest {
        id: "applet-rust".into(),
        name: "Queue".into(),
        contract_version: CONTRACT_VERSION.into(),
        refresh: Refresh::Poll {
            interval_ms: 5000,
            min_interval_ms: Some(1000),
        },
        layout: LayoutHints {
            size: Size::Medium,
            priority: 0,
            min_size: None,
        },
        commands: vec![],
        config_schema: None,
    }
}

impl Queue {
    fn fetch(&self) -> Result<Stats> {
        let response = self.client.get(&self.config.url).send()?;
        let stats: Stats = response
            .error_for_status()?
            .json()
            .context("not queue stats")?;
        ensure!(
            stats.at.fract() == 0.0 && stats.at.abs() < 9e15,
            "`at` is not a time in whole milliseconds"
        );
        Ok(stats)
    }

    fn render(&self) -> Result<View, RpcError> {
        let stats = self.fetch().map_err(|e| {
            eprintln!("{e:#}"); // sitroom's log
            error(
                error_code::UPSTREAM_UNAVAILABLE,
                format!("can't read the queue stats from {}", self.config.url),
            )
        })?;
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

fn to_value(v: impl serde::Serialize) -> Result<serde_json::Value, RpcError> {
    serde_json::to_value(v).map_err(|e| error(-32603, e.to_string()))
}

fn answer(queue: &mut Option<Queue>, req: Request) -> Result<serde_json::Value, RpcError> {
    match req.method.as_str() {
        method::INITIALIZE => {
            *queue = Some(initialize(req.params)?);
            to_value(InitializeResult {
                manifest: manifest(),
            })
        }
        method::VIEW_RENDER => match queue {
            Some(queue) => to_value(queue.render()?),
            None => Err(error(-32603, "view/render before initialize".into())),
        },
        method::SHUTDOWN => Ok(serde_json::Value::Null),
        other => Err(error(
            error_code::METHOD_NOT_FOUND,
            format!("unknown method {other}"),
        )),
    }
}

fn main() -> Result<()> {
    let mut queue = None;
    let mut stdout = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        match serde_json::from_str(&line?) {
            Ok(Message::Request(req)) => {
                let id = req.id;
                let (result, error) = match answer(&mut queue, req) {
                    Ok(result) => (Some(result), None),
                    Err(error) => (None, Some(error)),
                };
                let response = Response {
                    jsonrpc: "2.0".into(),
                    id,
                    result,
                    error,
                };
                writeln!(stdout, "{}", serde_json::to_string(&response)?)?;
                stdout.flush()?;
            }
            Ok(Message::Notification(n)) if n.method == method::EXIT => break,
            Ok(_) => {}
            Err(err) => eprintln!("not a JSON-RPC message: {err}"),
        }
    }
    Ok(())
}
