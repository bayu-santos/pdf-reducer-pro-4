//! Static build info for Pdf Reducer Pro 4.

pub const BUILD_VERSION: &str  = "v1.8.11";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "2c626522b981";
pub const BUILD_TIMESTAMP: u64 = 1774582964;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Pdf Reducer Pro 4", BUILD_VERSION, BUILD_CHANNEL)
}
