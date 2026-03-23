# Vight — Implementation Plan

## Overview

Vight is a macOS menu bar app written in Rust that controls WiZ smart lights over a local network. It replicates the core features of the WiZ mobile app without requiring any cloud connectivity. WiZ bulbs communicate via a simple UDP JSON protocol on port 38899 with no authentication, making full local control feasible.

---

## Feasibility

| Feature | Feasible? | Notes |
|---|---|---|
| On/Off toggle | Yes | `setPilot` with `state: bool` |
| Brightness | Yes | `setPilot` with `dimming: 10–255` |
| Color (RGB) | Yes | `setPilot` with `r`, `g`, `b` |
| Color temperature | Yes | `setPilot` with `temp` in Kelvin |
| Scenes (Cozy, Relax, etc.) | Yes | `setPilot` with predefined `sceneId` |
| Auto-discovery | Yes | UDP broadcast `registration` method |
| Manual add by IP | Yes | `getPilot` to verify + fetch device info |
| Room grouping | Yes | Stored locally in JSON config |
| Rename lights/rooms | Yes | Stored locally |
| Device info (IP, MAC, home ID) | Yes | Returned by bulb in `getDevInfo` response |
| Room fan-out control | Yes | Concurrent UDP sends via tokio |
| Menu bar app (no Dock icon) | Yes | `tray-icon` crate + `LSUIElement=true` in plist |
| Cloud sync / schedules | No | Requires WiZ cloud API — out of scope |
| Push state updates | No | WiZ doesn't push; polling required if needed |
| Firmware updates | No | Proprietary |

**Distribution note:** macOS App Sandbox blocks raw UDP broadcast. Distribute as a direct `.app` outside the App Store (ad-hoc codesigned with `codesign --sign -`).

---

## Functional Requirements

### FR-1: Light Control
- **FR-1.1** Turn a single light on or off
- **FR-1.2** Set brightness of a single light (1–100%)
- **FR-1.3** Set color temperature of a single light (2200K–6500K)
- **FR-1.4** Set RGB color of a single light
- **FR-1.5** Apply a scene to a single light: Cozy, Relax, Night Light, Cool White, Warm White, Daylight

### FR-2: Room Control
- **FR-2.1** Turn all lights in a room on or off simultaneously (master toggle)
- **FR-2.2** Set brightness for all lights in a room
- **FR-2.3** Apply a scene to all lights in a room
- **FR-2.4** Turn off all lights across all rooms with one action ("All Off")

### FR-3: Room Management
- **FR-3.1** Create a new room with a custom name
- **FR-3.2** Rename an existing room
- **FR-3.3** Delete a room (lights become unassigned)
- **FR-3.4** View all lights in a room

### FR-4: Light Management
- **FR-4.1** Add a light via auto-discovery (UDP broadcast scan)
- **FR-4.2** Add a light manually by entering its IP address
- **FR-4.3** Assign an unassigned light to a room
- **FR-4.4** Rename a light
- **FR-4.5** Remove a light from the app
- **FR-4.6** View device info: IP address, MAC address, home ID, firmware version

### FR-5: Discovery
- **FR-5.1** Run auto-discovery on first launch
- **FR-5.2** Allow user to trigger a manual re-scan at any time
- **FR-5.3** If a light's IP changes (DHCP), update it automatically by matching on MAC address
- **FR-5.4** Lights found by discovery but not yet assigned appear in an "Unassigned" section

### FR-6: Persistence
- **FR-6.1** Room names, light names, and IP/MAC data persist across app restarts
- **FR-6.2** Config is saved to `~/.config/vight/config.json`
- **FR-6.3** Changes are saved automatically (no explicit "Save" button needed)

---

## Non-Functional Requirements

### NFR-1: Performance
- **NFR-1.1** Light control commands (on/off, scene, brightness) must reach the bulb within 300ms of user interaction
- **NFR-1.2** Room fan-out (all lights in a room) completes within 500ms regardless of room size
- **NFR-1.3** Auto-discovery completes within 5 seconds on a typical home LAN
- **NFR-1.4** The menu bar popup opens within 100ms of clicking the icon

### NFR-2: Reliability
- **NFR-2.1** A failed UDP command (timeout) must not crash the app; show an unobtrusive error indicator
- **NFR-2.2** The app must start cleanly even with no lights on the LAN (graceful empty state)
- **NFR-2.3** Config file corruption must not crash the app; fall back to empty state and log the error

