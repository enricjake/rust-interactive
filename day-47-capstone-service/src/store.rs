use std::path::Path;

use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, FromRow)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("title must not be empty")]
    EmptyTitle,

    #[error("task {0} not found")]
    NotFound(i64),
}

pub struct Store {
    pool: SqlitePool,
}

impl Store {
    pub async fn connect(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await?;
        Ok(Self { pool })
    }

    pub async fn in_memory() -> Result<Self, StoreError> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await?;
        Ok(Self { pool })
    }

    pub async fn migrate(&self) -> Result<(), StoreError> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS tasks (
                id    INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT    NOT NULL UNIQUE,
                done  INTEGER NOT NULL DEFAULT 0
            )",
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn create(&self, title: &str) -> Result<Task, StoreError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(StoreError::EmptyTitle);
        }

        let task = sqlx::query_as::<_, Task>(
            "INSERT INTO tasks (title, done) VALUES (?, 0)
             RETURNING id, title, done",
        )
        .bind(title)
        .fetch_one(&self.pool)
        .await?;
        Ok(task)
    }

    pub async fn list(&self) -> Result<Vec<Task>, StoreError> {
        let tasks = sqlx::query_as::<_, Task>("SELECT id, title, done FROM tasks ORDER BY id")
            .fetch_all(&self.pool)
            .await?;
        Ok(tasks)
    }

    pub async fn get(&self, id: i64) -> Result<Task, StoreError> {
        sqlx::query_as::<_, Task>("SELECT id, title, done FROM tasks WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(StoreError::NotFound(id))
    }

    pub async fn complete(&self, id: i64) -> Result<Task, StoreError> {
        let result = sqlx::query("UPDATE tasks SET done = 1 WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(StoreError::NotFound(id));
        }
        self.get(id).await
    }

    pub async fn delete(&self, id: i64) -> Result<(), StoreError> {
        let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(StoreError::NotFound(id));
        }
        Ok(())
    }

    pub async fn count(&self) -> Result<i64, StoreError> {
        let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM tasks")
            .fetch_one(&self.pool)
            .await?;
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn test_store() -> Store {
        let store = Store::in_memory().await.expect("in-memory store");
        store.migrate().await.expect("schema");
        store
    }

    #[tokio::test]
    async fn creates_and_reads_a_task() {
        let store = test_store().await;
        let task = store.create("ship it").await.expect("create");
        assert_eq!(store.get(task.id).await.expect("get"), task);
    }

    #[tokio::test]
    async fn empty_titles_are_rejected() {
        let store = test_store().await;
        assert!(matches!(
            store.create("  ").await,
            Err(StoreError::EmptyTitle)
        ));
    }

    #[tokio::test]
    async fn missing_tasks_are_not_found() {
        let store = test_store().await;
        assert!(matches!(store.get(7).await, Err(StoreError::NotFound(7))));
    }
}
