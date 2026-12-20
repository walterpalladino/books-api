use chrono::{DateTime, Utc};
use serde::Deserialize;

/// A row of the books table. The API sends it as a `BookDto`.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub genre: String,
    pub year: u16,
    pub pages: u32,
    pub isbn: String,
    /// Price multiplied by 100 (19.99 is stored as 1999) to keep it exact.
    pub price_cents: i64,
    /// Set by the database on insert.
    pub created_at: DateTime<Utc>,
    /// Set by the database on insert; an update must set it to the current time.
    pub updated_at: DateTime<Utc>,
}

/// A book to insert. Built from a `NewBookDto` (API) or by the seed.
#[derive(Debug)]
pub struct NewBook {
    pub title: String,
    pub author: String,
    pub genre: String,
    pub year: u16,
    pub pages: u32,
    pub isbn: String,
    pub price_cents: i64,
}

/// Query string for GET /books. Every field is optional.
#[derive(Debug, Deserialize, Default)]
pub struct SearchQuery {
    pub q: Option<String>,  // free text: matches title or author
    pub author: Option<String>, // substring match
    pub genre: Option<String>,  // exact match, case-insensitive
    pub year_from: Option<u16>,
    pub year_to: Option<u16>
}