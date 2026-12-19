// ! The app's own secrets (sessions, webhook secrets, the product API
// tokens) sealed with AES-256-GCM under one key: random in `master.key`
// beside the database, or derived from the app password with Argon2id.

use std::path::Path;

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VaultError {
    #[error("the vault cannot be read")]
    Invalid,
    #[error("wrong app password")]
    WrongPassphrase,
    #[error("vault key file: {0}")]
    Storage(String),
}

type Result<T> = std::result::Result<T, VaultError>;

pub const KEY_LENGTH: usize = 32;
const NONCE_LENGTH: usize = 12;
const SALT_LENGTH: usize = 16;
const KDF_MEMORY_KIB: u32 = 64 * 1024;
const KDF_ITERATIONS: u32 = 3;
const KDF_PARALLELISM: u32 = 1;
pub const KEY_FILE: &str = "master.key";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum VaultMode {
    KeyFile,
    Passphrase,
}

impl VaultMode {
    pub const ALL: [VaultMode; 2] = [Self::KeyFile, Self::Passphrase];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::KeyFile => "KEY_FILE",
            Self::Passphrase => "PASSPHRASE",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.as_str() == name)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sealed {
    pub nonce: String,
    pub ciphertext: String,
}

// ! Each sealed value is bound to the row it belongs to (`Row`): moved to
// another row by whoever can write the database, it no longer opens. The
// values an older version sealed are bound by `FORMAT`'s migration, which
// opens them with `unbound()` and seals them again.
#[derive(Clone)]
pub struct Vault {
    key: Zeroizing<[u8; KEY_LENGTH]>,
    bound: bool,
}

// ! The sealed rows' format, kept by the app beside them: 2 binds each value
// to its row.
pub const FORMAT: u32 = 2;

// ! What a reseal does with a value the current key cannot open: a rekey
// refuses it (the new key would lose it), the format migration keeps it as it
// is, unreadable as it already was, rather than lock the whole app out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    Refuse,
    Keep,
}

// ! The value opened with `current` and sealed with `next`; `None` when it
// stays as it is.
pub fn reseal(
    current: &Vault,
    next: &Vault,
    row: Row<'_>,
    sealed: &Sealed,
    unreadable: Unreadable,
) -> Result<Option<Sealed>> {
    match (current.open(row, sealed), unreadable) {
        (Ok(plain), _) => next.seal(row, &plain).map(Some),
        (Err(VaultError::Invalid), Unreadable::Keep) => {
            tracing::warn!(
                table = row.table,
                "a sealed value the key cannot open was left as it is"
            );
            Ok(None)
        }
        (Err(error), _) => Err(error),
    }
}

// ! Where a sealed value lives: its table, column and row key.
#[derive(Debug, Clone, Copy)]
pub struct Row<'a> {
    pub table: &'a str,
    pub column: &'a str,
    pub key: &'a str,
}

impl Row<'_> {
    fn associated_data(&self) -> Vec<u8> {
        format!("{}\0{}\0{}", self.table, self.column, self.key).into_bytes()
    }
}

// ! The app's one unlocked key, `None` while locked: read under its lock by
// whoever seals with it (a token store saving during a refresh), and replaced
// under its write lock together with the rekey, so nothing is ever sealed
// with a key the database just stopped using.
pub type SharedVault = std::sync::Arc<std::sync::RwLock<Option<Vault>>>;

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn unb64(value: &str) -> Result<Vec<u8>> {
    base64::engine::general_purpose::STANDARD
        .decode(value)
        .map_err(|_| VaultError::Invalid)
}

pub fn random_salt() -> String {
    let salt: [u8; SALT_LENGTH] = rand::random();

    b64(&salt)
}

impl Vault {
    // ! A key the caller already holds, such as one kept by another store.
    pub fn from_raw(key: [u8; KEY_LENGTH]) -> Self {
        Self {
            key: Zeroizing::new(key),
            bound: true,
        }
    }

    // ! The same key, reading and writing values bound to no row: only for
    // the migration of what an older version sealed.
    pub fn unbound(&self) -> Self {
        Self {
            key: self.key.clone(),
            bound: false,
        }
    }

    pub fn from_passphrase(passphrase: &str, salt_b64: &str) -> Result<Self> {
        let salt = unb64(salt_b64)?;
        let params = Params::new(
            KDF_MEMORY_KIB,
            KDF_ITERATIONS,
            KDF_PARALLELISM,
            Some(KEY_LENGTH),
        )
        .map_err(|_| VaultError::Invalid)?;
        let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut key = Zeroizing::new([0u8; KEY_LENGTH]);

        argon
            .hash_password_into(passphrase.as_bytes(), &salt, key.as_mut())
            .map_err(|_| VaultError::Invalid)?;

        Ok(Self { key, bound: true })
    }

