use std::fmt;

use zeroize::Zeroizing;

const KEYCHAIN_SERVICE: &str = "com.teteloso.desktop";
#[cfg(debug_assertions)]
const DEV_KEYCHAIN_SERVICE: &str = "com.teteloso.desktop.dev";
#[cfg(debug_assertions)]
const TEST_PROFILE_KEYCHAIN_SERVICE: &str = "com.teteloso.desktop.test-profile";
const KEYCHAIN_ACCOUNT: &str = "database-encryption-key";

pub trait CredentialStore {
    fn get(&self) -> Result<Option<Zeroizing<String>>, KeyStoreError>;
    fn set(&self, value: &str) -> Result<(), KeyStoreError>;
}

pub trait DatabaseKeyProvider {
    fn get_or_create_key(&self) -> Result<Zeroizing<String>, KeyStoreError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyStoreError {
    Unavailable,
    Missing,
    InvalidStoredKey,
    RandomGenerationFailed,
}

impl fmt::Display for KeyStoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unavailable => "OS secure credential storage is unavailable",
            Self::Missing => "the database key is missing from OS secure storage",
            Self::InvalidStoredKey => "the stored database key is invalid",
            Self::RandomGenerationFailed => "a secure database key could not be generated",
        })
    }
}

impl std::error::Error for KeyStoreError {}

pub struct OsDatabaseKeyProvider;

impl DatabaseKeyProvider for OsDatabaseKeyProvider {
    fn get_or_create_key(&self) -> Result<Zeroizing<String>, KeyStoreError> {
        let store = KeyringCredentialStore::new()?;
        get_or_create_key_with(&store)
    }
}

impl OsDatabaseKeyProvider {
    pub fn get_existing_key(&self) -> Result<Zeroizing<String>, KeyStoreError> {
        let store = KeyringCredentialStore::new()?;
        get_existing_key_with(&store)
    }
}

#[cfg(debug_assertions)]
pub struct DevDatabaseKeyProvider;

#[cfg(debug_assertions)]
impl DevDatabaseKeyProvider {
    pub fn get_existing_key(&self) -> Result<Zeroizing<String>, KeyStoreError> {
        let store = KeyringCredentialStore::for_dev()?;
        get_existing_key_with(&store)
    }
}

#[cfg(debug_assertions)]
impl DatabaseKeyProvider for DevDatabaseKeyProvider {
    fn get_or_create_key(&self) -> Result<Zeroizing<String>, KeyStoreError> {
        let store = KeyringCredentialStore::for_dev()?;
        get_or_create_key_with(&store)
    }
}

#[cfg(debug_assertions)]
pub struct TestProfileDatabaseKeyProvider {
    profile: String,
}

#[cfg(debug_assertions)]
impl TestProfileDatabaseKeyProvider {
    pub fn new(profile: String) -> Self {
        Self { profile }
    }

    pub fn get_existing_key(&self) -> Result<Zeroizing<String>, KeyStoreError> {
        let store = KeyringCredentialStore::for_test_profile(&self.profile)?;
        get_existing_key_with(&store)
    }
}

#[cfg(debug_assertions)]
impl DatabaseKeyProvider for TestProfileDatabaseKeyProvider {
    fn get_or_create_key(&self) -> Result<Zeroizing<String>, KeyStoreError> {
        let store = KeyringCredentialStore::for_test_profile(&self.profile)?;
        get_or_create_key_with(&store)
    }
}

struct KeyringCredentialStore {
    entry: keyring::Entry,
}

impl KeyringCredentialStore {
    fn new() -> Result<Self, KeyStoreError> {
        let entry = keyring::Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT)
            .map_err(|_| KeyStoreError::Unavailable)?;
        Ok(Self { entry })
    }

    #[cfg(debug_assertions)]
    fn for_dev() -> Result<Self, KeyStoreError> {
        let entry = keyring::Entry::new(DEV_KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT)
            .map_err(|_| KeyStoreError::Unavailable)?;
        Ok(Self { entry })
    }

    #[cfg(debug_assertions)]
    fn for_test_profile(profile: &str) -> Result<Self, KeyStoreError> {
        let entry = keyring::Entry::new(TEST_PROFILE_KEYCHAIN_SERVICE, profile)
            .map_err(|_| KeyStoreError::Unavailable)?;
        Ok(Self { entry })
    }
}

impl CredentialStore for KeyringCredentialStore {
    fn get(&self) -> Result<Option<Zeroizing<String>>, KeyStoreError> {
        match self.entry.get_password() {
            Ok(password) => Ok(Some(Zeroizing::new(password))),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(KeyStoreError::Unavailable),
        }
    }

    fn set(&self, value: &str) -> Result<(), KeyStoreError> {
        self.entry
            .set_password(value)
            .map_err(|_| KeyStoreError::Unavailable)
    }
}

/// Encodes 32 random bytes into a 64-character lowercase hex passphrase held in `Zeroizing<String>`.
/// We preserve the hex passphrase format passed to SQLCipher `PRAGMA key` so existing user
/// encrypted databases remain backward-compatible without requiring re-encryption.
fn encode_hex_key(bytes: &[u8; 32]) -> Zeroizing<String> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = Zeroizing::new(String::with_capacity(64));
    for &byte in bytes {
        encoded.push(HEX[(byte >> 4) as usize] as char);
        encoded.push(HEX[(byte & 0x0f) as usize] as char);
    }
    encoded
}

