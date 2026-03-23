use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use anyhow::{Context, Result};
use tokio::net::UdpSocket;
use tokio::time::timeout;

use crate::protocol::messages::{WizRequest, WizResponse};

const WIZ_PORT: u16 = 38899;
const DISCOVERY_TIMEOUT: Duration = Duration::from_secs(3);

/// A light discovered on the local network.
#[derive(Debug, Clone)]
pub struct DiscoveredLight {
    pub ip: IpAddr,
    pub mac: Option<String>,
    pub home_id: Option<u32>,
}

/// Get the local IP address of this machine (best effort).
fn get_local_ip() -> Result<IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0")?;
    // Connect to a non-routable address to determine local interface
    socket.connect("10.255.255.255:1")?;
    let addr = socket.local_addr()?;
    Ok(addr.ip())
}

/// Discover WiZ lights on the local network via UDP broadcast.
///
/// Sends a `registration` broadcast and collects responses for `DISCOVERY_TIMEOUT`.
/// Returns all discovered lights with their IP and MAC addresses.
pub async fn discover_lights() -> Result<Vec<DiscoveredLight>> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("Failed to bind discovery socket")?;

    socket
        .set_broadcast(true)
        .context("Failed to enable broadcast")?;

    let local_ip = get_local_ip().unwrap_or(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1)));
    let request = WizRequest::registration(&local_ip.to_string());
    let data = request.to_bytes();

    let broadcast_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::BROADCAST), WIZ_PORT);
    socket
        .send_to(&data, broadcast_addr)
        .await
        .context("Failed to send discovery broadcast")?;

    let mut discovered = Vec::new();
    let mut buf = [0u8; 4096];

    let collect = async {
        loop {
            match socket.recv_from(&mut buf).await {
                Ok((len, addr)) => {
                    if let Ok(response) = WizResponse::from_bytes(&buf[..len]) {
                        let mac = response
                            .result
                            .as_ref()
                            .or(response.params.as_ref())
                            .and_then(|v| v.get("mac"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());

                        let home_id = response
                            .result
                            .as_ref()
                            .or(response.params.as_ref())
                            .and_then(|v| v.get("homeId"))
                            .and_then(|v| v.as_u64())
                            .map(|v| v as u32);

                        let light = DiscoveredLight {
                            ip: addr.ip(),
                            mac,
                            home_id,
                        };

                        // Avoid duplicates by IP
                        if !discovered.iter().any(|d: &DiscoveredLight| d.ip == light.ip) {
                            discovered.push(light);
                        }
                    }
                }
                Err(_) => break,
            }
        }
    };

    let _ = timeout(DISCOVERY_TIMEOUT, collect).await;

    Ok(discovered)
}
