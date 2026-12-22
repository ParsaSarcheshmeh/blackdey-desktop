use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use anyhow::{anyhow, Result};
use base64::{engine::general_purpose, Engine as _};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex::encode(h.finalize())
}

pub fn sha256_file(path: &Path) -> Result<(u64, String)> {
    use std::io::Read;
    let mut f = fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 16 * 1024];
    let mut total = 0u64;
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        total += n as u64;
    }
    Ok((total, hex::encode(h.finalize())))
}

/// Base64 codec supporting standard, URL-safe, and missing-padding inputs.
pub fn decode_base64_flexible(raw: &str) -> Result<Vec<u8>> {
    let cleaned: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.is_empty() {
        return Ok(Vec::new());
    }
    let engines = [
        &general_purpose::STANDARD,
        &general_purpose::STANDARD_NO_PAD,
        &general_purpose::URL_SAFE,
        &general_purpose::URL_SAFE_NO_PAD,
    ];
    for e in engines {
        if let Ok(v) = e.decode(&cleaned) {
            return Ok(v);
        }
    }
    // Try adding padding explicitly
    let rem = cleaned.len() % 4;
    if rem != 0 {
        let padded = format!("{}{}", cleaned, "=".repeat(4 - rem));
        for e in [&general_purpose::STANDARD, &general_purpose::URL_SAFE] {
            if let Ok(v) = e.decode(&padded) {
                return Ok(v);
            }
        }
    }
    Err(anyhow!("Invalid base64 payload"))
}

pub fn encode_base64(data: &[u8]) -> String {
    general_purpose::STANDARD.encode(data)
}

/// Detached Ed25519 signature verifier matching `ManifestSignature.kt` and `CatalogSignatures.kt`.
#[derive(Clone)]
pub struct ManifestSignature {
    key: Option<VerifyingKey>,
}

impl ManifestSignature {
    pub const SIGNATURE_BYTES: usize = 64;
    pub const KEY_BYTES: usize = 32;

    pub fn from_base64(b64_key: Option<&str>) -> Self {
        let key = b64_key
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .and_then(|s| decode_base64_flexible(s).ok())
            .and_then(|raw| {
                let arr: [u8; 32] = raw.try_into().ok()?;
                VerifyingKey::from_bytes(&arr).ok()
            });
        Self { key }
    }

    pub fn enabled(&self) -> bool {
        self.key.is_some()
    }

    pub fn decode_signature(bytes: &[u8]) -> Option<[u8; 64]> {
        if bytes.len() == Self::SIGNATURE_BYTES {
            return bytes.try_into().ok();
        }
        let text = std::str::from_utf8(bytes).ok()?.trim();
        if text.is_empty() || text.len() > 200 {
            return None;
        }
        let decoded = decode_base64_flexible(text).ok()?;
        decoded.try_into().ok()
    }

    pub fn verify(&self, payload: &[u8], signature: &[u8]) -> bool {
        let Some(key) = self.key else {
            return false;
        };
        let Some(sig_bytes) = Self::decode_signature(signature) else {
            return false;
        };
        let sig = Signature::from_bytes(&sig_bytes);
        key.verify(payload, &sig).is_ok()
    }
}

pub fn generate_ed25519_keypair() -> (SigningKey, VerifyingKey) {
    let sk = SigningKey::generate(&mut OsRng);
    let vk = sk.verifying_key();
    (sk, vk)
}

pub fn sign_ed25519(sk: &SigningKey, payload: &[u8]) -> [u8; 64] {
    sk.sign(payload).to_bytes()
}

/// Encrypted secret storage (AES-256-GCM) mirroring `SecretFile.kt` and `CfSecretBox.kt`.
/// On Windows it can wrap the master key via DPAPI when available; on Linux/Unix the key file is
/// written with mode 0600 inside the app's private data directory.
#[derive(Clone)]
pub struct SecretBox {
    key: [u8; 32],
}

