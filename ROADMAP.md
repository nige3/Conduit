Conduit Project Roadmap
======================

This roadmap consolidates deliverables across the control plane (API), connector, device agent, and infrastructure.

Quarter 0 — Stabilize (current)
- Add environment configuration and `.env.example` (done)
- Add DB migrations and CI-run migrations (done)
- Add Kubernetes manifests (Deployments, Services, Ingress) and `kustomize` (done)
- Add ExternalSecrets examples for AWS/Vault/GCP (done)
- Add Postgres backup templates and HA guidance (done)
- Add device agent prototype with packaging and OTA verification (done)

Quarter 1 — Security & Production Hardening
- Secrets: integrate with Vault/GCP/AWS secrets manager and rotate keys automatically (ExternalSecrets in place)
- TLS: enable cert-manager and DNS-based issuance; enforce mTLS for critical endpoints
- Image security: add Trivy scanning (CI), cosign signing and verification (CI + device verification)
- Audit & Compliance: ensure audit logs are tamper-evident and retained per policy

Quarter 2 — Reliability & Scale
- Postgres: migrate to managed DB or an operator with HA and automated backups
- Observability: ServiceMonitors + Grafana dashboards, distributed tracing (OpenTelemetry)
- Autoscaling: HPA for API and connector, performance testing for >10k devices
- Connector resilience: improve reconnection logic and circuit-breakers

Quarter 3 — Device Fleet Features
- Device agent:
  - TPM/attestation support and secure key storage
  - Robust WireGuard lifecycle (re-key, peer management, NAT traversal)
  - Signed OTA with atomic upgrades and rollback
  - Packaging for Linux distributions and device provisioning flow
- Fleet management: group rollouts, staged updates, canarying, and health gates

Quarter 4 — Advanced Policy & Platform
- Policy language improvements and fast evaluation (WASM/OPA integration)
- Fine-grained RBAC and tenant isolation
- Integration with external identity providers for SSO and SCIM user provisioning

Milestones & Next Steps (actionable)
1. Replace placeholder env values and configure GitHub secrets for GHCR and cosign.
2. Deploy to a staging k8s cluster: apply `k8s/` manifests, install ExternalSecrets operator and cert-manager.
3. Configure managed Postgres and point `DATABASE_URL` to it; validate migrations and backups.
4. Wire device enrollment flow end-to-end: device agent enrolls, connector registers, and peers sync.
5. Implement robust update signing/verification with cosign and automated agent update.

If you'd like, I can create issues/PRs for each milestone and wire CI/CD to enforce checks and deploy to a staging environment.