### NFR-3: Platform
- **NFR-3.1** Target: macOS 13 (Ventura) or later, arm64 and x86_64
- **NFR-3.2** No Dock icon; app lives exclusively in the menu bar
- **NFR-3.3** Distributable as a self-contained `.app` bundle without App Store

### NFR-4: Network
- **NFR-4.1** All communication is local LAN only — no outbound internet connections
- **NFR-4.2** Mac and WiZ bulbs must be on the same network subnet for discovery to work
- **NFR-4.3** Manual IP entry works regardless of subnet (as long as the IP is reachable)

### NFR-5: UX
- **NFR-5.1** UI must never block or freeze during network operations (all I/O is async)
- **NFR-5.2** Optimistic updates: UI reflects the intended state immediately; reverts only on confirmed error
- **NFR-5.3** The app must be usable with zero configuration if lights are auto-discovered

---

## User Flows

### UF-1: First Launch

```
App starts
  │
  ├─ Load config.json
  │    ├─ File exists + has rooms/lights → Normal Launch (UF-2)
  │    └─ File missing or empty → First-time setup
  │
  └─ First-time setup:
       │
       ├─ Menu bar icon appears
       ├─ Full window opens automatically
       └─ "Discovering lights on your network..." spinner
            │
            ├─ Lights found → shown in "Unassigned Lights" section
            │    └─ User assigns each light to a room (see UF-4)
            │
            └─ No lights found:
                 "No lights found. Make sure your lights are on
                  the same WiFi network."
                 [Scan Again]  [Add Manually]
```

---

### UF-2: Normal Launch (Returning User)

```
App starts
  │
  ├─ Load config.json → rooms and lights restored
  ├─ Menu bar icon appears (no window opened)
  └─ Discovery runs silently in background
       ├─ Known light with changed IP (matched by MAC) → update silently
       └─ New unknown lights found → show badge/indicator on menu bar icon
```

---

### UF-3: Quick Control via Menu Bar Popup

```
User clicks menu bar icon 🔆
  │
  └─ Popup appears (top-right, anchored near menu bar)
       │
       ├─ [All Off] button
       │    └─ Click → turn off every light in all rooms
       │
       ├─ Per-room section (repeated for each room):
       │    ├─ Room name + master toggle (● ON / ○ OFF)
       │    │    └─ Toggle → turn all lights in room on or off simultaneously
       │    ├─ Brightness slider (0–100%)
       │    │    └─ Drag → set brightness for all lights in room
       │    └─ Scene buttons: [Cozy] [Relax] [Night] [Cool] [Warm]
       │         └─ Click → apply scene to all lights in room
       │
       ├─ [Open Vight...] → opens full management window
       └─ [Quit] → exits app

  User clicks outside popup → popup dismisses
```

---

### UF-4: Add a Light — Auto-Discovery (Full Window)

```
Full window open
  │
  ├─ Entry A: First launch → discovery already ran, results shown
  └─ Entry B: User clicks [Scan for Lights]
       │
       └─ "Scanning..." spinner (up to 5 seconds)
            │
            ├─ Lights found:
            │    └─ Each light shown as a card:
            │         💡 192.168.1.42  |  AA:BB:CC:DD:EE:FF
            │         Name: [Floor Lamp_______]
            │         Room: [Select room...  ▼]   [+ New Room]
            │         [Add to Vight]
            │              └─ Click → light saved, appears in selected room
            │
            └─ No new lights found:
                 "All lights on your network are already added."
                 [Add Manually by IP]
```

---

### UF-5: Add a Light — Manual Entry (Full Window)

```
Full window → [+ Add Light] → [Add Manually]
  │
  └─ Modal dialog:
       ┌────────────────────────────────┐
       │ Add Light Manually             │
       │                                │
       │ IP Address: [192.168.1.___]    │
       │ Name:       [My Light_______]  │
       │ Room:       [Living Room    ▼] │
       │                                │
       │ [Test Connection] [Add] [Cancel│
       └────────────────────────────────┘
       │
       ├─ [Test Connection] clicked:
       │    ├─ Success → "✓ WiZ light found (firmware 1.x.x)"
       │    └─ Failure → "✗ No response. Check IP and network."
       │
       └─ [Add] clicked:
            ├─ Validates IP format
            ├─ Sends getPilot to verify WiZ bulb
            ├─ Success → light added to selected room, modal closes
            └─ Failure → "Could not reach light. Try again."
```

---

### UF-6: Control a Light Individually (Full Window)

