use std::net::IpAddr;
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::Value;
use tokio::net::UdpSocket;
use tokio::time::timeout;

use crate::protocol::messages::{WizRequest, WizResponse};

const WIZ_PORT: u16 = 38899;
const COMMAND_TIMEOUT: Duration = Duration::from_millis(500);

/// Send a command to a single WiZ light and wait for a response.
pub async fn send_command(ip: IpAddr, method: &str, params: Option<Value>) -> Result<WizResponse> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("Failed to bind UDP socket")?;

    let request = WizRequest {
        method: method.to_string(),
        params,
    };

    let data = request.to_bytes();
    let addr = format!("{ip}:{WIZ_PORT}");

    socket
        .send_to(&data, &addr)
        .await
        .with_context(|| format!("Failed to send to {addr}"))?;

    let mut buf = [0u8; 4096];
    let (len, _) = timeout(COMMAND_TIMEOUT, socket.recv_from(&mut buf))
        .await
        .with_context(|| format!("Timeout waiting for response from {addr}"))?
        .with_context(|| format!("Failed to receive from {addr}"))?;

    WizResponse::from_bytes(&buf[..len])
}

/// Turn a light on or off.
pub async fn set_state(ip: IpAddr, on: bool) -> Result<WizResponse> {
    send_command(ip, "setPilot", Some(serde_json::json!({ "state": on }))).await
}

/// Set brightness (1–100 UI scale). Converts to WiZ dimming internally.
pub async fn set_brightness(ip: IpAddr, brightness: u8) -> Result<WizResponse> {
    let dimming = crate::protocol::scenes::brightness_to_dimming(brightness);
    send_command(
        ip,
        "setPilot",
        Some(serde_json::json!({ "state": true, "dimming": dimming })),
    )
    .await
}

/// Set a scene by scene ID.
pub async fn set_scene(ip: IpAddr, scene: crate::protocol::scenes::Scene) -> Result<WizResponse> {
    send_command(
        ip,
        "setPilot",
        Some(serde_json::json!({ "state": true, "sceneId": scene.scene_id() })),
    )
    .await
}

/// Set color temperature in Kelvin (2200–6500).
pub async fn set_color_temp(ip: IpAddr, temp_kelvin: u16) -> Result<WizResponse> {
    let temp = temp_kelvin.clamp(2200, 6500);
    send_command(
        ip,
        "setPilot",
        Some(serde_json::json!({ "state": true, "temp": temp })),
    )
    .await
}

/// Set RGB color.
pub async fn set_color(ip: IpAddr, r: u8, g: u8, b: u8) -> Result<WizResponse> {
    send_command(
        ip,
        "setPilot",
        Some(serde_json::json!({ "state": true, "r": r, "g": g, "b": b })),
    )
    .await
}

/// Get the current state of a light.
pub async fn get_pilot(ip: IpAddr) -> Result<WizResponse> {
    send_command(ip, "getPilot", None).await
}

/// Get device info (MAC, firmware, home ID).
pub async fn get_dev_info(ip: IpAddr) -> Result<WizResponse> {
    send_command(ip, "getDevInfo", None).await
}

/// Send a command to multiple lights concurrently.
pub async fn broadcast_command(
    ips: &[IpAddr],
    method: &str,
    params: Option<Value>,
) -> Vec<(IpAddr, Result<WizResponse>)> {
    let mut results = Vec::with_capacity(ips.len());
    let mut handles = Vec::with_capacity(ips.len());

    for ip in ips {
        let method = method.to_string();
        let params = params.clone();
        let ip = *ip;
        handles.push(tokio::spawn(
            async move { (ip, send_command(ip, &method, params).await) },
        ));
    }

    for handle in handles {
        match handle.await {
            Ok(result) => results.push(result),
            Err(e) => eprintln!("Task join error: {e}"),
        }
    }

    results
}
