#!/usr/bin/env bash
set -euo pipefail

OUT=conduit-device-agent-$(date +%Y%m%d%H%M).tar.gz
mkdir -p dist
cp device-agent/agent.py device-agent/README.md device-agent/ROADMAP.md device-agent/conduit-device-agent.service dist/
	tar -C dist -czf dist/${OUT} .

echo "Built package: dist/${OUT}"

# optionally sign with cosign if COSIGN_PRIVATE_KEY is present (base64)
if [[ -n "${COSIGN_PRIVATE_KEY-}" ]]; then
  echo "Signing package with cosign"
  echo "$COSIGN_PRIVATE_KEY" | base64 -d > cosign.key
  cosign sign-blob --key cosign.key dist/${OUT}
  echo "Signed: dist/${OUT}.sig"
fi
