# Day 24 — A Web Server That Handles One Visitor at a Time (Book Ch 20)

This lesson takes the first text a browser sends, picks the right page, and builds the text reply. It takes about 1 to 2 hours. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
|---|---|---|
| TCP | A rule for sending text over a network reliably, in order, without gaps | A phone call for text |
| socket | The connection point a program uses to send and receive over TCP | One end of a phone call |
| address and port | Where a socket lives: a number for the machine plus a door number | `127.0.0.1:7878` |
| HTTP | The rules for asking for web pages and answering, built on top of TCP | Request text in, response text out |
| request | The text a browser sends to ask for a page | `GET / HTTP/1.1` |
| response | The text a server sends back | `HTTP/1.1 200 OK` plus a page |
| status code | A three-digit number in a response saying how the answer went | `200` means OK, `404` means not found |
| header | A labelled line inside a request or response, before the main text | `Content-Length: 5` |
| Content-Length | A header giving the exact size of the page that follows | The answer ends after that many bytes |
| route | A rule mapping a requested path to an answer | `/` gives the home page |
| blocking | Waiting until a task finishes, doing nothing else meanwhile | Sleeping for 2 seconds before answering |

## Lesson

In this page, every try-it box works on plain text. That is honest, not a shortcut: on your own computer, the same parsing steps read real text arriving over a socket. Only the source of the text changes.

### 1. Read the first line of a request

Every HTTP request starts with one line: an action, a path, and a version, separated by spaces. The action is called the method, such as `GET`. The path is the page being asked for, such as `/sleep`. The version says which HTTP rules the speaker is using.

Splitting on spaces gives the three parts. A request is only used when all three parts are present and nothing extra follows. Anything else is treated as malformed (shaped wrong) and produces no parts at all, instead of crashing.

```rust,playground
fn first_line(text: &str) -> &str {
    match text.lines().next() {
        Some(line) => line,
        None => "",
    }
}

fn parse_path(request: &str) -> Option<String> {
    let line = first_line(request);
    let mut parts = line.split_whitespace();
    let _method = parts.next()?;
    let path = parts.next()?;
    let _version = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    Some(path.to_string())
}

fn main() {
    let request = "GET /sleep HTTP/1.1\r\nHost: localhost\r\n\r\n";
    println!("path = {:?}", parse_path(request));
    println!("bad = {:?}", parse_path("GARBAGE"));
}
```

**Predict:** What path prints for the sample request, and what prints for `GARBAGE`?
**What happens:** It prints `path = Some("/sleep")` and `bad = None`. The word `GARBAGE` has no second or third part, so the request is rejected rather than guessed at.

### 2. Choose an answer by route

A route maps a requested path to an answer. Here the home path `/` and the slow path `/sleep` both answer with status code 200, meaning OK. Every other path answers 404, meaning the page was not found.

Choosing the status is a pure step: it only looks at text and decides numbers. Nothing waits and nothing sleeps in this step. The waiting happens later, in the real server, which is Lesson 4's topic.

```rust,playground
fn route_status(path: &str) -> (u16, &'static str) {
    match path {
        "/" | "/sleep" => (200, "OK"),
        _ => (404, "NOT FOUND"),
    }
}

fn main() {
    for path in ["/", "/sleep", "/nope"] {
        let (code, reason) = route_status(path);
        println!("{path} -> {code} {reason}");
    }
}
```

**Predict:** What does `/nope` get?
**What happens:** It gets 404. The first arm fits only `/` and `/sleep`; anything else falls through to the catch-all arm (`_`) and is reported as not found.

### 3. Build the response text

A response also starts with a line: the HTTP version, the status code, and a short reason. After that come headers (labelled lines, such as the content type), then a blank line, then the page itself. The blank line is how the reader knows the headers have ended and the page has begun.

`Content-Length` is a header that states the exact size of the page in bytes. A reader uses it to know where the page ends. Getting this number wrong would cut the page short or hang the reader waiting for more, so it is computed from the page itself, never typed by hand.

```rust,playground
fn build_response(code: u16, reason: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn main() {
    let response = build_response(200, "OK", "<h1>Hello!</h1>");
    println!("starts with status: {}", response.starts_with("HTTP/1.1 200 OK\r\n"));
    println!("has length 15: {}", response.contains("Content-Length: 15"));
    println!("ends with body: {}", response.ends_with("<h1>Hello!</h1>"));
}
```

**Predict:** What length does the header claim, and is that number right?
**What happens:** It claims 15, and all three checks print `true`. The body `<h1>Hello!</h1>` is 15 bytes long, and the builder computed that count from the body itself.

