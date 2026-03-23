use eframe::egui;

use crate::app::VightApp;

impl VightApp {
    /// Render the left sidebar room list in the full window.
    pub fn render_room_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Rooms");
        ui.separator();

        let store = self.store.lock().unwrap();
        let rooms: Vec<_> = store
            .rooms
            .iter()
            .enumerate()
            .map(|(i, r)| (i, r.name.clone(), r.lights.len()))
            .collect();
        let unassigned_count = store.unassigned.len();
        drop(store);

        for (idx, name, light_count) in &rooms {
            let selected = self.selected_room == Some(*idx);
            let text = format!("{name} ({light_count})");
            let response = ui.selectable_label(selected, &text);
            if response.clicked() {
                self.selected_room = Some(*idx);
                self.show_unassigned = false;
            }

            // Right-click context menu
            response.context_menu(|ui| {
                if ui.button("Rename").clicked() {
                    self.editing_room = Some(*idx);
                    self.edit_buffer = name.clone();
                    ui.close_menu();
                }
                if ui.button("Delete").clicked() {
                    self.pending_delete_room = Some(*idx);
                    ui.close_menu();
                }
            });
        }

        // Unassigned section
        if unassigned_count > 0 {
            ui.separator();
            let text = format!("Unassigned ({unassigned_count})");
            if ui.selectable_label(self.show_unassigned, &text).clicked() {
                self.show_unassigned = !self.show_unassigned;
                self.selected_room = None;
            }
        }

        ui.separator();

        // Add room
        if self.adding_room {
            ui.horizontal(|ui| {
                let resp = ui.text_edit_singleline(&mut self.edit_buffer);
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if !self.edit_buffer.trim().is_empty() {
                        let mut store = self.store.lock().unwrap();
                        store.add_room(self.edit_buffer.trim().to_string());
                    }
                    self.adding_room = false;
                    self.edit_buffer.clear();
                }
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.adding_room = false;
                    self.edit_buffer.clear();
                }
                resp.request_focus();
            });
        } else if ui.button("+ Add Room").clicked() {
            self.adding_room = true;
            self.edit_buffer.clear();
        }

        // Scan and add buttons
        ui.separator();
        if ui.button("Scan for Lights").clicked() {
            self.run_discovery();
        }
        if ui.button("+ Add Light Manually").clicked() {
            self.show_add_light = true;
        }

        // Font size
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Font:");
            if ui.small_button("-").clicked() {
                self.font_size = (self.font_size - 1.0).max(10.0);
            }
            ui.label(format!("{:.0}", self.font_size));
            if ui.small_button("+").clicked() {
                self.font_size = (self.font_size + 1.0).min(28.0);
            }
        });

        // Handle pending room rename
        if let Some(idx) = self.editing_room {
            egui::Window::new("Rename Room")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.text_edit_singleline(&mut self.edit_buffer);
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            if !self.edit_buffer.trim().is_empty() {
                                let mut store = self.store.lock().unwrap();
                                store.rename_room(idx, self.edit_buffer.trim().to_string());
                            }
                            self.editing_room = None;
                            self.edit_buffer.clear();
                        }
                        if ui.button("Cancel").clicked() {
                            self.editing_room = None;
                            self.edit_buffer.clear();
                        }
                    });
                });
        }

        // Handle pending room deletion
        if let Some(idx) = self.pending_delete_room {
            egui::Window::new("Delete Room?")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.label("Lights will be moved to Unassigned.");
                    ui.horizontal(|ui| {
                        if ui.button("Delete").clicked() {
                            let mut store = self.store.lock().unwrap();
                            store.remove_room(idx);
                            if self.selected_room == Some(idx) {
                                self.selected_room = None;
                            }
                            self.pending_delete_room = None;
                        }
                        if ui.button("Cancel").clicked() {
                            self.pending_delete_room = None;
                        }
                    });
                });
        }
    }
}
