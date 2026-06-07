use serde::Deserialize;
use std::env;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_address: String,
    pub bind_port: u16,
    pub rust_log: String,
    pub request_timeout_ms: u64,
    pub max_request_body_size: usize,
    pub oidc_google_client_id: String,
    pub oidc_google_client_secret: String,
    pub oidc_google_redirect_uri: String,
    pub oidc_okta_domain: String,
    pub oidc_okta_client_id: String,
    pub oidc_okta_client_secret: String,
    pub oidc_okta_redirect_uri: String,
    pub wireguard_private_key: String,
    pub wireguard_listen_port: u16,
    pub wireguard_dns: String,
    pub wireguard_endpoint: String,
    pub wireguard_ip_range: String,
    pub policy_engine: String,
    pub policy_cache_ttl_minutes: u64,
    pub policy_evaluation_timeout_ms: u64,
    pub session_token_ttl_hours: u64,
    pub session_token_length: usize,
    pub session_revocation_check_interval_minutes: u64,
    pub rate_limit_auth_attempts: u32,
    pub rate_limit_auth_window_minutes: u64,
    pub rate_limit_policy_checks: u32,
    pub rate_limit_policy_window_minutes: u64,
    pub audit_log_rotation_days: u64,
    pub audit_log_retention_days: u64,
    pub audit_log_hash_chain_enabled: bool,
    pub audit_log_data_redaction: bool,
    pub audit_log_encryption: String,
    pub metrics_enabled: bool,
    pub metrics_port: u16,
    pub structured_logging: bool,
    pub tls_enabled: bool,
    pub tls_cert_path: String,
    pub tls_key_path: String,
    pub api_key_hash_algorithm: String,
    pub token_signing_algorithm: String,
    pub admin_api_token: Option<String>,
    pub development_settings: bool,
    pub allow_insecure_oidc: bool,
    pub skip_device_posture_check: bool,
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            database_url: env::var("DATABASE_URL")?,
            bind_address: env::var("BIND_ADDRESS").unwrap_or_else(|_| "0.0.0.0".to_string()),
            bind_port: env::var("BIND_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()?,
            rust_log: env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
            request_timeout_ms: env::var("REQUEST_TIMEOUT_MS")
                .unwrap_or_else(|_| "30000".to_string())
                .parse()?,
            max_request_body_size: env::var("MAX_REQUEST_BODY_SIZE")
                .unwrap_or_else(|_| "1048576".to_string())
                .parse()?,
            oidc_google_client_id: env::var("OIDC_GOOGLE_CLIENT_ID")?,
            oidc_google_client_secret: env::var("OIDC_GOOGLE_CLIENT_SECRET")?,
            oidc_google_redirect_uri: env::var("OIDC_GOOGLE_REDIRECT_URI")?,
            oidc_okta_domain: env::var("OIDC_OKTA_DOMAIN").unwrap_or_default(),
            oidc_okta_client_id: env::var("OIDC_OKTA_CLIENT_ID").unwrap_or_default(),
            oidc_okta_client_secret: env::var("OIDC_OKTA_CLIENT_SECRET").unwrap_or_default(),
            oidc_okta_redirect_uri: env::var("OIDC_OKTA_REDIRECT_URI").unwrap_or_default(),
            wireguard_private_key: env::var("WIREGUARD_PRIVATE_KEY")?,
            wireguard_listen_port: env::var("WIREGUARD_LISTEN_PORT")
                .unwrap_or_else(|_| "51820".to_string())
                .parse()?,
            wireguard_dns: env::var("WIREGUARD_DNS").unwrap_or_else(|_| "10.0.0.1".to_string()),
            wireguard_endpoint: env::var("WIREGUARD_ENDPOINT")?,
            wireguard_ip_range: env::var("WIREGUARD_IP_RANGE").unwrap_or_else(|_| "10.0.0.0/24".to_string()),
            policy_engine: env::var("POLICY_ENGINE").unwrap_or_else(|_| "custom_dsl".to_string()),
            policy_cache_ttl_minutes: env::var("POLICY_CACHE_TTL_MINUTES")
                .unwrap_or_else(|_| "5".to_string())
                .parse()?,
            policy_evaluation_timeout_ms: env::var("POLICY_EVALUATION_TIMEOUT_MS")
                .unwrap_or_else(|_| "10000".to_string())
                .parse()?,
            session_token_ttl_hours: env::var("SESSION_TOKEN_TTL_HOURS")
                .unwrap_or_else(|_| "1".to_string())
                .parse()?,
            session_token_length: env::var("SESSION_TOKEN_LENGTH")
                .unwrap_or_else(|_| "32".to_string())
                .parse()?,
            session_revocation_check_interval_minutes: env::var("SESSION_REVOCATION_CHECK_INTERVAL_MINUTES")
                .unwrap_or_else(|_| "5".to_string())
                .parse()?,
            rate_limit_auth_attempts: env::var("RATE_LIMIT_AUTH_ATTEMPTS")
                .unwrap_or_else(|_| "5".to_string())
                .parse()?,
            rate_limit_auth_window_minutes: env::var("RATE_LIMIT_AUTH_WINDOW_MINUTES")
                .unwrap_or_else(|_| "5".to_string())
                .parse()?,
            rate_limit_policy_checks: env::var("RATE_LIMIT_POLICY_CHECKS")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            rate_limit_policy_window_minutes: env::var("RATE_LIMIT_POLICY_WINDOW_MINUTES")
                .unwrap_or_else(|_| "1".to_string())
                .parse()?,
            audit_log_rotation_days: env::var("AUDIT_LOG_ROTATION_DAYS")
                .unwrap_or_else(|_| "1".to_string())
                .parse()?,
            audit_log_retention_days: env::var("AUDIT_LOG_RETENTION_DAYS")
                .unwrap_or_else(|_| "90".to_string())
                .parse()?,
            audit_log_hash_chain_enabled: env::var("AUDIT_LOG_HASH_CHAIN_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            audit_log_data_redaction: env::var("AUDIT_LOG_DATA_REDACTION")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            audit_log_encryption: env::var("AUDIT_LOG_ENCRYPTION").unwrap_or_else(|_| "AES-256-GCM-SIV".to_string()),
            metrics_enabled: env::var("METRICS_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            metrics_port: env::var("METRICS_PORT")
                .unwrap_or_else(|_| "9090".to_string())
                .parse()?,
            structured_logging: env::var("STRUCTURED_LOGGING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            tls_enabled: env::var("TLS_ENABLED")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            tls_cert_path: env::var("TLS_CERT_PATH").unwrap_or_default(),
            tls_key_path: env::var("TLS_KEY_PATH").unwrap_or_default(),
            api_key_hash_algorithm: env::var("API_KEY_HASH_ALGORITHM").unwrap_or_else(|_| "bcrypt".to_string()),
            token_signing_algorithm: env::var("TOKEN_SIGNING_ALGORITHM").unwrap_or_else(|_| "HS256".to_string()),
            admin_api_token: env::var("ADMIN_API_TOKEN").ok(),
            development_settings: env::var("DEVELOPMENT_SETTINGS")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            allow_insecure_oidc: env::var("ALLOW_INSECURE_OIDC")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            skip_device_posture_check: env::var("SKIP_DEVICE_POSTURE_CHECK")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
        })
    }
}