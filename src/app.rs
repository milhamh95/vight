use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;

use eframe::egui;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

use crate::config::persistence;
use crate::protocol::scenes::Scene;
use crate::state::store::SharedStore;

/// Shared flag set by the tray icon event handler when clicked.
pub static TRAY_CLICKED: AtomicBool = AtomicBool::new(false);
/// X position of the tray icon click (to position popup on the correct monitor).
pub static TRAY_CLICK_X: AtomicI32 = AtomicI32::new(0);
/// Y position of the tray icon click.
pub static TRAY_CLICK_Y: AtomicI32 = AtomicI32::new(0);

pub struct VightApp {
    pub runtime: Arc<Runtime>,
    pub store: SharedStore,

    // UI state
    pub font_size: f32,
    pub show_full_window: bool,
    pub selected_room: Option<usize>,
    pub show_unassigned: bool,

    // Room panel state
    pub adding_room: bool,
    pub editing_room: Option<usize>,
    pub pending_delete_room: Option<usize>,
    pub edit_buffer: String,

    // Popup quick-control state
    pub room_states: HashMap<String, bool>,
    pub room_brightness: HashMap<String, u8>,

    // Light control state
    pub light_brightness: HashMap<String, u8>,
    pub light_tabs: HashMap<String, usize>,
    pub light_temps: HashMap<String, u16>,
    pub light_colors: HashMap<String, [f32; 3]>,
    pub light_scenes: HashMap<String, Option<crate::protocol::scenes::Scene>>,

    // Add light modal
    pub show_add_light: bool,
    pub add_light_ip: String,
    pub add_light_name: String,
    pub add_light_room_idx: usize,
    pub add_light_status: Option<String>,

    // Device info modal
    pub show_device_info: Option<(usize, usize)>,

    // Rename light modal: (room_idx, light_idx)
    pub editing_light: Option<(usize, usize)>,
    pub light_edit_buffer: String,

    // Channels for async feedback
    pub status_tx: mpsc::UnboundedSender<String>,
    pub status_rx: mpsc::UnboundedReceiver<String>,

    // Menu bar popup
    pub show_popup: bool,

    // Window visibility (for background mode)
    pub window_visible: bool,

    // Tray icon (must stay alive for the icon to remain visible)
    pub _tray_icon: Option<tray_icon::TrayIcon>,

    // Persistence
    save_timer: std::time::Instant,
}

impl VightApp {
    pub fn new(runtime: Arc<Runtime>, store: SharedStore, first_launch: bool) -> Self {
        let (status_tx, status_rx) = mpsc::unbounded_channel();

        Self {
            runtime,
            store,
            font_size: 16.0,
            show_full_window: first_launch,
            selected_room: None,
            show_unassigned: false,
            adding_room: false,
            editing_room: None,
            pending_delete_room: None,
            edit_buffer: String::new(),
            room_states: HashMap::new(),
            room_brightness: HashMap::new(),
            light_brightness: HashMap::new(),
            light_tabs: HashMap::new(),
            light_temps: HashMap::new(),
            light_colors: HashMap::new(),
            light_scenes: HashMap::new(),
            show_add_light: false,
            add_light_ip: String::new(),
            add_light_name: String::new(),
            add_light_room_idx: 0,
            add_light_status: None,
            show_device_info: None,
            editing_light: None,
            light_edit_buffer: String::new(),
            status_tx,
            status_rx,
            show_popup: false,
            window_visible: false,
            _tray_icon: None,
            save_timer: std::time::Instant::now(),
        }
    }

    /// Run discovery in the background.
    pub fn run_discovery(&self) {
        let store = self.store.clone();
        self.runtime.spawn(async move {
            match crate::network::discovery::discover_lights().await {
                Ok(lights) => {
                    let mut s = store.lock().unwrap();
                    for light in lights {
                        let mac = light.mac.unwrap_or_default();
                        let home_id = light.home_id.unwrap_or(0);
                        if !mac.is_empty() {
                            s.merge_discovered(light.ip, &mac, home_id);
                        }
                    }
                    eprintln!("Discovery complete.");
                }
                Err(e) => {
                    eprintln!("Discovery failed: {e}");
                }
            }
        });
    }

