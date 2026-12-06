//! End-to-end (secret chat) message encryption — MTProto 2.0.
//!
//! Implements the required part of [core.telegram.org/api/end-to-end]:
//! the shared-key fingerprint and the `msg_key`/AES-IGE message cipher for a
//! secret chat. Key agreement (Diffie-Hellman) is performed by the caller; this
//! type takes the resulting shared secret.
//!
//! Direction matters: the subkey offset `x` is `0` for messages sent by the
//! originator of the chat and `8` for messages sent in the opposite direction.

use num_bigint::BigUint;
use rtd_crypto::{ige_decrypt, ige_encrypt, random_bytes};
use sha1::Sha1;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};

/// Minimum random padding in a secret-chat message.
const MIN_PADDING: usize = 12;

/// An established secret-chat key with a direction.
pub struct SecretChat {
    /// The 256-byte shared key (left-padded shared secret).
    key: [u8; 256],
    /// Whether this device originated the chat.
    originator: bool,
}

impl SecretChat {
    /// Builds a chat from the Diffie-Hellman shared secret.
    ///
    /// `shared` is `g^(ab) mod p`; it is left-padded to 256 bytes.
    #[must_use]
    pub fn from_shared(shared: &BigUint, originator: bool) -> Self {
        let bytes = shared.to_bytes_be();
        let mut key = [0u8; 256];
        if bytes.len() <= key.len() {
            let offset = key.len() - bytes.len();
            key[offset..].copy_from_slice(&bytes);
        }
        Self { key, originator }
    }

    /// Returns the key fingerprint (the last 64 bits of `SHA1(key)`).
    ///
    /// Sent in `messages.acceptEncryption`/`encryptedChat` as a sanity check.
    #[must_use]
    pub fn key_fingerprint(&self) -> i64 {
        let mut hasher = Sha1::new();
        hasher.update(self.key);
        let digest = hasher.finalize();
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&digest[12..20]);
        i64::from_be_bytes(bytes)
    }

    /// Encrypts a serialized TL object for sending.
    ///
    /// Returns `msg_key(16) || AES-IGE(payload)`.
    #[must_use]
    pub fn encrypt(&self, object: &[u8]) -> Vec<u8> {
        let mut data = Vec::with_capacity(object.len() + 16);
        let length = u32::try_from(object.len()).unwrap_or(u32::MAX);
        data.extend_from_slice(&length.to_le_bytes());
        data.extend_from_slice(object);
        let mut padding = 16 - (data.len() % 16);
        if padding < MIN_PADDING {
            padding += 16;
        }
        data.extend_from_slice(&random_bytes(padding));

        let x = if self.originator { 0 } else { 8 };
        let msg_key = self.message_key(x, &data);
        let (aes_key, aes_iv) = self.derive_keys(x, &msg_key);
        ige_encrypt(&aes_key, &aes_iv, &mut data);
        let mut out = Vec::with_capacity(16 + data.len());
        out.extend_from_slice(&msg_key);
        out.extend_from_slice(&data);
        out
    }

    /// Decrypts a received `msg_key(16) || AES-IGE(payload)`, verifying `msg_key`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Decode`] when the input is malformed or the `msg_key`
    /// check fails.
    pub fn decrypt(&self, data: &[u8]) -> Result<Vec<u8>> {
        if data.len() < 16 || !(data.len() - 16).is_multiple_of(16) {
            return Err(Error::Decode(
                "secret message is not block aligned".to_owned(),
            ));
        }
        let msg_key = &data[..16];
        let mut payload = data[16..].to_vec();
        // A message received by the originator was sent by the other side (x=8)
        // and vice versa.
        let x = if self.originator { 8 } else { 0 };
        let (aes_key, aes_iv) = self.derive_keys(x, msg_key);
        ige_decrypt(&aes_key, &aes_iv, &mut payload);
        if self.message_key(x, &payload) != msg_key {
            return Err(Error::Decode("secret message msg_key mismatch".to_owned()));
        }
        if payload.len() < 4 {
            return Err(Error::Decode("secret message is truncated".to_owned()));
        }
        let length = u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]) as usize;
        let end = 4usize
            .checked_add(length)
            .filter(|end| *end <= payload.len())
            .ok_or_else(|| Error::Decode("secret message length is out of range".to_owned()))?;
        Ok(payload[4..end].to_vec())
    }

    /// Computes `msg_key` = `SHA256(key[88+x..120+x] + data)[8..24]`.
    fn message_key(&self, x: usize, data: &[u8]) -> [u8; 16] {
        let mut hasher = Sha256::new();
        hasher.update(&self.key[88 + x..88 + x + 32]);
        hasher.update(data);
        let digest = hasher.finalize();
        let mut msg_key = [0u8; 16];
        msg_key.copy_from_slice(&digest[8..24]);
        msg_key
    }

    /// Derives the AES key and IV from `msg_key` and the shared key.
    fn derive_keys(&self, x: usize, msg_key: &[u8]) -> ([u8; 32], [u8; 32]) {
        let sha256_a = {
            let mut hasher = Sha256::new();
            hasher.update(msg_key);
            hasher.update(&self.key[x..x + 36]);
            hasher.finalize()
        };
        let sha256_b = {
            let mut hasher = Sha256::new();
            hasher.update(&self.key[40 + x..40 + x + 36]);
            hasher.update(msg_key);
            hasher.finalize()
        };
        let mut aes_key = [0u8; 32];
        aes_key[..8].copy_from_slice(&sha256_a[..8]);
        aes_key[8..24].copy_from_slice(&sha256_b[8..24]);
        aes_key[24..].copy_from_slice(&sha256_a[24..32]);
        let mut aes_iv = [0u8; 32];
        aes_iv[..8].copy_from_slice(&sha256_b[..8]);
        aes_iv[8..24].copy_from_slice(&sha256_a[8..24]);
        aes_iv[24..].copy_from_slice(&sha256_b[24..32]);
        (aes_key, aes_iv)
    }
}

