# Conduit

Conduit is an open-source zero-trust access platform designed as an MVP alternative to commercial solutions like Twingate.

This repository contains:
- `ARCHITECTURE.md`: complete design and implementation roadmap for the MVP.
- `docker-compose.yml`: runtime manifest for a minimal Conduit stack.
- `api-server/`: Rust implementation of the control plane API server.
- `connector/`: placeholder service container for the relay.
- `init-db.sql` and `init-test-data.sql`: sample PostgreSQL schema and seed data.
- `prometheus.yml` and Grafana provisioning to support optional observability.

## Goal

The Conduit MVP focuses on a single-tenant zero-trust deployment with:
- unlimited users
- unlimited Linux devices
- up to 999 active policies in MVP (expandable later)
- any number of private resources

It is designed to be production-ready for the minimum viable zero-trust use case with:
- OIDC identity verification
- WireGuard relay-only connectivity
- osquery posture-based device health
- deny-by-default policy enforcement
- append-only audit logging with hash chaining
- AES-256-GCM-SIV strong at-rest encryption for audit and secret material

## Quick Start

### Using Docker Compose (Recommended)

1. Build and start the full stack:

```bash
docker compose up --build
```

2. Verify the API server:

```bash
curl http://localhost:8080/health
```

3. Verify the connector placeholder metrics:

```bash
curl http://localhost:9091/metrics
```

### Development Setup

If you want to develop or run the API server locally:

1. Install Rust 1.70+ and PostgreSQL.

2. Set up the database:

```bash
createdb conduit
```

4. Set the admin API token for protected admin UI operations:

```bash
export ADMIN_API_TOKEN=change_me_admin_token
```

## Web Admin UI

A React-based admin UI is available in `web/admin` for managing connector peer configuration and update metadata.

- Development: `cd web/admin && npm install && VITE_API_BASE=http://localhost:8080 npm run dev`
- Build: `cd web/admin && npm run build`
- Docker: `docker build -t conduit-admin:ci ./web/admin`

psql conduit < init-db.sql
psql conduit < init-test-data.sql
```

3. Configure environment variables (see `docker-compose.yml` for examples).

4. Build and run the API server:

```bash
cd api-server
cargo build --release
DATABASE_URL="postgresql://user:pass@localhost/conduit" ./target/release/conduit-api-server
```

5. Test the API:

```bash
curl http://localhost:8080/health
```

## API Endpoints

The API server exposes the following endpoints (see `ARCHITECTURE.md` for details):

- `GET /health` — Health check
- `GET /metrics` — Prometheus metrics
- `POST /api/v1/auth/oidc/callback` — OIDC authentication
- `POST /api/v1/devices/enroll` — Device enrollment
- `POST /api/v1/policies` — Policy creation
- `POST /api/v1/connectors/register` — Connector registration
- `POST /api/v1/decisions/evaluate` — Policy evaluation

## Roadmap

- [x] Rust API server MVP
- [ ] Device agent (Linux/osquery)
- [ ] Connector relay (WireGuard)
- [ ] Admin UI (React)
- [ ] Multi-tenancy and advanced features

See `ARCHITECTURE.md` for the full roadmap.
- `docker-compose.yml` — minimal deployment manifest for the MVP stack.
- `api-server/` — placeholder API service and Dockerfile.
- `connector/` — placeholder relay connector service and Dockerfile.
- `init-db.sql` — minimal PostgreSQL schema for tenants, users, devices, policies, connectors, and audit logs.
- `init-test-data.sql` — sample tenant and user data for local evaluation.
- `prometheus.yml` — optional metrics scrape configuration.
- `grafana/` — Grafana provisioning for Prometheus datasource.
- `.gitignore` — recommended ignores for runtime artifacts.
- `SECURITY.md` — security reporting and responsible disclosure guidance.

## What’s included in this repo

This repository is intended to be the design and operations foundation for Conduit, with a runnable local skeleton and architecture documentation. It is not yet a complete Rust/OpenAPI implementation, but it is structured to support the planned MVP.

## Recommended next steps

- Implement the Rust/Axum API server in `api-server/`.
- Build the Conduit Linux agent and on-device enrollment flow.
- Implement connector relay logic to route private network resources through WireGuard.
- Expand `init-db.sql` and `init-test-data.sql` with tenant isolation, role, and policy data.
- Add `README.md` and docs for developer onboarding and contribution guidelines.

## License

This project is released under the terms of the MIT License. See `LICENSE` for details.
