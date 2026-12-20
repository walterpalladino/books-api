
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};


pub async fn connect(url: &str) -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)          // see the in-memory gotcha below
        .connect(url)
        .await
        .expect("cannot connect to database");
    create_schema(&pool).await;
    pool
}


// db.rs
async fn create_schema(pool: &SqlitePool) {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS books (
            id     INTEGER PRIMARY KEY AUTOINCREMENT,
            title  TEXT NOT NULL COLLATE NOCASE,
            author TEXT NOT NULL COLLATE NOCASE,
            genre  TEXT NOT NULL,
            year   INTEGER NOT NULL,
            pages  INTEGER NOT NULL,
            isbn   TEXT NOT NULL UNIQUE,
            price_cents BIGINT NOT NULL CHECK (price_cents >= 0),
            created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
            updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
            UNIQUE (title, author)
        )",
    )
    .execute(pool)
    .await
    .expect("cannot create schema");
}
