// Day 43 — HTTP Services with `axum`
//
// Days 24/25 built HTTP by hand over `TcpListener`. This day uses the stack a
// real service uses:
//
//   axum::Router        -> route table
//   State               -> shared application state
//   Path / Json         -> typed extractors
//   IntoResponse        -> one error type mapped to status + JSON body
//   middleware::from_fn -> request logging
//   axum::serve         -> graceful shutdown
//
// `cargo run` prints a demo and exits. `cargo run -- --serve` listens on
// http://127.0.0.1:3000 until Ctrl-C.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

// ---------------------------------------------------------------------------
// 1. Domain
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Item {
    id: u64,
    name: String,
    quantity: u32,
}

#[derive(Debug, Deserialize)]
struct CreateItem {
    name: String,
    quantity: u32,
}

// ---------------------------------------------------------------------------
// 2. One error type for every handler
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum ApiError {
    NotFound(u64),
    BadRequest(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "item {id} not found"),
            Self::BadRequest(message) => f.write_str(message),
        }
    }
}

impl Error for ApiError {}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::NotFound(id) => (StatusCode::NOT_FOUND, format!("item {id} not found")),
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}

// ---------------------------------------------------------------------------
// 3. Store and shared state
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct Store {
    items: RwLock<HashMap<u64, Item>>,
    next_id: AtomicU64,
}

impl Store {
    fn new() -> Self {
        Self {
            items: RwLock::new(HashMap::new()),
            next_id: AtomicU64::new(1),
        }
    }

    async fn create(&self, input: CreateItem) -> Result<Item, ApiError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(ApiError::BadRequest("name is required".to_string()));
        }

        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let item = Item {
            id,
            name: name.to_string(),
            quantity: input.quantity,
        };
        self.items.write().await.insert(id, item.clone());
        Ok(item)
    }

    async fn list(&self) -> Vec<Item> {
        let items = self.items.read().await;
        let mut values: Vec<Item> = items.values().cloned().collect();
        values.sort_by_key(|item| item.id);
        values
    }

    async fn get(&self, id: u64) -> Result<Item, ApiError> {
        self.items
            .read()
            .await
            .get(&id)
            .cloned()
            .ok_or(ApiError::NotFound(id))
    }

    async fn delete(&self, id: u64) -> Result<(), ApiError> {
        self.items
            .write()
            .await
            .remove(&id)
            .map(|_| ())
            .ok_or(ApiError::NotFound(id))
    }
}

#[derive(Clone)]
struct AppState {
    store: Arc<Store>,
}

impl AppState {
    fn new() -> Self {
        Self {
            store: Arc::new(Store::new()),
        }
    }
}

// ---------------------------------------------------------------------------
// 4. Handlers
// ---------------------------------------------------------------------------

async fn health() -> &'static str {
    "ok"
}

async fn list_items(State(state): State<AppState>) -> Json<Vec<Item>> {
    Json(state.store.list().await)
}

async fn get_item(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Item>, ApiError> {
    Ok(Json(state.store.get(id).await?))
}

async fn create_item(
    State(state): State<AppState>,
    Json(input): Json<CreateItem>,
) -> Result<(StatusCode, Json<Item>), ApiError> {
    let item = state.store.create(input).await?;
    Ok((StatusCode::CREATED, Json(item)))
}

async fn delete_item(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<StatusCode, ApiError> {
    state.store.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------
// 5. Middleware
// ---------------------------------------------------------------------------

async fn log_request(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let started = Instant::now();

    let response = next.run(request).await;

    println!(
        "  {method} {path} -> {} ({} ms)",
        response.status().as_u16(),
        started.elapsed().as_millis()
    );
    response
}

// ---------------------------------------------------------------------------
// 6. Router
// ---------------------------------------------------------------------------

fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/items", get(list_items).post(create_item))
        .route("/items/{id}", get(get_item).delete(delete_item))
        .layer(middleware::from_fn(log_request))
        .with_state(state)
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    println!("shutdown signal received");
}

// ---------------------------------------------------------------------------
// Demo
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let state = AppState::new();

    if std::env::args().any(|argument| argument == "--serve") {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
        println!("listening on http://{}", listener.local_addr()?);
        axum::serve(listener, app(state))
            .with_graceful_shutdown(shutdown_signal())
            .await?;
        return Ok(());
    }

    println!("--- Demo store (no server) ---");
    let bolt = state
        .store
        .create(CreateItem {
            name: "bolt".to_string(),
            quantity: 10,
        })
        .await?;
    let nut = state
        .store
        .create(CreateItem {
            name: "nut".to_string(),
            quantity: 4,
        })
        .await?;
    println!("created = {bolt:?}, {nut:?}");
    println!("list = {:?}", state.store.list().await);
    println!("get 1 = {:?}", state.store.get(1).await);
    state.store.delete(1).await?;
    println!("after delete = {:?}", state.store.list().await);

    println!("\n--- Routes ---");
    println!("GET    /health");
    println!("GET    /items");
    println!("POST   /items          {{\"name\":\"bolt\",\"quantity\":10}}");
    println!("GET    /items/{{id}}");
    println!("DELETE /items/{{id}}");
    println!("\nRun `cargo run -- --serve` and try:");
    println!("  curl -s localhost:3000/items");
    println!(
        "  curl -s -X POST localhost:3000/items -H 'content-type: application/json' -d '{{\"name\":\"bolt\",\"quantity\":10}}'"
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode, header};
    use http_body_util::BodyExt;
    use serde::de::DeserializeOwned;
    use tower::ServiceExt;

    fn json_request(method: &str, uri: &str, body: &str) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("valid request")
    }

    async fn body_json<T: DeserializeOwned>(response: Response) -> T {
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("read body")
            .to_bytes();
        serde_json::from_slice(&bytes).expect("valid json")
    }

    #[tokio::test]
    async fn health_returns_ok() {
        let response = app(AppState::new())
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn create_then_list() {
        let router = app(AppState::new());
        let created = router
            .clone()
            .oneshot(json_request(
                "POST",
                "/items",
                r#"{"name":"bolt","quantity":3}"#,
            ))
            .await
            .expect("create");
        assert_eq!(created.status(), StatusCode::CREATED);

        let item: Item = body_json(created).await;
        assert_eq!(item.id, 1);
        assert_eq!(item.name, "bolt");

        let listed = router
            .oneshot(
                Request::builder()
                    .uri("/items")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("list");
        let items: Vec<Item> = body_json(listed).await;
        assert_eq!(items, vec![item]);
    }

    #[tokio::test]
    async fn missing_item_returns_404() {
        let response = app(AppState::new())
            .oneshot(
                Request::builder()
                    .uri("/items/99")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let body: serde_json::Value = body_json(response).await;
        assert!(body["error"].as_str().expect("error string").contains("99"));
    }

    #[tokio::test]
    async fn empty_name_returns_400() {
        let response = app(AppState::new())
            .oneshot(json_request(
                "POST",
                "/items",
                r#"{"name":"   ","quantity":1}"#,
            ))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn delete_removes_the_item() {
        let router = app(AppState::new());
        let created = router
            .clone()
            .oneshot(json_request(
                "POST",
                "/items",
                r#"{"name":"bolt","quantity":3}"#,
            ))
            .await
            .expect("create");
        let item: Item = body_json(created).await;

        let deleted = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/items/{}", item.id))
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("delete");
        assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

        let missing = router
            .oneshot(
                Request::builder()
                    .uri(format!("/items/{}", item.id))
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("get");
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    }
}
