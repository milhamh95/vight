use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::state::model::{Light, Room};
use crate::state::store::AppStore;

#[derive(Debug, Serialize, Deserialize)]
struct ConfigFile {
    rooms: Vec<Room>,
    #[serde(default)]
    unassigned: Vec<Light>,
}

fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join("vight")
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

/// Load app state from disk. Returns default state if file doesn't exist or is corrupted.
pub fn load() -> AppStore {
    match load_inner() {
        Ok(store) => store,
        Err(e) => {
            if config_path().exists() {
                eprintln!("Warning: failed to load config: {e}. Starting with empty state.");
            }
            AppStore::default()
        }
    }
}

fn load_inner() -> Result<AppStore> {
    let path = config_path();
    let data = std::fs::read_to_string(&path)
        .with_context(|| format!("Failed to read {}", path.display()))?;

    let config: ConfigFile =
        serde_json::from_str(&data).context("Failed to parse config.json")?;

    Ok(AppStore {
        rooms: config.rooms,
        unassigned: config.unassigned,
        dirty: false,
    })
}

/// Save app state to disk atomically (write to .tmp, then rename).
pub fn save(store: &AppStore) -> Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("Failed to create config dir {}", dir.display()))?;

    let config = ConfigFile {
        rooms: store.rooms.clone(),
        unassigned: store.unassigned.clone(),
    };

    let json = serde_json::to_string_pretty(&config).context("Failed to serialize config")?;

    let path = config_path();
    let tmp_path = path.with_extension("json.tmp");

    std::fs::write(&tmp_path, &json)
        .with_context(|| format!("Failed to write {}", tmp_path.display()))?;

    std::fs::rename(&tmp_path, &path)
        .with_context(|| format!("Failed to rename {} to {}", tmp_path.display(), path.display()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::model::{DeviceInfo, Light, Room};
    use std::net::IpAddr;
    use uuid::Uuid;

    #[test]
    fn test_config_roundtrip() {
        let store = AppStore {
            rooms: vec![Room {
                id: Uuid::new_v4(),
                name: "Living Room".to_string(),
                lights: vec![Light {
                    id: Uuid::new_v4(),
                    name: "Floor Lamp".to_string(),
                    device: DeviceInfo {
                        ip: "192.168.1.42".parse::<IpAddr>().unwrap(),
                        mac: "AABBCCDDEEFF".to_string(),
                        home_id: 12345,
                        firmware: Some("1.22.0".to_string()),
                    },
                    state: None,
                }],
            }],
            unassigned: vec![],
            dirty: false,
        };

        let config = ConfigFile {
            rooms: store.rooms.clone(),
            unassigned: store.unassigned.clone(),
        };

        let json = serde_json::to_string_pretty(&config).unwrap();
        let parsed: ConfigFile = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.rooms.len(), 1);
        assert_eq!(parsed.rooms[0].name, "Living Room");
        assert_eq!(parsed.rooms[0].lights.len(), 1);
        assert_eq!(parsed.rooms[0].lights[0].name, "Floor Lamp");
        assert_eq!(
            parsed.rooms[0].lights[0].device.ip,
            "192.168.1.42".parse::<IpAddr>().unwrap()
        );
    }
}
