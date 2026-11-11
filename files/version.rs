//! Static build info for Plugin Alliance Shadow Hills.

pub const BUILD_VERSION: &str  = "v3.4.1";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "86ea3d46c2c0";
pub const BUILD_TIMESTAMP: u64 = 1766276708;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Plugin Alliance Shadow Hills", BUILD_VERSION, BUILD_CHANNEL)
}
