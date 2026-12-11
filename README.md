# Laravel Rust API

A production-ready, API-only Laravel for Rust starter kit following REST API best practices. Headless API for mobile apps, SPAs, or microservices with zero frontend dependencies.

[![Rust Version](https://img.shields.io/badge/Rust-1.100%2B-orange)](https://rust-lang.org)
[![Laravel for Rust](https://img.shields.io/badge/Laravel%20for%20Rust-0.3.x-red)](https://laravel.com/rust)
[![License](https://img.shields.io/badge/License-MIT-green)](LICENSE.md)

## Features

- **API-Only** - Headless architecture, no frontend dependencies
- **Token Authentication** - API token auth with configurable expiration (Sanctum-like)
- **Email Verification** - Built-in email verification flow with signed URLs
- **Password Reset** - Secure password reset with token-based flow
- **API Versioning** - URI-based versioning (`/api/v1`, `/api/v2`) with migration support
- **Request Validation** - Type-safe request bodies with compile-time validation
- **OpenAPI Documentation** - Auto-generated Swagger UI via utoipa
- **Modern Testing** - `#[laravel::test]` with async support and database transactions
- **Code Quality** - `cargo clippy` and `cargo fmt` enforced, 31+ tests included
- **Docker Ready** - Multi-stage build with security best practices (distroless runtime)
- **Standardized Responses** - Consistent JSON response format
- **Email Integration** - Queue-based email sending with fake mail driver for testing
- **Database Migrations** - Type-safe SQL migrations with sqlx

## Requirements

- Docker & Docker Compose
- Or: Rust 1.100+, Cargo 1.80+, PostgreSQL 16+

## Quick Start

### With Docker (Recommended)

```bash
# Clone the repository
git clone https://github.com/LeinahI/laravel-rust-api-kit.git
cd laravel-rust-api-kit

# Copy environment file
cp .env.example .env

# Build and start containers
docker compose build
docker compose up -d

# Run migrations
docker compose exec app migrate --force

# Run tests to verify installation
docker compose exec app cargo test

# API ready at http://localhost:8000
# Swagger UI at http://localhost:8000/docs
```

### Without Docker (Local Development)

```bash
# Install Rust (https://rustup.rs)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone and build
git clone https://github.com/LeinahI/laravel-rust-api-kit.git
cd laravel-rust-api-kit
cargo build --release

# Configure
cp .env.example .env
export DATABASE_URL="postgres://user:password@localhost:5432/laravel_rust_api"

# Database (create manually or use migrations)
psql -c "CREATE DATABASE laravel_rust_api;"

# Run migrations
cargo run -- migrate --force

# Start development server
cargo run

# Verify tests pass
cargo test
```

## API Documentation

Once running, access the auto-generated documentation:

- **Swagger UI**: [http://localhost:8000/docs](http://localhost:8000/docs)
- **OpenAPI JSON**: [http://localhost:8000/openapi.json](http://localhost:8000/openapi.json)

## Authentication

This kit uses **API token authentication** with configurable expiration (like Laravel Sanctum's `token_prefix` and expiration settings).

### Register a New User

```bash
curl -X POST http://localhost:8000/api/v1/register \
  -H "Content-Type: application/json" \
  -H "Accept: application/json" \
  -d '{
    "name": "John Doe",
    "email": "john@example.com",
    "password": "password123",
    "password_confirmation": "password123"
  }'
```

**Response:**
```json
{
  "success": true,
  "message": "User registered successfully. Please check your email to verify your account.",
  "data": {
    "user": {
      "id": 1,
      "name": "John Doe",
      "email": "john@example.com",
      "email_verified_at": null,
      "created_at": "2026-01-15T10:30:00+00:00"
    },
    "token": "1|abc123..."
  }
}
```

### Login

```bash
curl -X POST http://localhost:8000/api/v1/login \
  -H "Content-Type: application/json" \
  -H "Accept: application/json" \
  -d '{
    "email": "john@example.com",
    "password": "password123"
  }'
```

### Using the Token

Include the token in the `Authorization` header for protected routes:

```bash
curl -X GET http://localhost:8000/api/v1/me \
  -H "Authorization: Bearer 1|abc123..." \
  -H "Accept: application/json"
```

### Logout

```bash
curl -X POST http://localhost:8000/api/v1/logout \
  -H "Authorization: Bearer 1|abc123..." \
  -H "Accept: application/json"
```

### Email Verification

After registration, users receive a verification email. The kit integrates email verification checks.

**Verify Email (via signed URL from email):**
```bash
curl -X POST "http://localhost:8000/api/v1/email/verify/{id}/{hash}" \
  -H "Authorization: Bearer 1|abc123..." \
  -H "Accept: application/json"
```

**Resend Verification Email:**
```bash
curl -X POST http://localhost:8000/api/v1/email/resend \
  -H "Authorization: Bearer 1|abc123..." \
  -H "Content-Type: application/json" \
  -H "Accept: application/json"
```

### Password Reset

**Request Password Reset Link:**
```bash
curl -X POST http://localhost:8000/api/v1/forgot-password \
  -H "Content-Type: application/json" \
  -H "Accept: application/json" \
  -d '{"email": "john@example.com"}'
```

**Reset Password (with token from email):**
```bash
curl -X POST http://localhost:8000/api/v1/reset-password \
  -H "Content-Type: application/json" \
  -H "Accept: application/json" \
  -d '{
    "email": "john@example.com",
    "token": "reset-token-from-email",
    "password": "newpassword123",
    "password_confirmation": "newpassword123"
  }'
```

## API Endpoints

### Version 1 (`/api/v1`)

| Method | Endpoint                     | Auth | Description                   | Rate Limit |
|--------|------------------------------|------|-------------------------------|------------|
| POST   | /register                    | No   | Register new user             | 5/min      |
| POST   | /login                       | No   | Get authentication token      | 5/min      |
| POST   | /logout                      | Yes  | Revoke current token          | 120/min    |
| GET    | /me                          | Yes  | Get current user profile      | 120/min    |
| POST   | /email/verify/{id}/{hash}    | Yes  | Verify email address          | 120/min    |
| POST   | /email/resend                | Yes  | Resend verification email     | 6/min      |
| POST   | /forgot-password             | No   | Request password reset link   | 6/min      |
| POST   | /reset-password              | No   | Reset password with token     | 6/min      |

## Response Format

All API responses follow a consistent format:

### Success Response

```json
{
  "success": true,
  "message": "Operation successful",
  "data": {
    // Response data here
  }
}
```

### Error Response

```json
{
  "success": false,
  "message": "Error description",
  "errors": {
    "field": ["Validation error message"]
  }
}
```

### HTTP Status Codes

| Code | Description |
|------|-------------|
| 200  | Success |
| 201  | Resource created |
| 204  | No content |
| 400  | Bad request (validation error) |
| 401  | Unauthorized (missing/invalid token) |
| 403  | Forbidden (insufficient permissions) |
| 404  | Not found |
| 422  | Unprocessable entity (validation failed) |
| 429  | Too many requests (rate limit exceeded) |
| 500  | Server error |

## Project Structure

```
laravel-rust-api-kit/
├── src/
│   ├── app.rs                     # Application configuration
│   ├── config/                    # Configuration structs
│   │   ├── mod.rs
│   │   ├── auth.rs               # Auth config (token expiration)
│   │   └── sentry.rs             # Error tracking
│   ├── http/
│   │   ├── guards.rs             # Request guards (auth)
│   │   ├── responses.rs          # Response types
│   │   ├── middleware/           # HTTP middleware
│   │   └── handlers/             # Request handlers
│   │       ├── api/
│   │       │   └── v1/           # Version 1 handlers
│   │       │       ├── mod.rs
│   │       │       ├── auth.rs
│   │       │       └── verification.rs
│   │       └── docs.rs           # API docs handler
│   ├── models/                    # Database models
│   ├── routes/                    # Route definitions
│   ├── events/                    # Application events
│   ├── listeners/                 # Event listeners
│   ├── console/                   # Console commands
│   └── lib.rs                     # Library exports
├── database/
│   ├── migrations/                # SQL migrations
│   └── seeders/                   # Database seeders
├── tests/                         # Feature and unit tests
├── docker-compose.yml
├── Dockerfile
├── .env.example                   # Environment template
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## API Versioning

This kit supports URI-based API versioning with `/api/v1`, `/api/v2`, etc. routes.

### Adding a New API Version

1. Create handlers in `src/http/handlers/api/v2/`
2. Create routes in `src/routes/api/v2.rs`:

```rust
use axum::routing::{get, post};
use crate::http::handlers::api::v2::*;

pub fn routes() -> axum::Router {
    axum::Router::new()
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        // ... more routes
}
```

3. Add to `src/routes/api/mod.rs`:

```rust
pub mod v2;

pub fn routes() -> axum::Router {
    axum::Router::new()
        .nest("/v1", v1::routes())
        .nest("/v2", v2::routes())
}
```

4. Update OpenAPI spec in `src/openapi.rs` to include v2 paths

## Rate Limiting

Configure in `src/routes/api/mod.rs`. Default limits:

| Limiter | Limit | Use Case |
|---------|-------|----------|
| `auth` | 5/min | Login/register (brute force protection) |
| `default` | 60/min | General API endpoints |
| `authenticated` | 120/min | Logged-in user endpoints |

Currently implemented via route-level middleware. Extend with tower-governor for distributed rate limiting.

## Request Validation

Requests use Axum's `Valid<T>` extractor with serde validation:

```rust
use axum::extract::rejection::JsonRejection;
use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8))]
    pub password: String,
}

pub async fn login(
    Valid(payload): Valid<LoginRequest>,
) -> impl IntoResponse {
    // payload is guaranteed valid here
}
```

## Query Building

Use `sqlx::query!()` macros for compile-time verified SQL:

```rust
let users = sqlx::query!(
    "SELECT id, name, email FROM users WHERE status = $1 ORDER BY created_at DESC",
    "active"
)
.fetch_all(&pool)
.await?;
```

## Middleware

The kit includes production-ready middleware patterns.

### Available Middleware

| Name | Purpose | Location |
|------|---------|----------|
| `auth` | Verifies API token and injects user | `src/http/guards.rs` |
| `trace` | Request logging and tracing | `src/http/middleware/` |

### Using Middleware

```rust
use axum::middleware::Next;

pub async fn custom_middleware(
    req: Request,
    next: Next,
) -> Response {
    // Before request
    let response = next.run(req).await;
    // After response
    response
}
```

## Testing

Run tests with `#[laravel::test]`:

```bash
# Run all tests
cargo test

# Run specific test
cargo test auth::login

# Run with output
cargo test -- --nocapture

# Run with parallel jobs
cargo test -- --test-threads=1
```

### Writing Tests

```rust
#[laravel::test]
async fn test_user_can_login(app: app::Application) -> Result<()> {
    let user = User::factory().create(&app.db()).await?;
    
    let response = app.post("/api/v1/login")
        .json(json!({
            "email": user.email,
            "password": "password",
        }))
        .await;
    
    assert_eq!(response.status(), 200);
    Ok(())
}
```

### Database in Tests

Tests run in transactions and are automatically rolled back:

```rust
#[laravel::test]
async fn test_with_database(app: app::Application) -> Result<()> {
    // Database transaction starts
    let user = User::factory().create(&app.db()).await?;
    
    // ... test assertions ...
    
    // Transaction rolls back automatically
    Ok(())
}
```

### Faking External Services

```rust
#[laravel::test]
async fn test_sends_verification_email(app: app::Application) -> Result<()> {
    mail::fake();  // Start faking mail
    
    app.post("/api/v1/register")
        .json(json!({ /* ... */ }))
        .await;
    
    mail::assert_sent_count(1);
    Ok(())
}
```

## Code Quality

This kit uses strict Rust standards:

### Tools

| Tool | Purpose | Command |
|------|---------|---------|
| `cargo clippy` | Linting | `cargo clippy -- -D warnings` |
| `cargo fmt` | Code formatting | `cargo fmt --all` |
| `cargo test` | Testing | `cargo test` |
| `cargo doc` | Documentation | `cargo doc --open` |

### Running Checks

```bash
# Full quality check
cargo fmt --all && cargo clippy -- -D warnings && cargo test

# In Docker
docker compose exec app sh -c "cargo fmt --all && cargo clippy -- -D warnings && cargo test"
```

## Development Commands

```bash
# Run development server
cargo run

# Run with hot reload (requires cargo-watch)
cargo watch -x run

# List all routes
cargo run -- route:list

# Check compilation without building
cargo check

# Generate documentation
cargo doc --open

# Run migrations
cargo run -- migrate --force

# Create migration
cargo run -- make:migration create_posts_table

# Seed database
cargo run -- seed
```

## Environment Configuration

Key `.env` variables:

```env
# Application
APP_NAME="Laravel Rust API"
APP_ENV=local
APP_DEBUG=true
APP_URL=http://localhost:8000
SERVER_HOST=0.0.0.0
SERVER_PORT=8000

# Database (PostgreSQL)
DATABASE_URL=postgres://laravel:secret@localhost:5432/laravel_rust_api

# Authentication
TOKEN_EXPIRATION=    # Minutes until API tokens expire (empty = never)

# Email
MAIL_FROM_ADDRESS=noreply@example.com

# Docker
REVERB_APP_ID=laravel
REVERB_APP_KEY=laravel
REVERB_APP_SECRET=laravel
```

## Deployment

### Production Checklist

- [ ] Set `APP_ENV=production` and `APP_DEBUG=false`
- [ ] Configure PostgreSQL with proper backups
- [ ] Set `APP_URL` to your production domain
- [ ] Enable HTTPS and update `SERVER_HOST` / `SERVER_PORT`
- [ ] Configure `TOKEN_EXPIRATION` appropriately (e.g., 43200 = 30 days)
- [ ] Set up error tracking (Sentry)
- [ ] Configure email service (SendGrid, AWS SES, etc.)
- [ ] Enable logging and monitoring
- [ ] Set up automated backups
- [ ] Run `cargo build --release` for optimized binary

### Docker Production

```bash
# Build production image
docker build -t laravel-rust-api-kit:latest .

# Run with production settings
docker run -e APP_ENV=production -p 8000:8000 laravel-rust-api-kit:latest
```

## Extending the Kit

### Adding a New Resource (CRUD Example)

1. **Create Migration:**
```bash
cargo run -- make:migration create_posts_table
```

2. **Define Model (`src/models/post.rs`):**
```rust
use laravel::models::{Model, HasFactory};

#[derive(Debug, Clone, Model)]
#[table = "posts"]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub content: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
```

3. **Create Handler (`src/http/handlers/api/v1/posts.rs`):**
```rust
pub async fn index(State(app): State<Application>) -> impl IntoResponse {
    let posts = sqlx::query_as::<_, Post>("SELECT * FROM posts")
        .fetch_all(&app.db)
        .await?;
    
    response::success(posts)
}
```

4. **Add Routes (`src/routes/api/v1.rs`):**
```rust
.route("/posts", get(posts::index).post(posts::store))
.route("/posts/:id", get(posts::show).put(posts::update).delete(posts::destroy))
```

5. **Write Tests (`tests/posts.rs`):**
```rust
#[laravel::test]
async fn test_list_posts(app: app::Application) -> Result<()> {
    let response = app.get("/api/v1/posts").await;
    assert_eq!(response.status(), 200);
    Ok(())
}
```

## Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes with conventional commits
4. Push to the branch
5. Open a Pull Request

## License

This project is open-sourced software licensed under the [MIT License](LICENSE.md).

## Credits

- [Laravel for Rust](https://laravel.com/rust) - The Rust framework
- [Laravel API Kit](https://github.com/Grazulex/laravel-api-kit) - Base reference of this api kit
- [Axum](https://github.com/tokio-rs/axum) - Web framework
- [SQLx](https://github.com/launchbadge/sqlx) - Type-safe SQL
- [Tokio](https://tokio.rs/) - Async runtime
- [Utoipa](https://github.com/juhaku/utoipa) - OpenAPI documentation

## Support

- Documentation: [Laravel for Rust Docs](https://laravel.com/rust/docs)
- Issues: GitHub Issues
- Discussions: GitHub Discussions
