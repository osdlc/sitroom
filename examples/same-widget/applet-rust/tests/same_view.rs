//! Every version of the widget in `examples/same-widget` must show the same view
//! for the same stats, and fail the same way. Each one fetches from a small
//! server on 127.0.0.1. An applet whose interpreter isn't installed is skipped;
//! CI installs them all (`setup` in .github/workflows/rust-ci.yml).

#![cfg(unix)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};
use sitroom_contract::check::{Finding, check_manifest, check_view};
use sitroom_contract::{View, Widget};
use sitroom_core::config::packages::load_package;
use sitroom_core::host::{Module, Plugin};

const STATS: &str = r#"{"at":1793000000000,"waiting":14,"workers":4,"p99_ms":182}"#;

/// Folder, and the programs it needs.
const APPLETS: &[(&str, &[&str])] = &[
    ("applet-sh", &["curl", "jq"]),
    ("applet-go", &["go"]),
    ("applet-ruby", &["ruby"]),
    ("applet-ts", &["node"]),
    ("applet-py", &["python3"]),
    ("applet-rust", &[]),
];

fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(name)
}

fn have(program: &str) -> bool {
    // `go --version` is an error, but it runs, which is all this asks.
    let Ok(out) = Command::new(program).arg("--version").output() else {
        return false;
    };
    // Older versions of Node don't run .ts files.
    program != "node"
        || String::from_utf8_lossy(&out.stdout)
            .trim_start_matches('v')
            .split('.')
            .next()
            .and_then(|major| major.parse::<u32>().ok())
            .is_some_and(|major| major >= 24)
}

/// The applets that can run here, each started by its package's `run:`. The
/// Rust one is the binary cargo built for this test.
fn applets() -> Vec<(&'static str, Plugin)> {
    let mut out = vec![];
    for (name, needs) in APPLETS {
        let package = load_package(&folder(name)).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        if !needs.iter().all(|p| have(p)) {
            eprintln!("skipped {name}: needs {}", needs.join(", "));
            continue;
        }
        if *name == "applet-go" {
            // Compiled into Go's cache first: a cold `go run` can take longer
            // than the host waits for `initialize`.
            static BUILT: std::sync::Once = std::sync::Once::new();
            BUILT.call_once(|| {
                let build = Command::new("go")
                    .args(["build", "-o", "/dev/null", "main.go"])
                    .current_dir(&package.dir)
                    .status();
                assert!(build.unwrap().success(), "go build");
            });
        }
        let argv = match *name {
            "applet-rust" => vec![env!("CARGO_BIN_EXE_queue-applet").to_string()],
            _ => package.argv(),
        };
        out.push((*name, Plugin::new(name, argv).in_dir(&package.dir)));
    }
    out
}

/// A server that sends the same reply to every request.
fn serve(status: &'static str, body: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/stats", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for sock in listener.incoming() {
            let mut sock = sock.unwrap();
            let mut request = vec![];
            let mut buf = [0; 1024];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                match sock.read(&mut buf) {
                    Ok(n) if n > 0 => request.extend_from_slice(&buf[..n]),
                    _ => break,
                }
            }
            let len = body.len();
            let _ = write!(
                sock,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n{body}"
            );
        }
    });
    url
}

fn problems(found: Vec<Finding>) -> Vec<String> {
    found
        .into_iter()
        .filter(|f| f.problem)
        .map(|f| f.text)
        .collect()
}

fn expected(warn: bool) -> View {
    serde_json::from_value(json!({
        "status": if warn { "warn" } else { "ok" },
        "summary": "Waiting 14 · Workers 4 · p99 182 ms",
        "root": { "type": "column", "children": [
            { "type": "row", "children": [
                { "type": "stat", "label": "Waiting", "value": "14" },
                { "type": "stat", "label": "Workers", "value": "4" },
                { "type": "stat", "label": "p99", "value": "182", "unit": "ms" },
            ] },
            { "type": "series", "id": "waiting", "label": "Waiting",
              "series": [{ "name": "waiting", "points": [[1793000000000_i64, 14]] }] },
        ] },
    }))
    .unwrap()
}

