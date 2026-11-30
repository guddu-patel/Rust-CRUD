# Rust CRUD – Posts API

A small REST API for managing blog posts, written in Rust with [Axum](https://github.com/tokio-rs/axum), [SQLx](https://github.com/launchbadge/sqlx) and PostgreSQL.

## Features

- Create a post
- List all posts (newest first)
- Read a single post by id
- Update a post (partial update: send only the fields you want to change)
- Delete a post
- Input validation with clear JSON error messages
- Database schema is created automatically on startup (embedded SQL migration)

## Tech stack

| Purpose | Crate |
|---|---|
| Web framework | `axum` |
| Async runtime | `tokio` |
| Database access + migrations | `sqlx` (PostgreSQL) |
| JSON | `serde` |
| Timestamps | `chrono` |
| Environment variables from `.env` | `dotenvy` |
| Logging | `tracing`, `tracing-subscriber` |

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (recent stable toolchain, edition 2024 – Rust 1.85 or newer)
- [PostgreSQL](https://www.postgresql.org/download/) running locally (pgAdmin is optional, just a GUI for it)

## Getting started

### 1. Create the database

In pgAdmin: right-click **Databases → Create → Database…** and name it `rust-crud`.

Or with `psql`:

```sql
CREATE DATABASE "rust-crud";
```

> The name contains a hyphen, so it must be quoted in SQL. You don't need to create any tables – the app does that for you.

### 2. Configure environment variables

Copy the example file and fill in your PostgreSQL password:

```powershell
# Windows (PowerShell)
Copy-Item .env.example .env
```

```bash
# macOS / Linux
cp .env.example .env
```

Then edit `.env`:

```env
DATABASE_URL=postgres://postgres:YOUR_PASSWORD@localhost:5432/rust-crud
# Optional (default shown)
# BIND_ADDR=127.0.0.1:3000
```

| Variable | Required | Default | Description |
|---|---|---|---|
| `DATABASE_URL` | yes | – | PostgreSQL connection string: `postgres://USER:PASSWORD@HOST:PORT/DBNAME` |
| `BIND_ADDR` | no | `127.0.0.1:3000` | Address and port the server listens on |

If your password contains special characters (`@`, `:`, `/`, `#`, `%`, …), URL-encode them (for example `@` becomes `%40`).

`.env` is listed in `.gitignore`, so your password is never committed. Never commit real credentials.

### 3. Run the server

```bash
cargo run
```

On first run, Cargo downloads and compiles the dependencies, which can take a few minutes. When the server is ready you will see:

```
INFO rust_crud: listening on http://127.0.0.1:3000
```

The `posts` table is created automatically the first time the app starts. Logs are printed at the default `INFO` level (`RUST_LOG` filtering is not enabled).

### 4. Try it out

See [API reference](#api-reference) below.

## API reference

Base URL: `http://127.0.0.1:3000`

| Action | Method | Path | Body | Success |
|---|---|---|---|---|
| Create post | `POST` | `/posts` | `{"title": "...", "content": "..."}` | `201 Created` + post |
| List all posts | `GET` | `/posts` | – | `200 OK` + array of posts |
| Get post by id | `GET` | `/posts/{id}` | – | `200 OK` + post |
| Update post | `PUT` | `/posts/{id}` | `{"title": "..."}` and/or `{"content": "..."}` | `200 OK` + updated post |
| Delete post | `DELETE` | `/posts/{id}` | – | `204 No Content` |

### Post object

```json
{
  "id": 1,
  "title": "Hello",
  "content": "First post",
  "created_at": "2026-11-30T05:00:00.123456Z",
  "updated_at": "2026-11-30T05:00:00.123456Z"
}
```

### Validation rules

- `title`: required on create, trimmed, must not be empty, at most 255 characters.
- `content`: required on create, trimmed, must not be empty.
- Update: at least one of `title` / `content` must be provided; any field you do provide follows the same rules.

### Error responses

All errors are JSON in the form `{"error": "message"}`.

| Status | When |
|---|---|
| `400 Bad Request` | Validation failed (empty/too long fields, no fields on update) |
| `404 Not Found` | No post with that id |
| `500 Internal Server Error` | Database or unexpected error (details are logged server-side, not returned) |

Malformed JSON or a non-numeric id is rejected by Axum with a `4xx` response (`400`, `415` or `422`).

## Example requests

### PowerShell (Windows)

```powershell
$base = "http://127.0.0.1:3000"

# Create
Invoke-RestMethod -Method Post -Uri "$base/posts" -ContentType "application/json" `
  -Body '{"title":"Hello","content":"First post"}'

# List all
Invoke-RestMethod -Uri "$base/posts"

# Get by id
Invoke-RestMethod -Uri "$base/posts/1"

# Update (partial)
Invoke-RestMethod -Method Put -Uri "$base/posts/1" -ContentType "application/json" `
  -Body '{"title":"Hello, updated"}'

# Delete
Invoke-RestMethod -Method Delete -Uri "$base/posts/1"
```

### curl (macOS / Linux / Git Bash)

```bash
BASE=http://127.0.0.1:3000

# Create
curl -X POST $BASE/posts -H "Content-Type: application/json" \
  -d '{"title":"Hello","content":"First post"}'

# List all
curl $BASE/posts

# Get by id
curl $BASE/posts/1

# Update (partial)
curl -X PUT $BASE/posts/1 -H "Content-Type: application/json" \
  -d '{"title":"Hello, updated"}'

# Delete
curl -X DELETE $BASE/posts/1 -i
```

## Project structure

```
.
├── Cargo.toml
├── Cargo.lock
├── .env.example                 # template for local configuration
├── migrations/
│   └── 20261129000000_create_posts.sql   # creates the `posts` table
└── src/
    ├── main.rs                  # startup, DB pool, migrations, routes
    ├── handlers.rs              # create / list / get / update / delete handlers
    ├── models.rs                # Post, CreatePost, UpdatePost + validation + tests
    └── error.rs                 # AppError -> HTTP status + JSON error body
```

## Database schema

```sql
CREATE TABLE IF NOT EXISTS posts (
    id         BIGSERIAL PRIMARY KEY,
    title      VARCHAR(255) NOT NULL,
    content    TEXT         NOT NULL,
    created_at TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
```

Migrations live in `migrations/` and are embedded into the binary at compile time. To change the schema, add a **new** migration file (for example `20261201000000_add_author.sql`); do not edit an existing one after it has been applied.

## Development

```bash
cargo test      # run unit tests (input validation; no database needed)
cargo clippy    # lint
cargo fmt       # format
cargo build --release   # optimized build
```

The current tests cover input validation only. Endpoint-level tests against a real database are not included yet.

## Troubleshooting

| Problem | Fix |
|---|---|
| `DATABASE_URL must be set` | Create the `.env` file in the project root (next to `Cargo.toml`) – see step 2. |
| `password authentication failed for user "postgres"` | The password in `DATABASE_URL` is wrong, or needs URL-encoding. |
| `database "rust-crud" does not exist` | Create the database first – see step 1. |
| `connection refused` / timeout | PostgreSQL isn't running, or it is on a different host/port than in `DATABASE_URL`. Default port is `5432`. |
| `address already in use` | Another program uses port 3000. Set a different `BIND_ADDR`, e.g. `127.0.0.1:8080`. |