    /// Fetch current state from all known lights and populate UI state.
    pub fn poll_light_states(&self) {
        let store = self.store.lock().unwrap();
        let mut lights_to_poll: Vec<(String, std::net::IpAddr)> = Vec::new();

        for room in &store.rooms {
            for light in &room.lights {
                lights_to_poll.push((light.id.to_string(), light.device.ip));
            }
        }
        for light in &store.unassigned {
            lights_to_poll.push((light.id.to_string(), light.device.ip));
        }
        drop(store);

        let tx = self.status_tx.clone();

        self.runtime.spawn(async move {
            for (light_id, ip) in lights_to_poll {
                match crate::network::commander::send_command(ip, "getPilot", None).await {
                    Ok(resp) if resp.is_success() => {
                        if let Some(result) = &resp.result {
                            let dimming = result.get("dimming").and_then(|v| v.as_u64()).unwrap_or(100) as u8;
                            let brightness = crate::protocol::scenes::dimming_to_brightness(dimming);
                            let is_on = result.get("state").and_then(|v| v.as_bool()).unwrap_or(true);
                            let scene_id = result.get("sceneId").and_then(|v| v.as_u64()).map(|v| v as u8);
                            let _scene = scene_id.and_then(crate::protocol::scenes::Scene::from_scene_id);

                            let scene_str = scene_id.map(|s| s.to_string()).unwrap_or_default();
                            let _ = tx.send(format!("state:{}:{}:{}:{}", light_id, brightness, is_on, scene_str));
                        }
                    }
                    _ => {}
                }
            }
        });
    }

    // --- Room-level command dispatchers ---

    pub fn all_off(&self) {
        let store = self.store.lock().unwrap();
        let all_ips: Vec<IpAddr> = store
            .rooms
            .iter()
            .flat_map(|r| r.light_ips())
            .collect();
        drop(store);

        let rt = self.runtime.clone();
        rt.spawn(async move {
            crate::network::commander::broadcast_command(
                &all_ips,
                "setPilot",
                Some(serde_json::json!({"state": false})),
            )
            .await;
        });
    }

    pub fn set_room_state(&self, room_idx: usize, on: bool) {
        let store = self.store.lock().unwrap();
        let ips = store
            .rooms
            .get(room_idx)
            .map(|r| r.light_ips())
            .unwrap_or_default();
        drop(store);

        let rt = self.runtime.clone();
        rt.spawn(async move {
            crate::network::commander::broadcast_command(
                &ips,
                "setPilot",
                Some(serde_json::json!({"state": on})),
            )
            .await;
        });
    }

    pub fn set_room_brightness(&self, room_idx: usize, brightness: u8) {
        let store = self.store.lock().unwrap();
        let ips = store
            .rooms
            .get(room_idx)
            .map(|r| r.light_ips())
            .unwrap_or_default();
        drop(store);

        let dimming = crate::protocol::scenes::brightness_to_dimming(brightness);
        let rt = self.runtime.clone();
        rt.spawn(async move {
            crate::network::commander::broadcast_command(
                &ips,
                "setPilot",
                Some(serde_json::json!({"state": true, "dimming": dimming})),
            )
            .await;
        });
    }

    pub fn set_room_scene(&self, room_idx: usize, scene: Scene) {
        let store = self.store.lock().unwrap();
        let ips = store
            .rooms
            .get(room_idx)
            .map(|r| r.light_ips())
            .unwrap_or_default();
        drop(store);

        let rt = self.runtime.clone();
        rt.spawn(async move {
            crate::network::commander::broadcast_command(
                &ips,
                "setPilot",
                Some(serde_json::json!({"state": true, "sceneId": scene.scene_id()})),
            )
            .await;
        });
    }

    /// Periodically save dirty state to disk.
    fn maybe_save(&mut self) {
        if self.save_timer.elapsed() >= std::time::Duration::from_secs(1) {
            self.save_timer = std::time::Instant::now();
            let store = self.store.lock().unwrap();
            if store.dirty {
                let snapshot_rooms = store.rooms.clone();
                let snapshot_unassigned = store.unassigned.clone();
                drop(store);

                let save_store = crate::state::store::AppStore {
                    rooms: snapshot_rooms,
                    unassigned: snapshot_unassigned,
                    dirty: false,
                };

                if let Err(e) = persistence::save(&save_store) {
                    eprintln!("Failed to save config: {e}");
                } else {
                    let mut store = self.store.lock().unwrap();
                    store.dirty = false;
                }
            }
        }
    }