/// The module's settings in a level 1 example's config.yaml.
fn declarative_config(name: &str) -> Value {
    let text = std::fs::read_to_string(folder(name).join("config.yaml")).unwrap();
    let config: Value = serde_saphyr::from_str(&text).unwrap();
    config["modules"]["queue"]["config"].clone()
}

/// Runs declarative-file's script, then shows the file it wrote.
async fn file_view(test: &str, url: &str, args: &[&str]) -> (bool, View) {
    let path = std::env::temp_dir().join(format!("queue-{test}-{}.json", std::process::id()));
    let ok = Command::new("sh")
        .arg(folder("declarative-file").join("queue.sh"))
        .arg(url)
        .arg(&path)
        .args(args)
        .status()
        .unwrap()
        .success();
    let mut config = declarative_config("declarative-file");
    config["path"] = json!(path);
    let mut module = sitroom_modules::builtin("file").unwrap();
    module.init(config).await.unwrap();
    let view = module.render().await.unwrap();
    std::fs::remove_file(&path).unwrap();
    (ok, view)
}

#[tokio::test]
async fn same_view() {
    let url = serve("200 OK", STATS);
    for (warn, config) in [
        (false, json!({ "url": url })),
        // At the limit is still ok; over it is a warning.
        (false, json!({ "url": url, "warn_at": 14 })),
        (true, json!({ "url": url, "warn_at": 13 })),
    ] {
        let want = expected(warn);
        for (name, mut plugin) in applets() {
            let manifest = plugin
                .init(config.clone())
                .await
                .unwrap_or_else(|e| panic!("{name}: {e:#}"));
            assert_eq!(manifest.id, name);
            assert_eq!(problems(check_manifest(&manifest)), Vec::<String>::new());
            let view = plugin
                .render()
                .await
                .unwrap_or_else(|e| panic!("{name}: {e:#}"));
            assert_eq!(problems(check_view(&view)), Vec::<String>::new());
            assert_eq!(view, want, "{name}");
        }
        let mut builtin = queue_builtin::Queue::default();
        builtin.init(config).await.unwrap();
        assert_eq!(builtin.render().await.unwrap(), want, "builtin-rust");
    }
    if have("curl") && have("jq") {
        assert_eq!(file_view("ok", &url, &[]).await, (true, expected(false)));
        let warned = file_view("warn", &url, &["13"]).await;
        assert_eq!(warned, (true, expected(true)));
    }
}

/// A fraction is kept, and a whole number shows as one however the JSON
/// writes it (Python's `json.dumps` writes a float as 182.0).
#[tokio::test]
async fn numbers_show_the_same() {
    for (body, p99) in [
        (
            r#"{"at":1793000000000,"waiting":14,"workers":4,"p99_ms":182.5}"#,
            "182.5",
        ),
        (
            r#"{"at":1793000000000.0,"waiting":14.0,"workers":4,"p99_ms":1e3}"#,
            "1000",
        ),
    ] {
        let url = serve("200 OK", body);
        let want = format!("Waiting 14 · Workers 4 · p99 {p99} ms");
        let mut http = declarative_config("declarative-http");
        http["url"] = json!(url);
        let mut modules: Vec<(&str, Box<dyn Module>, Value)> = vec![
            ("http", sitroom_modules::builtin("http").unwrap(), http),
            (
                "builtin-rust",
                Box::new(queue_builtin::Queue::default()),
                json!({ "url": url }),
            ),
        ];
        for (name, plugin) in applets() {
            modules.push((name, Box::new(plugin), json!({ "url": url })));
        }
        for (name, mut module, config) in modules {
            module.init(config).await.unwrap();
            assert_eq!(module.render().await.unwrap().summary, want, "{name}");
        }
        if have("curl") && have("jq") {
            assert_eq!(file_view("numbers", &url, &[]).await.1.summary, want);
        }
    }
}

/// `fields` can't draw a chart or set a status: that version is the others'
/// row of stats.
#[tokio::test]
async fn the_http_version_is_the_stats_without_the_chart() {
    let mut config = declarative_config("declarative-http");
    config["url"] = json!(serve("200 OK", STATS));
    let mut module = sitroom_modules::builtin("http").unwrap();
    module.init(config).await.unwrap();
    let view = module.render().await.unwrap();
    let full = expected(false);
    let Widget::Column { children } = full.root else {
        panic!("a column")
    };
    assert_eq!(view.root, children[0]);
    assert_eq!(view.summary, full.summary);
}

