use sqlx::PgPool;
use crate::config::Config;
use uuid::Uuid;

pub async fn init_db(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPool::connect(database_url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

// Example query functions
pub async fn get_user_by_email(pool: &PgPool, email: &str) -> Result<Option<crate::models::User>, sqlx::Error> {
    sqlx::query_as!(
        crate::models::User,
        "SELECT id, email, tenant_id, oidc_sub FROM users WHERE email = $1",
        email
    )
    .fetch_optional(pool)
    .await
}

pub async fn create_user(pool: &PgPool, user: &crate::models::User) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO users (id, email, tenant_id, oidc_sub) VALUES ($1, $2, $3, $4)",
        user.id,
        user.email,
        user.tenant_id,
        user.oidc_sub
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_device_by_id(pool: &PgPool, device_id: &str) -> Result<Option<crate::models::Device>, sqlx::Error> {
    sqlx::query_as!(
        crate::models::Device,
        "SELECT id, name, wireguard_public_key, os_type, os_version, health_status, enrolled_at FROM devices WHERE id = $1",
        device_id.parse::<uuid::Uuid>().unwrap()
    )
    .fetch_optional(pool)
    .await
}

pub async fn create_device(pool: &PgPool, device: &crate::models::Device) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO devices (id, name, wireguard_public_key, os_type, os_version, health_status, enrolled_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        device.id,
        device.name,
        device.wireguard_public_key,
        device.os_type,
        device.os_version,
        device.health_status,
        device.enrolled_at
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_policy_by_id(pool: &PgPool, policy_id: Uuid) -> Result<Option<crate::models::Policy>, sqlx::Error> {
    sqlx::query_as!(
        crate::models::Policy,
        "SELECT id, name, description, dsl_text, created_at FROM policies WHERE id = $1",
        policy_id
    )
    .fetch_optional(pool)
    .await
}

pub async fn create_policy(pool: &PgPool, policy: &crate::models::Policy) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO policies (id, name, description, dsl_text, created_at) VALUES ($1, $2, $3, $4, $5)",
        policy.id,
        policy.name,
        policy.description,
        policy.dsl_text,
        policy.created_at
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn create_audit_log(pool: &PgPool, log: &crate::models::AuditLog) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO audit_logs (id, user_id, device_id, resource, decision, timestamp, hash, encrypted_data) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        log.id,
        log.user_id,
        log.device_id,
        log.resource,
        log.decision,
        log.timestamp,
        log.hash,
        log.encrypted_data
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_connector_by_connector_id(pool: &PgPool, connector_identifier: &str) -> Result<Option<crate::models::Connector>, sqlx::Error> {
    sqlx::query_as!(
        crate::models::Connector,
        "SELECT id, network_name, resources, last_heartbeat FROM connectors WHERE connector_id = $1",
        connector_identifier
    )
    .fetch_optional(pool)
    .await
}

pub async fn get_peers_for_connector(pool: &PgPool, connector_identifier: &str) -> Result<Vec<crate::models::Peer>, sqlx::Error> {
    if let Some(conn) = get_connector_by_connector_id(pool, connector_identifier).await? {
        let rows = sqlx::query_as!(
            crate::models::Peer,
            "SELECT public_key AS public_key, allowed_ips AS allowed_ips, endpoint AS endpoint FROM connector_peers WHERE connector_id = $1",
            conn.id
        )
        .fetch_all(pool)
        .await?;
        Ok(rows)
    } else {
        Ok(vec![])
    }
}

pub async fn get_latest_update(pool: &PgPool) -> Result<Option<crate::models::UpdateMetadata>, sqlx::Error> {
    sqlx::query_as!(
        crate::models::UpdateMetadata,
        "SELECT artifact_url AS url, hmac AS hmac, sig_url AS sig_url FROM updates WHERE is_active = true ORDER BY created_at DESC LIMIT 1"
    )
    .fetch_optional(pool)
    .await
}