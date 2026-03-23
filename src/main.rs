mod app;
mod config;
mod network;
mod protocol;
mod state;
mod ui;

use std::sync::Arc;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // Create tokio runtime
    let runtime = Arc::new(
        tokio::runtime::Runtime::new().expect("Failed to create tokio runtime"),
    );

    // Load persisted state
    let saved = config::persistence::load();
    let first_launch = saved.rooms.is_empty() && saved.unassigned.is_empty();

    let store = Arc::new(std::sync::Mutex::new(saved));

    // Run initial discovery
    {
        let store_clone = store.clone();
        runtime.spawn(async move {
            match network::discovery::discover_lights().await {
                Ok(lights) => {
                    let mut s = store_clone.lock().unwrap();
                    let count = lights.len();
                    for light in lights {
                        let mac = light.mac.unwrap_or_default();
                        let home_id = light.home_id.unwrap_or(0);
                        if !mac.is_empty() {
                            s.merge_discovered(light.ip, &mac, home_id);
                        }
                    }
                    eprintln!("Initial discovery: found {count} lights");
                }
                Err(e) => {
                    eprintln!("Initial discovery failed: {e}");
                }
            }
        });
    }

    let mut app = app::VightApp::new(runtime, store, first_launch);

    // Fetch current state from all known lights
    app.poll_light_states();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_decorations(true)
            .with_title("Vight")
            .with_icon(create_app_icon()),
        ..Default::default()
    };

    eframe::run_native("Vight", options, Box::new(move |_cc| {
        // Create tray icon on the main thread (macOS requirement)
        let tray_icon = create_tray_icon();
        app._tray_icon = Some(tray_icon);

        Ok(Box::new(app))
    }))
}

fn create_tray_icon() -> tray_icon::TrayIcon {
    // Load the menu bar icon PNG from the assets directory
    let icon_bytes = include_bytes!("../assets/icon_menubar.png");
    let img = image::load_from_memory(icon_bytes)
        .expect("Failed to load menu bar icon")
        .into_rgba8();
    let (width, height) = img.dimensions();
    let rgba = img.into_raw();
    let icon = tray_icon::Icon::from_rgba(rgba, width, height)
        .expect("Failed to create tray icon from PNG");

    match tray_icon::TrayIconBuilder::new()
        .with_icon(icon)
        .with_tooltip("Vight - WiZ Light Controller")
        .with_menu_on_left_click(false)
        .build()
    {
        Ok(tray) => {
            // Template mode: macOS adapts icon color for light/dark menu bar
            tray.set_icon_as_template(true);
            tray
        }
        Err(e) => {
            panic!("Failed to build tray icon: {e}");
        }
    }
}

fn create_app_icon() -> egui::IconData {
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let idx = ((y * size + x) * 4) as usize;

            // Circle background
            let cx = size as f32 / 2.0;
            let cy = size as f32 / 2.0;
            let radius = size as f32 / 2.0 - 2.0;
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist <= radius {
                // Purple background
                rgba[idx] = 100;
                rgba[idx + 1] = 60;
                rgba[idx + 2] = 180;
                rgba[idx + 3] = 255;

                // Draw "V" letter
                let nx = x as f32 / size as f32;
                let ny = y as f32 / size as f32;

                // V shape: two diagonal lines from top-left/right meeting at bottom-center
                let in_v = if ny >= 0.2 && ny <= 0.82 {
                    let progress = (ny - 0.2) / 0.62;
                    let left_x = 0.22 + progress * 0.28;
                    let right_x = 0.78 - progress * 0.28;
                    let thickness = 0.07;
                    (nx - left_x).abs() < thickness || (nx - right_x).abs() < thickness
                } else {
                    false
                };

                if in_v {
                    rgba[idx] = 255;
                    rgba[idx + 1] = 255;
                    rgba[idx + 2] = 255;
                    rgba[idx + 3] = 255;
                }
            }
        }
    }

    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}