/// A one-time AES key for a secret-chat file (`core.telegram.org/api/end-to-end`).
///
/// Secret-chat files are encrypted with a random 256-bit key and IV, unrelated
/// to the chat's shared key; the key and IV travel inside the encrypted media
/// and the fingerprint identifies the uploaded blob.
pub struct SecretFileKey {
    /// The 256-bit AES key.
    key: [u8; 32],
    /// The 256-bit AES initialization vector.
    iv: [u8; 32],
}

impl SecretFileKey {
    /// Generates a random key and IV.
    #[must_use]
    pub fn generate() -> Self {
        let mut key = [0u8; 32];
        key.copy_from_slice(&random_bytes(32));
        let mut iv = [0u8; 32];
        iv.copy_from_slice(&random_bytes(32));
        Self { key, iv }
    }

    /// Returns `(key, iv)` to send in the encrypted media.
    #[must_use]
    pub fn key_iv(&self) -> (&[u8; 32], &[u8; 32]) {
        (&self.key, &self.iv)
    }

    /// Returns the file fingerprint: `md5(key ++ iv)[0..4] XOR md5(key ++ iv)[4..8]`.
    #[must_use]
    pub fn fingerprint(&self) -> [u8; 4] {
        let mut input = Vec::with_capacity(64);
        input.extend_from_slice(&self.key);
        input.extend_from_slice(&self.iv);
        let digest = crate::md5::md5(&input);
        let mut out = [0u8; 4];
        for (index, byte) in out.iter_mut().enumerate() {
            *byte = digest[index] ^ digest[index + 4];
        }
        out
    }

    /// Encrypts `data` with AES-256-IGE, padding to a 16-byte boundary with
    /// random bytes.
    #[must_use]
    pub fn encrypt(&self, data: &[u8]) -> Vec<u8> {
        let mut buffer = data.to_vec();
        let padding = 16 - (buffer.len() % 16);
        buffer.extend_from_slice(&random_bytes(padding));
        ige_encrypt(&self.key, &self.iv, &mut buffer);
        buffer
    }

    /// Decrypts `data` and truncates the result to `size` bytes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Decode`] when `data` is not block aligned.
    pub fn decrypt(&self, data: &[u8], size: usize) -> Result<Vec<u8>> {
        if !data.len().is_multiple_of(16) {
            return Err(Error::Decode("secret file is not block aligned".to_owned()));
        }
        let mut buffer = data.to_vec();
        ige_decrypt(&self.key, &self.iv, &mut buffer);
        buffer.truncate(size.min(buffer.len()));
        Ok(buffer)
    }
}

#[cfg(test)]
mod tests {
    use num_bigint::BigUint;

    use super::{SecretChat, SecretFileKey};

    fn shared() -> BigUint {
        // A 256-byte shared secret.
        BigUint::from_bytes_be(&[0x5a; 256])
    }

    #[test]
    fn round_trips_a_self_message() {
        let chat = SecretChat::from_shared(&shared(), true);
        let plaintext = b"decryptedMessageLayer";
        let encrypted = chat.encrypt(plaintext);
        assert_eq!(chat.decrypt(&encrypted).expect("decrypt"), plaintext);
    }

    #[test]
    fn both_directions_round_trip() {
        let key = shared();
        let originator = SecretChat::from_shared(&key, true);
        let other = SecretChat::from_shared(&key, false);
        assert_eq!(originator.key_fingerprint(), other.key_fingerprint());

        // Originator sends (x=0); the other decrypts with x=0.
        let from_a = originator.encrypt(b"from A");
        assert_eq!(other.decrypt(&from_a).expect("A->B"), b"from A");

        // The other sends (x=8); the originator decrypts with x=8.
        let from_b = other.encrypt(b"from B");
        assert_eq!(originator.decrypt(&from_b).expect("B->A"), b"from B");
    }

    #[test]
    fn a_tampered_message_fails_closed() {
        let chat = SecretChat::from_shared(&shared(), true);
        let mut encrypted = chat.encrypt(b"hello");
        let last = encrypted.len() - 1;
        encrypted[last] ^= 0x01;
        assert!(chat.decrypt(&encrypted).is_err());
    }

    #[test]
    fn unaligned_input_is_rejected() {
        let chat = SecretChat::from_shared(&shared(), true);
        assert!(chat.decrypt(&[0u8; 20]).is_err());
    }

    #[test]
    fn file_round_trips_and_truncates() {
        let key = SecretFileKey::generate();
        let plaintext = b"a secret file payload of some length";
        let encrypted = key.encrypt(plaintext);
        assert!(encrypted.len().is_multiple_of(16));
        assert!(encrypted.len() >= plaintext.len());
        let decrypted = key.decrypt(&encrypted, plaintext.len()).expect("decrypt");
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn file_fingerprint_is_stable_and_four_bytes() {
        let key = SecretFileKey::generate();
        assert_eq!(key.fingerprint(), key.fingerprint());
        assert_eq!(key.fingerprint().len(), 4);
    }

    #[test]
    fn file_decrypt_rejects_unaligned_input() {
        let key = SecretFileKey::generate();
        assert!(key.decrypt(&[0u8; 20], 20).is_err());
    }
}
