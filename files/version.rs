//! Static build info for Cytomic The Glue.

pub const BUILD_VERSION: &str  = "v4.8.20";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "534e504e0a63";
pub const BUILD_TIMESTAMP: u64 = 1713303936;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Cytomic The Glue", BUILD_VERSION, BUILD_CHANNEL)
}
