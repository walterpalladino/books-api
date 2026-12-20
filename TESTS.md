# Manual API tests

A series of `curl` commands covering every feature of the API, with the expected result of each one.

## Setup

Start the server with a fresh in-memory database and the 20 default seed books:

```sh
SEED_COUNT=20 DATABASE_URL=sqlite::memory: cargo run
```

Variables set on the command line override `.env`, so these results don't depend on what `.env` contains. The seed always generates the same books (fixed random seed), so the ids and results below are stable.

Run the sections **in order**: the POST tests create books, and later tests expect them.

`jq -c '[.[].id]'` prints only the ids of a list, which keeps the filter results short. Errors produced by axum itself (422, 415, invalid URL or JSON) are **plain text**, not JSON, so those commands don't use `jq`.

---

## 1. List books

### All books

```sh
curl -s localhost:3000/books | jq length
# 20
```

```sh
curl -s localhost:3000/books | jq '.[0]'
```

```json
{
  "id": 1,
  "title": "The Hidden Mountain, Vol. 2",
  "author": "Oscar Castro",
  "genre": "Biography",
  "year": 1980,
  "pages": 875,
  "isbn": "9780000000019",
  "price": 38.95,
  "created_at": "...",
  "updated_at": "..."
}
```

`created_at` and `updated_at` are the time the server started.

## 2. Search filters

### Free text (`q`): matches title

```sh
curl -s "localhost:3000/books?q=algorithm" | jq -c '[.[].id]'
# [3,4,8,9,15]
```

### Free text (`q`): matches author, case-insensitive

```sh
curl -s "localhost:3000/books?q=TANAKA" | jq -c '[.[].id]'
# [2,11,14]   Clara Tanaka, Javier Tanaka (x2)
```

### Author substring

```sh
curl -s "localhost:3000/books?author=novak" | jq -c '[.[].id]'
# [3,5,7]   Oscar, Isabel and Paula Novak
```

### Genre, exact match, case-insensitive

```sh
curl -s "localhost:3000/books?genre=fantasy" | jq -c '[.[].id]'
# [2,12,13,15]
```

### Year from

```sh
curl -s "localhost:3000/books?year_from=2010" | jq -c '[.[].id]'
# [9,10,11,16,17,18]
```

### Year range

```sh
curl -s "localhost:3000/books?year_from=1960&year_to=1975" | jq -c '[.[].id]'
# [3,6,12,14,15,20]
```

### Genre plus year

```sh
curl -s "localhost:3000/books?genre=history&year_from=2000" | jq -c '[.[].id]'
# [17,19]   The Burning Empire (2017), The Wandering Signal (2008)
```

### Free text plus author

```sh
curl -s "localhost:3000/books?q=signal&author=ortega" | jq -c '[.[].id]'
# [12,20]   The Frozen Signal, The Broken Signal
```

### No match returns an empty list, not an error

```sh
curl -si "localhost:3000/books?genre=poetry"
# HTTP/1.1 200 OK
# []
```

## 3. Get one book

### Existing book

```sh
curl -s localhost:3000/books/1 | jq '{id, title, price}'
# { "id": 1, "title": "The Hidden Mountain, Vol. 2", "price": 38.95 }
```

### Missing book

```sh
curl -si localhost:3000/books/999
# HTTP/1.1 404 Not Found
# {"error":"book not found"}
```

### Id that is not a number (plain text, from axum)

```sh
curl -si localhost:3000/books/abc
# HTTP/1.1 400 Bad Request
# Invalid URL: Cannot parse `abc` to a `i64`
```

## 4. Create a book

### Valid book

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Dune","author":"Frank Herbert","genre":"Sci-Fi","year":1965,"pages":412,"isbn":"9780441013593","price":19.99}'
# HTTP/1.1 201 Created
# {"id":21,"title":"Dune","author":"Frank Herbert","genre":"Sci-Fi","year":1965,"pages":412,
#  "isbn":"9780441013593","price":19.99,"created_at":"...","updated_at":"..."}
```

### The new book is found by search

```sh
curl -s "localhost:3000/books?q=dune" | jq -c '[.[] | {id, title, price}]'
# [{"id":21,"title":"Dune","price":19.99}]
```

### Price of zero is allowed

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Free Book","author":"Nobody","genre":"Fiction","year":2020,"pages":10,"isbn":"9780000000999","price":0}'
# HTTP/1.1 201 Created
# {"id":22,...,"price":0.0,...}
```