#[tokio::test]
async fn an_unreadable_queue_is_an_error() {
    // A whole number too long for a float.
    let endless = format!(
        r#"{{"at":1793000000000,"waiting":1{},"workers":4,"p99_ms":182}}"#,
        "0".repeat(400)
    );
    // A port nothing listens on: bound, then let go.
    let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr();
    for url in [
        format!("http://{}/stats", closed.unwrap()),
        serve("500 Internal Server Error", STATS),
        serve("200 OK", "not json"),
        serve("200 OK", r#"{"at":1793000000000,"waiting":14}"#),
        serve(
            "200 OK",
            r#"{"at":1793000000000,"waiting":true,"workers":4,"p99_ms":182}"#,
        ),
        serve(
            "200 OK",
            r#"{"at":1793000000000,"waiting":1e400,"workers":4,"p99_ms":182}"#,
        ),
        serve(
            "200 OK",
            r#"{"at":1793000000000.5,"waiting":14,"workers":4,"p99_ms":182}"#,
        ),
        serve(
            "200 OK",
            r#"{"at":1e20,"waiting":14,"workers":4,"p99_ms":182}"#,
        ),
        serve("200 OK", endless.leak()),
    ] {
        let message = format!("can't read the queue stats from {url}");
        for (name, mut plugin) in applets() {
            plugin.init(json!({ "url": url })).await.unwrap();
            let err = plugin.render().await.expect_err(name).to_string();
            assert_eq!(err, format!("{message} (code -32001)"), "{name}");
        }
        let mut builtin = queue_builtin::Queue::default();
        builtin.init(json!({ "url": url })).await.unwrap();
        assert_eq!(builtin.render().await.unwrap_err().to_string(), message);
        if have("curl") && have("jq") {
            // A file can't fail, so its view says it.
            let (ok, view) = file_view("error", &url, &[]).await;
            assert!(!ok);
            assert_eq!(view.status, sitroom_contract::Status::Error);
            assert_eq!(view.summary, message);
        }
    }
}

#[tokio::test]
async fn a_bad_config_is_refused() {
    let url = "http://127.0.0.1:9/stats";
    let no_url = "set `url` to an http(s) URL";
    let not_a_number = "`warn_at` must be a number";
    for (config, message) in [
        (Value::Null, no_url),
        (json!("x"), "the config must be a mapping"),
        (json!([1]), "the config must be a mapping"),
        (json!(false), "the config must be a mapping"),
        (json!({ "url": 5 }), no_url),
        (json!({ "url": "ftp://example.com" }), no_url),
        (
            json!({ "url": url, "warn_ta": 5, "color": 1 }),
            "unknown settings: color, warn_ta",
        ),
        (json!({ "url": url, "warn_at": "many" }), not_a_number),
        (json!({ "url": url, "warn_at": true }), not_a_number),
        (json!({ "url": url, "warn_at": null }), not_a_number),
    ] {
        for (name, mut plugin) in applets() {
            if name == "applet-py" && config == json!(false) {
                continue; // the Python SDK reads `false` as no config
            }
            let err = plugin.init(config.clone()).await.expect_err(name);
            let want = format!("{message} (code -32002)");
            assert_eq!(err.to_string(), want, "{name}: {config}");
        }
        // Its messages are serde's, as for every built-in.
        let mut builtin = queue_builtin::Queue::default();
        assert!(builtin.init(config).await.is_err());
    }
}

#[test]
fn copies_and_demos_are_current() {
    let root = folder("../..");
    for (copy, original) in [
        (
            "applet-ts/sitroom-plugin.ts",
            "sdk/typescript/sitroom-plugin.ts",
        ),
        (
            "applet-py/sitroom_plugin.py",
            "sdk/python/sitroom_plugin.py",
        ),
    ] {
        assert!(
            std::fs::read(folder(copy)).unwrap() == std::fs::read(root.join(original)).unwrap(),
            "{copy} differs from {original}: copy it again"
        );
    }
    let demo = expected(false);
    for (name, _) in APPLETS {
        let package = load_package(&folder(name)).unwrap();
        assert_eq!(package.package.demo, demo, "{name}");
    }
    assert_eq!(queue_builtin::catalog().demo, demo);
}
