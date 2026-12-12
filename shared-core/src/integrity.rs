use hmac::{Hmac, Mac};
use serde::Serialize;
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

/// Computes a tamper-evident SHA-256 chain hash linking the previous record hash, payload, and local secret key
pub fn compute_chained_hash<T: Serialize>(
    prev_hash: &str,
    payload: &T,
    secret_key: &[u8],
) -> Result<String, String> {
    let serialized = serde_json::to_string(payload)
        .map_err(|e| format!("Serialization error during hash computation: {}", e))?;

    let mut mac = HmacSha256::new_from_slice(secret_key)
        .map_err(|e| format!("Invalid HMAC key length: {}", e))?;

    mac.update(prev_hash.as_bytes());
    mac.update(b"|");
    mac.update(serialized.as_bytes());

    let result = mac.finalize();
    Ok(hex::encode(result.into_bytes()))
}

/// Verifies a record's hash against its expected chained HMAC-SHA256 value
pub fn verify_chained_hash<T: Serialize>(
    prev_hash: &str,
    payload: &T,
    expected_hash: &str,
    secret_key: &[u8],
) -> bool {
    match compute_chained_hash(prev_hash, payload, secret_key) {
        Ok(computed) => computed == expected_hash,
        Err(_) => false,
    }
}

/// Computes a standalone SHA-256 digest (used for framework registry verification)
pub fn sha256_digest(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())

}
