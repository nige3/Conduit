use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub tenant_id: Uuid,
    pub oidc_sub: String,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct Device {
    pub id: Uuid,
    pub name: String,
    pub wireguard_public_key: String,
    pub os_type: String,
    pub os_version: String,
    pub health_status: String,
    pub enrolled_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct Policy {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub dsl_text: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct Connector {
    pub id: Uuid,
    pub network_name: String,
    pub resources: serde_json::Value, // JSON array of {name, ip, port, protocol}
    pub last_heartbeat: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub device_id: Option<Uuid>,
    pub resource: Option<String>,
    pub decision: String,
    pub timestamp: DateTime<Utc>,
    pub hash: String,
    pub encrypted_data: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Session {
    pub token: String,
    pub user_id: Uuid,
    pub device_id: Option<Uuid>,
    pub expires_at: DateTime<Utc>,
}

// API request/response structs
#[derive(Deserialize)]
pub struct OidcCallbackRequest {
    pub code: String,
    pub state: String,
}

#[derive(Serialize)]
pub struct OidcCallbackResponse {
    pub session_token: String,
    pub device_enrollment_status: String,
}

#[derive(Deserialize)]
pub struct DeviceEnrollRequest {
    pub tenant_id: Uuid,
    pub device_id: String,
    pub device_name: String,
    pub wireguard_public_key: String,
    pub os_type: String,
    pub os_version: String,
}

#[derive(Serialize)]
pub struct DeviceEnrollResponse {
    pub enrollment_confirmation: String,
    pub assigned_policy: String,
}

#[derive(Deserialize)]
pub struct PolicyCreateRequest {
    pub name: String,
    pub description: String,
    pub language: String,
    pub policy_text: String,
}

#[derive(Serialize)]
pub struct PolicyCreateResponse {
    pub id: Uuid,
    pub name: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct ConnectorRegisterRequest {
    pub connector_id: String,
    pub network_name: String,
    pub resources: Vec<Resource>,
}

#[derive(Deserialize)]
pub struct AdminPeerRequest {
    pub connector_id: String,
    pub public_key: String,
    pub allowed_ips: Option<String>,
    pub endpoint: Option<String>,
}

#[derive(Deserialize)]
pub struct AdminPeerDeleteRequest {
    pub public_key: String,
}

#[derive(Deserialize)]
pub struct AdminUpdateRequest {
    pub tenant_id: String,
    pub version: String,
    pub artifact_url: String,
    pub hmac: Option<String>,
    pub sig_url: Option<String>,
}

#[derive(Deserialize)]
pub struct AdminUpdateDeactivateRequest {
    pub version: String,
}

#[derive(Serialize, Deserialize)]
pub struct Resource {
    pub name: String,
    pub ip: String,
    pub port: u16,
    pub protocol: String,
}

#[derive(Serialize)]
pub struct ConnectorRegisterResponse {
    pub registration_status: String,
}

#[derive(Deserialize)]
pub struct DecisionEvaluateRequest {
    pub user: UserContext,
    pub device: DeviceContext,
    pub resource: ResourceContext,
}

#[derive(Deserialize)]
pub struct UserContext {
    pub email: String,
}

#[derive(Deserialize)]
pub struct DeviceContext {
    pub id: String,
    pub health_status: String,
}

#[derive(Deserialize)]
pub struct ResourceContext {
    pub name: String,
    pub address: String,
    pub port: u16,
}

#[derive(Serialize)]
pub struct DecisionEvaluateResponse {
    pub decision: String,
    pub reason: String,
}

#[derive(Serialize, Deserialize)]
pub struct Peer {
    pub public_key: String,
    pub allowed_ips: Option<String>,
    pub endpoint: Option<String>,
}

#[derive(Serialize)]
pub struct UpdateMetadata {
    pub url: String,
    pub hmac: String,
    pub sig_url: Option<String>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct UpdateSummary {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: String,
    pub artifact_url: String,
    pub hmac: Option<String>,
    pub sig_url: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}