### 4. Feel the problem: one thread, one visitor

A thread is one path of running code. This server has one thread, so it handles visitors one at a time, in order. The `/sleep` route waits 2 seconds before answering — useful for seeing the problem, because while it waits, every other visitor waits too.

No try-it box is needed here: the wait is real time passing, and everything so far has been about preparing text. On your own computer, two visitors asking for `/sleep` at once take about 4 seconds in total, because the second waits behind the first. Tomorrow's lesson gives each visitor a separate thread from a pool.

## Your turn

1. Extract the path. In the starter, `parse_path` returns the placeholder `None` for every input. Fill it in so it takes the first line of a request, splits it into method, path, and version, returns the path, and returns `None` when any part is missing or an extra part appears.
   **Check:** After your change, the output is exactly:
   ```text
   Some("/sleep")
   None
   ```
2. Build a response. In the starter, `build_response` returns an empty string. Fill it in so it produces a status line, a `Content-Type` header for HTML, a `Content-Length` header with the body's byte length, a blank line, and then the body.
   **Check:** After your change, the output is exactly:
   ```text
   true
   true
   true
   ```

```rust,playground
fn parse_path(request: &str) -> Option<String> {
    let _ = request;
    None
}

fn build_response(code: u16, reason: &str, body: &str) -> String {
    let _ = (code, reason, body);
    String::new()
}

fn main() {
    let request = "GET /sleep HTTP/1.1\r\nHost: localhost\r\n\r\n";
    println!("{:?}", parse_path(request));
    println!("{:?}", parse_path("GARBAGE"));

    let response = build_response(200, "OK", "<h1>Hello!</h1>");
    println!("{}", response.starts_with("HTTP/1.1 200 OK\r\n"));
    println!("{}", response.contains("Content-Length: 15"));
    println!("{}", response.ends_with("<h1>Hello!</h1>"));
}
```

## Take it to your machine

The same parsing and routing steps, wired to a real socket, live in this day's project in `src/main.rs`. Run it on your own computer:

```sh
cargo run --manifest-path day-24-web-server-single/Cargo.toml
cargo run --manifest-path day-24-web-server-single/Cargo.toml -- --serve
curl http://127.0.0.1:7878/
curl http://127.0.0.1:7878/sleep
curl http://127.0.0.1:7878/nope
```

Run the plain command first; it prints parser demos and exits. The `--serve` command starts the real server on port 7878 and keeps running until you stop it with Ctrl-C. Use the `curl` commands from another terminal while it runs.

The local tasks, condensed:

1. Parse the request line into method, path, and version, returning `None` (never crashing) on malformed input. Acceptance: the parser tests pass.
2. Route `/` and `/sleep` to 200 and everything else to 404. Acceptance: the routing tests assert all three mappings.
3. Build responses with a correct status line and `Content-Length`. Acceptance: the response starts with `HTTP/1.1 <code>` and ends with the body.
4. Create the starter pages in `./static/` if they are missing. Acceptance: deleting `./static` and running again recreates `hello.html` and `404.html`.
5. Make `/sleep` wait 2 seconds on the single thread. Acceptance: two `curl /sleep` calls at the same time take about 4 seconds total, showing the blocking problem.

Now open `src/main.rs` and find the parsing steps from this page reading real text off a socket.

## Recap

- Now you can read the first line of an HTTP request and pull out its method, path, and version.
- Now you can map a path to a status code with simple routes.
- Now you can build a complete HTTP response, including a correct `Content-Length` header.
- Now you can explain why a one-thread server makes every visitor wait behind a slow one.

## Definition of Done

- [ ] I ran every try-it box on this page.
- [ ] I completed both "Your turn" exercises and matched the expected output.
- [ ] `cargo run --manifest-path day-24-web-server-single/Cargo.toml` prints its demos and exits on its own.
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` are all green for this day.
- [ ] With `--serve`, the home page answers 200 and an unknown path answers 404 on port 7878.
- [ ] I answered the Day 24 quiz questions in `quizzes.md`.
- [ ] I filled in today's row of my progress tracker.

## Resources

- Book Ch 20.1–20.2: <https://doc.rust-lang.org/book/ch20-01-single-threaded.html>
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- `std::net` docs: <https://doc.rust-lang.org/std/net/index.html>

## Stretch (optional)

- Answer malformed request lines with status 400 instead of treating them as unknown pages.
- Add a `/json` route that serves JSON with a JSON content type.
- Print each visitor's address and request line to the terminal as connections arrive.
