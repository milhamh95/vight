//! Test binary: test different brightness/dimming values on a WiZ light.
//! Usage: cargo run --bin test_brightness -- <IP_ADDRESS>

use std::net::IpAddr;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ip: IpAddr = args
        .get(1)
        .expect("Usage: test_brightness <IP_ADDRESS>")
        .parse()
        .expect("Invalid IP address");

    // Test different dimming values to find what the bulb actually responds to
    let test_values: Vec<(u8, &str)> = vec![
        (10, "dimming=10 (should be dimmest)"),
        (25, "dimming=25"),
        (50, "dimming=50"),
        (75, "dimming=75"),
        (100, "dimming=100"),
        (128, "dimming=128"),
        (200, "dimming=200"),
        (255, "dimming=255 (max)"),
    ];

    for (dimming, label) in &test_values {
        println!("\nSetting {label}...");
        let result = vight::network::commander::send_command(
            ip,
            "setPilot",
            Some(serde_json::json!({"state": true, "dimming": dimming})),
        )
        .await;

        match result {
            Ok(resp) => println!("  Response: {:?}", resp.result),
            Err(e) => println!("  Error: {e}"),
        }

        // Also read back the state
        match vight::network::commander::send_command(ip, "getPilot", None).await {
            Ok(resp) => {
                if let Some(result) = &resp.result {
                    println!("  getPilot dimming: {}", result.get("dimming").unwrap_or(&serde_json::Value::Null));
                }
            }
            Err(e) => println!("  getPilot error: {e}"),
        }

        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    }

    println!("\nDone. Check which values produced visible differences.");
}
