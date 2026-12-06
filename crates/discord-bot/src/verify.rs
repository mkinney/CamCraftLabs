//! Request signature check of Discord's interactions endpoint: Ed25519 over
//! `timestamp + body`, public key and signature in hex. Source: Discord's public
//! "Receiving and responding" documentation (behaviour only); our own code.

use ed25519_dalek::{Signature, VerifyingKey};

fn hex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return Err("hex text must have an even length and be ASCII".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| "not hex".to_string()))
        .collect()
}

/// The application's public key (64 hex characters).
#[derive(Clone)]
pub struct PublicKey(VerifyingKey);

impl PublicKey {
    pub fn from_hex(s: &str) -> Result<Self, String> {
        let bytes: [u8; 32] = hex(s.trim())?
            .try_into()
            .map_err(|_| "public key must be 32 bytes (64 hex characters)".to_string())?;
        VerifyingKey::from_bytes(&bytes)
            .map(Self)
            .map_err(|e| format!("public key: {e}"))
    }

    /// `Ok(())` only when `signature_hex` signs `timestamp` followed by `body`.
    pub fn verify(&self, signature_hex: &str, timestamp: &str, body: &[u8]) -> Result<(), String> {
        let sig: [u8; 64] = hex(signature_hex)?
            .try_into()
            .map_err(|_| "signature must be 64 bytes".to_string())?;
        let mut msg = timestamp.as_bytes().to_vec();
        msg.extend_from_slice(body);
        self.0
            .verify_strict(&msg, &Signature::from_bytes(&sig))
            .map_err(|_| "bad signature".to_string())
    }
}
