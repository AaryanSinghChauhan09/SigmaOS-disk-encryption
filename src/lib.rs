//! SigmaOS disk-encryption — disk encryption management.
//!
//! Manages LUKS/dm-crypt encrypted volumes, encryption keys,
//! encrypted devices, and unlock keyfiles with JSON persistence.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EncryptionError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Volume not found: {0}")]
    VolumeNotFound(String),
}

/// Encryption cipher.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Cipher {
    AesXts,
    AesCbc,
    Twofish,
    Serpent,
}

/// Encryption key slot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeySlot {
    /// Slot number.
    pub slot: u8,
    /// Key type (passphrase/keyfile).
    pub key_type: String,
    /// Key description.
    pub description: String,
    /// Active.
    pub active: bool,
}

/// Encrypted volume.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedVolume {
    /// Volume ID.
    pub id: String,
    /// Device path.
    pub device_path: PathBuf,
    /// Mapper name.
    pub mapper_name: String,
    /// Cipher.
    pub cipher: Cipher,
    /// Key size (bits).
    pub key_size: u16,
    /// Key slots.
    pub key_slots: Vec<KeySlot>,
    /// Auto-unlock.
    pub auto_unlock: bool,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// Keyfile entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Keyfile {
    /// Keyfile ID.
    pub id: String,
    /// Keyfile path.
    pub path: PathBuf,
    /// Associated volume ID.
    pub volume_id: String,
    /// Keyfile permissions.
    pub permissions: String,
}

/// Disk encryption manager state.
pub struct DiskEncryptionManager {
    /// Encrypted volumes.
    pub volumes: HashMap<String, EncryptedVolume>,
    /// Keyfiles.
    pub keyfiles: Vec<Keyfile>,
    /// State file path.
    pub state_path: PathBuf,
}

impl DiskEncryptionManager {
    pub fn new(state_path: PathBuf) -> Result<Self, EncryptionError> {
        let mut volumes = HashMap::new();
        let mut keyfiles = Vec::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                volumes: Vec<EncryptedVolume>,
                keyfiles: Vec<Keyfile>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for v in p.volumes {
                    volumes.insert(v.id.clone(), v);
                }
                keyfiles = p.keyfiles;
            }
        }

        Ok(Self {
            volumes,
            keyfiles,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), EncryptionError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            volumes: Vec<&'a EncryptedVolume>,
            keyfiles: &'a [Keyfile],
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            volumes: self.volumes.values().collect(),
            keyfiles: &self.keyfiles,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_volume(&mut self, volume: EncryptedVolume) {
        self.volumes.insert(volume.id.clone(), volume);
    }

    pub fn remove_volume(&mut self, id: &str) -> Result<(), EncryptionError> {
        self.volumes
            .remove(id)
            .ok_or_else(|| EncryptionError::VolumeNotFound(id.to_string()))?;
        self.keyfiles.retain(|k| k.volume_id != id);
        Ok(())
    }

    pub fn add_keyfile(&mut self, keyfile: Keyfile) {
        self.keyfiles.push(keyfile);
    }

    pub fn get_volume(&self, id: &str) -> Option<&EncryptedVolume> {
        self.volumes.get(id)
    }

    pub fn volumes_with_auto_unlock(&self) -> Vec<&EncryptedVolume> {
        self.volumes.values().filter(|v| v.auto_unlock).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("disk-encryption.json");
        let mgr = DiskEncryptionManager::new(path).unwrap();
        assert_eq!(mgr.volumes.len(), 0);
    }

    #[test]
    fn test_add_volume() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("disk-encryption.json");
        let mut mgr = DiskEncryptionManager::new(path).unwrap();
        let volume = EncryptedVolume {
            id: "root".to_string(),
            device_path: PathBuf::from("/dev/sda2"),
            mapper_name: "cryptroot".to_string(),
            cipher: Cipher::AesXts,
            key_size: 512,
            key_slots: vec![],
            auto_unlock: true,
            created_at: Utc::now(),
        };
        mgr.add_volume(volume);
        assert_eq!(mgr.volumes.len(), 1);
    }

    #[test]
    fn test_add_keyfile() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("disk-encryption.json");
        let mut mgr = DiskEncryptionManager::new(path).unwrap();
        mgr.add_keyfile(Keyfile {
            id: "key1".to_string(),
            path: PathBuf::from("/etc/keys/root.key"),
            volume_id: "root".to_string(),
            permissions: "600".to_string(),
        });
        assert_eq!(mgr.keyfiles.len(), 1);
    }

    #[test]
    fn test_auto_unlock_volumes() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("disk-encryption.json");
        let mut mgr = DiskEncryptionManager::new(path).unwrap();
        mgr.add_volume(EncryptedVolume {
            id: "root".to_string(),
            device_path: PathBuf::from("/dev/sda2"),
            mapper_name: "cryptroot".to_string(),
            cipher: Cipher::AesXts,
            key_size: 512,
            key_slots: vec![],
            auto_unlock: true,
            created_at: Utc::now(),
        });
        assert_eq!(mgr.volumes_with_auto_unlock().len(), 1);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("disk-encryption.json");
        let mut mgr = DiskEncryptionManager::new(path.clone()).unwrap();
        mgr.add_volume(EncryptedVolume {
            id: "root".to_string(),
            device_path: PathBuf::from("/dev/sda2"),
            mapper_name: "cryptroot".to_string(),
            cipher: Cipher::AesXts,
            key_size: 512,
            key_slots: vec![],
            auto_unlock: true,
            created_at: Utc::now(),
        });
        mgr.save().unwrap();
        let loaded = DiskEncryptionManager::new(path).unwrap();
        assert_eq!(loaded.volumes.len(), 1);
    }
}
