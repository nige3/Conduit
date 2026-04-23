use aes_gcm_siv::{Aes256GcmSiv, Key, Nonce};
use aes_gcm_siv::aead::{Aead, NewAead};
use sha2::{Digest, Sha256};
use base64::{encode, decode};
use chrono::Utc;
use uuid::Uuid;
use crate::models::AuditLog;
use crate::error::AppError;

pub fn compute_hash(previous_hash: &str, data: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(previous_hash);
    hasher.update(data);
    encode(hasher.finalize())
}

pub fn encrypt_data(data: &str, key: &[u8]) -> Result<String, AppError> {
    let key = Key::from_slice(key);
    let cipher = Aes256GcmSiv::new(key);
    let nonce = Nonce::from_slice(b"unique nonce"); // In production, use random nonce
    let ciphertext = cipher.encrypt(nonce, data.as_bytes()).map_err(|_| AppError::Internal)?;
    Ok(encode(ciphertext))
}

pub fn decrypt_data(encrypted: &str, key: &[u8]) -> Result<String, AppError> {
    let key = Key::from_slice(key);
    let cipher = Aes256GcmSiv::new(key);
    let nonce = Nonce::from_slice(b"unique nonce");
    let ciphertext = decode(encrypted).map_err(|_| AppError::Internal)?;
    let plaintext = cipher.decrypt(nonce, ciphertext.as_ref()).map_err(|_| AppError::Internal)?;
    String::from_utf8(plaintext).map_err(|_| AppError::Internal)
}

pub fn create_audit_log(
    user_id: Option<Uuid>,
    device_id: Option<Uuid>,
    resource: Option<String>,
    decision: &str,
    previous_hash: &str,
) -> AuditLog {
    let data = format!("{:?} {:?} {:?} {}", user_id, device_id, resource, decision);
    let hash = compute_hash(previous_hash, &data);
    AuditLog {
        id: Uuid::new_v4(),
        user_id,
        device_id,
        resource,
        decision: decision.to_string(),
        timestamp: Utc::now(),
        hash,
        encrypted_data: None, // Encrypt if needed
    }
}