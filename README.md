# laravel-rust-hello

A tiny API built with [Laravel Rust](https://laravel.com/rust) (beta).

## Requirements

- Rust 1.99 or newer (`rustup update stable`)

## Run

```bash
cargo run -- serve          # http://127.0.0.1:8000
cargo test
```

## Endpoints

| Method | Path           | Description                       |
|--------|----------------|-----------------------------------|
| GET    | `/up`          | Health check                      |
| GET    | `/api/version` | Returns the Laravel Rust version  |
| POST   | `/api/greet`   | Body `{"name": "..."}`, validated |

```bash
curl -X POST localhost:8000/api/greet \
  -H 'Content-Type: application/json' -H 'Accept: application/json' \
  -d '{"name":"Lib"}'
# {"message":"Hello, Lib!"}
```

## Layout

- `src/app.rs`: application setup and routing
- `src/routes/api.rs`: API routes
- `src/http/greet.rs`: handler and typed validated request
- `tests/api.rs`: feature tests
