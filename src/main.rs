mod config;

use config::Profile;

fn main() {
    println!(
        "vpn-app {}: placeholder (planning skeleton)",
        env!("CARGO_PKG_VERSION")
    );

    let demo = Profile::new("demo", "vpn.example.com:51820");
    println!("demo profile: {:?}", demo);

    // TODO(M1): parse a WireGuard .conf and validate its fields.
    // TODO(M1): load wireguard.dll (wireguard-nt) and create the adapter.
    // TODO(M2): run as a Windows service and expose a named pipe for the UI.
    // TODO(M3): protect the private key with DPAPI (CryptProtectData).
    // TODO(M4): install WFP filters for the kill switch.
    // TODO(M5): tray UI with Tauri.
}
