# CinePoints

CinePoints is a full-stack short-drama streaming and loyalty platform. It combines a drama catalogue and playback experience with a points wallet, daily rewards, referrals, rewarded ads, premium episode unlocks, fraud monitoring, and administrative reporting.

The backend is built with Laravel for Rust and exposes a versioned REST API. The repository also includes a Next.js client and an Inertia/Vite frontend.

## Features

- Account registration, email verification, login, and profile management
- Drama, genre, season, and episode catalogue
- Search, filtering, watchlist, and continue-watching support
- Signed playback URL support and watch-progress tracking
- Loyalty points earned from watch completion
- Points wallet with available, pending, expiring, and frozen balances
- Append-only points ledger and FIFO point spending
- Daily check-ins and streak rewards
- Referral bonuses and rewarded-ad flows
- Premium episode unlocks using points and idempotency keys
- Reward-rule configuration
- Fraud-signal queue and resolution workflow
- User management and manual balance adjustments
- Daily liability and weekly A/B reporting

## Technology stack

### Backend

- Rust 2024
- Laravel for Rust
- PostgreSQL or MySQL
- Redis
- REST API under `/api/v1`

### Frontends

- Next.js 15
- React 19
- TypeScript
- Inertia 3 and Vite Plus

## Repository layout

```text
src/
  modules/
    auth/         Authentication and account handlers
    catalogue/    Genres, dramas, watchlist, and continue watching
    playback/     Signed playback and watch progress
    points/       Wallet, batches, ledger, and point calculations
    rewards/      Check-ins, ads, referrals, and redemptions
    admin/        Users, catalogue, rules, and adjustments
    fraud/        Fraud signals and review workflow
    reports/      Daily and weekly reports
  routes/         API and web routes
database/
  migrations/     Database schema migrations
frontend/         Next.js client
resources/js/     Inertia/Vite frontend
openapi.yaml      API overview
tests/            Backend tests
```

## Requirements

- Rust and Cargo
- A supported Rust toolchain
- Node.js 22 or newer
- npm
- PostgreSQL or MySQL
- Redis, if Redis-backed features are enabled
- Docker and Docker Compose, optional

The repository's [`.env.example`](.env.example) uses PostgreSQL, while [docker-compose.yml](docker-compose.yml) currently defines MySQL. Configure the database connection consistently with the database you choose.

## Local setup

### 1. Install dependencies

```bash
cargo build
npm install
cd frontend && npm install
```

The repository does not contain a backend Dockerfile, and the Compose backend service currently cannot be started without one. For local development, run the backend and frontend processes directly.

### 2. Configure the backend

Copy the environment template:

```bash
cp .env.example .env
```

Set at least:

```dotenv
APP_NAME=CinePoints
APP_ENV=local
APP_DEBUG=true
APP_URL=http://localhost:8000

DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1:5432/laravel

REDIS_URL=redis://127.0.0.1:6379
```

For MySQL, update both `DB_CONNECTION` and `DATABASE_URL`, for example:

```dotenv
DB_CONNECTION=mysql
DATABASE_URL=mysql://root:secret@127.0.0.1:3306/token
```

Create the database in PostgreSQL or MySQL before running migrations.

### 3. Run migrations

```bash
laravel migrate
```

If the `laravel` CLI is not installed:

```bash
cargo run -- migrate
```

The migrations create the application tables and seed reward rules and an initial admin user where configured.

### 4. Start the backend

```bash
cargo run
```

The API is served at `http://localhost:8000/api/v1`. The health endpoint is available at `http://localhost:8000/up`.

For backend development with automatic restarts:

```bash
npm run dev:server
```

### 5. Start the Next.js frontend

```bash
cd frontend
npm run dev
```

The client runs at `http://localhost:3000`.

Set the API origin if it differs from the default:

```dotenv
NEXT_PUBLIC_API_URL=http://localhost:8000/api/v1
```

### 6. Start the Inertia/Vite frontend

From the repository root:

```bash
npm run dev:vite
```

Use the root Vite process when developing the Inertia application under `resources/js`.

To run the backend, queue worker, and root Vite process together:

```bash
npm run dev
```

## API overview

The API overview is available in [openapi.yaml](openapi.yaml). The main route groups are:

| Area | Examples |
| --- | --- |
| Authentication | `POST /auth/register`, `POST /auth/login`, `POST /auth/verify-email` |
| Profile | `GET /profile`, `PATCH /profile` |
| Catalogue | `GET /genres`, `GET /dramas`, `GET /dramas/{slug}` |
| Viewing | `GET /episodes/{id}/playback`, `POST /episodes/{id}/progress` |
| Watchlist | `GET /watchlist`, `POST /watchlist`, `DELETE /watchlist/{drama_id}` |
| Wallet | `GET /wallet`, `GET /wallet/history` |
| Rewards | `POST /rewards/check-in`, `POST /rewards/ads/start`, `POST /rewards/redeem` |
| Administration | `/admin/users`, `/admin/rules`, `/admin/dramas`, `/admin/adjustments` |
| Fraud and reports | `/admin/fraud`, `/admin/reports/daily`, `/admin/reports/weekly` |

All API routes are prefixed with `/api/v1`. For example:

```text
http://localhost:8000/api/v1/dramas
```

### Authentication headers

Protected frontend requests send a bearer token and a user ID:

```http
Authorization: Bearer <token>
x-user-id: <id>
```

The frontend API helper in [frontend/src/lib/api.ts](frontend/src/lib/api.ts) reads these values from browser storage.

### Reward redemption

Premium episode redemption requires an idempotency key:

```http
POST /api/v1/rewards/redeem
Idempotency-Key: <unique-request-key>
Content-Type: application/json

{
  "episode_id": 123
}
```

The backend should return the existing redemption result when the same idempotency key is reused.

## Points model

The points system uses:

- A wallet for each user
- Available and pending balances
- Expiring point batches
- An append-only ledger
- FIFO consumption for point spending
- Event IDs to prevent duplicate crediting
- Wallet freezing support for suspended accounts

Wallet changes should be made through the points service rather than by directly updating balances.

## Development

Run backend tests:

```bash
cargo test
```

Format Rust code:

```bash
cargo fmt
cargo fmt --check
```

Run Rust linting:

```bash
cargo clippy --all-targets -- -D warnings
```

Run Next.js type checking:

```bash
cd frontend
npx tsc --noEmit
```

Run root frontend formatting and lint checks:

```bash
npm run check
```

Apply root frontend formatting fixes:

```bash
npm run check:fix
```

Build root frontend assets:

```bash
npm run build
```

Build the Next.js client:

```bash
cd frontend
npm run build
```

## Production considerations

Before deploying:

- Replace development secrets and configure a secure `APP_KEY`
- Use HTTPS and restrict CORS/trusted origins appropriately
- Configure persistent PostgreSQL or MySQL storage
- Configure Redis or another appropriate queue/cache backend
- Move ad and playback-provider integrations from mock/development implementations to verified production providers
- Protect internal routes such as `/internal/ads/callback`
- Validate and secure all signed playback URLs
- Set up database backups and monitoring
- Store secrets in a managed secret system rather than in source control
- Review fraud controls and manual adjustment approval policies
- Restrict the admin routes and roles appropriately

## License

This project is currently licensed under the MIT License. See [LICENSE.md](LICENSE.md).
