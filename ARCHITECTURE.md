# Conduit: Zero-Trust Access Platform - Architecture Design


## Table of Contents
1. [Executive Summary](#executive-summary)
2. [Core Objective and Scope](#core-objective-and-scope)
3. [System Architecture](#system-architecture)
4. [Data Models](#data-models)
5. [Component Design](#component-design)
6. [Threat Model (STRIDE)](#threat-model-stride)
7. [Policy Engine](#policy-engine)
8. [API Specification](#api-specification)
9. [Deployment Architecture](#deployment-architecture)
10. [Performance and Latency Budget](#performance-and-latency-budget)
11. [Failure Modes and Resilience](#failure-modes-and-resilience)
12. [Design Evaluation](#design-evaluation)

---

## Executive Summary

Conduit is an open-source zero-trust access platform designed as a production-ready alternative to Twingate. The MVP delivers a minimal working system with **deny-by-default access control**, **continuous device posture verification**, and **immutable audit trails**, enabling secure remote access without exposing infrastructure.

**MVP Target:** 3–6 months with a small team (4-6 engineers)

**Key Differentiators:**
- Relay-only architecture (no P2P complexity in MVP)
- Immediate device health-based revocation (no grace periods)
- Append-only audit logs with hash chaining for tamper detection
- Linux-only agent for MVP (simplifies device posture)
- WireGuard tunnel with periodic policy re-evaluation every 5 minutes

---

## Core Objective and Scope

### MVP Philosophy
**One complete zero-trust system with realistic operational scaling:**
- Single tenant with support for unlimited users and unlimited devices
- Up to 999 active policies in MVP, with policy count extensibility planned for later phases
- Any number of private resources within the same logical tenant boundary
- All components connected end-to-end with policy enforcement at every layer
- Production-ready system, not a proof-of-concept

### In-Scope (MVP)
| Component | Implementation | Rationale |
|-----------|-----------------|-----------|
| **Identity** | OIDC only (Google, Okta) | Fastest to implement; SAML complex for MVP |
| **Client** | Linux only (kernel 4.1+) | Simplest OS posture; macOS/Windows add complexity |
| **Tunnel** | WireGuard exclusively | Kernel-level, proven secure, no crypto to invent |
| **Posture** | osquery + basic health checks | Lightweight, cloud-native standard; TPM deferred |
| **Connectivity** | Relay-only (no P2P) | Eliminates NAT traversal; simplifies MVP |
| **Policy Engine** | Single DSL implementation | Choose one: custom DSL for MVP |
| **Multi-tenancy** | Logical (SQL schema isolation) | Sufficient for MVP; cryptographic separation phase 2 |
| **Audit** | Append-only + hash chaining | Practical immutability; full cryptographic audit phase 2 |

### Out-of-Scope (Phase 2+)
- SAML, LDAP, Kerberos
- macOS, Windows, iOS, Android
- TPM-based trusted boot attestation
- Peer-to-peer (P2P) direct tunnels
- Multi-connector failover and load balancing
- TLS custom tunnels, QUIC
- Advanced observability (OpenTelemetry)
- Offline support, cache-based access during outages
- Cryptographic multi-tenancy

---

## System Architecture

### Component Overview
- **API Server**: Rust + Axum control plane for authentication, authorization, policy decisions, and audit logging.
- **Admin Console**: React-based UI for policy creation, device enrollment, access logs, and audit trails.
- **Device Agent**: Linux-only agent that performs OIDC login, osquery posture collection, WireGuard tunnel management, and policy caching.
- **Connector**: Outbound-only relay agent that maps private L3/L4 resources and forwards WireGuard traffic into the private network.
- **PostgreSQL**: append-only audit logs with hash chaining and tenant isolation.

### High-level Architecture
```
[Admin Console] -> [API Server] -> [Policy Engine]
                       ▲              ▲
                       │              │
                     [OIDC]        [Audit DB]
                       ▲
                       │
                 [Conduit Agent] -> [WireGuard Tunnel] -> [Connector] -> [Private Resource]
```

### Control Plane vs. Data Plane
- **Control Plane**: API server, policy engine, OIDC, audit logging.
- **Data Plane**: Conduit agent, WireGuard tunnel, connector, private resource access.
- **Failure behavior**:
  - Control plane unavailable: deny new access, allow cached sessions only for configured TTL.
  - Data plane issues: independent termination and cleanup of WireGuard sessions.

---

## Data Models

### Tenant
```sql
CREATE TABLE tenants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    domain TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);
```

### User
```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    email TEXT NOT NULL,
    display_name TEXT,
    oidc_sub TEXT NOT NULL,
    oidc_issuer TEXT NOT NULL,
    mfa_enabled BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    last_login TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    UNIQUE (tenant_id, email),
    UNIQUE (tenant_id, oidc_sub, oidc_issuer)
);
```

### Device
```sql
CREATE TABLE devices (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    device_name TEXT NOT NULL,
    device_id TEXT NOT NULL,
    os_type TEXT NOT NULL DEFAULT 'linux',
    os_version TEXT,
    wireguard_public_key TEXT NOT NULL,
    enrolled_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    last_health_check TIMESTAMPTZ,
    health_status TEXT NOT NULL DEFAULT 'unknown',
    revoked_at TIMESTAMPTZ,
    UNIQUE (tenant_id, device_id),
    UNIQUE (tenant_id, wireguard_public_key)
);
```

### Session
```sql
CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    device_id UUID NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    wireguard_peer_key TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    last_checked_at TIMESTAMPTZ,
    expires_at TIMESTAMPTZ,
    status TEXT NOT NULL DEFAULT 'active',
    invalidation_reason TEXT
);
```

### Policy
```sql
CREATE TABLE policies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    language TEXT NOT NULL DEFAULT 'custom_dsl',
    policy_text TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    is_active BOOLEAN DEFAULT TRUE
);
```

### Resource
```sql
CREATE TABLE resources (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    address TEXT NOT NULL,
    port INTEGER NOT NULL,
    protocol TEXT NOT NULL DEFAULT 'tcp',
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (tenant_id, name)
);
```

### Connector
```sql
CREATE TABLE connectors (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    connector_id TEXT NOT NULL,
    network_name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'healthy',
    last_seen TIMESTAMPTZ,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (tenant_id, connector_id)
);
```

### Audit Log
```sql
CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    event_type TEXT NOT NULL,
    actor_id UUID,
    target_id UUID,
    resource_id UUID,
    decision TEXT NOT NULL,
    details JSONB,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    previous_hash TEXT,
    entry_hash TEXT NOT NULL
);
```

---

## Component Design

### API Server
Responsibilities:
- OIDC login orchestration for Google and Okta
- Device enrollment and device identity binding
- Session lifecycle management
- Policy decision endpoints and re-check orchestration
- Audit log ingestion with hash chaining
- Tenant isolation via separate schema or RLS

### Device Agent
Responsibilities:
- Authenticate user with OIDC and bind to device identity
- Generate WireGuard keypair locally and store private key securely
- Run osquery health checks and report posture status
- Request policy decisions from the control plane
- Establish WireGuard tunnel to connector relay
- Perform periodic re-evaluation every 5 minutes
- Immediately terminate active sessions when posture fails

### Connector
Responsibilities:
- Outbound-only relay into private network
- Register with API server and maintain heartbeat
- Map configured L3/L4 resources to internal endpoints
- Forward tunneled traffic from WireGuard to private addresses
- Enforce access only for allowed sessions
- Operate on a single network segment for MVP

### Policy Engine
- Use a custom DSL for MVP to minimize integration complexity.
- Support identity, device posture, and resource rules.
- Enforce explicit allow semantics: deny-by-default.

---

## Threat Model (STRIDE)

### Spoofing
- Risk: Attacker impersonates user or device.
- Mitigation:
  - OIDC token verification from trusted provider.
  - Device WireGuard public keys bound to enrollment records.
  - Session tokens with strong entropy.

### Tampering
- Risk: Tampering with policy, audit logs, or tunnel config.
- Mitigation:
  - Append-only audit logging with chained hashes.
  - Logical tenant isolation and RLS in PostgreSQL.
  - WireGuard config generated on device and stored with 0600 file permissions.

### Repudiation
- Risk: Denying actions by users or devices.
- Mitigation:
  - Audit logs include user ID, device ID, resource, decision, timestamp.
  - Immutable chain ensures continuity and tamper evidence.

### Information Disclosure
- Risk: Sensitive tokens exposed in logs or transit.
- Mitigation:
  - Redact OIDC tokens and private keys from logs.
  - Use TLS for control plane endpoints.
  - WireGuard encrypts data plane traffic.

### Denial of Service
- Risk: API server or connector overload.
- Mitigation:
  - Rate limits for auth attempts and policy checks.
  - Relay-only architecture avoids broad NAT traversal attack surface.
  - Safe default: deny on policy engine failure.

### Elevation of Privilege
- Risk: Policy bypass or tenant crossover.
- Mitigation:
  - Deny-by-default policy enforcement.
  - Strict tenant scoping on every request.
  - Device posture check before granting resource access.

---

## Policy Engine

### Policy Language
MVP uses a custom policy DSL for fast implementation and clear semantics.

Example policy syntax:
```text
allow(user.email == "user@example.com" && device.health_status == "healthy" && resource.name == "private-api")
```

### Example Rules
- Allow specific user and device to access a named resource.
- Deny if device health fails.
- Deny all other requests by default.

### Evaluation Context
```json
{
  "user": {"email": "user@example.com", "tenant_id": "..."},
  "device": {"id": "...", "health_status": "healthy", "os_type": "linux"},
  "resource": {"name": "private-api", "address": "192.168.1.100", "port": 443}
}
```

### Sample Policy Blocks
```text
allow(user.email == "user@example.com" && device.health_status == "healthy" && resource.name == "private-api")

deny(true)
```

### Rego vs Custom DSL
- **Custom DSL** selected for MVP to keep implementation scope small.
- **Tradeoff**: faster delivery, less expressiveness than Rego.
- Phase 2 can migrate to Rego/OPA for advanced policy composition.

---

## API Specification

### Core Endpoints
- `POST /api/v1/auth/oidc/callback`
  - Request: callback payload from OIDC provider.
  - Response: session token and device enrollment status.

- `POST /api/v1/devices/enroll`
  - Request: `{ "device_id", "device_name", "wireguard_public_key", "os_type", "os_version" }`
  - Response: enrollment confirmation and assigned policy.

- `POST /api/v1/policies`
  - Request: `{ "name", "description", "language", "policy_text" }`
  - Response: created policy metadata.

- `POST /api/v1/connectors/register`
  - Request: `{ "connector_id", "network_name", "resources" }`
  - Response: registration status.

- `POST /api/v1/decisions/evaluate`
  - Request: `{ "user", "device", "resource" }`
  - Response: `{ "decision": "allow" | "deny", "reason" }`

### Sample Payloads
```json
POST /api/v1/devices/enroll
{
  "tenant_id": "...",
  "device_id": "linux-workstation-01",
  "device_name": "linux-workstation",
  "wireguard_public_key": "BASE64PUBKEY",
  "os_type": "linux",
  "os_version": "5.15.0"
}
```

```json
POST /api/v1/decisions/evaluate
{
  "user": {"email": "user@example.com"},
  "device": {"id": "...", "health_status": "healthy"},
  "resource": {"name": "private-api", "address": "192.168.1.100", "port": 443}
}
```

### Authentication Patterns
- User authentication via OIDC.
- API requests authenticated using bearer session tokens or connector API keys.
- Tenant-specific authorization enforced on every endpoint.

### Versioning Strategy
- Use `Accept: application/vnd.conduit.v1+json` or path versioning, e.g. `/api/v1/...`.
- Preserve backward compatibility for policy and session semantics.

---

## Deployment Architecture

### MVP Deployment
- Single Rust API server process containing control plane, policy engine, and audit logger.
- PostgreSQL for persistent state and append-only audit chain.
- One Linux conduit agent and one connector relay.
- Docker Compose for local deployment and testing.

### Outbound-only Connector
- Connector initiates outbound HTTPS connection to API server.
- Server pushes resource mappings and authorization state.
- Connector translates WireGuard traffic into private network L3/L4 endpoints.

### Minimal Deployment Footprint
- `api-server` + `policy engine` + `audit logger` can run in one Rust process.
- One PostgreSQL instance.
- One connector and one Linux client.
- This is the recommended MVP deployment.

---

## Performance and Latency Budget

### Latency Targets
- Authentication: <100ms
- Policy evaluation: <50ms
- WireGuard tunnel establishment: <350ms
- Total target: 500ms–2s for full access flow

### Bottleneck Analysis
- WireGuard handshake is the primary data-plane cost.
- Control plane evaluation dominated by database and policy engine.
- Caching policy decisions for 5 minutes minimizes repeated load.

### Scaling Targets
- Concurrent sessions: initial MVP supports small team workloads; scale later by adding API server replicas.
- Throughput per relay: use kernel WireGuard for optimal packet forwarding.

---

## Failure Modes and Resilience

### Safe Defaults
- Policy engine failure => deny all access.
- Missing or stale control plane => active sessions expire after cache TTL.
- Device posture failure => immediate session termination with no grace.

### Partial Failures
- **Control plane outage**: allow cached sessions only for TTL, then revoke.
- **Credential expiration**: user must reauthenticate with OIDC.
- **Clock skew**: require NTP and tolerate ±5 seconds.

### Time Sync
- Devices must maintain clock drift within ±5 seconds.
- API server and connector should use NTP or systemd-timesyncd.

---

## Connector Architecture

### Placement Strategy
- One connector per private network segment.
- Each connector hosts mapping for multiple L3/L4 resources inside that network.
- No multi-connector failover in MVP.

### Resource Mapping
- Map `resource.name` to `ip:port` on the private network.
- Connector maintains the mapping list and forwards allowed traffic.

### Resilience
- Connector heartbeat every 30 seconds.
- If connector is unreachable, tunnel endpoints are not established for resources behind it.

---

## Device and Connection Requirements

### OS Requirements
- Linux kernel 4.1+ for WireGuard.
- Ubuntu 18.04+, Debian 10+, RHEL 8+ for MVP.
- macOS/Windows deferred to phase 2.

### Security Settings
- WireGuard UDP port allowed outbound.
- Local agent must store private keys at `0600`.
- osquery installed and able to run required health queries.

### Network Requirements
- Outbound HTTPS to API server.
- Outbound UDP to WireGuard endpoint.
- No offline support in MVP.

### Enrollment Prerequisites
- Successful osquery posture check.
- Device keypair generated locally.
- Device enrolled via authenticated API call.

---

## Observability and Operations

### Metrics
- Auth attempts
- Policy decisions count
- Tunnel connection counts
- Device revocation events
- Audit log hash chain verification

### Logging
- JSON structured logs.
- Redact sensitive data from logs.

### Alerts
- Control plane unavailable
- Audit log integrity failure
- High revocation rates
- Policy engine errors

---

## Audit and Log Security

### Append-only Audit Design
- `audit_logs` stores event chain with `previous_hash` and `entry_hash`.
- Periodic chain validation checks continuity.
- Audit entries are encrypted at rest using AES-256-GCM-SIV to protect confidentiality and guard against nonce misuse.

### Data Redaction
- OIDC tokens and WireGuard private keys are never stored.
- Logs retain actors, resource, decision, and timestamp.

### Retention
- 90-day retention for MVP.
- Archival and long-term retention deferred to phase 2.

### At-Rest Encryption
- Sensitive control-plane data (audit logs, stored secrets, config blobs) should use AES-256-GCM-SIV for authenticated encryption at rest.
- This AEAD mode is strong and protects against nonce misuse while preventing silent data corruption.

---

## Secret Management

### Secrets
- API secrets stored as environment variables for MVP.
- WireGuard private keys stored on device with strict permissions.
- Sensitive stored values should be persisted using AES-256-GCM-SIV encryption keys kept separate from the database.

### Rotation
- Session / WireGuard key rotation on policy re-evaluation every 5 minutes.
- Full secret rotation automation deferred to phase 2.

---

## Multi-Tenancy Model

### Logical Isolation
- Separate PostgreSQL schema per tenant or row-level security.
- Tenant policies, users, devices, resources, and audit logs isolated.

### Resource Quotas
- Per-tenant limits on device and policy counts.
- Quota enforcement deferred to phase 2 if needed.

### Explicit Constraint
- No cryptographic tenant separation in MVP.
- Shared control plane with logical isolation only.

---

## Extensibility

### Authentication
- OIDC abstraction supports future SAML and enterprise identity providers.

### Policy Engine
- Custom DSL now, with future Rego/OPA migration path.

---

## Software Supply Chain Security

### Release Practices
- Release binaries signed with maintainer GPG key.
- Publish SBOM with each release.

### Disclosure
- Use `SECURITY.md` for reporting.

---

## MVP Implementation Roadmap

### Phase 1 (3–6 months)
1. Core data models and database schema
2. API server authentication and device enrollment
3. Device agent and WireGuard tunnel setup
4. Policy engine integration with deny-by-default rules
5. Connector relay and private resource access
6. Admin console for policy, enrollment, and audit
7. Audit logging and hash chaining

### Minimum Success Criteria
- End-to-end flow works from enrollment to resource access.
- Device posture failure immediately revokes access.
- Policy re-evaluation every 5 minutes functions correctly.
- Docker Compose can bring up the MVP stack.

### Phase 2
- SAML and enterprise identity
- macOS/Windows clients
- TPM attestation
- Connector failover and multi-region support
- Rego/OPA policy engine migration
- OpenTelemetry tracing

---

## Design Evaluation

### Primary Weaknesses
- Single API server is a single point of failure in MVP.
- Policy cache invalidation requires careful handling to avoid stale access.
- osquery availability is assumed; if osquery fails, devices are revoked.

### Operational Challenges
- High concurrent sessions may stress the control plane without replicas.
- Control plane outages must be tightly monitored.
- Clock skew on client devices can break session validation.

### Simplification Opportunities
- Phase 1 can reduce complexity by deferring periodic re-evaluation to a shorter implementation window, using on-demand re-check plus heartbeat.
- Keep policy DSL minimal and avoid advanced expression features.
- Use a single Rust process for API, policy, and audit to reduce ops overhead.

### Open Decisions
- Policy language: custom DSL for MVP vs Rego for flexibility.
- Audit retention: 90 days for MVP, longer retention later.
- Connector routing model: single relay vs multi-connector network.

### Minimal Footprint
- API server, policy engine, and audit logger can run in one Rust process in MVP.
- PostgreSQL and one connector comprise the full deployment.
- Docker Compose is the recommended developer delivery model.

### Timeline Feasibility
- Achievable in 3–6 months for a small team if scope stays tightly limited.
- Cut further if needed by deferring the admin console or optional observability components.

### Essential vs Deferrable
- Essential: deny-by-default policy, identity verification, device posture, audit trail, relay-only WireGuard.
- Deferrable: multi-connector failover, advanced policy syntax, cryptographic audit, P2P tunnels.
