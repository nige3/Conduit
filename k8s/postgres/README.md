Postgres HA & Backups (recommendation)
====================================

We recommend using a managed Postgres service (RDS, Cloud SQL) or a tested operator/Helm chart
for production. Example: Bitnami's PostgreSQL HA chart or Zalando Postgres Operator.

Install Bitnami PostgreSQL HA (example):

```bash
helm repo add bitnami https://charts.bitnami.com/bitnami
helm install conduit-postgres bitnami/postgresql-ha --namespace conduit --create-namespace \
  --set postgresql.password=REPLACE_ME,
  --set replication.enabled=true
```

Backups
- Use scheduled `pg_dump` CronJobs to push backups to S3, or use cloud provider automated backups.
- Example CronJob template is provided below (edit credentials and bucket).
