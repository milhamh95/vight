use std::net::IpAddr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::scenes::Scene;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub ip: IpAddr,
    pub mac: String,
    pub home_id: u32,
    pub firmware: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Light {
    pub id: Uuid,
    pub name: String,
    pub device: DeviceInfo,
    #[serde(skip)]
    pub state: Option<LightState>,
}

#[derive(Debug, Clone)]
pub struct LightState {
    pub on: bool,
    pub brightness: u8,
    pub mode: LightMode,
}

#[derive(Debug, Clone)]
pub enum LightMode {
    White { temp_kelvin: u16 },
    Color { r: u8, g: u8, b: u8 },
    Scene(Scene),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: Uuid,
    pub name: String,
    pub lights: Vec<Light>,
}

impl Room {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            lights: Vec::new(),
        }
    }

    pub fn light_ips(&self) -> Vec<IpAddr> {
        self.lights.iter().map(|l| l.device.ip).collect()
    }
}

impl Light {
    pub fn new(name: String, device: DeviceInfo) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            device,
            state: None,
        }
    }
}
