# Day 40 — Observability with `tracing`

Part II — Beyond the Book · Prerequisite: Day 37 (async with Tokio) · Time: ~80 min

> **Part II — Beyond the Book.** You should already know: Day 37 (async with Tokio). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)

```rust,playground
fn handle_request(id: u32) {
    println!("INFO handle_request: id={id}");
    println!("DEBUG db_query: table=tasks id={id}");
    println!("INFO handle_request: done id={id}");
}

fn main() {
    handle_request(7);
}
```
**Predict:** Which lines are INFO? **What happens:** The two INFO lines bracket the DEBUG line — that nesting is what the `tracing` crate shows as spans on your machine.


## Objectives

- Replace `println!` debugging with structured `tracing` events and spans.
- Create spans with `info_span!` and `#[instrument]`, including custom fields.
- Keep a span entered across `.await` with `Instrument::instrument`.
- Filter at runtime with `EnvFilter` / `RUST_LOG`, per crate and per level.
- Emit JSON logs for aggregation (`LOG_JSON=1`).
- Record errors as fields (`error = %err`) instead of formatting them into the message.

## Pre-read

- `tracing` docs: <https://docs.rs/tracing/latest/tracing/>
- `tracing-subscriber` docs: <https://docs.rs/tracing-subscriber/latest/tracing_subscriber/>
- Tokio — tracing and async: <https://tokio.rs/tokio/topics/tracing>
- `EnvFilter` syntax: <https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html>

## Demo

`cargo run --manifest-path day-40-tracing-observability/Cargo.toml` prints a
colored, timestamped log where each line carries the `checkout` span fields
(`order_id=42 customer="ada"`) and, nested inside, `process_order` fields
(`order_id=42 item_count=2`).

Order of events:

1. `service starting version="0.1.0"`
2. `checkout started`
3. `validating items` → `order accepted total=7`
4. `charging card`
5. `rejecting empty order` (ERROR) → `expected rejection error="order has no items"` (WARN)
6. `demo finished`

Try:

```sh
RUST_LOG=warn cargo run --manifest-path day-40-tracing-observability/Cargo.toml
RUST_LOG=day_38_observability=trace cargo run --manifest-path day-40-tracing-observability/Cargo.toml
LOG_JSON=1 cargo run --manifest-path day-40-tracing-observability/Cargo.toml
```

## Tasks

### 1. Deferred field with `Empty`

Steps: declare `fields(item_count = tracing::field::Empty)` on `process_order` and
record it only after the items are validated (`Span::current().record(...)`).

Acceptance: the span shows `item_count=<empty>` before validation and the real
count after; the demo output proves both states (use two events).

### 2. Span close events

Steps: add `.with_span_events(FmtSpan::CLOSE)` to the subscriber and compare the
output; explain what `time.busy` and `time.idle` mean for an async span.

Acceptance: closing spans print `close` with timings; the README note explains
that `time.idle` includes time spent waiting on I/O.

### 3. Error field, not string concatenation

Steps: add `OrderError::RateLimited { retry_after_ms: u64 }`; log it with
`error!(error = %error, retry_after_ms, "rate limited")` instead of
`error!("rate limited: {error}")`.

Acceptance: the JSON output (`LOG_JSON=1`) contains `"error"` and
`"retry_after_ms"` as separate fields; a test asserts the `Display` message.

### 4. Per-module filter

Steps: split `charge` into a `payments` module and set
`RUST_LOG=day_38_observability=info,day_38_observability::payments=debug`.

Acceptance: `payments` debug lines appear while other debug lines stay hidden.

### 5. Correlation id

Steps: generate a request id with `AtomicU64`, put it in the root span, and add it
to every event via the span context. Log two concurrent orders and show that the
ids never mix.

Acceptance: two `tokio::spawn` tasks produce logs with distinct `request_id`
fields; a test asserts the generated ids differ.

## Stretch

- Add `tracing-opentelemetry` and export spans to a local Jaeger/OTLP collector.
- Add a `metrics` counter for accepted/rejected orders and expose `/metrics`.
- Compare `#[instrument]` with `span.enter()` across an `.await` and explain the
  bug the latter causes (the span guard is not `Send` and the context is lost).
- Add `tracing-test` and assert that an expected event was emitted.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-40-tracing-observability/Cargo.toml` shows nested spans with fields
- [ ] `RUST_LOG=warn ...` hides INFO lines
- [ ] `LOG_JSON=1 ...` emits one JSON object per line
- [ ] `cargo fmt --check --manifest-path day-40-tracing-observability/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-40-tracing-observability/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-40-tracing-observability/Cargo.toml` all green (≥ 8 tests after tasks)
- [ ] Quiz 38 in `quizzes.md` answered (spans, fields, filters, JSON)

## Resources

- `tracing`: <https://docs.rs/tracing/latest/tracing/>
- `tracing-subscriber`: <https://docs.rs/tracing-subscriber/latest/tracing_subscriber/>
- Tokio tracing topic: <https://tokio.rs/tokio/topics/tracing>
- `EnvFilter` syntax: <https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html>
- OpenTelemetry Rust: <https://opentelemetry.io/docs/languages/rust/>