    // ! A new key would make every sealed session unreadable without a word.
    pub fn from_key_file(dir: &Path, create: bool) -> Result<Self> {
        let path = dir.join(KEY_FILE);

        if path.exists() {
            let content = Zeroizing::new(
                std::fs::read_to_string(&path).map_err(|e| VaultError::Storage(e.to_string()))?,
            );
            let bytes =
                Zeroizing::new(hex::decode(content.trim()).map_err(|_| VaultError::Invalid)?);
            let mut key = Zeroizing::new([0u8; KEY_LENGTH]);

            if bytes.len() != KEY_LENGTH {
                return Err(VaultError::Invalid);
            }

            key.copy_from_slice(&bytes);

            return Ok(Self { key, bound: true });
        }

        if !create {
            return Err(VaultError::Invalid);
        }

        let mut key = Zeroizing::new([0u8; KEY_LENGTH]);

        rand::fill(&mut key[..]);
        // ! On the disk before the database names this key: a crash right after
        // the vault switches to it must not lose it.
        crate::fs::write_private(&path, Zeroizing::new(hex::encode(key.as_ref())).as_bytes())
            .map_err(|e| VaultError::Storage(e.to_string()))?;

        Ok(Self { key, bound: true })
    }

    pub fn seal(&self, row: Row<'_>, plaintext: &[u8]) -> Result<Sealed> {
        self.encrypt(&self.associated_data(row), plaintext)
    }

    pub fn open(&self, row: Row<'_>, sealed: &Sealed) -> Result<Zeroizing<Vec<u8>>> {
        self.decrypt(&self.associated_data(row), sealed)?
            .ok_or(VaultError::Invalid)
    }

    fn associated_data(&self, row: Row<'_>) -> Vec<u8> {
        if self.bound {
            row.associated_data()
        } else {
            Vec::new()
        }
    }

    fn encrypt(&self, aad: &[u8], plaintext: &[u8]) -> Result<Sealed> {
        let cipher =
            Aes256Gcm::new_from_slice(self.key.as_ref()).map_err(|_| VaultError::Invalid)?;
        let nonce: [u8; NONCE_LENGTH] = rand::random();

        let ciphertext = cipher
            .encrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: plaintext,
                    aad,
                },
            )
            .map_err(|_| VaultError::Invalid)?;

        Ok(Sealed {
            nonce: b64(&nonce),
            ciphertext: b64(&ciphertext),
        })
    }

    fn decrypt(&self, aad: &[u8], sealed: &Sealed) -> Result<Option<Zeroizing<Vec<u8>>>> {
        let nonce =
            Nonce::try_from(unb64(&sealed.nonce)?.as_slice()).map_err(|_| VaultError::Invalid)?;
        let ciphertext = unb64(&sealed.ciphertext)?;
        let cipher =
            Aes256Gcm::new_from_slice(self.key.as_ref()).map_err(|_| VaultError::Invalid)?;

        Ok(cipher
            .decrypt(
                &nonce,
                Payload {
                    msg: &ciphertext,
                    aad,
                },
            )
            .ok()
            .map(Zeroizing::new))
    }

    // ! `check` is the app's own fixed text, sealed into every vault:
    // changing it, even for the app's new name, locks every existing vault.
    // Bound to no row, whatever the format: it is the same in every vault.
    pub fn check_blob(&self, check: &[u8]) -> Result<Sealed> {
        self.encrypt(&[], check)
    }

    pub fn verify(&self, sealed: &Sealed, check: &[u8]) -> Result<()> {
        match self.decrypt(&[], sealed)? {
            Some(plain) if plain.as_slice() == check => Ok(()),
            _ => Err(VaultError::WrongPassphrase),
        }
    }
}

// ! Overwritten before it goes, so the old key does not stay readable on the
// disk; best effort: a copy-on-write or flash disk may keep it anyway.
pub fn remove_key_file(dir: &Path) {
    use std::io::Write;

    let path = dir.join(KEY_FILE);

    if let Ok(mut file) = std::fs::OpenOptions::new().write(true).open(&path) {
        let length = file.metadata().map_or(0, |metadata| metadata.len());

        let _ = file.write_all(&vec![0u8; usize::try_from(length).unwrap_or(0)]);
        let _ = file.sync_all();
    }

    let _ = std::fs::remove_file(&path);
}
