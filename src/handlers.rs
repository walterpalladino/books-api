use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    response::Response,
};

use serde::Serialize;

use crate::state::AppState;

use crate::dto::{BookDto, NewBookDto};
use crate::model::{NewBook, SearchQuery};

use crate::service;
use crate::service::{ServiceError};

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            ServiceError::BookNotFound      => (StatusCode::NOT_FOUND,   "book not found"),
            ServiceError::BookMissingFields => (StatusCode::BAD_REQUEST, "title, author and isbn are required"),
            ServiceError::InvalidPrice      => (StatusCode::BAD_REQUEST, "price must be zero or more, with at most 2 decimals"),
            ServiceError::BookAlreadyExist  => (StatusCode::CONFLICT,    "book already exists"),
            ServiceError::Database => (StatusCode::INTERNAL_SERVER_ERROR, "database error"),
        };
        (status, Json(ErrorBody{ error: msg.to_string() } )).into_response()
    }
}

#[derive(Serialize)]
struct ErrorBody { error: String }

pub async fn list_books(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Vec<BookDto>>, ServiceError> {

    let books = service::list_books(&state, query).await?;
    Ok(Json(books.into_iter().map(BookDto::from).collect()))
}

pub async fn get_book(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<BookDto>, ServiceError> {

    let book = service::get_book(&state, id).await?;
    Ok(Json(BookDto::from(book)))
}

pub async fn create_book(
    State(state): State<AppState>,
    Json(dto): Json<NewBookDto>,
) -> Result<(StatusCode, Json<BookDto>), ServiceError> {

    let new = NewBook::try_from(dto)?;  // price 19.99 -> 1999 cents
    let book = service::create_book(&state, new).await?;
    Ok((StatusCode::CREATED, Json(BookDto::from(book))))
}
