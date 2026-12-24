// Day 44 — Persistence with `sqlx` + SQLite
//
// Day 42 persisted JSON with `serde_json`. That is fine for a toy, but real
// services need queries, indexes, transactions, and concurrency. `sqlx` gives
// you async SQL without an ORM:
//
//   SqlitePool           -> connection pool (async, shared)
//   query / query_as     -> typed rows via `FromRow`
//   query_scalar         -> one column, one row
//   pool.begin()         -> transaction; commit or roll back
//   rows_affected()      -> did the UPDATE/DELETE match anything?
//
// SQLite is used because it needs zero setup. The same API shape applies to
// Postgres/MySQL by changing the feature flag and the URL.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
struct Task {
    id: i64,
    title: String,
    done: bool,
}

async fn connect_file(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
}

async fn init(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS tasks (
            id    INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT    NOT NULL UNIQUE,
            done  INTEGER NOT NULL DEFAULT 0
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn create_task(pool: &SqlitePool, title: &str) -> Result<Task, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title, done) VALUES (?, 0)
         RETURNING id, title, done",
    )
    .bind(title)
    .fetch_one(pool)
    .await
}

async fn list_tasks(pool: &SqlitePool) -> Result<Vec<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>("SELECT id, title, done FROM tasks ORDER BY id")
        .fetch_all(pool)
        .await
}

async fn complete_task(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("UPDATE tasks SET done = 1 WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

async fn delete_task(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

async fn count_done(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM tasks WHERE done = 1")
        .fetch_one(pool)
        .await
}

/// Inserts all titles or none of them.
async fn create_many(pool: &SqlitePool, titles: &[&str]) -> Result<Vec<Task>, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let mut tasks = Vec::with_capacity(titles.len());

    for title in titles {
        let task = sqlx::query_as::<_, Task>(
            "INSERT INTO tasks (title, done) VALUES (?, 0)
             RETURNING id, title, done",
        )
        .bind(*title)
        .fetch_one(&mut *transaction)
        .await?;
        tasks.push(task);
    }

    transaction.commit().await?;
    Ok(tasks)
}

fn temp_db_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    std::env::temp_dir().join(format!("day43-{}-{nanos}.db", std::process::id()))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let path = temp_db_path();
    let pool = connect_file(&path).await?;
    init(&pool).await?;

    println!("--- Insert ---");
    let bolt = create_task(&pool, "ship bolts").await?;
    let docs = create_task(&pool, "write docs").await?;
    println!("{bolt:?}");
    println!("{docs:?}");

    println!("\n--- Transaction (all or nothing) ---");
    let batch = create_many(&pool, &["review PR", "deploy"]).await?;
    println!("inserted {} tasks in one transaction", batch.len());
    match create_many(&pool, &["unique-a", "unique-a"]).await {
        Ok(tasks) => println!("unexpected success: {tasks:?}"),
        Err(error) => println!("duplicate rolled back: {error}"),
    }

    println!("\n--- Update ---");
    println!("complete 1 = {}", complete_task(&pool, 1).await?);
    println!("complete 99 = {}", complete_task(&pool, 99).await?);
    println!("done count = {}", count_done(&pool).await?);

    println!("\n--- List ---");
    for task in list_tasks(&pool).await? {
        println!("{task:?}");
    }

    println!("\n--- Delete ---");
    println!("delete 1 = {}", delete_task(&pool, 1).await?);
    println!("delete 99 = {}", delete_task(&pool, 99).await?);
    println!("remaining = {}", list_tasks(&pool).await?.len());

    pool.close().await;
    std::fs::remove_file(&path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("connect");
        init(&pool).await.expect("init");
        pool
    }

    #[tokio::test]
    async fn inserts_and_lists_in_order() {
        let pool = test_pool().await;
        create_task(&pool, "first").await.expect("insert");
        create_task(&pool, "second").await.expect("insert");

        let tasks = list_tasks(&pool).await.expect("list");
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[0].title, "first");
        assert_eq!(tasks[1].title, "second");
        assert!(!tasks[0].done);
    }

    #[tokio::test]
    async fn duplicate_titles_are_rejected() {
        let pool = test_pool().await;
        create_task(&pool, "only").await.expect("insert");
        assert!(create_task(&pool, "only").await.is_err());
    }

    #[tokio::test]
    async fn completing_updates_exactly_one_row() {
        let pool = test_pool().await;
        let task = create_task(&pool, "ship").await.expect("insert");

        assert!(complete_task(&pool, task.id).await.expect("complete"));
        assert!(!complete_task(&pool, 999).await.expect("missing"));
        assert_eq!(count_done(&pool).await.expect("count"), 1);
    }

    #[tokio::test]
    async fn deleting_reports_whether_a_row_matched() {
        let pool = test_pool().await;
        let task = create_task(&pool, "ship").await.expect("insert");
        assert!(delete_task(&pool, task.id).await.expect("delete"));
        assert!(!delete_task(&pool, task.id).await.expect("already gone"));
        assert!(list_tasks(&pool).await.expect("list").is_empty());
    }

    #[tokio::test]
    async fn transaction_rolls_back_on_error() {
        let pool = test_pool().await;
        let result = create_many(&pool, &["a", "b", "a"]).await;
        assert!(result.is_err());
        assert!(list_tasks(&pool).await.expect("list").is_empty());
    }

    #[tokio::test]
    async fn transaction_commits_all_rows() {
        let pool = test_pool().await;
        let tasks = create_many(&pool, &["a", "b"]).await.expect("commit");
        assert_eq!(tasks.len(), 2);
        assert_eq!(list_tasks(&pool).await.expect("list").len(), 2);
    }
}
