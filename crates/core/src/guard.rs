//! Validarea originii expeditorului IPC (audit #6). Potrivire pe origine, cu granita corecta:
//! `http://tauri.localhost.evil.com` NU trece.

pub const TRUSTED_ORIGINS: [&str; 3] = [
    "http://tauri.localhost",
    "https://tauri.localhost",
    "tauri://localhost",
];

pub fn is_trusted_url(url: &str) -> bool {
    is_trusted_url_with(url, &TRUSTED_ORIGINS)
}

pub fn is_trusted_url_with(url: &str, origins: &[&str]) -> bool {
    origins.iter().any(|o| match url.strip_prefix(o) {
        Some(rest) => rest.is_empty() || rest.starts_with('/') || rest.starts_with('?') || rest.starts_with('#'),
        None => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_app_pages() {
        assert!(is_trusted_url("http://tauri.localhost/index.html"));
        assert!(is_trusted_url("http://tauri.localhost"));
        assert!(is_trusted_url("tauri://localhost/overlay.html?x=1"));
    }

    #[test]
    fn rejects_lookalikes() {
        assert!(!is_trusted_url("http://tauri.localhost.evil.com/index.html"));
        assert!(!is_trusted_url("http://tauri.localhost@evil.com/"));
        assert!(!is_trusted_url("https://evil.com/http://tauri.localhost/"));
        assert!(!is_trusted_url(""));
    }

    #[test]
    fn dev_origin_is_explicit() {
        assert!(is_trusted_url_with("http://localhost:1420/", &["http://localhost:1420"]));
        assert!(!is_trusted_url_with("http://localhost:14200/", &["http://localhost:1420"]));
    }
}
