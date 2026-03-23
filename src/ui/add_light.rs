use eframe::egui;

use crate::app::VightApp;
use crate::state::model::{DeviceInfo, Light};

impl VightApp {
    /// Render the "Add Light Manually" modal dialog.
    pub fn render_add_light_modal(&mut self, ctx: &egui::Context) {
        if !self.show_add_light {
            return;
        }

        egui::Window::new("Add Light Manually")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("IP Address:");
                    ui.text_edit_singleline(&mut self.add_light_ip);
                });

                ui.horizontal(|ui| {
                    ui.label("Name:");
                    ui.text_edit_singleline(&mut self.add_light_name);
                });

                // Room selector
                let store = self.store.lock().unwrap();
                let room_names: Vec<_> = store.rooms.iter().map(|r| r.name.clone()).collect();
                drop(store);

                ui.horizontal(|ui| {
                    ui.label("Room:");
                    egui::ComboBox::from_id_salt("add_light_room")
                        .selected_text(
                            if self.add_light_room_idx < room_names.len() {
                                &room_names[self.add_light_room_idx]
                            } else {
                                "Select room..."
                            },
                        )
                        .show_ui(ui, |ui| {
                            for (i, name) in room_names.iter().enumerate() {
                                ui.selectable_value(&mut self.add_light_room_idx, i, name);
                            }
                        });
                });

                // Status message
                if let Some(ref status) = self.add_light_status {
                    ui.label(status);
                }

                ui.separator();

                ui.horizontal(|ui| {
                    if ui.button("Test Connection").clicked() {
                        self.test_light_connection();
                    }

                    let can_add = !self.add_light_ip.trim().is_empty()
                        && !self.add_light_name.trim().is_empty()
                        && self.add_light_room_idx < room_names.len();

                    if ui.add_enabled(can_add, egui::Button::new("Add")).clicked() {
                        self.add_light_manually();
                    }

                    if ui.button("Cancel").clicked() {
                        self.close_add_light_modal();
                    }
                });
            });
    }

    fn test_light_connection(&mut self) {
        let ip_str = self.add_light_ip.trim().to_string();
        let ip = match ip_str.parse() {
            Ok(ip) => ip,
            Err(_) => {
                self.add_light_status = Some("Invalid IP address format.".to_string());
                return;
            }
        };

        self.add_light_status = Some("Testing...".to_string());

        let status_tx = self.status_tx.clone();
        self.runtime.spawn(async move {
            match crate::network::commander::get_pilot(ip).await {
                Ok(resp) if resp.is_success() => {
                    let _ = status_tx.send(format!("✓ WiZ light found at {ip}"));
                }
                Ok(_) => {
                    let _ = status_tx.send(format!("✗ Response received but device reported an error."));
                }
                Err(e) => {
                    let _ = status_tx.send(format!("✗ No response from {ip}: {e}"));
                }
            }
        });
    }

    fn add_light_manually(&mut self) {
        let ip_str = self.add_light_ip.trim().to_string();
        let ip = match ip_str.parse() {
            Ok(ip) => ip,
            Err(_) => {
                self.add_light_status = Some("Invalid IP address format.".to_string());
                return;
            }
        };

        let name = self.add_light_name.trim().to_string();
        let room_idx = self.add_light_room_idx;

        let device = DeviceInfo {
            ip,
            mac: String::new(), // Will be populated on next discovery
            home_id: 0,
            firmware: None,
        };

        let light = Light::new(name, device);

        let mut store = self.store.lock().unwrap();
        store.add_light_to_room(room_idx, light);
        drop(store);

        // Try to fetch device info in background
        let store_clone = self.store.clone();
        self.runtime.spawn(async move {
            if let Ok(resp) = crate::network::commander::get_dev_info(ip).await {
                if let Some(result) = resp.result {
                    let mac = result
                        .get("mac")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let home_id = result
                        .get("homeId")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as u32;
                    let firmware = result
                        .get("fwVersion")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());

                    let mut store = store_clone.lock().unwrap();
                    if let Some(room) = store.rooms.get_mut(room_idx) {
                        if let Some(light) = room.lights.last_mut() {
                            if light.device.ip == ip {
                                light.device.mac = mac;
                                light.device.home_id = home_id;
                                light.device.firmware = firmware;
                                store.mark_dirty();
                            }
                        }
                    }
                }
            }
        });

        self.close_add_light_modal();
    }

    fn close_add_light_modal(&mut self) {
        self.show_add_light = false;
        self.add_light_ip.clear();
        self.add_light_name.clear();
        self.add_light_room_idx = 0;
        self.add_light_status = None;
    }
}
