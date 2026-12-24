// Day 33 — Single-Threaded Web Server (Book Ch 20.1–20.2)
// Concepts: std::net::TcpListener/TcpStream, BufReader request parsing,
// minimal HTTP/1.1 responses, routing, blocking I/O problem (/sleep demo).
//
// Run demo (terminates): `cargo run --manifest-path day-33-web-server-single/Cargo.toml`
// Run server (blocks):   `cargo run --manifest-path day-33-web-server-single/Cargo.toml -- --serve`
// Then: `curl http://127.0.0.1:7878/` and `curl http://127.0.0.1:7878/sleep`
//
// TASKS:
// 1. Parse the HTTP request line (`METHOD PATH VERSION`) without panicking.
// 2. Route `/` -> 200, `/sleep` -> 200 after 2s blocking sleep, else 404.
// 3. Serve body from ./static/hello.html (created at runtime if missing).
// 4. Build correct `HTTP/1.1 <code> <text>\r\nContent-Length: N\r\n...` responses.
// 5. Start the server ONLY with `--serve` so plain `cargo run` terminates.

use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Pure HTTP helpers — no I/O, fully unit-testable.
// ---------------------------------------------------------------------------

/// A minimal parsed HTTP request line, e.g. `GET /sleep HTTP/1.1`.
#[derive(Debug, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub version: String,
}

/// Parse one HTTP request line into its three parts.
///
/// Returns `None` for malformed input instead of panicking, so the server
/// can answer 400/404 rather than crashing on a bad client.
pub fn parse_request_line(line: &str) -> Option<HttpRequest> {
    let mut parts = line.split_whitespace();
    let method = parts.next()?;
    let path = parts.next()?;
    let version = parts.next()?;
    // A valid request line has exactly three whitespace-separated parts.
    if parts.next().is_some() {
        return None;
    }
    if method.is_empty() || path.is_empty() || version.is_empty() {
        return None;
    }
    Some(HttpRequest {
        method: method.to_string(),
        path: path.to_string(),
        version: version.to_string(),
    })
}

/// Extract just the path from a raw request line. Convenience wrapper.
pub fn parse_request_path(request_line: &str) -> Option<String> {
    parse_request_line(request_line).map(|req| req.path)
}

/// Map a path to `(status_code, reason_phrase)`. Pure — no sleeping here
/// so tests stay fast; the `/sleep` delay lives in `handle_connection`.
pub fn route_status(path: &str) -> (u16, &'static str) {
    match path {
        "/" | "/sleep" => (200, "OK"),
        _ => (404, "NOT FOUND"),
    }
}

/// Build a complete HTTP/1.1 response string with Content-Length + type.
pub fn build_response(status_code: u16, reason: &str, body: &str) -> String {
    let length = body.len();
    format!(
        "HTTP/1.1 {status_code} {reason}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
    )
}

/// Build the full response for a path (pure part: no blocking sleep).
/// The `/sleep` pause is applied by the connection handler, not here.
pub fn response_for_path(path: &str) -> String {
    let (code, reason) = route_status(path);
    let body = body_for_path(path, code);
    build_response(code, reason, &body)
}

/// Choose a body for a path + status. Tries ./static/hello.html for `/`.
fn body_for_path(path: &str, status: u16) -> String {
    if status == 200 && path == "/" {
        match fs::read_to_string("static/hello.html") {
            Ok(contents) => contents,
            Err(_) => String::from(
                "<html><body><h1>Hello from Day 33!</h1><p>static/hello.html missing; inline fallback.</p></body></html>",
            ),
        }
    } else if path == "/sleep" {
        String::from(
            "<html><body><h1>Slept 2s</h1><p>This route blocks the single thread — try two clients at once!</p></body></html>",
        )
    } else {
        match fs::read_to_string("static/404.html") {
            Ok(contents) => contents,
            Err(_) => {
                String::from("<html><body><h1>404</h1><p>Sorry, unknown page.</p></body></html>")
            }
        }
    }
}

// ---------------------------------------------------------------------------
// I/O wiring — impure, returns Results, never panics on client input.
// ---------------------------------------------------------------------------

/// Create ./static + default pages if they are missing (idempotent).
pub fn ensure_static_files() -> std::io::Result<()> {
    if fs::metadata("static").is_err() {
        fs::create_dir_all("static")?;
    }
    if fs::metadata("static/hello.html").is_err() {
        fs::write(
            "static/hello.html",
            "<html><body><h1>Hello from Day 33!</h1><p>Single-threaded std-only server.</p></body></html>\n",
        )?;
    }
    if fs::metadata("static/404.html").is_err() {
        fs::write(
            "static/404.html",
            "<html><body><h1>404</h1><p>Sorry, unknown page.</p></body></html>\n",
        )?;
    }
    Ok(())
}

