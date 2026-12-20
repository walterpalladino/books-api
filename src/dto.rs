//! Shapes of the JSON the API sends and receives.
//! Inside the app the price is kept in cents (i64); here it becomes a decimal (19.99).

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

use crate::model::{Book, NewBook};
use crate::service::ServiceError;

/// A book as returned by the API.
#[derive(Debug, Serialize)]
pub struct BookDto {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub genre: String,
    pub year: u16,
    pub pages: u32,
    pub isbn: String,
    #[serde(with = "rust_decimal::serde::float")]
    pub price: Decimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Book> for BookDto {
    fn from(book: Book) -> Self {
        Self {
            id: book.id,
            title: book.title,
            author: book.author,
            genre: book.genre,
            year: book.year,
            pages: book.pages,
            isbn: book.isbn,
            price: Decimal::new(book.price_cents, 2), // 1999 with 2 decimals = 19.99
            created_at: book.created_at,
            updated_at: book.updated_at,
        }
    }
}

/// Body for POST /books (no id or timestamps: the server assigns them).
#[derive(Debug, Deserialize)]
pub struct NewBookDto {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub author: String,
    pub genre: String,
    pub year: u16,
    pub pages: u32,
    #[serde(default)]
    pub isbn: String,
    #[serde(with = "rust_decimal::serde::float")]
    pub price: Decimal,
}

impl TryFrom<NewBookDto> for NewBook {
    type Error = ServiceError;

    /// Fails if the price has more than 2 decimals or does not fit in cents.
    fn try_from(dto: NewBookDto) -> Result<Self, Self::Error> {
        let scaled = dto.price * Decimal::from(100);
        if !scaled.fract().is_zero() {
            return Err(ServiceError::InvalidPrice);
        }
        let price_cents = scaled.to_i64().ok_or(ServiceError::InvalidPrice)?;

        Ok(NewBook {
            title: dto.title,
            author: dto.author,
            genre: dto.genre,
            year: dto.year,
            pages: dto.pages,
            isbn: dto.isbn,
            price_cents,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dto_with_price(json_price: &str) -> NewBookDto {
        serde_json::from_str(&format!(
            r#"{{"title":"T","author":"A","genre":"G","year":2000,"pages":10,"isbn":"1","price":{json_price}}}"#
        ))
        .unwrap()
    }

    #[test]
    fn price_is_converted_to_cents() {
        assert_eq!(NewBook::try_from(dto_with_price("19.99")).unwrap().price_cents, 1999);
        assert_eq!(NewBook::try_from(dto_with_price("0.1")).unwrap().price_cents, 10);
        assert_eq!(NewBook::try_from(dto_with_price("20")).unwrap().price_cents, 2000);
    }

    #[test]
    fn more_than_two_decimals_is_rejected() {
        assert!(NewBook::try_from(dto_with_price("19.999")).is_err());
    }

    #[test]
    fn cents_are_sent_as_a_decimal_number() {
        let dto = BookDto::from(Book {
            id: 1, title: "T".into(), author: "A".into(), genre: "G".into(), year: 2000, pages: 10,
            isbn: "1".into(), price_cents: 1999, created_at: Utc::now(), updated_at: Utc::now(),
        });
        let json = serde_json::to_string(&dto).unwrap();
        assert!(json.contains(r#""price":19.99"#), "got: {json}");
    }
}
