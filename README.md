# Omni Deploy

A Rust-based, CLI-first serverless deployment platform where developers deploy code via terminal and get live `*.omni.app` URLs. Each project runs in a Firecracker-isolated MicroVM with built-in Postgres + Redis.

## Architecture

```
┌─────────────┐     ┌──────────────┐     ┌─────────────┐
│  omni-cli   │────▶│   omni-api   │────▶│  PostgreSQL │
│  (Rust CLI) │     │  (Axum HTTP) │     │  (metadata) │
└─────────────┘     └──────┬───────┘     └─────────────┘
                           │
                    ┌──────▼───────┐     ┌─────────────┐
                    │  omni-build  │────▶│  S3 / Local │
                    │ (rootfs +    │     │  (artifacts)│
                    │  detector)   │     └─────────────┘
                    └──────┬───────┘
                           │
                    ┌──────▼───────┐
                    │ omni-runtime │
                    │ (Firecracker │
                    │  VM pool +   │
                    │  proxy)      │
                    └──────────────┘
```

### Crate Overview

| Crate | Description |
|-------|-------------|
| `omni-common` | Shared types, `omni.toml` config parser, enums, errors |
| `omni-cli` | CLI binary (`omni init`, `deploy`, `login`, `logout`, `status`) |
| `omni-api` | Axum HTTP API — auth, projects, builds, API keys, deploy pipeline |
| `omni-build` | Language detection (7 runtimes), rootfs tar.gz builder, S3 storage |
| `omni-runtime` | Firecracker VM client, VM pool, reverse proxy, idle scheduler |

## Prerequisites