```
Full window → select room in sidebar → light cards shown
  │
  └─ Light card:
       ├─ Light name + [●/○] on/off toggle
       ├─ Brightness slider (0–100%)
       ├─ Mode tabs:
       │    ├─ [White] → color temperature slider (2200K ──●── 6500K)
       │    ├─ [Color] → RGB color picker
       │    └─ [Scene] → scene grid:
       │         [Cozy]       [Relax]    [Night Light]
       │         [Cool White] [Warm White] [Daylight]
       └─ [ⓘ] → device info modal:
            ┌──────────────────────────────┐
            │ Device Info                  │
            │ Name:     Floor Lamp         │
            │ IP:       192.168.1.42       │
            │ MAC:      AA:BB:CC:DD:EE:FF  │
            │ Home ID:  12345              │
            │ Firmware: 1.22.0             │
            └──────────────────────────────┘
```

---

### UF-7: Manage Rooms and Lights (Full Window)

```
Room management:
  ├─ [+ Add Room] → inline text field → type name → Enter to confirm
  ├─ Double-click room name → inline edit
  └─ Right-click room → [Rename] / [Delete]
       └─ Delete: "Lights will be moved to Unassigned. Continue? [Yes] [Cancel]"

Light management:
  ├─ Double-click light name → inline edit → Enter to save
  └─ Right-click light card → [Rename] / [Move to Room...] / [Remove]
       └─ Remove: removes from app only (does not affect physical bulb)
```

---

## UX Architecture

The app lives in the macOS menu bar — no Dock icon. Two surfaces:

```
Menu bar popup (quick access):          Full window (management):
┌──────────────────────────────┐        ┌────────────┬──────────────────────────┐
│ 🔆  [All Off]                │        │ Rooms      │ Living Room   [Scan ↺]  │
├──────────────────────────────┤        │────────────│                          │
│ Living Room      ● ON  [⊙]  │        │ Living   ▶ │  Floor Lamp   ● ──────── │
│  ████░░░░ 60%                │        │ Bedroom    │  ┌─White──Color──Scene──┐ │
│ [Cozy][Relax][Night][Cool]   │        │ Office     │  │ 2200K ───●─── 6500K  │ │
├──────────────────────────────┤        │            │  └──────────────────────┘ │
│ Bedroom          ○ OFF [⊙]  │        │ [+ Room]   │  [ⓘ Device Info]         │
├──────────────────────────────┤        └────────────┴──────────────────────────┘
│ Open Vight...                │
│ Quit                         │
└──────────────────────────────┘
```

---

## Icons

### Menu Bar (Tray) Icon

| Variant | Size | Format |
|---|---|---|
| Standard | 18×18 px | PNG template (monochrome) |
| Retina (@2x) | 36×36 px | PNG template (monochrome) |

Use a **template image** (monochrome black PNG) so macOS automatically tints it white in dark mode and black in light mode. Design a simple lightbulb or brightness symbol.

### App Icon (Window + Finder)

| Size | Usage |
|---|---|
| 16×16, 32×32 | Menu extras, small contexts |
| 64×64, 128×128 | Finder list/icon view |
| 256×256, 512×512 | Finder large icon view |
| 1024×1024 | App Store / high-DPI |

All sizes are packaged into a single **`.icns`** file using `iconutil` (built into macOS):

```bash
# Create iconset folder with all required sizes, then:
iconutil --convert icns Vight.iconset --output assets/icon.icns
```

Design at 1024×1024, export down to all required sizes.

---

## Tech Stack

| Concern | Choice | Reason |
|---|---|---|
| Menu bar icon | `tray-icon` | Rust crate for macOS `NSStatusItem`; click triggers custom action |
| GUI | `egui` + `eframe` | Pure Rust, Metal-backed on macOS; full control over popup and window layout |
| Async runtime | `tokio` (full) | Concurrent UDP fan-out, background discovery, non-blocking I/O |
| JSON serialization | `serde` + `serde_json` | WiZ protocol is JSON over UDP |
| Config persistence | `serde_json` → `~/.config/vight/config.json` | No database needed at this scale |
| Stable IDs | `uuid` v4 | Stable identifiers for rooms and lights across renames |

**Threading model:**
- `egui` render loop runs on the main thread (~60fps), reads `Arc<Mutex<AppStore>>`
- `tokio` thread pool handles all UDP I/O and discovery
- UI event handlers spawn tokio tasks — never block the render thread
- Optimistic UI: state flips immediately in UI, reverts only on confirmed UDP error
- Discovery results and command errors flow back via `tokio::sync::mpsc` channels

**No Dock icon:** `LSUIElement = true` in `Info.plist`.

---

## Project Structure

