use std::sync::{Arc, Mutex};

use crate::state::model::{Light, Room};

/// Central application state shared between UI and async tasks.
#[derive(Debug)]
pub struct AppStore {
    pub rooms: Vec<Room>,
    pub unassigned: Vec<Light>,
    pub dirty: bool,
}

impl Default for AppStore {
    fn default() -> Self {
        Self {
            rooms: Vec::new(),
            unassigned: Vec::new(),
            dirty: false,
        }
    }
}

impl AppStore {
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn add_room(&mut self, name: String) {
        self.rooms.push(Room::new(name));
        self.mark_dirty();
    }

    pub fn remove_room(&mut self, room_idx: usize) {
        if room_idx < self.rooms.len() {
            let room = self.rooms.remove(room_idx);
            // Move lights to unassigned
            self.unassigned.extend(room.lights);
            self.mark_dirty();
        }
    }

    pub fn rename_room(&mut self, room_idx: usize, new_name: String) {
        if let Some(room) = self.rooms.get_mut(room_idx) {
            room.name = new_name;
            self.mark_dirty();
        }
    }

    pub fn add_light_to_room(&mut self, room_idx: usize, light: Light) {
        if let Some(room) = self.rooms.get_mut(room_idx) {
            room.lights.push(light);
            self.mark_dirty();
        }
    }

    pub fn assign_unassigned_to_room(&mut self, unassigned_idx: usize, room_idx: usize) {
        if unassigned_idx < self.unassigned.len() && room_idx < self.rooms.len() {
            let light = self.unassigned.remove(unassigned_idx);
            self.rooms[room_idx].lights.push(light);
            self.mark_dirty();
        }
    }

    pub fn rename_light(&mut self, room_idx: usize, light_idx: usize, new_name: String) {
        if let Some(room) = self.rooms.get_mut(room_idx) {
            if let Some(light) = room.lights.get_mut(light_idx) {
                light.name = new_name;
                self.mark_dirty();
            }
        }
    }

    pub fn remove_light(&mut self, room_idx: usize, light_idx: usize) {
        if let Some(room) = self.rooms.get_mut(room_idx) {
            if light_idx < room.lights.len() {
                room.lights.remove(light_idx);
                self.mark_dirty();
            }
        }
    }

    /// Merge discovered light into existing data. If a light with the same MAC
    /// already exists, update its IP. Otherwise, add to unassigned.
    pub fn merge_discovered(&mut self, ip: std::net::IpAddr, mac: &str, home_id: u32) {
        // Check existing rooms for a MAC match
        for room in &mut self.rooms {
            for light in &mut room.lights {
                if light.device.mac == mac {
                    light.device.ip = ip;
                    self.dirty = true;
                    return;
                }
            }
        }

        // Check unassigned
        for light in &mut self.unassigned {
            if light.device.mac == mac {
                light.device.ip = ip;
                self.dirty = true;
                return;
            }
        }

        // New light — add to unassigned
        let device = crate::state::model::DeviceInfo {
            ip,
            mac: mac.to_string(),
            home_id,
            firmware: None,
        };
        let light = Light::new(format!("Light {}", mac.chars().rev().take(5).collect::<String>().chars().rev().collect::<String>()), device);
        self.unassigned.push(light);
        self.dirty = true;
    }
}

pub type SharedStore = Arc<Mutex<AppStore>>;

pub fn new_shared_store() -> SharedStore {
    Arc::new(Mutex::new(AppStore::default()))
}
