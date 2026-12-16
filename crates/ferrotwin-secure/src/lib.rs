//! Small secrets (tokens, keys, a PIN's hash) kept encrypted on the phone, readable only by this
//! app and only on this phone: the iOS Keychain, and on Android AES-256-GCM with a key in the
//! Android Keystore over files in `noBackupFilesDir`. Gone when the app is uninstalled, on both.
//!
//! ```ignore
//! ferrotwin_secure::set_string("refresh-token", &token, SecureAccess::AfterFirstUnlock)?;
//! let token = ferrotwin_secure::get_string("refresh-token")?; // Option<String>
//! ```
//!
//! **Synchronous, on purpose.** A secret is usually read once at launch (`start` in ferrotwin.toml,
//! or `ferrotwin::task::blocking`) and kept in memory. A read is a Keychain lookup, or a small file
//! and one Keystore decryption: 3.5–4.8 ms on an API 36 emulator after warm-up. The first use on Android
//! creates the Keystore key, which can take tens of milliseconds; the adapter does that on a
//! background thread at launch.
//!
//! What survives what:
//! - **Process death, a restart, an app update:** everything; nothing is kept in memory.
//! - **Uninstall:** nothing. Android removes the files and the Keystore key with the app. iOS keeps
//!   Keychain items after an uninstall, so the adapter deletes this app's items at the first launch
//!   after an install (a flag in UserDefaults, which iOS does remove).
//! - **Backup and a new phone:** nothing moves. iOS items are `…ThisDeviceOnly`; Android's files
//!   are in `noBackupFilesDir`.
//!
//! Every call runs on the caller's thread and may be made from any thread.

use std::fmt;
use std::sync::{Arc, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// When a stored value can be read.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SecureAccess {
    /// From the first unlock after a restart until the phone shuts down, so background work can
    /// read it while the phone is locked. iOS's `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`;
    /// Android's credential-encrypted storage.
    #[default]
    AfterFirstUnlock,
    /// Only while the phone is unlocked. iOS's `kSecAttrAccessibleWhenUnlockedThisDeviceOnly`;
    /// Android's `setUnlockedDeviceRequired` from Android 9 (API 28). Before Android 9 it isn't
    /// enforced, and behaves as [`SecureAccess::AfterFirstUnlock`].
    /// Reading one while locked is `Locked` everywhere; storing one while locked is `Locked` too,
    /// except on Android 9–11, whose Keystore lets it encrypt.
    WhenUnlocked,
}

/// Why a call didn't do what it asked.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum SecureError {
    /// The phone is locked and the value is [`SecureAccess::WhenUnlocked`], or it hasn't been
    /// unlocked since it started.
    Locked,
    /// The value was there but can't be read any more: its key is gone (a Keystore reset) or the
    /// data is damaged. It has been deleted, so the next `get` answers `None`; the app starts
    /// over (signs in again).
    Lost,
    /// A key that isn't 1–128 of `A-Z a-z 0-9 . _ -`.
    BadKey { key: String },
    /// No platform installed (a host test without a fake).
    Unavailable,
    /// Anything else, with the platform's words for the log.
    Failed { message: String },
}

impl fmt::Display for SecureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SecureError::Locked => f.write_str("the phone is locked"),
            SecureError::Lost => f.write_str("the stored value was lost (its key is gone) and has been deleted"),
            SecureError::BadKey { key } => write!(f, "{key:?} isn't a key: 1-128 of A-Z a-z 0-9 . _ -"),
            SecureError::Unavailable => f.write_str("no secure storage here"),
            SecureError::Failed { message } => write!(f, "secure storage failed: {message}"),
        }
    }
}

impl std::error::Error for SecureError {}

/// A read's answer from the platform: the value (None: nothing stored under that key), or why
/// there's none.
#[derive(uniffi::Record, Clone, Debug, PartialEq, Default)]
pub struct SecureRead {
    pub value: Option<Vec<u8>>,
    pub error: Option<SecureError>,
}

/// The native side: ferrotwin-secure's Kotlin and Swift implement it, and install it at startup.
/// Each method runs on the caller's thread and returns when it's done. Errors come back as
/// values (`None` is success), not as exceptions.
#[uniffi::export(with_foreign)]
pub trait SecurePlatform: Send + Sync {
    fn store(&self, key: String, value: Vec<u8>, access: SecureAccess) -> Option<SecureError>;
    fn load(&self, key: String) -> SecureRead;
    fn delete(&self, key: String) -> Option<SecureError>;
    /// Everything this app stored.
    fn delete_all(&self) -> Option<SecureError>;
}

static PLATFORM: RwLock<Option<Arc<dyn SecurePlatform>>> = RwLock::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_secure_platform(platform: Arc<dyn SecurePlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

fn platform() -> Result<Arc<dyn SecurePlatform>, SecureError> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone().ok_or(SecureError::Unavailable)
}

fn checked(key: &str) -> Result<(), SecureError> {
    let good = (1..=128).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    if good { Ok(()) } else { Err(SecureError::BadKey { key: key.to_owned() }) }
}

fn done(error: Option<SecureError>) -> Result<(), SecureError> {
    error.map_or(Ok(()), Err)
}

/// Stores `value` under `key`, replacing what was there (and its access).
pub fn set(key: &str, value: &[u8], access: SecureAccess) -> Result<(), SecureError> {
    checked(key)?;
    done(platform()?.store(key.to_owned(), value.to_vec(), access))
}

/// The value stored under `key`, or `None`.
pub fn get(key: &str) -> Result<Option<Vec<u8>>, SecureError> {
    checked(key)?;
    let read = platform()?.load(key.to_owned());
    match read.error {
        Some(error) => Err(error),
        None => Ok(read.value),
    }
}

