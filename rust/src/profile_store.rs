//! Small, platform-neutral profile persistence for the Rust prototype.
//!
//! The caller must provide an app-private directory. This is deliberately
//! separate from Kime's production Kotlin stores and is not a migration format.

use crate::domain::Profile;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub enum ProfileStoreError {
    Io(io::Error),
    InvalidData(serde_json::Error),
    InvalidProfile(crate::domain::ValidationError),
}

impl From<io::Error> for ProfileStoreError {
    fn from(error: io::Error) -> Self { Self::Io(error) }
}

impl From<serde_json::Error> for ProfileStoreError {
    fn from(error: serde_json::Error) -> Self { Self::InvalidData(error) }
}

/// Stores one profile JSON document at the path supplied by the platform layer.
pub struct ProfileStore {
    path: PathBuf,
}

impl ProfileStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Returns None only when no profile has been saved yet.
    pub fn load(&self) -> Result<Option<Profile>, ProfileStoreError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };

        let stored: Profile = serde_json::from_slice(&bytes)?;
        let mut validated = Profile::new(stored.display_name)
            .map_err(ProfileStoreError::InvalidProfile)?;
        validated.set_status(stored.status)
            .map_err(ProfileStoreError::InvalidProfile)?;
        validated.set_bio(stored.bio)
            .map_err(ProfileStoreError::InvalidProfile)?;
        validated.set_accent_color(stored.accent_color)
            .map_err(ProfileStoreError::InvalidProfile)?;
        Ok(Some(validated))
    }

    /// Writes a complete replacement and renames it into place, avoiding a
    /// partially written profile if the process is interrupted.
    pub fn save(&self, profile: &Profile) -> Result<(), ProfileStoreError> {
        let mut validated = Profile::new(profile.display_name.clone())
            .map_err(ProfileStoreError::InvalidProfile)?;
        validated.set_status(profile.status.clone())
            .map_err(ProfileStoreError::InvalidProfile)?;
        validated.set_bio(profile.bio.clone())
            .map_err(ProfileStoreError::InvalidProfile)?;
        validated.set_accent_color(profile.accent_color.clone())
            .map_err(ProfileStoreError::InvalidProfile)?;

        let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        let bytes = serde_json::to_vec(&validated)?;
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temp_path = self.path.with_extension(format!("tmp-{}-{sequence}", std::process::id()));

        let write_result = (|| -> Result<(), ProfileStoreError> {
            let mut file = OpenOptions::new().write(true).create_new(true).open(&temp_path)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            fs::rename(&temp_path, &self.path)?;
            Ok(())
        })();

        if write_result.is_err() {
            let _ = fs::remove_file(&temp_path);
        }
        write_result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_path() -> PathBuf {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("kime-profile-store-{}-{stamp}/profile.json", std::process::id()))
    }

    #[test]
    fn missing_profile_loads_as_none() {
        let store = ProfileStore::new(test_path());
        assert!(store.load().unwrap().is_none());
    }

    #[test]
    fn profile_round_trips_through_disk() {
        let path = test_path();
        let store = ProfileStore::new(&path);
        let mut profile = Profile::new("Kime User").unwrap();
        profile.set_status("Available").unwrap();

        store.save(&profile).unwrap();
        assert_eq!(store.load().unwrap(), Some(profile));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn invalid_saved_profile_is_rejected() {
        let path = test_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{ "display_name": " ", "status": "" }"#).unwrap();

        let store = ProfileStore::new(&path);
        assert!(matches!(store.load(), Err(ProfileStoreError::InvalidProfile(_))));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
