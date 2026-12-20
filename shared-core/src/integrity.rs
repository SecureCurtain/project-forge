use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use hmac::{Hmac, Mac};
use rand::RngExt;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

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

#[derive(Debug, Serialize, Deserialize)]
struct VaultEnvelope {
    vault_version: u8,
    cipher: String,
    nonce_b64: String,
    ciphertext_b64: String,
}

/// Loads the local 256-bit vault key from disk or generates a new random key on first run
pub fn load_or_init_vault_key(key_path: &Path) -> Result<[u8; 32], String> {
    if key_path.exists() {
        let raw = fs::read_to_string(key_path)
            .map_err(|e| format!("Failed to read vault key file: {}", e))?;
        let bytes = B64
            .decode(raw.trim())
            .map_err(|e| format!("Corrupted vault key encoding: {}", e))?;
        if bytes.len() != 32 {
            return Err("Invalid vault key length (expected 32 bytes).".into());
        }
        let mut key = [0u8; 32];
        key.copy_from_slice(&bytes);
        return Ok(key);
    }

    let mut key = [0u8; 32];
    rand::rng().fill(&mut key);
    fs::write(key_path, B64.encode(key))
        .map_err(|e| format!("Failed to write new vault key file: {}", e))?;
    Ok(key)
}

/// Encrypts any serializable struct/vec with ChaCha20-Poly1305 and writes an authenticated VaultEnvelope
pub fn save_encrypted_json<T: Serialize>(
    file_path: &Path,
    data: &T,
    key: &[u8; 32],
) -> Result<(), String> {
    let plaintext = serde_json::to_vec_pretty(data)
        .map_err(|e| format!("Vault serialization error: {}", e))?;

    let cipher = ChaCha20Poly1305::new(key.into());
    let mut nonce_bytes = [0u8; 12];
    rand::rng().fill(&mut nonce_bytes);
    let nonce = Nonce::from(nonce_bytes);

    let ciphertext = cipher
        .encrypt(&nonce, plaintext.as_ref())
        .map_err(|_| "Vault encryption failure.".to_string())?;

    let envelope = VaultEnvelope {
        vault_version: 1,
        cipher: "ChaCha20-Poly1305".to_string(),
        nonce_b64: B64.encode(nonce_bytes),
        ciphertext_b64: B64.encode(ciphertext),
    };

    let wrapped = serde_json::to_string_pretty(&envelope)
        .map_err(|e| format!("Envelope serialization error: {}", e))?;
    fs::write(file_path, wrapped).map_err(|e| format!("Failed to write encrypted vault: {}", e))
}

/// Decrypts an authenticated VaultEnvelope (with automatic fallback for legacy unencrypted JSON files)
pub fn load_encrypted_json<T: DeserializeOwned + Default>(
    file_path: &Path,
    key: &[u8; 32],
) -> Result<T, String> {
    if !file_path.exists() {
        return Ok(T::default());
    }

    let raw = fs::read_to_string(file_path)
        .map_err(|e| format!("Failed to read vault file '{}': {}", file_path.display(), e))?;

    if let Ok(envelope) = serde_json::from_str::<VaultEnvelope>(&raw) {
        if envelope.cipher != "ChaCha20-Poly1305" {
            return Err(format!("Unsupported vault cipher: {}", envelope.cipher));
        }
        let nonce_bytes = B64
            .decode(envelope.nonce_b64.trim())
            .map_err(|_| "Invalid vault nonce encoding.".to_string())?;
        let ciphertext = B64
            .decode(envelope.ciphertext_b64.trim())
            .map_err(|_| "Invalid vault ciphertext encoding.".to_string())?;

        if nonce_bytes.len() != 12 {
            return Err("Invalid vault nonce length.".to_string());
        }

        let cipher = ChaCha20Poly1305::new(key.into());
let nonce = Nonce::try_from(nonce_bytes.as_slice())
    .map_err(|_| "Invalid vault nonce length.".to_string())?;
        let plaintext = cipher
           .decrypt(&nonce, ciphertext.as_ref())
            .map_err(|_| {
                format!(
                    "SECURITY ALERT: Vault decryption failed for '{}'. Wrong key or external file tampering!",
                    file_path.display()
                )
            })?;

        serde_json::from_slice::<T>(&plaintext)
            .map_err(|e| format!("Decrypted JSON parse error: {}", e))
    } else {
        // Legacy plaintext JSON migration path
        serde_json::from_str::<T>(&raw)
            .map_err(|e| format!("Legacy JSON parse error in '{}': {}", file_path.display(), e))
    }
}
