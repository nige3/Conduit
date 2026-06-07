Conduit Deployment & Secrets Guide

This document summarizes deployment recommendations for production.

1) Kubernetes
- Install cert-manager for TLS certificate issuance.
- Install ExternalSecrets Operator (ESO) for secrets integration.

2) Secrets
- Use ESO with provider-specific stores (AWS Secrets Manager, HashiCorp Vault, GCP Secret Manager).
- Store DB credentials, OIDC client secrets, cosign keys, and Grafana admin password in a secrets backend.
- Use Kubernetes `Secret` only for runtime ephemeral data; prefer ESO for synchronization.

3) TLS
- Configure `ClusterIssuer` in `k8s/cert-manager/` for ACME (Let's Encrypt) or internal CA.
- Ensure `ingress` resources reference appropriate `cert-manager` annotations.

4) Postgres
- Use a managed Postgres (Cloud SQL, RDS) or operator (CrunchyData, Zalando) for HA.
- Backups: use scheduled backups to S3 or provider snapshots; encryption at rest.

5) Admin UI
- Build the React UI and serve via an authenticated ingress (TLS + auth).
- Alternatively host via a CDN and protect API with mTLS or API gateway.

6) CI/CD
- CI builds images, runs `sqlx migrate run` against a test DB, scans images with Trivy, and signs images with cosign.
- Use GitHub Actions or GitLab CI to deploy to staging; use protected branches for production deploys.

7) Device Agent
- Devices must be provisioned with cosign public key (for OTA) and mTLS client certs for enrollment if used.
- Run device agents with `NET_ADMIN` capability or in host network for WireGuard.

Security notes:
- Rotate cosign keys and OIDC client secrets regularly.
- Enforce RBAC for admin UI and API actions.

