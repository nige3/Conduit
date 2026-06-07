Kubernetes deployment for Conduit
===============================

Quick start
1. Replace image references in `api-server-deployment.yaml` and `connector-deployment.yaml` with your image registry (the CI pushes to GHCR).
2. Populate secrets: either create `conduit-secrets` from `conduit-secret.yaml` (edit values) or inject from your secrets manager.
3. Apply namespace then resources:

```bash
kubectl apply -f k8s/namespace.yaml
kubectl apply -f k8s/conduit-configmap.yaml
kubectl apply -f k8s/conduit-secret.yaml
kubectl apply -f k8s/api-server-deployment.yaml
kubectl apply -f k8s/connector-deployment.yaml
kubectl apply -f k8s/ingress.yaml
```

Notes
- The connector uses `hostNetwork: true` and requires `NET_ADMIN` capabilities for WireGuard. Adjust for your cluster security policies.
- For production, use a Secrets manager and replace `conduit-secret.yaml` with `ExternalSecret` or Kubernetes `Secret` mounted from your provider.
- Ensure `cert-manager` is installed if you use the provided Ingress TLS example.