impl SecretBox {
    pub fn open_or_create(data_dir: &Path) -> Result<Self> {
        let key_path = data_dir.join(".blackdey.key");
        if key_path.exists() {
            let raw = fs::read(&key_path)?;
            if raw.len() == 32 {
                let mut key = [0u8; 32];
                key.copy_from_slice(&raw);
                return Ok(Self { key });
            }
            if let Ok(decoded) = Self::unprotect_master_key(&raw) {
                if decoded.len() == 32 {
                    let mut key = [0u8; 32];
                    key.copy_from_slice(&decoded);
                    return Ok(Self { key });
                }
            }
        }
        fs::create_dir_all(data_dir)?;
        let mut key = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut key);
        let stored = Self::protect_master_key(&key);
        fs::write(&key_path, &stored)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
        }
        Ok(Self { key })
    }

    pub fn from_bytes(key: [u8; 32]) -> Self {
        Self { key }
    }

    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let cipher = Aes256Gcm::new_from_slice(&self.key).map_err(|e| anyhow!("{e}"))?;
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ct = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| anyhow!("encrypt failed: {e}"))?;
        let mut out = Vec::with_capacity(4 + 12 + ct.len());
        out.extend_from_slice(b"BDK1");
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ct);
        Ok(out)
    }

    pub fn decrypt(&self, blob: &[u8]) -> Result<Vec<u8>> {
        if blob.len() < 16 || &blob[..4] != b"BDK1" {
            return Err(anyhow!("invalid secret blob header"));
        }
        let cipher = Aes256Gcm::new_from_slice(&self.key).map_err(|e| anyhow!("{e}"))?;
        let nonce = Nonce::from_slice(&blob[4..16]);
        cipher
            .decrypt(nonce, &blob[16..])
            .map_err(|e| anyhow!("decrypt failed: {e}"))
    }

    pub fn write_secret_string(&self, path: &Path, value: &str) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let enc = self.encrypt(value.as_bytes())?;
        fs::write(path, enc)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub fn read_secret_string(&self, path: &Path) -> Result<Option<String>> {
        if !path.exists() {
            return Ok(None);
        }
        let enc = fs::read(path)?;
        let dec = self.decrypt(&enc)?;
        Ok(Some(String::from_utf8(dec)?))
    }

    pub fn random_token_hex(bytes: usize) -> String {
        let mut buf = vec![0u8; bytes];
        rand::thread_rng().fill_bytes(&mut buf);
        hex::encode(buf)
    }

    #[cfg(not(windows))]
    fn protect_master_key(key: &[u8]) -> Vec<u8> {
        key.to_vec()
    }

    #[cfg(not(windows))]
    fn unprotect_master_key(raw: &[u8]) -> Result<Vec<u8>> {
        Ok(raw.to_vec())
    }

    #[cfg(windows)]
    fn protect_master_key(key: &[u8]) -> Vec<u8> {
        // Store raw 32-byte key if DPAPI call fails (e.g., headless Wine environments).
        unsafe {
            use windows_sys::Win32::Security::Cryptography::{
                CryptProtectData, CRYPT_INTEGER_BLOB,
            };
            let input = CRYPT_INTEGER_BLOB {
                cbData: key.len() as u32,
                pbData: key.as_ptr() as *mut u8,
            };
            let mut output = CRYPT_INTEGER_BLOB {
                cbData: 0,
                pbData: std::ptr::null_mut(),
            };
            let ok = CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null(),
                0,
                &mut output,
            );
            if ok != 0 && !output.pbData.is_null() && output.cbData > 0 {
                let slice = std::slice::from_raw_parts(output.pbData, output.cbData as usize);
                let mut v = Vec::with_capacity(4 + slice.len());
                v.extend_from_slice(b"DPA1");
                v.extend_from_slice(slice);
                windows_sys::Win32::Foundation::LocalFree(output.pbData as _);
                return v;
            }
        }
        key.to_vec()
    }

    #[cfg(windows)]
    fn unprotect_master_key(raw: &[u8]) -> Result<Vec<u8>> {
        if raw.len() == 32 {
            return Ok(raw.to_vec());
        }
        if raw.starts_with(b"DPA1") {
            let enc = &raw[4..];
            unsafe {
                use windows_sys::Win32::Security::Cryptography::{
                    CryptUnprotectData, CRYPT_INTEGER_BLOB,
                };
                let input = CRYPT_INTEGER_BLOB {
                    cbData: enc.len() as u32,
                    pbData: enc.as_ptr() as *mut u8,
                };
                let mut output = CRYPT_INTEGER_BLOB {
                    cbData: 0,
                    pbData: std::ptr::null_mut(),
                };
                let ok = CryptUnprotectData(
                    &input,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    0,
                    &mut output,
                );
                if ok != 0 && !output.pbData.is_null() && output.cbData > 0 {
                    let slice = std::slice::from_raw_parts(output.pbData, output.cbData as usize);
                    let v = slice.to_vec();
                    windows_sys::Win32::Foundation::LocalFree(output.pbData as _);
                    return Ok(v);
                }
            }
        }
        Err(anyhow!("failed to unprotect master key"))
    }
}