- **Rust 1.96+** (install from https://rustup.rs)
- **PostgreSQL 16+** running locally (or Docker)
- **just** command runner (optional, for `justfile` recipes)

## Quick Start — Sirf 4 Steps

### 1. Clone & Build

```bash
git clone https://github.com/mayanksaraswat086-art/omni-deploy.git
cd omni-deploy
cargo build --workspace
```

### 2. Start Server (One Command)

**Docker se** (recommended):
```powershell
powershell -ExecutionPolicy Bypass -File scripts\start.ps1
```
Yeh PostgreSQL + API server background mein start karta hai aur default user register karta hai.

**Docker nahi hai to** PostgreSQL alag se install karo (https://www.postgresql.org/download/) aur phir:
```powershell
$env:DATABASE_URL="postgres://postgres:postgres@localhost:5432/omni_deploy"
$env:JWT_SECRET="my-dev-secret"
cargo run -p omni-api
```

### 3. Deploy Your Project

```bash
cd C:\Users\Mayank\Desktop\your-project
cargo run -p omni-cli -- init --name my-app --language node
cargo run -p omni-cli -- deploy
cargo run -p omni-cli -- status
```

### 4. Docker Production Deploy

#### 1. Start all services

```bash
docker compose up --build
```

This starts:
- **PostgreSQL 16** on port `5432`
- **MinIO (S3-compatible)** on port `9000` (API) and `9001` (console)
- **Omni API** on port `3000` (API) and `8080` (reverse proxy)
- Creates the `omni-artifacts` bucket in MinIO automatically

#### 2. Register a user

```bash
curl -X POST http://localhost:3000/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com","password":"password123"}'
```

#### 3. Use the API

The API is identical — all endpoints work the same as local development (steps 8-13 above).

#### 4. Stop everything

```bash
docker compose down
```

To also delete volumes (DB data, MinIO files):

```bash
docker compose down -v
```

## Reverse Proxy (Subdomain → VM Routing)

The API server automatically starts a reverse proxy on port `8080` that routes `*.omni.app` subdomain requests to running Firecracker VMs:

```
Host header: my-project.omni.app
         │
         ▼
    Proxy extracts "my-project"
         │
         ▼
    Queries PostgreSQL for project_id
         │
         ▼
    Looks up VM in pool by project_id
         │
         ▼
    Forwards HTTP request to VM's internal IP:8080
         │
         ▼
    Returns VM's response to caller
```

If the VM is not running (no deploy yet), the proxy returns **503 Service Unavailable**.
If the subdomain is not found, the proxy returns **404 Not Found**.

## Available CLI Commands

```bash
cargo run -p omni-cli -- --help
```

| Command | Description |
|---------|-------------|
| `omni init` | Create `omni.toml` in current directory |
| `omni login` | Log in with email/password |
| `omni logout` | Remove saved credentials |
| `omni deploy` | Package and upload source code |
| `omni status` | Show current project status |
| `omni --version` | Show version |

## API Endpoints

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| `GET` | `/health` | No | Health check |
| `POST` | `/api/auth/register` | No | Register user |
| `POST` | `/api/auth/login` | No | Login, get JWT |
| `GET` | `/api/auth/me` | JWT | Current user info |
| `GET` | `/api/projects` | JWT | List user's projects |
| `POST` | `/api/projects` | JWT | Create project |
| `GET` | `/api/projects/{id}` | JWT | Get project + builds |
| `DELETE` | `/api/projects/{id}` | JWT | Delete project |
| `GET` | `/api/projects/{id}/status` | JWT | Project status |
| `POST` | `/api/projects/{id}/deploy` | JWT | Upload tarball, trigger build |
| `POST` | `/api/api-keys` | JWT | Create API key |
| `GET` | `/api/api-keys` | JWT | List API keys |
| `DELETE` | `/api/api-keys/{id}` | JWT | Revoke API key |

## Database Schema

4 tables (auto-migrated on server start):

```
users        — id, email, password_hash, tier, created_at
projects     — id, user_id, name, language, status, tier, subdomain, created_at, updated_at
builds       — id, project_id, status, rootfs_url, error_log, created_at
api_keys     — id, user_id, key_hash, name, created_at
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE_URL` | `postgres://postgres:postgres@localhost:5432/omni_deploy` | PostgreSQL connection string |
| `JWT_SECRET` | `omni-dev-secret-change-in-production` | Secret for JWT signing |
| `API_HOST` | `0.0.0.0` | API bind address |
| `API_PORT` | `3000` | API bind port |
| `STORAGE_BACKEND` | `local` | Artifact storage: `local` or `s3` |
| `S3_BUCKET` | `omni-artifacts` | S3 bucket name |
| `S3_ENDPOINT` | `http://localhost:9000` | S3-compatible endpoint |
| `S3_REGION` | `us-east-1` | S3 region |
| `S3_ACCESS_KEY` | `minioadmin` | S3 access key |
| `S3_SECRET_KEY` | `minioadmin` | S3 secret key |
| `LOCAL_STORAGE_DIR` | `/tmp/omni-artifacts` | Local artifact directory |

## Project Configuration (`omni.toml`)

```toml
[project]
name = "my-app"
language = "node"
build_command = "npm run build"
run_command = "node dist/index.js"

[project.database]
postgres = true
redis = false
```

### Supported Languages

| Language | Value | Detection |
|----------|-------|-----------|
| Node.js | `node` | `package.json` + `index.js` |
| Python | `python` | `requirements.txt` + `main.py` / `app.py` |
| Rust | `rust` | `Cargo.toml` + `src/main.rs` |
| Go | `go` | `go.mod` + `main.go` |
| Static HTML | `static` | `index.html` |
| Ruby | `ruby` | `Gemfile` + `app.rb` / `config.ru` |
| Java | `java` | `pom.xml` or `build.gradle` + `Main.java` |
| Generic | `generic` | Fallback for unknown projects |

## Tier System

| Feature | Free | Paid |
|---------|------|------|
| Idle timeout | 20 min | Unlimited |
| RAM | 256 MiB | 1024 MiB |
| vCPUs | 1 | 2 |

## Common Tasks

### Run linter

```bash
cargo clippy --workspace -- -D warnings
```

### Build release binaries

```bash
cargo build --workspace --release
```

### Clean build artifacts

```bash
cargo clean
```

### Watch files and auto-check

```bash
cargo watch -x check
```

## Project Structure

```
omni-deploy/
├── Cargo.toml              # Workspace definition
├── justfile                # Task runner recipes
├── Dockerfile              # Production Docker image
├── docker-compose.yml      # Docker Compose (Postgres + MinIO + API)
├── .env.example            # Environment variable template
├── scripts/
│   ├── setup.ps1           # Windows setup script (install PostgreSQL)
│   └── start.ps1           # One-click: Docker + API server start
├── crates/
│   ├── omni-common/        # Shared types, config parser, errors
│   │   └── src/
│   │       ├── config.rs   # omni.toml parser
│   │       ├── types.rs    # User, Project, Build, Language, Tier enums
│   │       └── errors.rs   # OmniError enum
│   ├── omni-cli/           # CLI binary
│   │   └── src/
│   │       ├── main.rs     # Clap CLI entrypoint
│   │       └── commands/   # login, deploy, logout, init, status
│   ├── omni-api/           # HTTP API server
│   │   └── src/
│   │       ├── main.rs     # Axum server setup
│   │       ├── config.rs   # ApiConfig, env loading
│   │       ├── auth.rs     # JWT create/verify, AuthenticatedUser
│   │       ├── lib.rs      # AppState, ApiResult, ErrorResponse
│   │       ├── db/
│   │       │   ├── models.rs   # DB row types (sqlx::FromRow)
│   │       │   └── queries.rs  # SQL queries
│   │       ├── routes/
│   │       │   ├── auth.rs     # register, login, me
│   │       │   ├── projects.rs # CRUD + deploy
│   │       │   └── api_keys.rs # CRUD
│   │       └── migrations/     # 4 SQL migration files
│   ├── omni-build/         # Build system
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── detector.rs # Language detection (7 runtimes)
│   │       ├── builder.rs  # Full build pipeline
│   │       ├── rootfs.rs   # s6-overlay Alpine rootfs archive
│   │       ├── storage.rs  # Local + S3 artifact storage
│   │       └── runtimes/   # Per-runtime configs (7 runtimes)
│   └── omni-runtime/       # Runtime orchestration
│       └── src/
│           ├── lib.rs
│           ├── firecracker.rs # Firecracker VM API client
│           ├── vm_pool.rs     # VM lifecycle + tier limits
│           ├── proxy.rs       # HTTP reverse proxy (subdomain routing)
│           ├── networking.rs  # TAP devices, MAC generation
│           └── scheduler.rs   # Idle timeout reaper
```

## Debugging

### API logs

The API server outputs structured logs via `tracing`. Set log level:

```bash
$env:RUST_LOG="omni_api=debug,tower_http=debug"
```

### CLI verbose mode

```bash
cargo run -p omni-cli -- --verbose deploy
```

## Status

- ✅ **18 unit tests pass** (7 build + 11 runtime)
- ✅ **0 compilation errors, 0 warnings**
- ✅ All API routes wired and tested
- ✅ JWT auth with Argon2 password hashing
- ✅ 7-runtime language detection
- ✅ S3-compatible artifact storage
- ✅ Firecracker VM orchestration (client + pool)
- ✅ Real reverse proxy — subdomain → DB → VM pool → HTTP forwarding
- ✅ Docker Compose setup (Postgres + MinIO + API)
- ✅ API key management (create/list/revoke)
- ✅ CLI login, deploy, logout, status, init
- ⏳ Firecracker VM auto-start on proxy request
- ⏳ Usage tracking & Stripe payments
- ⏳ Production TLS (Let's Encrypt)