```
vight/
├── Cargo.toml
├── Info.plist                    # LSUIElement=true, app metadata
├── assets/
│   ├── icon.icns                 # App icon (all sizes)
│   ├── tray_icon.png             # 18×18 monochrome template
│   └── tray_icon@2x.png          # 36×36 monochrome template
└── src/
    ├── main.rs                   # Entry point: tokio runtime + tray-icon + eframe
    ├── app.rs                    # Shared AppState (Arc<Mutex<AppStore>> + tokio Handle)
    ├── protocol/
    │   ├── mod.rs
    │   ├── messages.rs           # WizRequest / WizResponse serde structs
    │   └── scenes.rs             # Scene enum → sceneId mapping
    ├── network/
    │   ├── mod.rs
    │   ├── discovery.rs          # UDP broadcast discovery
    │   └── commander.rs          # send_command / broadcast_command
    ├── state/
    │   ├── mod.rs
    │   ├── model.rs              # Light, Room, LightState, AppStore structs
    │   └── store.rs              # Dirty-flag + background persistence flush
    ├── config/
    │   └── persistence.rs        # load / save ~/.config/vight/config.json
    └── ui/
        ├── mod.rs
        ├── popup.rs              # Menu bar popup (quick controls)
        ├── room_panel.rs         # Full window: sidebar room list
        ├── light_control.rs      # Full window: per-light detail panel
        ├── add_light.rs          # Full window: add light modal (discovery + manual)
        └── device_info.rs        # Full window: device info modal
```

---

## Key Data Structures

```rust
// src/state/model.rs

pub struct DeviceInfo {
    pub ip: IpAddr,
    pub mac: String,
    pub home_id: u32,
    pub firmware: Option<String>,
}

pub struct Light {
    pub id: Uuid,
    pub name: String,
    pub device: DeviceInfo,
    #[serde(skip)]
    pub state: Option<LightState>,  // runtime only, not persisted
}

pub struct LightState {
    pub on: bool,
    pub brightness: u8,    // 0–100 (UI scale)
    pub mode: LightMode,
}

pub enum LightMode {
    White { temp_kelvin: u16 },
    Color { r: u8, g: u8, b: u8 },
    Scene(Scene),
}

pub struct Room {
    pub id: Uuid,
    pub name: String,
    pub lights: Vec<Light>,
}

pub struct AppStore {
    pub rooms: Vec<Room>,
    pub unassigned: Vec<Light>,  // discovered but not yet in any room
    pub dirty: bool,
}
```

---

## Protocol Reference

**Transport:** UDP, port `38899`
**Format:** UTF-8 JSON, no framing

**Key commands:**

| Method | Example params | Purpose |
|---|---|---|
| `registration` | `{"phoneIp":"192.168.1.10","register":true}` | Discovery broadcast |
| `setPilot` | `{"state":true,"dimming":200}` | Control light |
| `getPilot` | `{}` | Read current state |
| `getDevInfo` | `{}` | Read MAC, firmware, home ID |

**Scene IDs:**

| Scene | sceneId |
|---|---|
| Cozy | 6 |
| Daylight | 10 |
| Cool White | 11 |
| Warm White | 12 |
| Night Light | 14 |
| Relax | 16 |

**Dimming range:** WiZ uses `10–255` (not `0–255`). UI 1–100% maps linearly to `10–255`. Turning off uses `state: false`, never `dimming: 0`.

**Color vs temperature:** Never send both `temp` and `r/g/b` in the same `setPilot` call — send only one mode at a time.

---

## Implementation Phases

### Phase 1 — Protocol + Commander
- `Cargo.toml` with all dependencies
- `src/protocol/messages.rs` and `src/protocol/scenes.rs`
- `src/network/commander.rs`: `send_command(ip, method, params) -> Result<WizResponse>`
- Test binary `src/bin/test_toggle.rs`: hard-coded IP, toggles light on then off
- **Gate:** physically toggles a real WiZ bulb

### Phase 2 — Discovery
- `src/network/discovery.rs`: broadcast `registration`, collect responses for 2s
- Test binary `src/bin/test_discovery.rs`: prints all found lights
- **Gate:** lists all WiZ lights on LAN within 5 seconds

### Phase 3 — State + Persistence
- `src/state/model.rs`, `src/state/store.rs`
- `src/config/persistence.rs`: load/save `~/.config/vight/config.json`
- Background dirty-flag flush (1s debounce, atomic write via `.tmp` → rename)
- **Gate:** rooms and lights survive a config round-trip (save → load → assert equal)