### Whole number price

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Five","author":"Nobody","genre":"Fiction","year":2020,"pages":10,"isbn":"9780000000998","price":5}'
# HTTP/1.1 201 Created
# {"id":23,...,"price":5.0,...}
```

## 5. Duplicates

These need Dune from section 4.

### Same book again

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Dune","author":"Frank Herbert","genre":"Sci-Fi","year":1965,"pages":412,"isbn":"9780441013593","price":19.99}'
# HTTP/1.1 409 Conflict
# {"error":"book already exists"}
```

### Same title and author in different case, new ISBN

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"DUNE","author":"frank herbert","genre":"Sci-Fi","year":1965,"pages":412,"isbn":"9780441172719","price":19.99}'
# HTTP/1.1 409 Conflict
# {"error":"book already exists"}
```

### Same ISBN, different title

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Dune Messiah","author":"Frank Herbert","genre":"Sci-Fi","year":1969,"pages":256,"isbn":"9780441013593","price":17.50}'
# HTTP/1.1 409 Conflict
# {"error":"book already exists"}
```

## 6. Validation errors (JSON, from the service)

### Missing title

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"author":"Frank Herbert","genre":"Sci-Fi","year":1965,"pages":412,"isbn":"9780441013593","price":19.99}'
# HTTP/1.1 400 Bad Request
# {"error":"title, author and isbn are required"}
```

### Blank title

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"   ","author":"Frank Herbert","genre":"Sci-Fi","year":1965,"pages":412,"isbn":"9780441013593","price":19.99}'
# HTTP/1.1 400 Bad Request
# {"error":"title, author and isbn are required"}
```

### Missing ISBN

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Children of Dune","author":"Frank Herbert","genre":"Sci-Fi","year":1976,"pages":444,"price":18.00}'
# HTTP/1.1 400 Bad Request
# {"error":"title, author and isbn are required"}
```

### Negative price

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Children of Dune","author":"Frank Herbert","genre":"Sci-Fi","year":1976,"pages":444,"isbn":"9780593098240","price":-1}'
# HTTP/1.1 400 Bad Request
# {"error":"price must be zero or more, with at most 2 decimals"}
```

### Price with more than 2 decimals

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Children of Dune","author":"Frank Herbert","genre":"Sci-Fi","year":1976,"pages":444,"isbn":"9780593098240","price":18.999}'
# HTTP/1.1 400 Bad Request
# {"error":"price must be zero or more, with at most 2 decimals"}
```

## 7. Request errors (plain text, from axum)

These are rejected before the handler runs.

### Missing price

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Children of Dune","author":"Frank Herbert","genre":"Sci-Fi","year":1976,"pages":444,"isbn":"9780593098240"}'
# HTTP/1.1 422 Unprocessable Entity
# Failed to deserialize the JSON body into the target type: missing field `price` at line 1 column 117
```

### Wrong type

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Children of Dune","author":"Frank Herbert","genre":"Sci-Fi","year":"soon","pages":444,"isbn":"9780593098240","price":18}'
# HTTP/1.1 422 Unprocessable Entity
# Failed to deserialize the JSON body into the target type: year: invalid type: string "soon", expected u16 at line 1 column 83
```

### Invalid JSON

```sh
curl -si -X POST localhost:3000/books \
  -H 'content-type: application/json' \
  -d '{"title":"Children of Dune",'
# HTTP/1.1 400 Bad Request
# Failed to parse the request body as JSON: EOF while parsing a value at line 1 column 28
```

### Missing content-type header

```sh
curl -si -X POST localhost:3000/books -d '{"title":"x"}'
# HTTP/1.1 415 Unsupported Media Type
# Expected request with `Content-Type: application/json`
```

## 8. Seeding with a file database

The seed only runs when the table is empty. Stop the server, then start it twice with a file:

```sh
DATABASE_URL="sqlite://books.db?mode=rwc" SEED_COUNT=20 cargo run
# Seeded 20 dummy books

# Ctrl+C, then again:
DATABASE_URL="sqlite://books.db?mode=rwc" SEED_COUNT=20 cargo run
# Seed skipped: database already has 20 books
```

If `books.db` was created before the `isbn`, `price_cents`, `created_at` and `updated_at` columns existed, delete it first: `CREATE TABLE IF NOT EXISTS` does not change an existing table.

## 9. Unit tests

```sh
cargo test
# test result: ok. 5 passed
```

They cover the ISBN-13 checksum and the price conversion (19.99 to 1999 cents, rejecting 3 decimals, sending 19.99 as a JSON number).
