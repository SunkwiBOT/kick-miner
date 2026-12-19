// ! The secrets a miner keeps in its settings (proxy credentials, notification
// targets and their tokens) sealed at rest with a key file of their own,
// beside the database: never the app password's key, so the settings stay
// readable while the app is locked. What it protects against is a database
// file copied without its folder (a backup, a support bundle, a synced
// copy); whoever holds the whole folder holds the key too, like the vault's
// own key file.

use std::path::{Path, PathBuf};

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use zeroize::Zeroizing;

pub const SETTINGS_KEY_FILE: &str = "settings.key";
// ! Left once, beside the key, the first time one is created: tells a
// folder that never held a key apart from one whose key is now gone,
// without caring what else the app wrote to the folder or in what order.
const SETTINGS_KEY_CREATED_MARKER: &str = ".settings.key.created";

const KEY_LENGTH: usize = 32;
const NONCE_LENGTH: usize = 12;
// ! No proxy URL, webhook URL, bot token or header value starts like this:
// a stored value without it was never sealed by this key.
const SEALED_PREFIX: &str = "sealed:v1:";

#[derive(Debug, thiserror::Error)]
pub enum SettingsKeyError {
    #[error("the settings key file could not be read or written: {0}")]
    Io(#[from] std::io::Error),
    #[error("a sealed setting does not open with this settings key")]
    Unreadable,
    #[error("the settings key file at {path:?} is missing, but a key was created here before: refusing to generate a new one, which would orphan whatever it sealed")]
    Missing { path: PathBuf },
    #[error("the settings key file at {path:?} is not a key: refusing to replace it, which would orphan whatever it sealed")]
    Mismatch { path: PathBuf },
}

pub struct SettingsKey(Zeroizing<[u8; KEY_LENGTH]>);

impl SettingsKey {
    // ! A key file that does not decode is never replaced: whatever it
    // sealed would be orphaned, silently and all at once. A fresh key is
    // only ever generated where none was ever created before (the marker
    // says so); otherwise the caller gets a typed error to surface and
    // recover from, not a wipe it never asked for. An empty file with no
    // marker sealed nothing: a stop before the key was written left it.
    pub fn load_or_create(dir: &Path) -> Result<Self, SettingsKeyError> {
        let path = dir.join(SETTINGS_KEY_FILE);
        let marker = dir.join(SETTINGS_KEY_CREATED_MARKER);

        match std::fs::read_to_string(&path) {
            Ok(existing) => {
                let existing = Zeroizing::new(existing);

                if let Ok(bytes) = hex::decode(existing.trim()) {
                    if let Ok(key) = <[u8; KEY_LENGTH]>::try_from(bytes.as_slice()) {
                        return Ok(Self(Zeroizing::new(key)));
                    }
                }

                if !existing.trim().is_empty() || marker.exists() {
                    return Err(SettingsKeyError::Mismatch { path });
                }

                std::fs::remove_file(&path)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if marker.exists() {
                    return Err(SettingsKeyError::Missing { path });
                }
            }
            Err(error) => return Err(error.into()),
        }

        let mut key = Zeroizing::new([0u8; KEY_LENGTH]);

        rand::fill(&mut key[..]);
        // ! On the disk before anything is sealed with it: a crash right
        // after must not lose the key of values already saved.
        crate::fs::write_private(&path, Zeroizing::new(hex::encode(key.as_ref())).as_bytes())?;
        crate::fs::write_private(&marker, b"")?;

        Ok(Self(key))
    }

    pub fn is_sealed(stored: &str) -> bool {
        stored.starts_with(SEALED_PREFIX)
    }

    // ! `field` is bound into the ciphertext: a sealed value copied into
    // another setting does not open there. An empty value stays empty.
    pub fn seal(&self, field: &str, plain: &str) -> String {
        if plain.is_empty() {
            return String::new();
        }

        let nonce: [u8; NONCE_LENGTH] = rand::random();
        let ciphertext = self
            .cipher()
            .encrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: plain.as_bytes(),
                    aad: field.as_bytes(),
                },
            )
            .expect("AES-GCM seals any message this short");
        let mut sealed = Vec::with_capacity(NONCE_LENGTH + ciphertext.len());

        sealed.extend_from_slice(&nonce);
        sealed.extend_from_slice(&ciphertext);

        format!("{SEALED_PREFIX}{}", URL_SAFE_NO_PAD.encode(sealed))
    }

    // ! An empty value stays empty; any other one this key did not seal is unreadable.
    pub fn open(&self, field: &str, stored: &str) -> Result<String, SettingsKeyError> {
        if stored.is_empty() {
            return Ok(String::new());
        }

        let Some(encoded) = stored.strip_prefix(SEALED_PREFIX) else {
            return Err(SettingsKeyError::Unreadable);
        };
        let sealed = URL_SAFE_NO_PAD
            .decode(encoded)
            .map_err(|_| SettingsKeyError::Unreadable)?;

        if sealed.len() < NONCE_LENGTH {
            return Err(SettingsKeyError::Unreadable);
        }

        let (nonce, ciphertext) = sealed.split_at(NONCE_LENGTH);
        let nonce = Nonce::try_from(nonce).map_err(|_| SettingsKeyError::Unreadable)?;
        let plain = self
            .cipher()
            .decrypt(
                &nonce,
                Payload {
                    msg: ciphertext,
                    aad: field.as_bytes(),
                },
            )
            .map_err(|_| SettingsKeyError::Unreadable)?;

        String::from_utf8(plain).map_err(|_| SettingsKeyError::Unreadable)
    }

    pub fn seal_fields<'a>(
        &self,
        fields: impl IntoIterator<Item = (&'static str, &'a mut String)>,
    ) {
        for (field, value) in fields {
            *value = self.seal(field, value);
        }
    }

    // ! Opens each field in place. One this key cannot open comes back
    // cleared (never the ciphertext, which a caller could mistake for a real
    // value) and is named in `unreadable`.
    pub fn open_fields<'a>(
        &self,
        fields: impl IntoIterator<Item = (&'static str, &'a mut String)>,
    ) -> OpenedFields {
        let mut opened = OpenedFields::default();

        for (field, value) in fields {
            if value.is_empty() {
                continue;
            }

            match self.open(field, value) {
                Ok(plain) => *value = plain,
                Err(_) => {
                    tracing::warn!(field, "a saved setting does not open with the settings key: it is cleared here and must be entered again, or the right key restored");
                    value.clear();
                    opened.unreadable.push(field);
                }
            }
        }

        opened
    }

    fn cipher(&self) -> Aes256Gcm {
        Aes256Gcm::new_from_slice(self.0.as_ref()).expect("the key is 32 bytes")
    }
}

// ! What `open_fields` found: the fields this key does not open.
#[derive(Debug, Default)]
pub struct OpenedFields {
    pub unreadable: Vec<&'static str>,
}

impl std::fmt::Debug for SettingsKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("SettingsKey([redacted])")
    }
}
