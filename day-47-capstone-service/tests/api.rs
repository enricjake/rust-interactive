// Integration tests: the router is exercised in-process with `oneshot`.
// No port is opened, so the suite is fast and parallel-safe.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use day_47_capstone_service::{AppState, Store, app};
use http_body_util::BodyExt;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn test_app() -> Router {
    let store = Store::in_memory().await.expect("in-memory store");
    store.migrate().await.expect("schema");
    app(AppState::new(store))
}

fn json_request(method: &str, uri: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .expect("valid request")
}

async fn body_json<T: DeserializeOwned>(response: axum::response::Response) -> T {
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
    let response = test_app()
        .await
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
    let router = test_app().await;
    let created = router
        .clone()
        .oneshot(json_request(
            "POST",
            "/tasks",
            r#"{"title":"ship the capstone"}"#,
        ))
        .await
        .expect("create");
    assert_eq!(created.status(), StatusCode::CREATED);
    let task: Value = body_json(created).await;
    assert_eq!(task["id"], 1);
    assert_eq!(task["title"], "ship the capstone");
    assert_eq!(task["done"], false);

    let listed = router
        .oneshot(
            Request::builder()
                .uri("/tasks")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("list");
    let tasks: Vec<Value> = body_json(listed).await;
    assert_eq!(tasks, vec![task]);
}

#[tokio::test]
async fn empty_title_returns_400() {
    let response = test_app()
        .await
        .oneshot(json_request("POST", "/tasks", r#"{"title":"   "}"#))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = body_json(response).await;
    assert!(body["error"].as_str().expect("error").contains("title"));
}

#[tokio::test]
async fn missing_task_returns_404() {
    let response = test_app()
        .await
        .oneshot(
            Request::builder()
                .uri("/tasks/99")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body: Value = body_json(response).await;
    assert!(body["error"].as_str().expect("error").contains("99"));
}

#[tokio::test]
async fn completing_marks_the_task_done() {
    let router = test_app().await;
    let created = router
        .clone()
        .oneshot(json_request("POST", "/tasks", r#"{"title":"finish"}"#))
        .await
        .expect("create");
    let task: Value = body_json(created).await;
    let id = task["id"].as_i64().expect("id");

    let completed = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/tasks/{id}/complete"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("complete");
    assert_eq!(completed.status(), StatusCode::OK);
    let completed: Value = body_json(completed).await;
    assert_eq!(completed["done"], true);

    let fetched = router
        .oneshot(
            Request::builder()
                .uri(format!("/tasks/{id}"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("get");
    let fetched: Value = body_json(fetched).await;
    assert_eq!(fetched["done"], true);
}

#[tokio::test]
async fn delete_removes_the_task() {
    let router = test_app().await;
    let created = router
        .clone()
        .oneshot(json_request("POST", "/tasks", r#"{"title":"delete me"}"#))
        .await
        .expect("create");
    let task: Value = body_json(created).await;
    let id = task["id"].as_i64().expect("id");

    let deleted = router
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/tasks/{id}"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("delete");
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

    let missing = router
        .oneshot(
            Request::builder()
                .uri(format!("/tasks/{id}"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("get");
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn duplicate_titles_surface_as_a_server_error() {
    let router = test_app().await;
    let first = router
        .clone()
        .oneshot(json_request("POST", "/tasks", r#"{"title":"unique"}"#))
        .await
        .expect("create");
    assert_eq!(first.status(), StatusCode::CREATED);

    let duplicate = router
        .oneshot(json_request("POST", "/tasks", r#"{"title":"unique"}"#))
        .await
        .expect("duplicate");
    assert_eq!(duplicate.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body: Value = body_json(duplicate).await;
    assert!(body["error"].as_str().expect("error").contains("UNIQUE"));
}

#[tokio::test]
async fn unknown_json_fields_are_ignored() {
    let response = test_app()
        .await
        .oneshot(json_request(
            "POST",
            "/tasks",
            &json!({"title": "extra", "ignored": 1}).to_string(),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CREATED);
}
