//! Test binary: discover WiZ lights on the local network.
//! Usage: cargo run --bin test_discovery

#[tokio::main]
async fn main() {
    println!("Scanning for WiZ lights...");

    match vight::network::discovery::discover_lights().await {
        Ok(lights) => {
            if lights.is_empty() {
                println!("No lights found. Make sure you're on the same WiFi network.");
            } else {
                println!("Found {} light(s):", lights.len());
                for light in &lights {
                    println!(
                        "  IP: {}  MAC: {}  Home ID: {}",
                        light.ip,
                        light.mac.as_deref().unwrap_or("unknown"),
                        light.home_id.unwrap_or(0),
                    );
                }
            }
        }
        Err(e) => eprintln!("Discovery failed: {e}"),
    }

    // Also try getting raw responses to debug
    println!("\n--- Raw response debug ---");
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use tokio::net::UdpSocket;

    let socket = UdpSocket::bind("0.0.0.0:0").await.unwrap();
    socket.set_broadcast(true).unwrap();

    let local_ip = {
        let s = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
        s.connect("10.255.255.255:1").unwrap();
        s.local_addr().unwrap().ip()
    };

    let request = serde_json::json!({
        "method": "registration",
        "params": {
            "phoneIp": local_ip.to_string(),
            "register": false,
            "phoneOs": "mac",
            "id": "1"
        }
    });

    let data = serde_json::to_vec(&request).unwrap();
    let broadcast_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::BROADCAST), 38899);
    socket.send_to(&data, broadcast_addr).await.unwrap();

    let mut buf = [0u8; 4096];
    for _ in 0..5 {
        match tokio::time::timeout(std::time::Duration::from_secs(2), socket.recv_from(&mut buf)).await {
            Ok(Ok((len, addr))) => {
                let raw = String::from_utf8_lossy(&buf[..len]);
                println!("  From {addr}: {raw}");
            }
            _ => break,
        }
    }
}
