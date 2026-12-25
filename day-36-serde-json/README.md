# Day 36 — Structured Data with Serde

Part II — Beyond the Book · Prerequisite: Day 10 (collections) · Time: ~1–2h

> **Part II — Beyond the Book.** You should already know: Day 10 (collections). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
fn main() {
    // A JSON object is text with a strict shape. Serde (in the lesson) builds this for you from a struct.
    let name = "bolt";
    let qty = 10;
    println!("{{\"name\":\"{name}\",\"quantity\":{qty}}}");
}
```
**Predict:** What text prints? **What happens:** `{"name":"bolt","quantity":10}` — exactly the bytes `serde_json` produces from the lesson's struct.

## Objectives

- Derive `Serialize`/`Deserialize` with rename/default/skip attributes.
- Model nested structs + `Vec` fields.
- Persist through `/tmp` files with `Result`-based, expect-free error handling.

## Pre-read

- Serde field attributes: `rename`, `default`, `skip_serializing_if`.
- `serde_json::{to_string_pretty, from_str, to_value}`.

## Demo

```sh
cargo run --manifest-path day-36-serde-json/Cargo.toml
cargo test --manifest-path day-36-serde-json/Cargo.toml
```

Demo serializes a sample config, fills defaults from sparse JSON, and round-trips `/tmp/day28_demo.json`. Predicted output:

```text
=== Day 36: serde + serde_json demo ===

Serialized pretty JSON:
{
  "appName": "day28-demo",
  "port": 8080,
  "description": "serde tour",
  "debug": true,
  "database": {
    "host": "localhost",
    "pool_size": 5
  },
  "tags": [
    "rust",
    "serde"
  ]
}

Sparse JSON filled defaults -> port 8080, pool_size 5, debug false, tags []

Saved to /tmp/day28_demo.json and reloaded: equal = true
```

Predict before running: which fields appear for `None` values (skipped,
not `null`), and which defaults the second block proves exist.

## Tasks

1. Schema — `AppConfig` + `Database` with rename/default/skip.
   - Acceptance: `app_name` serializes as `appName`; `None` description is omitted.
2. Pretty JSON — `to_json_pretty` / `from_json` roundtrip.
   - Acceptance: sample value survives `to_string_pretty` → `from_str`.
3. Defaults — sparse JSON `{"appName":..,"database":{"host":..}}` fills port 8080, pool 5, debug false, empty tags.
   - Acceptance: dedicated test asserts every default.
4. File I/O — `save_to_file` / `load_from_file` return `Result`, create parents.
   - Acceptance: roundtrip via `/tmp` file; missing file errors (no panic).
5. Rename roundtrip — serialize `AppConfig`, then deserialize the emitted
   JSON back; assert equality field-by-field (`PartialEq` derive).
   - Acceptance: test proves `rename = "appName"` works in both directions
     and that a hand-written `app_name` key is *rejected or defaulted*
     (state which, and why, in a comment).

## Stretch

- Add `#[serde(deny_unknown_fields)]` and test the rejection.
- Support `TOML` via the `toml` crate behind the same load/save shape.
- Validate `port != 0` in a `try_from` constructor.

## Definition of Done

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` green (≥5 tests).
- Zero `unwrap`/`expect` in non-test code.

## Resources

- <https://serde.rs/> · <https://serde.rs/field-attrs.html>
- <https://docs.rs/serde_json>
