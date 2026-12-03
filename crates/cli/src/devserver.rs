//! Local development server: serves the user interface from `crates/app/ui` and answers `/api/<command>`
//! like the desktop app. Listens on 127.0.0.1 only; there are no file dialogs here.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub fn serve(port: u16, ui: PathBuf, library: PathBuf) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!(
        "User interface: http://127.0.0.1:{port}/  (folder {}, data library {})",
        ui.display(),
        library.display()
    );
    // One request per thread: during a long calculation the user interface must be able to
    // poll the progress and send the cancellation.
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let (ui, library) = (ui.clone(), library.clone());
        std::thread::spawn(move || {
            if let Err(e) = handle(stream, &ui, &library) {
                eprintln!("Request failed: {e}");
            }
        });
    }
    Ok(())
}

fn handle(mut stream: TcpStream, ui: &Path, library: &Path) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or("/").to_string());
    let mut length = 0usize;
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h)? == 0 || h == "\r\n" {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                length = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;

    let (status, ctype, out): (&str, &str, Vec<u8>) = if method == "POST" && target.starts_with("/api/") {
        let args: Value = serde_json::from_slice(&body).unwrap_or(json!({}));
        match call(&target[5..], &args, library) {
            Ok(v) => ("200 OK", "application/json", v.to_string().into_bytes()),
            Err(e) => (
                "400 Bad Request",
                "application/json",
                error_body(&e).to_string().into_bytes(),
            ),
        }
    } else {
        let rel = target.split('?').next().unwrap_or("/").trim_start_matches('/');
        let rel = if rel.is_empty() { "index.html" } else { rel };
        let file = ui.join(rel);
        match (rel.contains(".."), std::fs::read(&file)) {
            (false, Ok(data)) => ("200 OK", content_type(&file), data),
            _ => ("404 Not Found", "text/plain", b"not found".to_vec()),
        }
    };
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {ctype}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", out.len())?;
    stream.write_all(&out)
}

fn content_type(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("md") => "text/markdown",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}

/// #171: Answer to a failed command: German text, code and parameters of the message (the user interface translates it).
fn error_body(e: &engine::message::Message) -> Value {
    json!({ "error": e.text(), "code": e.code(), "params": e.params() })
}

/// #142: the calculation commands are answered by the same dispatcher that the desktop app's contract test checks
/// (`engine::dispatch`); without a plan file, relative paths start in the working directory.
fn call(cmd: &str, args: &Value, library: &Path) -> Result<Value, engine::message::Message> {
    match cmd {
        "beta_status" | "beta_activate" => beta(cmd, args),
        "mcpb_status" => Ok(mcpb_status(args)),
        "mcpb_install" => Ok(Value::Null),
        _ => engine::dispatch::call(cmd, args, library, &std::env::current_dir().unwrap_or_default()),
    }
}

/// #270/AK4: The development server needs no activation (`beta_status`: not required). The test access `#beta` of the
/// user interface behaves like an app without an activation; `beta_activate` then checks with the test key and saves
/// nothing.
fn beta(cmd: &str, args: &Value) -> Result<Value, engine::message::Message> {
    use engine::beta;
    let status = match cmd {
        "beta_activate" => {
            let token = args.get("token").and_then(Value::as_str).unwrap_or_default();
            let claims = beta::redeem(token, Some(&beta::test_key()), &beta::today())?;
            let activation = beta::Activation {
                token: token.into(),
                activated: beta::today(),
            };
            beta::Status::activated(&claims, &activation)
        }
        _ => beta::Status {
            required: false,
            active: true,
            who: None,
            id: None,
            activated: None,
        },
    };
    Ok(serde_json::to_value(status).expect("serialisable"))
}

/// #384: The development server has no data folder of the app and no bundle: the test access `#mcpb=<n>` of the user
/// interface passes the recorded number as `api` (absent: no record), `#mcpbv=<v>` the recorded version as `version`
/// (#412); the decision is the same as in the app. It
/// offers a package, and «installing» opens nothing.
fn mcpb_status(args: &Value) -> Value {
    let api = args
        .get("api")
        .and_then(Value::as_u64)
        .and_then(|a| u32::try_from(a).ok());
    // #412: the test access `#mcpbv=<version>` passes the recorded version; no settings: offered unless outdated
    let version = env!("CARGO_PKG_VERSION");
    let outdated = engine::mcpb::outdated(api);
    let older = engine::mcpb::older(args.get("version").and_then(Value::as_str), version);
    json!({ "outdated": outdated, "bundled": true, "older": older, "offer": older && !outdated, "version": version })
}

#[cfg(test)]
mod tests;