/// Handle one TCP connection: read request line, route, optionally block, reply.
pub fn handle_connection(stream: TcpStream) -> std::io::Result<()> {
    // Scope the borrow of `stream` so we can write to it afterwards.
    let path = {
        let mut reader = BufReader::new(&stream);
        let mut request_line = String::new();
        reader.read_line(&mut request_line)?;
        // Drain remaining request headers (until blank line) so the client
        // doesn't get a reset on keep-alive connections.
        loop {
            let mut header = String::new();
            let n = reader.read_line(&mut header)?;
            if n == 0 || header == "\r\n" || header == "\n" || header.trim().is_empty() {
                break;
            }
        }
        match parse_request_line(request_line.trim_end()) {
            Some(req) => req.path,
            None => String::from("__bad_request__"),
        }
    };

    // THE blocking problem: on the single-threaded server this stalls
    // every other client for 2 seconds. Day 34 fixes it with a ThreadPool.
    if path == "/sleep" {
        thread::sleep(Duration::from_secs(2));
    }

    let response = if path == "__bad_request__" {
        build_response(400, "BAD REQUEST", "<h1>400 Bad Request</h1>")
    } else {
        response_for_path(&path)
    };

    let mut stream = stream;
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

/// Bind and serve forever (one connection at a time).
pub fn run_server(addr: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(addr)?;
    println!("Day 33 serving on http://{addr} (single-threaded, Ctrl-C to stop)");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(err) = handle_connection(stream) {
                    eprintln!("connection error: {err}");
                }
            }
            Err(err) => {
                eprintln!("accept error: {err}");
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Demo entry point — terminates unless `--serve` is passed.
// ---------------------------------------------------------------------------

fn run_demo() {
    println!("=== Day 33: single-threaded web server (Ch 20.1-20.2) ===\n");

    let samples = [
        "GET / HTTP/1.1",
        "GET /sleep HTTP/1.1",
        "GET /nope HTTP/1.1",
    ];
    for line in samples {
        match parse_request_line(line) {
            Some(req) => {
                let (code, reason) = route_status(&req.path);
                println!("{line:?} -> path {:?}, route {code} {reason}", req.path);
            }
            None => println!("{line:?} -> malformed"),
        }
    }

    let ok = response_for_path("/");
    let preview: String = ok.chars().take(90).collect();
    println!("\nSample 200 response head: {preview}...");
    println!("Sample 404 status: {:?}", route_status("/missing"));

    match ensure_static_files() {
        Ok(()) => println!("static/ pages ensured (./static/hello.html)."),
        Err(err) => eprintln!("could not ensure static files: {err}"),
    }
}

fn main() {
    run_demo();

    let args: Vec<String> = env::args().collect();
    let serve = args.iter().any(|a| a == "--serve");
    if serve {
        if let Err(err) = run_server("127.0.0.1:7878") {
            eprintln!("server error: {err}");
        }
    } else {
        println!(
            "\nDemo done (process exits). To start the blocking server:\n  cargo run --manifest-path day-33-web-server-single/Cargo.toml -- --serve"
        );
    }
}

// ---------------------------------------------------------------------------
// Tests (>=6) — fast, pure, no networking, no sleeping.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_root_request_line() {
        let req = parse_request_line("GET / HTTP/1.1").unwrap();
        assert_eq!(req.method, "GET");
        assert_eq!(req.path, "/");
        assert_eq!(req.version, "HTTP/1.1");
    }

    #[test]
    fn parses_sleep_path() {
        assert_eq!(
            parse_request_path("GET /sleep HTTP/1.1").unwrap(),
            "/sleep".to_string()
        );
    }

    #[test]
    fn rejects_empty_line() {
        assert!(parse_request_line("").is_none());
    }

    #[test]
    fn rejects_line_with_extra_parts() {
        assert!(parse_request_line("GET / HTTP/1.1 EXTRA").is_none());
    }

    #[test]
    fn rejects_partial_line() {
        assert!(parse_request_line("GET /").is_none());
    }

    #[test]
    fn routes_root_and_sleep_to_200() {
        assert_eq!(route_status("/"), (200, "OK"));
        assert_eq!(route_status("/sleep"), (200, "OK"));
    }

    #[test]
    fn routes_unknown_to_404() {
        assert_eq!(route_status("/nope"), (404, "NOT FOUND"));
    }

    #[test]
    fn response_builder_sets_status_and_length() {
        let body = "<h1>hi</h1>";
        let res = build_response(200, "OK", body);
        assert!(res.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(res.contains(&format!("Content-Length: {}", body.len())));
        assert!(res.ends_with(body));
    }

    #[test]
    fn response_for_unknown_path_is_404() {
        let res = response_for_path("/definitely-missing");
        assert!(res.starts_with("HTTP/1.1 404 NOT FOUND\r\n"));
    }
}
