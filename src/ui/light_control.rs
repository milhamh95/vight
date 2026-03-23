use std::net::IpAddr;

use eframe::egui;

use crate::app::VightApp;
use crate::protocol::scenes::Scene;

impl VightApp {
    /// Render the main panel for the selected room's lights.
    pub fn render_light_controls(&mut self, ui: &mut egui::Ui) {
        let store = self.store.lock().unwrap();

        let room_data = if let Some(room_idx) = self.selected_room {
            store.rooms.get(room_idx).map(|r| {
                let lights: Vec<_> = r
                    .lights
                    .iter()
                    .enumerate()
                    .map(|(i, l)| {
                        let id_str = l.id.to_string();
                        (
                            i,
                            id_str,
                            l.name.clone(),
                            l.device.ip,
                        )
                    })
                    .collect();
                (r.name.clone(), lights)
            })
        } else {
            None
        };

        drop(store);

        let Some((room_name, lights)) = room_data else {
            if self.show_unassigned {
                self.render_unassigned(ui);
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label("Select a room to control lights.");
                });
            }
            return;
        };

        ui.heading(&room_name);
        ui.separator();

        if lights.is_empty() {
            ui.label("No lights in this room. Use 'Scan for Lights' to discover or add manually.");
            if ui.button("Add Light Manually").clicked() {
                self.show_add_light = true;
            }
            return;
        }

        // --- Room-level controls ---
        let room_idx = self.selected_room.unwrap();
        {
            let room_on_key = format!("room_{room_idx}_all_on");
            let all_on = self.room_states.get(&room_on_key).copied().unwrap_or(true);

            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.strong("All Lights");

                    // Room on/off toggle
                    let (btn_text, btn_color) = if all_on {
                        ("All ON", egui::Color32::from_rgb(80, 180, 80))
                    } else {
                        ("All OFF", egui::Color32::from_rgb(150, 150, 150))
                    };
                    let btn = egui::Button::new(
                        egui::RichText::new(btn_text).color(egui::Color32::WHITE),
                    ).fill(btn_color);
                    if ui.add(btn).clicked() {
                        let new_state = !all_on;
                        self.room_states.insert(room_on_key.clone(), new_state);
                        // Also update individual light states
                        for (_, light_id, _, _) in &lights {
                            self.room_states.insert(format!("light_{light_id}_on"), new_state);
                        }
                        self.set_room_state(room_idx, new_state);
                    }
                });

                // Room scene buttons
                let room_scene_key = format!("room_{room_idx}_scene");
                let active_room_scene = self.light_scenes.get(&room_scene_key).copied().flatten();
                ui.horizontal_wrapped(|ui| {
                    for scene in Scene::all() {
                        let is_active = active_room_scene == Some(*scene);
                        let btn = if is_active {
                            egui::Button::new(
                                egui::RichText::new(scene.label()).color(egui::Color32::WHITE).strong(),
                            ).fill(egui::Color32::from_rgb(60, 120, 200))
                        } else {
                            egui::Button::new(scene.label())
                        };
                        if ui.add(btn).clicked() {
                            self.light_scenes.insert(room_scene_key.clone(), Some(*scene));
                            // Also update individual light scenes
                            for (_, light_id, _, _) in &lights {
                                self.light_scenes.insert(format!("light_{light_id}_scene"), Some(*scene));
                            }
                            self.set_room_scene(room_idx, *scene);
                        }
                    }
                });
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
        }

        for (light_idx, light_id, light_name, ip) in &lights {
            let room_idx = self.selected_room.unwrap();
            let on_key = format!("light_{light_id}_on");
            let is_on = self.room_states.get(&on_key).copied().unwrap_or(true);

            ui.group(|ui| {
                ui.horizontal(|ui| {
                    // On/Off button
                    let (btn_text, btn_color) = if is_on {
                        ("ON", egui::Color32::from_rgb(80, 180, 80))
                    } else {
                        ("OFF", egui::Color32::from_rgb(150, 150, 150))
                    };
                    let btn = egui::Button::new(
                        egui::RichText::new(btn_text).color(egui::Color32::WHITE),
                    ).fill(btn_color);
                    if ui.add(btn).clicked() {
                        let new_state = !is_on;
                        self.room_states.insert(on_key.clone(), new_state);
                        self.toggle_light(*ip, new_state);
                    }

                    // Light name
                    ui.strong(light_name);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Info button
                        if ui.small_button("ℹ").clicked() {
                            self.show_device_info = Some((room_idx, *light_idx));
                        }

                        // Rename button
                        if ui.small_button("✏").clicked() {
                            self.editing_light = Some((room_idx, *light_idx));
                            self.light_edit_buffer = light_name.clone();
                        }
                    });
                });

                // Brightness slider
                let key = format!("light_{light_id}_brightness");
                let mut b = self.light_brightness.get(&key).copied().unwrap_or(50) as f32;
                if ui
                    .add(egui::Slider::new(&mut b, 1.0..=100.0).text("Brightness %"))
                    .changed()
                {
                    let new_b = b as u8;
                    self.light_brightness.insert(key, new_b);
                    self.set_light_brightness(*ip, new_b);
                }

                // Mode tabs
                let tab_key = format!("light_{light_id}_tab");
                let current_tab = self.light_tabs.get(&tab_key).copied().unwrap_or(0);

                ui.horizontal(|ui| {
                    for (i, label) in ["White", "Color", "Scene"].iter().enumerate() {
                        if ui.selectable_label(current_tab == i, *label).clicked() {
                            self.light_tabs.insert(tab_key.clone(), i);
                        }
                    }
                });

                match current_tab {
                    0 => {
                        // White — color temperature slider
                        let temp_key = format!("light_{light_id}_temp");
                        let mut temp =
                            self.light_temps.get(&temp_key).copied().unwrap_or(4000) as f32;
                        if ui
                            .add(
                                egui::Slider::new(&mut temp, 2200.0..=6500.0)
                                    .text("K")
                                    .integer(),
                            )
                            .changed()
                        {
                            let new_temp = temp as u16;
                            self.light_temps.insert(temp_key, new_temp);
                            self.light_scenes.insert(format!("light_{light_id}_scene"), None);
                            self.set_light_color_temp(*ip, new_temp);
                        }
                    }
                    1 => {
                        // Color — RGB picker
                        let color_key = format!("light_{light_id}_color");
                        let mut color = self
                            .light_colors
                            .get(&color_key)
                            .copied()
                            .unwrap_or([1.0, 1.0, 1.0]);
                        if ui.color_edit_button_rgb(&mut color).changed() {
                            self.light_colors.insert(color_key, color);
                            self.light_scenes.insert(format!("light_{light_id}_scene"), None);
                            let r = (color[0] * 255.0) as u8;
                            let g = (color[1] * 255.0) as u8;
                            let b = (color[2] * 255.0) as u8;
                            self.set_light_color(*ip, r, g, b);
                        }
                    }
                    2 => {
                        // Scene buttons
                        let scene_key = format!("light_{light_id}_scene");
                        let active_scene = self.light_scenes.get(&scene_key).copied().flatten();
                        ui.horizontal_wrapped(|ui| {
                            for scene in Scene::all() {
                                let is_active = active_scene == Some(*scene);
                                let btn = if is_active {
                                    egui::Button::new(
                                        egui::RichText::new(scene.label()).color(egui::Color32::WHITE).strong(),
                                    ).fill(egui::Color32::from_rgb(60, 120, 200))
                                } else {
                                    egui::Button::new(scene.label())
                                };
                                if ui.add(btn).clicked() {
                                    self.light_scenes.insert(scene_key.clone(), Some(*scene));
                                    self.set_light_scene(*ip, *scene);
                                }
                            }
                        });
                    }
                    _ => {}
                }
            });

            ui.add_space(4.0);
        }

        // Rename light modal
        if let Some((r_idx, l_idx)) = self.editing_light {
            egui::Window::new("Rename Light")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.text_edit_singleline(&mut self.light_edit_buffer);
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            if !self.light_edit_buffer.trim().is_empty() {
                                let mut store = self.store.lock().unwrap();
                                store.rename_light(
                                    r_idx,
                                    l_idx,
                                    self.light_edit_buffer.trim().to_string(),
                                );
                            }
                            self.editing_light = None;
                            self.light_edit_buffer.clear();
                        }
                        if ui.button("Cancel").clicked() {
                            self.editing_light = None;
                            self.light_edit_buffer.clear();
                        }
                    });
                });
        }
    }

    fn render_unassigned(&mut self, ui: &mut egui::Ui) {
        ui.heading("Unassigned Lights");
        ui.separator();

        let store = self.store.lock().unwrap();
        let unassigned: Vec<_> = store
            .unassigned
            .iter()
            .enumerate()
            .map(|(i, l)| (i, l.name.clone(), l.device.ip, l.device.mac.clone()))
            .collect();
        let room_names: Vec<_> = store.rooms.iter().map(|r| r.name.clone()).collect();
        drop(store);

        if unassigned.is_empty() {
            ui.label("No unassigned lights.");
            return;
        }

        for (idx, name, ip, mac) in &unassigned {
            ui.group(|ui| {
                ui.label(format!("{name}  |  {ip}  |  {mac}"));
                ui.horizontal(|ui| {
                    ui.label("Assign to:");
                    for (room_idx, room_name) in room_names.iter().enumerate() {
                        if ui.button(room_name).clicked() {
                            let mut store = self.store.lock().unwrap();
                            store.assign_unassigned_to_room(*idx, room_idx);
                        }
                    }
                });
            });
        }
    }

    // --- Command dispatchers ---

    fn toggle_light(&self, ip: IpAddr, on: bool) {
        let rt = self.runtime.clone();
        rt.spawn(async move {
            if let Err(e) = crate::network::commander::set_state(ip, on).await {
                eprintln!("Failed to toggle {ip}: {e}");
            }
        });
    }

    fn set_light_brightness(&self, ip: IpAddr, brightness: u8) {
        let rt = self.runtime.clone();
        rt.spawn(async move {
            if let Err(e) = crate::network::commander::set_brightness(ip, brightness).await {
                eprintln!("Failed to set brightness on {ip}: {e}");
            }
        });
    }

    fn set_light_color_temp(&self, ip: IpAddr, temp: u16) {
        let rt = self.runtime.clone();
        rt.spawn(async move {
            if let Err(e) = crate::network::commander::set_color_temp(ip, temp).await {
                eprintln!("Failed to set color temp on {ip}: {e}");
            }
        });
    }

    fn set_light_color(&self, ip: IpAddr, r: u8, g: u8, b: u8) {
        let rt = self.runtime.clone();
        rt.spawn(async move {
            if let Err(e) = crate::network::commander::set_color(ip, r, g, b).await {
                eprintln!("Failed to set color on {ip}: {e}");
            }
        });
    }

    fn set_light_scene(&self, ip: IpAddr, scene: Scene) {
        let rt = self.runtime.clone();
        rt.spawn(async move {
            if let Err(e) = crate::network::commander::set_scene(ip, scene).await {
                eprintln!("Failed to set scene on {ip}: {e}");
            }
        });
    }
}
