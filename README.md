# Vight

A macOS desktop app to control WiZ smart lights over your local network. Built with Rust.

Vight communicates directly with WiZ bulbs via UDP on port 38899 — no cloud, no account, no internet required.

## Features

- **Auto-discovery** — finds WiZ lights on your LAN automatically
- **On/Off toggle** — individual lights or entire rooms
- **Brightness control** — 1–100% slider
- **Color temperature** — 2200K (warm) to 6500K (cool)
- **RGB color picker** — full color control
- **Scenes** — Cozy, Daylight, Cool White, Warm White, Night Light, Relax
- **Room grouping** — organize lights into rooms, control all at once
- **Menu bar quick controls** — toggle lights, change brightness and scenes without opening the full app
- **Runs in background** — lives in the macOS menu bar, full window opens on demand
- **Persistent config** — rooms, names, and assignments saved across restarts
- **DHCP-safe** — re-discovery updates IPs matched by MAC address

## Requirements

- macOS 13+
- Rust toolchain (for building)
- WiZ smart lights on the same WiFi network

## Build

### Development (fast iteration)

```sh
make dev
```

Creates `./Vight.app` with an ad-hoc signature.

### Install to Applications

```sh
cp -r Vight.app /Applications/
```

### Run from source

```sh
cargo run
```

## Usage

1. **Launch Vight** — the app starts in the background with a "Vight" label in the macOS menu bar
2. **Click "Vight" in the menu bar** — a quick controls popup appears with per-room on/off, brightness, and scene buttons
3. **Click "Open Vight"** — opens the full management window (dock icon appears)
4. **Close the window** — app returns to background mode (menu bar only)
5. **Click "Quit"** in the popup — exits the app

### First launch

On first launch, Vight automatically scans for WiZ lights on your network. Discovered lights appear in the "Unassigned" section. Create rooms and assign lights to organize them.

### Adding lights manually

If a light isn't discovered automatically, click "+ Add Light Manually" in the sidebar and enter the light's IP address.

## Project Structure

```
src/
  main.rs              # Entry point, tray icon, eframe setup
  app.rs               # App state, tray event handling, dock control
  protocol/
    messages.rs        # WiZ UDP JSON request/response structs
    scenes.rs          # Scene enum and dimming conversion
  network/
    discovery.rs       # UDP broadcast discovery
    commander.rs       # Light command sender (setPilot, getPilot, etc.)
  state/
    model.rs           # Light, Room, DeviceInfo data structures
    store.rs           # AppStore with rooms, unassigned lights, dirty flag
  config/
    persistence.rs     # JSON config load/save (~/.config/vight or ~/Library/Application Support/vight)
  ui/
    room_panel.rs      # Sidebar: room list, add/rename/delete rooms
    light_control.rs   # Per-light controls: on/off, brightness, color, scenes
    popup.rs           # Menu bar quick controls
    add_light.rs       # Manual light addition modal
    device_info.rs     # Device info modal (IP, MAC, firmware)
```

## WiZ Protocol

Vight uses the WiZ local UDP protocol on port 38899:

| Command | Method | Purpose |
|---------|--------|---------|
| Toggle | `setPilot` | `{"state": true/false}` |
| Brightness | `setPilot` | `{"dimming": 10-100}` |
| Color temp | `setPilot` | `{"temp": 2200-6500}` |
| RGB color | `setPilot` | `{"r": 0-255, "g": 0-255, "b": 0-255}` |
| Scene | `setPilot` | `{"sceneId": 6}` |
| Read state | `getPilot` | Returns current light state |
| Device info | `getDevInfo` | Returns MAC, firmware, etc. |
| Discovery | `registration` | UDP broadcast to find lights |

## License

MIT
