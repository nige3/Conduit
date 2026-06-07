Device Agent Roadmap — Conduit
=================================

Goal: build a secure, resilient, and updatable device agent that enrolls endpoints, maintains WireGuard tunnels,
enforces device posture, reports telemetry, and supports safe OTA updates.

Phases (prioritized)

1) Foundation (MVP — completed preliminary skeleton)
  - Enrollment protocol: secure REST enrollment with API server (tokenized, short-lived auth)
  - Health reporting and metrics: expose Prometheus metrics and export to central Prometheus
  - WireGuard key handling: integrate correct key generation and storage (on-disk with restricted perms)
  - Installer and systemd unit: package agent for Linux (deb/rpm) with systemd service

2) Security & Attestation
  - Device attestation: support TPM/TEE attestation to prove device identity
  - Strong key provisioning: generate WireGuard keys in secure modules (TPM or OS keyring)
  - Mutual TLS: use mTLS between agent and API server for control operations
  - Secure storage: encrypt secrets at rest, use OS keystore or hardware-backed keys

3) Connectivity & WireGuard Management
  - Reliable WireGuard lifecycle: create interface, apply peer config, handle re-keying
  - Manage IP assignment and route rules programmatically
  - Graceful handling of network changes (roaming, NAT, sleep/wake)

4) Policy & Posture Enforcement
  - Local policy enforcement for device posture checks (antivirus, disk encryption, firewall)
  - Remote policy evaluation + local cache for offline decisions
  - Endpoint isolation controls (block access if posture fails)

5) Updates & Resilience
  - Robust auto-update mechanism with signed updates (A/B or atomic replacement)
  - Fallback / rollback strategy and health checks after updates
  - Low-bandwidth and intermittent connectivity optimizations

6) Observability & Fleet Management
  - Structured logs, traces (OpenTelemetry), and richer telemetry metrics
  - Grouping, tagging, and fleet-level rollout controls from API server
  - Device-side metrics aggregation and batching

7) Scale & Security Ops
  - Integration with Secrets Manager and hardware-backed key rotation
  - Support for multi-tenant fleets, device groups, and role-based access
  - Operational playbooks (recovery, revocation, incident response)

Implementation milestones (next 90 days)
- Week 1-2: Implement secure key generation and safe on-disk storage; add enrollment retry/backoff and exponential backoff logic.
- Week 3-4: Add WireGuard interface management (create interface, apply config) and test on Linux VM; add unit tests.
- Week 5-6: Add OTA update mechanism with signed artifacts; basic rollback.
- Week 7-8: Integrate TPM attestation for supported hardware; optional fallback to signed tokens.
- Week 9-12: Harden security, add E2E tests, integrate logging/tracing, and prepare packaging pipeline (deb/rpm/docker).

Developer notes
- Use existing libraries where possible (`pyroute2` for networking, `wgctrl` bindings, TPM libs). Prefer Rust for performance and safety if you need low-level networking.
- Keep a small trusted bootstrap path and move heavy logic to the control plane where appropriate.