fn is_valid_stored_key(key: &str) -> bool {
    key.len() == 64
        && key
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn get_or_create_key_with(
    store: &impl CredentialStore,
) -> Result<Zeroizing<String>, KeyStoreError> {
    if let Some(key) = store.get()? {
        if !is_valid_stored_key(key.as_str()) {
            return Err(KeyStoreError::InvalidStoredKey);
        }
        return Ok(key);
    }

    let mut bytes = Zeroizing::new([0_u8; 32]);
    getrandom::fill(bytes.as_mut()).map_err(|_| KeyStoreError::RandomGenerationFailed)?;
    let key = encode_hex_key(&bytes);
    store.set(key.as_str())?;
    Ok(key)
}

fn get_existing_key_with(store: &impl CredentialStore) -> Result<Zeroizing<String>, KeyStoreError> {
    let key = store.get()?.ok_or(KeyStoreError::Missing)?;
    if !is_valid_stored_key(key.as_str()) {
        return Err(KeyStoreError::InvalidStoredKey);
    }
    Ok(key)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use zeroize::Zeroizing;

    use super::{
        encode_hex_key, get_existing_key_with, get_or_create_key_with, CredentialStore,
        KeyStoreError,
    };
    use crate::infrastructure::persistence::encrypted_sqlite::EncryptedDatabase;

    #[derive(Default)]
    struct FakeCredentialStore {
        value: Mutex<Option<Zeroizing<String>>>,
        fail_reads: bool,
        fail_writes: bool,
    }

    impl CredentialStore for FakeCredentialStore {
        fn get(&self) -> Result<Option<Zeroizing<String>>, KeyStoreError> {
            if self.fail_reads {
                return Err(KeyStoreError::Unavailable);
            }
            Ok(self.value.lock().unwrap().clone())
        }

        fn set(&self, value: &str) -> Result<(), KeyStoreError> {
            if self.fail_writes {
                return Err(KeyStoreError::Unavailable);
            }
            *self.value.lock().unwrap() = Some(Zeroizing::new(value.to_owned()));
            Ok(())
        }
    }

    #[test]
    fn encodes_32_random_bytes_as_64_char_lowercase_hex() {
        let mut sample = [0_u8; 32];
        for (index, slot) in sample.iter_mut().enumerate() {
            *slot = index as u8;
        }
        let encoded = encode_hex_key(&sample);
        assert_eq!(encoded.len(), 64);
        assert_eq!(
            encoded.as_str(),
            "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
        );
    }

    #[test]
    fn provisions_a_random_key_and_reuses_the_stored_key() {
        let store = FakeCredentialStore::default();
        let first = get_or_create_key_with(&store).unwrap();
        let second = get_or_create_key_with(&store).unwrap();
        assert_eq!(first.len(), 64);
        assert!(first
            .chars()
            .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_uppercase()));
        assert_eq!(first.as_str(), second.as_str());
    }

    #[test]
    fn does_not_proceed_when_os_storage_is_unavailable_or_key_is_invalid() {
        let unavailable = FakeCredentialStore {
            fail_reads: true,
            ..Default::default()
        };
        assert_eq!(
            get_or_create_key_with(&unavailable),
            Err(KeyStoreError::Unavailable)
        );

        for malformed in [
            "  ".to_owned(),
            "deadbeef".to_owned(),
            "A".repeat(64),
            "g".repeat(64),
            "a".repeat(65),
        ] {
            let invalid = FakeCredentialStore {
                value: Mutex::new(Some(Zeroizing::new(malformed))),
                ..Default::default()
            };
            assert_eq!(
                get_or_create_key_with(&invalid),
                Err(KeyStoreError::InvalidStoredKey)
            );
            assert_eq!(
                get_existing_key_with(&invalid),
                Err(KeyStoreError::InvalidStoredKey)
            );
        }

        let cannot_persist = FakeCredentialStore {
            fail_writes: true,
            ..Default::default()
        };
        assert_eq!(
            get_or_create_key_with(&cannot_persist),
            Err(KeyStoreError::Unavailable)
        );
    }

    #[test]
    fn does_not_provision_a_replacement_when_an_existing_database_key_is_missing() {
        let store = FakeCredentialStore::default();

        assert_eq!(get_existing_key_with(&store), Err(KeyStoreError::Missing));
        assert!(store.value.lock().unwrap().is_none());
    }

    #[test]
    fn provisions_a_key_that_initializes_and_reopens_the_encrypted_database() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("teteloso.sqlite3");
        let store = FakeCredentialStore::default();
        let first_key = get_or_create_key_with(&store).unwrap();
        drop(EncryptedDatabase::open(&path, first_key.as_str()).unwrap());

        let persisted_key = get_or_create_key_with(&store).unwrap();
        let database = EncryptedDatabase::open(&path, persisted_key.as_str()).unwrap();
        let version: i64 = database
            .connection()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();

        assert_eq!(first_key.as_str(), persisted_key.as_str());
        assert_eq!(version, 6);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn debug_and_test_keyring_services_are_distinct_from_production() {
        assert_ne!(super::DEV_KEYCHAIN_SERVICE, super::KEYCHAIN_SERVICE);
        assert_ne!(
            super::TEST_PROFILE_KEYCHAIN_SERVICE,
            super::KEYCHAIN_SERVICE
        );
        assert_ne!(
            super::DEV_KEYCHAIN_SERVICE,
            super::TEST_PROFILE_KEYCHAIN_SERVICE
        );
    }
}
