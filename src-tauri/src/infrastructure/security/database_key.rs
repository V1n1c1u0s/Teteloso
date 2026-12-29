use std::fmt;

const KEYCHAIN_SERVICE: &str = "com.teteloso.desktop";
#[cfg(debug_assertions)]
const DEV_KEYCHAIN_SERVICE: &str = "com.teteloso.desktop.dev";
#[cfg(debug_assertions)]
const TEST_PROFILE_KEYCHAIN_SERVICE: &str = "com.teteloso.desktop.test-profile";
const KEYCHAIN_ACCOUNT: &str = "database-encryption-key";

pub trait CredentialStore {
    fn get(&self) -> Result<Option<String>, KeyStoreError>;
    fn set(&self, value: &str) -> Result<(), KeyStoreError>;
}

pub trait DatabaseKeyProvider {
    fn get_or_create_key(&self) -> Result<String, KeyStoreError>;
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
    fn get_or_create_key(&self) -> Result<String, KeyStoreError> {
        let store = KeyringCredentialStore::new()?;
        get_or_create_key_with(&store)
    }
}

impl OsDatabaseKeyProvider {
    pub fn get_existing_key(&self) -> Result<String, KeyStoreError> {
        let store = KeyringCredentialStore::new()?;
        get_existing_key_with(&store)
    }
}

#[cfg(debug_assertions)]
pub struct DevDatabaseKeyProvider;

#[cfg(debug_assertions)]
impl DevDatabaseKeyProvider {
    pub fn get_existing_key(&self) -> Result<String, KeyStoreError> {
        let store = KeyringCredentialStore::for_dev()?;
        get_existing_key_with(&store)
    }
}

#[cfg(debug_assertions)]
impl DatabaseKeyProvider for DevDatabaseKeyProvider {
    fn get_or_create_key(&self) -> Result<String, KeyStoreError> {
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

    pub fn get_existing_key(&self) -> Result<String, KeyStoreError> {
        let store = KeyringCredentialStore::for_test_profile(&self.profile)?;
        get_existing_key_with(&store)
    }
}

#[cfg(debug_assertions)]
impl DatabaseKeyProvider for TestProfileDatabaseKeyProvider {
    fn get_or_create_key(&self) -> Result<String, KeyStoreError> {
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
    fn get(&self) -> Result<Option<String>, KeyStoreError> {
        match self.entry.get_password() {
            Ok(password) => Ok(Some(password)),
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

fn get_or_create_key_with(store: &impl CredentialStore) -> Result<String, KeyStoreError> {
    if let Some(key) = store.get()? {
        if key.trim().is_empty() {
            return Err(KeyStoreError::InvalidStoredKey);
        }
        return Ok(key);
    }

    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| KeyStoreError::RandomGenerationFailed)?;
    let key = bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    store.set(&key)?;
    Ok(key)
}

fn get_existing_key_with(store: &impl CredentialStore) -> Result<String, KeyStoreError> {
    let key = store.get()?.ok_or(KeyStoreError::Missing)?;
    if key.trim().is_empty() {
        return Err(KeyStoreError::InvalidStoredKey);
    }
    Ok(key)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::{get_existing_key_with, get_or_create_key_with, CredentialStore, KeyStoreError};
    use crate::infrastructure::persistence::encrypted_sqlite::EncryptedDatabase;

    #[derive(Default)]
    struct FakeCredentialStore {
        value: Mutex<Option<String>>,
        fail_reads: bool,
        fail_writes: bool,
    }

    impl CredentialStore for FakeCredentialStore {
        fn get(&self) -> Result<Option<String>, KeyStoreError> {
            if self.fail_reads {
                return Err(KeyStoreError::Unavailable);
            }
            Ok(self.value.lock().unwrap().clone())
        }

        fn set(&self, value: &str) -> Result<(), KeyStoreError> {
            if self.fail_writes {
                return Err(KeyStoreError::Unavailable);
            }
            *self.value.lock().unwrap() = Some(value.to_owned());
            Ok(())
        }
    }

    #[test]
    fn provisions_a_random_key_and_reuses_the_stored_key() {
        let store = FakeCredentialStore::default();
        let first = get_or_create_key_with(&store).unwrap();
        let second = get_or_create_key_with(&store).unwrap();
        assert_eq!(first.len(), 64);
        assert!(first.chars().all(|character| character.is_ascii_hexdigit()));
        assert_eq!(first, second);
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

        let invalid = FakeCredentialStore {
            value: Mutex::new(Some("  ".into())),
            ..Default::default()
        };
        assert_eq!(
            get_or_create_key_with(&invalid),
            Err(KeyStoreError::InvalidStoredKey)
        );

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
        assert_eq!(*store.value.lock().unwrap(), None);
    }

    #[test]
    fn provisions_a_key_that_initializes_and_reopens_the_encrypted_database() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("teteloso.sqlite3");
        let store = FakeCredentialStore::default();
        let first_key = get_or_create_key_with(&store).unwrap();
        drop(EncryptedDatabase::open(&path, &first_key).unwrap());

        let persisted_key = get_or_create_key_with(&store).unwrap();
        let database = EncryptedDatabase::open(&path, &persisted_key).unwrap();
        let version: i64 = database
            .connection()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();

        assert_eq!(first_key, persisted_key);
        assert_eq!(version, 4);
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