### Phase 4 — Menu Bar Icon + Popup
- `src/main.rs`: `tray-icon` NSStatusItem setup, click → show/hide popup egui window
- `src/ui/popup.rs`: All Off button, per-room master toggle + brightness slider + scene buttons, Open Vight / Quit
- `Info.plist` with `LSUIElement = true`
- **Gate:** popup appears on icon click; room toggle physically changes lights

### Phase 5 — Full Window
- `src/ui/room_panel.rs`: room sidebar, Add Room button, rename/delete
- `src/ui/light_control.rs`: per-light on/off, brightness, White/Color/Scene mode tabs
- `src/ui/device_info.rs`: device info modal (IP, MAC, home ID, firmware)
- Inline rename on double-click for rooms and lights
- **Gate:** "Open Vight" shows full window; all controls work live on real hardware

### Phase 6 — Add Light Flows
- `src/ui/add_light.rs`: discovery results list + assign-to-room UI + manual IP modal
- Auto-discovery runs on startup (first launch auto-opens full window)
- Re-scan button in full window
- MAC-based IP update on re-discovery (DHCP handling)
- **Gate:** new light addable via both discovery and manual entry; DHCP IP change handled transparently

### Phase 7 — Polish + Packaging
- `assets/icon.icns` and `assets/tray_icon.png` / `tray_icon@2x.png`
- Error UI: "No lights found" empty state, command timeout indicator on light card
- Add `Makefile` with dev/release targets (see Build & Packaging below)
- **Gate:** `.app` launches from Finder, no Dock icon, Gatekeeper allows launch

---

## Build & Packaging

### Development (fast iteration — manual .app structure)

```bash
cargo build --release
mkdir -p Vight.app/Contents/MacOS Vight.app/Contents/Resources
cp target/release/vight Vight.app/Contents/MacOS/Vight
cp assets/icon.icns Vight.app/Contents/Resources/
cp Info.plist Vight.app/Contents/
codesign --sign - --force Vight.app
```

### Release (`cargo-bundle`)

Add to `Cargo.toml`:

```toml
[package.metadata.bundle]
name = "Vight"
identifier = "com.yourname.vight"
icon = ["assets/icon.icns"]
version = "1.0.0"
category = "Utility"
osx_minimum_system_version = "13.0"
```

```bash
cargo install cargo-bundle   # one-time
cargo bundle --release
codesign --sign - --force target/release/bundle/osx/Vight.app
```

### Makefile

```makefile
.PHONY: dev release install clean

dev:
	cargo build --release
	mkdir -p Vight.app/Contents/MacOS Vight.app/Contents/Resources
	cp target/release/vight Vight.app/Contents/MacOS/Vight
	cp assets/icon.icns Vight.app/Contents/Resources/ 2>/dev/null || true
	cp Info.plist Vight.app/Contents/
	codesign --sign - --force Vight.app

release:
	cargo bundle --release
	codesign --sign - --force target/release/bundle/osx/Vight.app

install: release
	cp -r target/release/bundle/osx/Vight.app /Applications/

clean:
	cargo clean
	rm -rf Vight.app
```

---

## Verification

**Unit tests (no network required):**
- `setPilot` JSON serialization matches expected wire format exactly
- Each `Scene` variant maps to the correct `sceneId`
- Config round-trip: serialize `AppStore` → write string → parse → assert equal
- Brightness mapping: UI 1% → `dimming=10`, UI 100% → `dimming=255`

**Integration test binaries (require real WiZ hardware):**
- `test_toggle`: sends on → 2s delay → off, checks both responses
- `test_discovery`: runs scan, asserts ≥1 light found within 5s
- `test_scenes`: cycles all 6 scenes on a light with 2s delay each

**Manual checklist:**
- [ ] First launch opens full window and runs discovery automatically
- [ ] Light added via auto-discovery appears in Unassigned, assignable to a room
- [ ] Light added via manual IP with Test Connection feedback before adding
- [ ] Menu bar popup appears within 100ms of clicking icon
- [ ] Room master toggle turns all lights in room on/off simultaneously
- [ ] "All Off" kills every light across all rooms
- [ ] Brightness slider in popup affects all lights in room
- [ ] Scene buttons in popup apply correct WiZ scene
- [ ] Full window: per-light White/Color/Scene modes all work
- [ ] Room rename and light rename persist after app restart
- [ ] DHCP IP change: re-scan updates stored IP, light still controllable
- [ ] No crash or freeze when no lights are reachable
- [ ] Config file missing on startup → graceful empty state, not a crash
- [ ] `.app` bundle launches from Finder with no Dock icon
