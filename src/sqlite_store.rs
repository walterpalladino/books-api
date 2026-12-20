use sqlx::sqlite::SqlitePool;

use crate::model::{Book, NewBook, SearchQuery};



#[derive(Clone)]
pub struct BookRepo {
    pool: SqlitePool,
}

impl BookRepo {
    pub fn new(pool: SqlitePool) -> Self { Self { pool } }

    pub async fn find_by_id(&self, id: i64) -> Result<Option<Book>, sqlx::Error> {
        sqlx::query_as::<_, Book>("SELECT * FROM books WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    /// created_at and updated_at are filled by the column defaults.
    pub async fn insert(&self, new: NewBook) -> Result<Book, sqlx::Error> {
        sqlx::query_as::<_, Book>(
            "INSERT INTO books (title, author, genre, year, pages, isbn, price_cents)
             VALUES (?, ?, ?, ?, ?, ?, ?)
             RETURNING *",
        )
        .bind(new.title)
        .bind(new.author)
        .bind(new.genre)
        .bind(new.year)
        .bind(new.pages)
        .bind(new.isbn)
        .bind(new.price_cents)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn count(&self) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar("SELECT COUNT(*) FROM books")
            .fetch_one(&self.pool)
            .await
    }

    pub async fn search(&self, query: &SearchQuery) -> Result<Vec<Book>, sqlx::Error> {
        sqlx::query_as::<_, Book>(
            "SELECT * FROM books
             WHERE (?1 IS NULL OR title LIKE '%' || ?1 || '%' OR author LIKE '%' || ?1 || '%')
               AND (?2 IS NULL OR author LIKE '%' || ?2 || '%')
               AND (?3 IS NULL OR genre = ?3 COLLATE NOCASE)
               AND (?4 IS NULL OR year >= ?4)
               AND (?5 IS NULL OR year <= ?5)
             ORDER BY id",
        )
        .bind(query.q.as_deref())
        .bind(query.author.as_deref())
        .bind(query.genre.as_deref())
        .bind(query.year_from)
        .bind(query.year_to)
        .fetch_all(&self.pool)
        .await
    }

}