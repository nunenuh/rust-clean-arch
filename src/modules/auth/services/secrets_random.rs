use std::fmt::Write as _;

use password_hash::rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};

use crate::modules::auth::domain::{SecretGenerator, TokenHash};

/// 32 random bytes from the OS, hex encoded. Hashed with plain SHA-256: the secret is random
/// and long, so a slow hash (as for passwords) adds nothing.
pub struct RandomSecrets;

impl SecretGenerator for RandomSecrets {
    fn generate(&self) -> String {
        let mut bytes = [0u8; 32];
        OsRng.fill_bytes(&mut bytes);
        hex(&bytes)
    }

    fn hash(&self, secret: &str) -> TokenHash {
        TokenHash(hex(&Sha256::digest(secret.as_bytes())))
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}
