use eframe::egui;

use crate::app::VightApp;
use crate::protocol::scenes::Scene;

impl VightApp {
    /// Render quick controls directly in the window (popup mode).
    pub fn render_popup_content(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.add_space(8.0);

        // Header
        ui.horizontal(|ui| {
            ui.heading("Vight");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn = egui::Button::new(
                    egui::RichText::new("All Off").color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(180, 60, 60));
                if ui.add(btn).clicked() {
                    self.all_off();
                    let store = self.store.lock().unwrap();
                    for (i, room) in store.rooms.iter().enumerate() {
                        for light in &room.lights {
                            self.room_states
                                .insert(format!("light_{}_on", light.id), false);
                        }
                        self.room_states
                            .insert(format!("room_{i}_all_on"), false);
                    }
                }
            });
        });

        ui.separator();

        // Per-room quick controls
        let store = self.store.lock().unwrap();
        let rooms: Vec<_> = store
            .rooms
            .iter()
            .enumerate()
            .map(|(i, r)| (i, r.name.clone(), r.lights.len()))
            .collect();
        drop(store);

        if rooms.is_empty() {
            ui.label("No rooms yet. Open Vight to set up.");
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for (room_idx, room_name, light_count) in &rooms {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong(format!("{room_name} ({light_count})"));
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                let key = format!("room_{room_idx}_all_on");
                                let on =
                                    self.room_states.get(&key).copied().unwrap_or(true);

                                let (btn_text, btn_color) = if on {
                                    ("ON", egui::Color32::from_rgb(80, 180, 80))
                                } else {
                                    ("OFF", egui::Color32::from_rgb(150, 150, 150))
                                };
                                let btn = egui::Button::new(
                                    egui::RichText::new(btn_text)
                                        .color(egui::Color32::WHITE),
                                )
                                .fill(btn_color);
                                if ui.add(btn).clicked() {
                                    let new_state = !on;
                                    self.room_states.insert(key, new_state);
                                    let store = self.store.lock().unwrap();
                                    if let Some(room) = store.rooms.get(*room_idx) {
                                        for light in &room.lights {
                                            self.room_states.insert(
                                                format!("light_{}_on", light.id),
                                                new_state,
                                            );
                                        }
                                    }
                                    drop(store);
                                    self.set_room_state(*room_idx, new_state);
                                }
                            },
                        );
                    });

                    // Brightness slider
                    let brightness_key = format!("room_{room_idx}_brightness");
                    let brightness = self
                        .room_brightness
                        .get(&brightness_key)
                        .copied()
                        .unwrap_or(50);
                    let mut b = brightness as f32;
                    if ui
                        .add(
                            egui::Slider::new(&mut b, 1.0..=100.0).text("Brightness %"),
                        )
                        .changed()
                    {
                        let new_b = b as u8;
                        self.room_brightness.insert(brightness_key, new_b);
                        self.set_room_brightness(*room_idx, new_b);
                    }

                    // Scene buttons
                    let scene_key = format!("room_{room_idx}_scene");
                    let active_scene =
                        self.light_scenes.get(&scene_key).copied().flatten();
                    ui.horizontal_wrapped(|ui| {
                        for scene in Scene::all() {
                            let is_active = active_scene == Some(*scene);
                            let btn = if is_active {
                                egui::Button::new(
                                    egui::RichText::new(scene.label())
                                        .color(egui::Color32::WHITE)
                                        .strong(),
                                )
                                .fill(egui::Color32::from_rgb(60, 120, 200))
                            } else {
                                egui::Button::new(scene.label())
                            };
                            if ui.add(btn).clicked() {
                                self.light_scenes
                                    .insert(scene_key.clone(), Some(*scene));
                                let store = self.store.lock().unwrap();
                                if let Some(room) = store.rooms.get(*room_idx) {
                                    for light in &room.lights {
                                        self.light_scenes.insert(
                                            format!("light_{}_scene", light.id),
                                            Some(*scene),
                                        );
                                    }
                                }
                                drop(store);
                                self.set_room_scene(*room_idx, *scene);
                            }
                        }
                    });
                });

                ui.add_space(2.0);
            }
        });

        ui.separator();

        // Bottom buttons
        ui.horizontal(|ui| {
            if ui.button("Open Vight").clicked() {
                self.show_window(ctx);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Quit").clicked() {
                    std::process::exit(0);
                }
            });
        });

        ui.add_space(4.0);
    }

    /// Legacy render_popup (kept for compatibility but no longer used as floating window).
    pub fn render_popup(&mut self, _ctx: &egui::Context) {
        // Popup content is now rendered directly via render_popup_content
    }
}
