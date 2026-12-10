//! Profile and split tunneling configuration types.
//! Pure data for now; parsing and validation come in milestone M1.

/// How traffic is routed for a profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitMode {
    /// Everything goes through the tunnel.
    Off,
    /// Only the listed networks (CIDR) go through the tunnel.
    IncludeNetworks(Vec<String>),
    /// Everything except the listed applications goes through the tunnel.
    ExcludeApps(Vec<String>),
}

/// A VPN profile. The private key is never stored here in plain text:
/// it lives as a DPAPI-protected blob (see docs/SEGURANCA.md).
#[derive(Debug, Clone)]
pub struct Profile {
    pub name: String,
    pub endpoint: String,
    pub kill_switch: bool,
    pub split: SplitMode,
}

impl Profile {
    pub fn new(name: &str, endpoint: &str) -> Self {
        Self {
            name: name.to_string(),
            endpoint: endpoint.to_string(),
            kill_switch: true, // safe default
            split: SplitMode::Off,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_profile_is_safe_by_default() {
        let p = Profile::new("casa", "vpn.example.com:51820");
        assert!(p.kill_switch);
        assert_eq!(p.split, SplitMode::Off);
    }
}
