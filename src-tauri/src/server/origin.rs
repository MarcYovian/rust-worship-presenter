use axum::http::Uri;
use std::net::{Ipv4Addr, Ipv6Addr};

/// Returns `true` ONLY for local, private RFC1918 LAN, or Tauri webview origins.
/// Rejects public internet domains, malformed origins, credentials (`@`), and paths.
pub fn is_allowed_local_origin(origin: &str) -> bool {
    let trimmed = origin.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("null")
        || trimmed.contains('@')
        || trimmed.contains('?')
        || trimmed.contains('#')
        || trimmed.ends_with('/')
    {
        return false;
    }

    if trimmed.eq_ignore_ascii_case("tauri://localhost")
        || trimmed.eq_ignore_ascii_case("http://tauri.localhost")
        || trimmed.eq_ignore_ascii_case("https://tauri.localhost")
    {
        return true;
    }

    // Standard Origin must be strictly `scheme://host[:port]` with no extra path slashes.
    let Some((scheme, rest)) = trimmed.split_once("://") else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return false;
    }
    if rest.contains('/') {
        return false;
    }

    let Ok(uri) = trimmed.parse::<Uri>() else {
        return false;
    };
    let Some(host) = uri.host() else {
        return false;
    };

    is_allowed_local_host(host)
}

fn is_allowed_local_host(host: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    if lower == "localhost" || lower == "tauri.localhost" {
        return true;
    }

    if let Ok(ipv4) = lower.parse::<Ipv4Addr>() {
        return ipv4.is_loopback() || ipv4.is_private();
    }

    let unbracketed = lower
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(&lower);
    if let Ok(ipv6) = unbracketed.parse::<Ipv6Addr>() {
        return ipv6.is_loopback();
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_local_lan_and_tauri_origins_only() {
        assert!(is_allowed_local_origin("http://localhost:1420"));
        assert!(is_allowed_local_origin("http://localhost:38450"));
        assert!(is_allowed_local_origin("http://127.0.0.1:38450"));
        assert!(is_allowed_local_origin("http://[::1]:38450"));
        assert!(is_allowed_local_origin("http://10.0.0.5:38450"));
        assert!(is_allowed_local_origin("http://172.16.12.4:38450"));
        assert!(is_allowed_local_origin("http://172.31.255.254:38450"));
        assert!(is_allowed_local_origin("http://192.168.1.42:38450"));
        assert!(is_allowed_local_origin("tauri://localhost"));
        assert!(is_allowed_local_origin("http://tauri.localhost"));
        assert!(is_allowed_local_origin("https://tauri.localhost"));

        assert!(!is_allowed_local_origin("https://evil.example"));
        assert!(!is_allowed_local_origin("http://172.32.0.1:38450"));
        assert!(!is_allowed_local_origin("http://8.8.8.8:38450"));
        assert!(!is_allowed_local_origin("http://localhost.evil.com"));
        assert!(!is_allowed_local_origin("http://192.168.1.1.evil.com"));
        assert!(!is_allowed_local_origin("http://localhost@evil.com"));
        assert!(!is_allowed_local_origin("http://localhost:38450/path"));
        assert!(!is_allowed_local_origin("null"));
        assert!(!is_allowed_local_origin("file://"));
    }
}
