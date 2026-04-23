# Security Policy

## Reporting a Vulnerability
If you discover a security issue in Conduit, please report it responsibly by opening an issue titled "SECURITY" or emailing the repository maintainer.

## Supported Versions
- MVP repo targets Linux-only clients and modern Rust/Axum backend components.
- Third-party dependencies should be audited before release.

## Security Principles
- Zero-trust by default: deny all access unless explicitly allowed.
- Minimal trusted surface: OIDC only for identity, WireGuard for connectivity, osquery for posture.
- Audit logs are append-only and hash chained for integrity verification.
