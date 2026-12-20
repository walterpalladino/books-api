mod handlers;
mod model;
mod seed;
mod service;
mod db;
mod dto;
mod sqlite_store;
mod state;

use axum::{Router, routing::get};

use crate::state::AppState;

#[tokio::main]
async fn main() {

    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite::memory:".to_string());
    let pool = db::connect(&database_url).await;
    let repo = sqlite_store::BookRepo::new(pool);

    let seed_count: usize = std::env::var("SEED_COUNT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);

    let existing = repo.count().await.expect("cannot count books");
    if existing == 0 {
        let inserted = seed::seed(&repo, seed_count).await;
        println!("Seeded {inserted} dummy books");
    } else {
        println!("Seed skipped: database already has {existing} books");
    }


    let state = AppState {
        books: repo,
    };

    let app = Router::new()
        .route("/books", get(handlers::list_books).post(handlers::create_book))
        .route("/books/{id}", get(handlers::get_book))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
