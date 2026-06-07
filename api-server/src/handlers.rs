use axum::{extract::{State, Path}, http::{HeaderMap, StatusCode, header::AUTHORIZATION}, Json};
use crate::AppState;
use crate::models::*;
use crate::error::AppError;
use crate::db::*;
use crate::auth::*;
use crate::policy::*;
use crate::audit::*;
use crate::metrics::*;
use uuid::Uuid;
use chrono::Utc;

fn require_admin_token(config: &crate::config::Config, headers: &HeaderMap) -> Result<(), AppError> {
    let expected = config.admin_api_token.as_ref().ok_or(AppError::Forbidden)?;
    let auth_header = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if auth_header == format!("Bearer {}", expected) {
        Ok(())
    } else {
        Err(AppError::Forbidden)
    }
}

pub async fn health() -> Json<serde_json::Value> {
    REQUEST_COUNT.inc();
    Json(serde_json::json!({"status": "ok"}))
}

pub async fn metrics() -> Result<String, AppError> {
    encode_metrics().map_err(|_| AppError::Internal)
}

pub async fn auth_oidc_callback(
    State(state): State<AppState>,
    Json(req): Json<OidcCallbackRequest>,
) -> Result<Json<OidcCallbackResponse>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();

    // Verify OIDC token (placeholder)
    let claims = verify_oidc_token(&req.code, "google").await?;

    // Get or create user
    let mut user = get_user_by_email(&state.db_pool, &claims.email).await?;
    if user.is_none() {
        let new_user = User {
            id: Uuid::new_v4(),
            email: claims.email.clone(),
            tenant_id: Uuid::new_v4(), // Placeholder
            oidc_sub: claims.sub,
        };
        create_user(&state.db_pool, &new_user).await?;
        user = Some(new_user);
    }
    let user = user.unwrap();

    // Generate session token
    let session_token = generate_session_token(&user, "secret_key")?;

    // Audit log
    let audit_log = create_audit_log(Some(user.id), None, None, "login", "previous_hash");
    create_audit_log(&state.db_pool, &audit_log).await?;

    Ok(Json(OidcCallbackResponse {
        session_token,
        device_enrollment_status: "pending".to_string(),
    }))
}

pub async fn devices_enroll(
    State(state): State<AppState>,
    Json(req): Json<DeviceEnrollRequest>,
) -> Result<Json<DeviceEnrollResponse>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();

    // Authenticate user (placeholder: check session token)
    // For MVP, assume authenticated

    let device = Device {
        id: Uuid::new_v4(),
        name: req.device_name,
        wireguard_public_key: req.wireguard_public_key,
        os_type: req.os_type,
        os_version: req.os_version,
        health_status: "healthy".to_string(), // Placeholder
        enrolled_at: Utc::now(),
    };

    create_device(&state.db_pool, &device).await?;

    // Audit log
    let audit_log = create_audit_log(None, Some(device.id), None, "enroll", "previous_hash");
    create_audit_log(&state.db_pool, &audit_log).await?;

    Ok(Json(DeviceEnrollResponse {
        enrollment_confirmation: "success".to_string(),
        assigned_policy: "default".to_string(),
    }))
}

pub async fn policies_create(
    State(state): State<AppState>,
    Json(req): Json<PolicyCreateRequest>,
) -> Result<Json<PolicyCreateResponse>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();

    // Validate DSL
    if !req.policy_text.starts_with("allow(") && !req.policy_text.starts_with("deny(") {
        return Err(AppError::BadRequest("Invalid policy syntax".to_string()));
    }

    let policy = Policy {
        id: Uuid::new_v4(),
        name: req.name,
        description: req.description,
        dsl_text: req.policy_text,
        created_at: Utc::now(),
    };

    create_policy(&state.db_pool, &policy).await?;

    Ok(Json(PolicyCreateResponse {
        id: policy.id,
        name: policy.name,
        description: policy.description,
    }))
}

pub async fn connectors_register(
    State(_state): State<AppState>,
    Json(req): Json<ConnectorRegisterRequest>,
) -> Result<Json<ConnectorRegisterResponse>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();

    // Placeholder: store connector
    // In real impl, insert into DB

    Ok(Json(ConnectorRegisterResponse {
        registration_status: "success".to_string(),
    }))
}