    /// Poll async status messages.
    fn poll_status(&mut self) {
        while let Ok(msg) = self.status_rx.try_recv() {
            if let Some(rest) = msg.strip_prefix("state:") {
                let parts: Vec<&str> = rest.splitn(4, ':').collect();
                if parts.len() >= 3 {
                    let light_id = parts[0];
                    if let Ok(brightness) = parts[1].parse::<u8>() {
                        self.light_brightness.insert(format!("light_{light_id}_brightness"), brightness);
                    }
                    if let Ok(on) = parts[2].parse::<bool>() {
                        self.room_states.insert(format!("light_{light_id}_on"), on);
                    }
                    if parts.len() == 4 && !parts[3].is_empty() {
                        if let Ok(scene_id) = parts[3].parse::<u8>() {
                            let scene = crate::protocol::scenes::Scene::from_scene_id(scene_id);
                            self.light_scenes.insert(format!("light_{light_id}_scene"), scene);
                        }
                    }
                }
            } else {
                self.add_light_status = Some(msg);
            }
        }
    }

    /// Show the full main window with dock icon.
    pub fn show_window(&mut self, ctx: &egui::Context) {
        self.window_visible = true;
        self.show_popup = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(800.0, 600.0)));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        set_dock_visible(true);
    }

    /// Show the popup-sized window (no dock icon), positioned near the tray icon click.
    fn show_popup_window(&self, ctx: &egui::Context) {
        // Tray click position is in physical pixels; convert to logical points
        let scale = ctx.pixels_per_point();
        let click_x = TRAY_CLICK_X.load(Ordering::Relaxed) as f32 / scale;
        let click_y = TRAY_CLICK_Y.load(Ordering::Relaxed) as f32 / scale;

        let popup_width = 350.0;
        let x = (click_x - popup_width / 2.0).max(0.0);
        let y = click_y + 5.0;

        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(popup_width, 450.0)));
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x, y)));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    /// Go to background: tiny window, no dock, no decorations.
    fn go_background(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1.0, 1.0)));
        set_dock_visible(false);
    }
}

impl eframe::App for VightApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // On first frame, set up tray handler and go to background
        static FIRST_FRAME: AtomicBool = AtomicBool::new(true);
        if FIRST_FRAME.swap(false, Ordering::Relaxed) {
            let ctx_clone = ctx.clone();
            tray_icon::TrayIconEvent::set_event_handler(Some(move |event| {
                if let tray_icon::TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up,
                    position,
                    ..
                } = event
                {
                    TRAY_CLICK_X.store(position.x as i32, Ordering::Relaxed);
                    TRAY_CLICK_Y.store(position.y as i32, Ordering::Relaxed);
                    TRAY_CLICKED.store(true, Ordering::Relaxed);
                    ctx_clone.request_repaint();
                }
            }));

            // Start in background: tiny undecorated window, no dock
            self.go_background(ctx);
        }

        // Check if tray icon was clicked
        if TRAY_CLICKED.swap(false, Ordering::Relaxed) {
            if self.show_popup {
                // Popup is open — close it and go to background
                self.show_popup = false;
                self.window_visible = false;
                self.go_background(ctx);
            } else {
                // Show popup mode (force window_visible false even if close_requested was missed)
                self.window_visible = false;
                self.show_popup = true;
                self.show_popup_window(ctx);
            }
        }

        // Intercept window close: go to background instead of quitting
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.show_popup = false;
            self.window_visible = false;
            self.go_background(ctx);
        }

        self.poll_status();
        self.maybe_save();

        // Apply font size
        let mut style = (*ctx.style()).clone();
        style.text_styles.iter_mut().for_each(|(_, font_id)| {
            font_id.size = self.font_size;
        });
        ctx.set_style(style);

        if self.window_visible {
            // Full app mode: sidebar + central panel
            egui::SidePanel::left("rooms_panel")
                .default_width(180.0)
                .show(ctx, |ui| {
                    self.render_room_panel(ui);
                });

            egui::CentralPanel::default().show(ctx, |ui| {
                self.render_light_controls(ui);
            });

            self.render_add_light_modal(ctx);
            self.render_device_info_modal(ctx);
        } else if self.show_popup {
            // Popup mode: render quick controls directly in the window
            egui::CentralPanel::default().show(ctx, |ui| {
                self.render_popup_content(ui, ctx);
            });
        } else {
            // Background mode: empty
            egui::CentralPanel::default().show(ctx, |_ui| {});
        }

        // Keep event loop alive
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }
}

/// Show or hide the dock icon by changing the activation policy.
#[cfg(target_os = "macos")]
pub fn set_dock_visible(visible: bool) {
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    use objc2_foundation::MainThreadMarker;

    if let Some(mtm) = MainThreadMarker::new() {
        let app = NSApplication::sharedApplication(mtm);
        let policy = if visible {
            NSApplicationActivationPolicy::Regular
        } else {
            NSApplicationActivationPolicy::Accessory
        };
        app.setActivationPolicy(policy);
    }
}

#[cfg(not(target_os = "macos"))]
pub fn set_dock_visible(_visible: bool) {}