/// Removes `key`; removing a key that isn't there is fine.
pub fn remove(key: &str) -> Result<(), SecureError> {
    checked(key)?;
    done(platform()?.delete(key.to_owned()))
}

/// Removes everything this app stored.
pub fn clear() -> Result<(), SecureError> {
    done(platform()?.delete_all())
}

/// [`set`] for text, stored as UTF-8.
pub fn set_string(key: &str, value: &str, access: SecureAccess) -> Result<(), SecureError> {
    set(key, value.as_bytes(), access)
}

/// [`get`] for text. A value that isn't UTF-8 (set with [`set`]) is `Failed`.
pub fn get_string(key: &str) -> Result<Option<String>, SecureError> {
    get(key)?
        .map(|bytes| String::from_utf8(bytes).map_err(|_| SecureError::Failed { message: format!("{key}: not UTF-8") }))
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// The platform is global: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// A phone's store: a map, and an answer to force for the next calls.
    #[derive(Default)]
    struct Phone {
        values: Mutex<HashMap<String, (Vec<u8>, SecureAccess)>>,
        calls: Mutex<u32>,
        fail: Mutex<Option<SecureError>>,
    }

    impl SecurePlatform for Phone {
        fn store(&self, key: String, value: Vec<u8>, access: SecureAccess) -> Option<SecureError> {
            *self.calls.lock().unwrap() += 1;
            if let Some(error) = self.fail.lock().unwrap().clone() {
                return Some(error);
            }
            self.values.lock().unwrap().insert(key, (value, access));
            None
        }
        fn load(&self, key: String) -> SecureRead {
            *self.calls.lock().unwrap() += 1;
            match self.fail.lock().unwrap().take() {
                // Lost: the platform deleted it, as the adapters do.
                Some(SecureError::Lost) => {
                    self.values.lock().unwrap().remove(&key);
                    SecureRead { value: None, error: Some(SecureError::Lost) }
                }
                Some(error) => SecureRead { value: None, error: Some(error) },
                None => SecureRead { value: self.values.lock().unwrap().get(&key).map(|(v, _)| v.clone()), error: None },
            }
        }
        fn delete(&self, key: String) -> Option<SecureError> {
            *self.calls.lock().unwrap() += 1;
            self.values.lock().unwrap().remove(&key);
            None
        }
        fn delete_all(&self) -> Option<SecureError> {
            *self.calls.lock().unwrap() += 1;
            self.values.lock().unwrap().clear();
            None
        }
    }

    fn phone() -> Arc<Phone> {
        let phone = Arc::new(Phone::default());
        install_secure_platform(phone.clone());
        phone
    }

    #[test]
    fn values_round_trip() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        set("token", &[0, 1, 255], SecureAccess::WhenUnlocked).unwrap();
        assert_eq!(get("token").unwrap(), Some(vec![0, 1, 255]));
        assert_eq!(phone.values.lock().unwrap()["token"].1, SecureAccess::WhenUnlocked);
        set_string("name.v2", "Ada ✓", SecureAccess::default()).unwrap();
        assert_eq!(get_string("name.v2").unwrap().as_deref(), Some("Ada ✓"));
        assert_eq!(get("missing").unwrap(), None);
        assert!(matches!(get_string("token"), Err(SecureError::Failed { .. })), "not UTF-8");

        remove("token").unwrap();
        remove("token").unwrap();
        assert_eq!(get("token").unwrap(), None);
        clear().unwrap();
        assert_eq!(get_string("name.v2").unwrap(), None);
    }

    #[test]
    fn bad_keys_never_reach_the_phone() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        let long = "k".repeat(129);
        for key in ["", "a b", "a/b", "../x", "ключ", long.as_str()] {
            assert_eq!(set(key, b"x", SecureAccess::default()), Err(SecureError::BadKey { key: key.to_owned() }));
            assert_eq!(get(key), Err(SecureError::BadKey { key: key.to_owned() }));
            assert_eq!(remove(key), Err(SecureError::BadKey { key: key.to_owned() }));
        }
        assert_eq!(*phone.calls.lock().unwrap(), 0);
        set(&"k".repeat(128), b"x", SecureAccess::default()).unwrap();
        set("A-Z_a.z-0", b"x", SecureAccess::default()).unwrap();
    }

    /// A value whose key is gone answers Lost once; the platform deleted it, so then None.
    #[test]
    fn lost_and_locked_pass_through() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        set("token", b"abc", SecureAccess::default()).unwrap();
        *phone.fail.lock().unwrap() = Some(SecureError::Lost);
        assert_eq!(get("token"), Err(SecureError::Lost));
        assert_eq!(get("token"), Ok(None));

        *phone.fail.lock().unwrap() = Some(SecureError::Locked);
        assert_eq!(get("token"), Err(SecureError::Locked));
        *phone.fail.lock().unwrap() = Some(SecureError::Locked);
        assert_eq!(set("token", b"x", SecureAccess::WhenUnlocked), Err(SecureError::Locked));
    }

    #[test]
    fn no_platform_is_unavailable() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        PLATFORM.write().unwrap_or_else(PoisonError::into_inner).take();
        assert_eq!(get("token"), Err(SecureError::Unavailable));
        assert_eq!(set("token", b"x", SecureAccess::default()), Err(SecureError::Unavailable));
        assert_eq!(clear(), Err(SecureError::Unavailable));
        assert_eq!(get(""), Err(SecureError::BadKey { key: String::new() }), "the key is checked first");
    }
}
