Conduit Device Agent
====================

Lightweight device agent to enroll endpoints with the Conduit control plane, maintain WireGuard keys/interfaces,
report health, and expose local metrics. This folder contains a minimal, extendable skeleton suitable for prototyping
or packaging as an OS service.

Quick start (local test)

1. Build the image (optional):

```bash
docker build -t conduit-device-agent:local ./device-agent
```

2. Run locally (requires API server reachable):

```bash
API_SERVER_URL=http://api-server:8080 CONNECTOR_ID=local-agent python3 device-agent/agent.py
```

Files
- `agent.py`: minimal Python agent (enrolls, posts health, serves metrics)
- `Dockerfile`: small image for running the agent in containers
- `conduit-device-agent.service`: example `systemd` unit for installing agent on Linux
- `ROADMAP.md`: prioritized roadmap for building a production device agent

Notes
- This is a prototype skeleton. Production agent must implement secure key generation, attestation,
  automatic updates, hardened runtime, and fail-safe network handling.
