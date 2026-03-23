use eframe::egui;

use crate::app::VightApp;

impl VightApp {
    /// Render the device info modal for a specific light.
    pub fn render_device_info_modal(&mut self, ctx: &egui::Context) {
        let Some((room_idx, light_idx)) = self.show_device_info else {
            return;
        };

        let store = self.store.lock().unwrap();
        let light_info = store
            .rooms
            .get(room_idx)
            .and_then(|r| r.lights.get(light_idx))
            .map(|l| {
                (
                    l.name.clone(),
                    l.device.ip.to_string(),
                    l.device.mac.clone(),
                    l.device.home_id,
                    l.device.firmware.clone().unwrap_or_default(),
                )
            });
        drop(store);

        let Some((name, ip, mac, home_id, firmware)) = light_info else {
            self.show_device_info = None;
            return;
        };

        egui::Window::new("Device Info")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("device_info_grid")
                    .num_columns(2)
                    .spacing([20.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Name:");
                        ui.label(&name);
                        ui.end_row();

                        ui.label("IP:");
                        ui.label(&ip);
                        ui.end_row();

                        ui.label("MAC:");
                        ui.label(if mac.is_empty() { "Unknown" } else { &mac });
                        ui.end_row();

                        ui.label("Home ID:");
                        ui.label(home_id.to_string());
                        ui.end_row();

                        ui.label("Firmware:");
                        ui.label(if firmware.is_empty() {
                            "Unknown"
                        } else {
                            &firmware
                        });
                        ui.end_row();
                    });

                ui.separator();

                if ui.button("Close").clicked() {
                    self.show_device_info = None;
                }
            });
    }
}
