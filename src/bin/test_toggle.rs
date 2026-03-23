//! Test binary: toggle a WiZ light on and off.
//! Usage: cargo run --bin test_toggle -- <IP_ADDRESS>

use std::net::IpAddr;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ip: IpAddr = args
        .get(1)
        .expect("Usage: test_toggle <IP_ADDRESS>")
        .parse()
        .expect("Invalid IP address");

    println!("Turning ON {ip}...");
    match vight::network::commander::set_state(ip, true).await {
        Ok(resp) => println!("ON response: {resp:?}"),
        Err(e) => eprintln!("ON failed: {e}"),
    }

    tokio::time::sleep(std::time::Duration::from_secs(2)).await;

    println!("Turning OFF {ip}...");
    match vight::network::commander::set_state(ip, false).await {
        Ok(resp) => println!("OFF response: {resp:?}"),
        Err(e) => eprintln!("OFF failed: {e}"),
    }
}
