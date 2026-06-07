ExternalSecrets Operator examples
================================

This folder contains example manifests showing how to fetch secrets from three providers
using the External Secrets Operator (https://external-secrets.io): AWS Secrets Manager, HashiCorp Vault,
and Google Secret Manager.

Prerequisites
- Install External Secrets Operator in your cluster (CRDs + controller).
- Create the required credential Secrets or configure cloud-native auth (IRSA, Workload Identity).

Usage
- Edit the provider ClusterSecretStore manifests to match your provider endpoints/regions/project IDs.
- Create the small credential Kubernetes Secrets referenced by the ClusterSecretStore, or configure node/pod
  identity integration and remove the local credential Secret.
- Apply the ClusterSecretStore first, then the ExternalSecret. The ExternalSecret will populate the Kubernetes Secret
  `conduit-secrets` that the deployments reference.

Security
- Prefer cloud-native auth (IRSA, Workload Identity) over storing long-lived credentials in Kubernetes Secrets.
- Rotate secrets in the provider and set a suitable `refreshInterval` in the ExternalSecret.
