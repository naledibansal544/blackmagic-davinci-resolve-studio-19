//! Static build info for Blackmagic Davinci Resolve Studio 19.

pub const BUILD_VERSION: &str  = "v4.4.2";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6f22f2618bb8";
pub const BUILD_TIMESTAMP: u64 = 1737359985;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Blackmagic Davinci Resolve Studio 19", BUILD_VERSION, BUILD_CHANNEL)
}