pub async fn admin_add_peer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminPeerRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();
    require_admin_token(&state.config, &headers)?;

    let connector = crate::db::get_connector_by_connector_id(&state.db_pool, &req.connector_id).await?;
    let connector = connector.ok_or(AppError::NotFound)?;

    sqlx::query!(
        "INSERT INTO connector_peers (connector_id, public_key, allowed_ips, endpoint) VALUES ($1, $2, $3, $4)",
        connector.id,
        req.public_key,
        req.allowed_ips,
        req.endpoint,
    )
    .execute(&state.db_pool)
    .await?;

    Ok(Json(serde_json::json!({"status":"added"})))
}

pub async fn admin_remove_peer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminPeerDeleteRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();
    require_admin_token(&state.config, &headers)?;

    sqlx::query!(
        "DELETE FROM connector_peers WHERE public_key = $1",
        req.public_key
    )
    .execute(&state.db_pool)
    .await?;

    Ok(Json(serde_json::json!({"status":"removed"})))
}

pub async fn admin_list_updates(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::models::UpdateSummary>>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();
    require_admin_token(&state.config, &headers)?;

    let updates = sqlx::query_as!(
        crate::models::UpdateSummary,
        "SELECT id, tenant_id, version, artifact_url, hmac, sig_url, is_active, created_at FROM updates ORDER BY created_at DESC"
    )
    .fetch_all(&state.db_pool)
    .await?;

    Ok(Json(updates))
}

pub async fn admin_add_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminUpdateRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();
    require_admin_token(&state.config, &headers)?;

    let tenant_id = Uuid::parse_str(&req.tenant_id).map_err(|_| AppError::BadRequest("Invalid tenant_id".into()))?;
    sqlx::query!(
        "INSERT INTO updates (tenant_id, version, artifact_url, hmac, sig_url, is_active) VALUES ($1, $2, $3, $4, $5, true)",
        tenant_id,
        req.version,
        req.artifact_url,
        req.hmac,
        req.sig_url,
    )
    .execute(&state.db_pool)
    .await?;

    Ok(Json(serde_json::json!({"status":"created"})))
}

pub async fn admin_deactivate_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminUpdateDeactivateRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();

    sqlx::query!(
        "UPDATE updates SET is_active = false WHERE version = $1",
        req.version
    )
    .execute(&state.db_pool)
    .await?;

    Ok(Json(serde_json::json!({"status":"deactivated"})))
}

pub async fn connectors_peers(
    State(state): State<AppState>,
    Path(connector_id): Path<String>,
) -> Result<Json<Vec<crate::models::Peer>>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();
    // Query DB for connector peers
    match crate::db::get_peers_for_connector(&state.db_pool, &connector_id).await {
        Ok(peers) => Ok(Json(peers)),
        Err(_) => Err(AppError::Internal),
    }
}

pub async fn updates_latest(State(state): State<AppState>) -> Result<Json<crate::models::UpdateMetadata>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();

    match crate::db::get_latest_update(&state.db_pool).await {
        Ok(Some(update)) => Ok(Json(update)),
        Ok(None) => Err(AppError::NotFound("No update configured".to_string())),
        Err(_) => Err(AppError::Internal),
    }
}

pub async fn decisions_evaluate(
    State(state): State<AppState>,
    Json(req): Json<DecisionEvaluateRequest>,
) -> Result<Json<DecisionEvaluateResponse>, AppError> {
    REQUEST_COUNT.inc();
    let _timer = REQUEST_LATENCY.start_timer();

    // Get policy (placeholder: use default)
    let policy_dsl = "allow(user.email == \"user@example.com\" && device.health_status == \"healthy\" && resource.name == \"private-api\")";

    let decision = evaluate_policy(policy_dsl, &req).map_err(AppError::Policy)?;

    let response = if decision {
        DecisionEvaluateResponse {
            decision: "allow".to_string(),
            reason: "Policy matched".to_string(),
        }
    } else {
        DecisionEvaluateResponse {
            decision: "deny".to_string(),
            reason: "Policy denied".to_string(),
        }
    };

    // Audit log
    let audit_log = create_audit_log(None, None, Some(req.resource.name.clone()), &response.decision, "previous_hash");
    create_audit_log(&state.db_pool, &audit_log).await?;

    Ok(Json(response))
}