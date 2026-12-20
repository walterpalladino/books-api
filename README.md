# Books API

A small REST API for managing books, written in Rust as a learning project.

It shows how to build a web service in layers (handlers, service, repository), store data in SQLite, validate input, and return errors as JSON.

## Tech stack

| Crate | Used for |
|---|---|
| [axum](https://crates.io/crates/axum) | HTTP server and routing |
| [tokio](https://crates.io/crates/tokio) | async runtime |
| [sqlx](https://crates.io/crates/sqlx) | SQLite database access |
| [serde](https://crates.io/crates/serde) | JSON serialization |
| [chrono](https://crates.io/crates/chrono) | timestamps |
| [rust_decimal](https://crates.io/crates/rust_decimal) | exact prices in the API |
| [dotenvy](https://crates.io/crates/dotenvy) | loading settings from `.env` |
| [rand](https://crates.io/crates/rand) | generating sample data |

SQLite is compiled into the program, so you don't need to install it.

## Getting started

You need [Rust](https://www.rust-lang.org/tools/install) (edition 2024). [jq](https://jqlang.org/) is optional, for pretty-printing JSON.

```sh
cp .env.example .env    # optional, see Configuration
cargo run
```

The server listens on `http://127.0.0.1:3000`. Try it:

```sh
curl -s localhost:3000/books | jq
```

## Configuration

Settings are read from environment variables. A `.env` file in the project root is loaded at startup, and variables set on the command line take priority over it.

| Variable | Default | Description |
|---|---|---|
| `DATABASE_URL` | `sqlite::memory:` | Where the data is stored |
| `SEED_COUNT` | `20` | How many sample books to create on startup |

Two common values for `DATABASE_URL`:

- `sqlite::memory:` keeps the data in memory. It starts empty on every run and is gone when the server stops.
- `sqlite://books.db?mode=rwc` stores the data in `books.db`, in the folder you run `cargo run` from. `mode=rwc` lets SQLite create the file if it doesn't exist.

The sample books are only created when the database is empty, so restarting with a file database doesn't add them again.

## API

| Method | Path | Description | Success |
|---|---|---|---|
| `GET` | `/books` | List books, with optional filters | `200` |
| `GET` | `/books/{id}` | Get one book | `200` |
| `POST` | `/books` | Create a book | `201` |

### Search filters

All filters are optional and can be combined.

| Parameter | Matches |
|---|---|
| `q` | text in the title or author |
| `author` | text in the author |
| `genre` | the exact genre |
| `year_from` | books from this year on |
| `year_to` | books up to this year |

Text matching ignores upper and lower case.

```sh
curl -s "localhost:3000/books?genre=history&year_from=2000" | jq
```

### A book

```json
{
  "id": 21,
  "title": "Dune",
  "author": "Frank Herbert",
  "genre": "Sci-Fi",
  "year": 1965,
  "pages": 412,
  "isbn": "9780441013593",
  "price": 19.99,
  "created_at": "2026-12-20T22:30:33.739Z",
  "updated_at": "2026-12-20T22:30:33.739Z"
}
```

To create one, send the same fields without `id`, `created_at` and `updated_at`, which the server sets:

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Dune","author":"Frank Herbert","genre":"Sci-Fi","year":1965,"pages":412,"isbn":"9780441013593","price":19.99}'
```

### Rules

- `title`, `author` and `isbn` are required.
- `price` must be zero or more, with at most 2 decimals.
- A book is a duplicate if another book has the same ISBN, or the same title and author (ignoring case).

### Errors

Errors from the API's rules are JSON:

| Status | When | Body |
|---|---|---|
| `400` | a rule above is broken | `{"error":"title, author and isbn are required"}` |
| `404` | no book with that id | `{"error":"book not found"}` |
| `409` | duplicate book | `{"error":"book already exists"}` |
| `500` | database problem | `{"error":"database error"}` |

Requests that can't be read at all are rejected by axum with a plain-text message: invalid JSON (`400`), a missing or wrongly typed field (`422`), or no `Content-Type: application/json` header (`415`).

## Project structure

```
src/
├── main.rs           startup: config, database, seed, routes
├── handlers.rs       HTTP layer: requests, responses, error status codes
├── dto.rs            JSON shapes sent and received (price as 19.99)
├── service.rs        business rules and validation
├── sqlite_store.rs   repository: the SQL queries
├── db.rs             connection and table creation
├── model.rs          internal types (price in cents)
├── state.rs          shared state given to every handler
└── seed.rs           sample data
```

A request goes through the layers in order:

```
handlers  →  service  →  sqlite_store  →  SQLite
```

Each layer only talks to the next one. For example, the service doesn't know about HTTP, and the handlers don't write SQL.

### How prices are stored

Money needs exact values, and floating-point numbers can't store most decimals exactly. The price is kept as a whole number of cents inside the app and the database (`19.99` is stored as `1999`). It is converted to and from a decimal only in `dto.rs`, when JSON comes in or goes out.

## Testing

Run the unit tests:

```sh
cargo test
```

[TESTS.md](TESTS.md) has a series of `curl` commands covering every feature, with the expected result of each one.
