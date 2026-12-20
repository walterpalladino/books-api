
use crate::model::{Book, NewBook, SearchQuery};
use crate::state::AppState;

#[derive(Debug)]
pub enum ServiceError {
    BookMissingFields,
    InvalidPrice,
    BookAlreadyExist,
    BookNotFound,
    Database,
}

pub type ServiceResult<T> = std::result::Result<T, ServiceError>;


pub async fn list_books(state: &AppState, query: SearchQuery) -> ServiceResult<Vec<Book>> {
    state
        .books
        .search(&query)
        .await
        .map_err(|_| ServiceError::Database)
}

pub async fn get_book(state: &AppState, id: i64) -> ServiceResult<Book> {
    match state.books.find_by_id(id).await {
        Ok(Some(book)) => Ok(book),
        Ok(None)       => Err(ServiceError::BookNotFound),
        Err(_)         => Err(ServiceError::Database),
    }
}


pub async fn create_book(state: &AppState, new: NewBook) -> ServiceResult<Book> {
    if new.title.trim().is_empty() || new.author.trim().is_empty() || new.isbn.trim().is_empty() {
        return Err(ServiceError::BookMissingFields);
    }
    if new.price_cents < 0 {
        return Err(ServiceError::InvalidPrice);
    }

    match state.books.insert(new).await {
        Ok(book) => Ok(book),
        Err(e) if e.as_database_error().is_some_and(|db| db.is_unique_violation()) => {
            Err(ServiceError::BookAlreadyExist)
        }
        Err(_) => Err(ServiceError::Database),
    }
}
