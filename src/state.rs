use crate::sqlite_store::BookRepo;

#[derive(Clone)]
pub struct AppState {
    pub books: BookRepo,
}