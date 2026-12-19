//! Logica updaterului (portata din lib/update.js): alegerea asset-ului, host allowlist,
//! verificare dimensiune + SHA-256, comparare de versiuni. Pura, fara retea si fara Tauri.
use sha2::{Digest, Sha256};

pub const ALLOWED_HOSTS: [&str; 2] = ["github.com", "objects.githubusercontent.com"];
pub const MAX_DOWNLOAD_BYTES: u64 = 400 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub sha256: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum UpdateError {
    BlockedHost(String),
    NoDigest,
    NoSize,
    TooLarge(u64),
    SizeMismatch { expected: u64, got: u64 },
    HashMismatch,
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BlockedHost(h) => write!(f, "Blocked download host: {h}"),
            Self::NoDigest => write!(f, "Release has no sha256 digest - refusing to run an unverified binary"),
            Self::NoSize => write!(f, "Release has no size - refusing to run an unverified binary"),
            Self::TooLarge(n) => write!(f, "Asset too large ({n} bytes)"),
            Self::SizeMismatch { expected, got } => write!(f, "Size mismatch (expected {expected}, got {got})"),
            Self::HashMismatch => write!(f, "SHA-256 mismatch - download aborted"),
        }
    }
}

impl std::error::Error for UpdateError {}

/// Hostul unui URL https. Respinge userinfo (`https://github.com@evil.com/`) si scheme != https.
pub fn host_of(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let end = rest.find(|c| c == '/' || c == '?' || c == '#').unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let host = authority.split(':').next()?;
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

/// Verifica URL-ul (inainte de download) – host + dimensiune declarata.
pub fn check_asset_meta(asset: &Asset) -> Result<(), UpdateError> {
    let host = host_of(&asset.url).unwrap_or_default();
    if !ALLOWED_HOSTS.contains(&host.as_str()) {
        return Err(UpdateError::BlockedHost(host));
    }
    if asset.sha256.as_deref().map(|s| s.trim().is_empty()).unwrap_or(true) {
        return Err(UpdateError::NoDigest);
    }
    if asset.size == 0 {
        return Err(UpdateError::NoSize);
    }
    if asset.size > MAX_DOWNLOAD_BYTES {
        return Err(UpdateError::TooLarge(asset.size));
    }
    Ok(())
}

/// Verifica bufferul descarcat. Nu pornim NICIODATA un binar fara sha256 + dimensiune.
pub fn verify_asset(asset: &Asset, data: &[u8]) -> Result<String, UpdateError> {
    check_asset_meta(asset)?;
    if data.len() as u64 != asset.size {
        return Err(UpdateError::SizeMismatch { expected: asset.size, got: data.len() as u64 });
    }
    let got = sha256_hex(data);
    let expected = asset
        .sha256
        .as_deref()
        .unwrap_or("")
        .trim()
        .trim_start_matches("sha256:")
        .to_ascii_lowercase();
    if got != expected {
        return Err(UpdateError::HashMismatch);
    }
    Ok(got)
}

/// Installerul (Setup) are prioritate; altfel primul .exe.
pub fn pick_asset(assets: &[Asset]) -> Option<&Asset> {
    let exes = || assets.iter().filter(|a| a.name.to_ascii_lowercase().ends_with(".exe"));
    exes().find(|a| a.name.to_ascii_lowercase().contains("setup")).or_else(|| exes().next())
}

/// "v1.6.3" / "Path of Expedition 1.6.3" -> [1,6,3]
pub fn extract_version(s: &str) -> Option<Vec<u64>> {
    let start = s.find(|c: char| c.is_ascii_digit())?;
    let ver: String = s[start..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let parts: Vec<u64> = ver.split('.').filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts)
    }
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (extract_version(latest), extract_version(current)) {
        (Some(mut a), Some(mut b)) => {
            let n = a.len().max(b.len());
            a.resize(n, 0);
            b.resize(n, 0);
            a > b
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(data: &[u8]) -> Asset {
        Asset {
            name: "Path of Expedition Setup 1.6.3.exe".into(),
            url: "https://github.com/iulicafarafrica/PathOfExpedition2/releases/download/v1.6.3/x.exe".into(),
            size: data.len() as u64,
            sha256: Some(format!("sha256:{}", sha256_hex(data))),
        }
    }

    #[test]
    fn verifies_good_download() {
        let d = b"installer bytes";
        assert!(verify_asset(&asset(d), d).is_ok());
    }

    #[test]
    fn rejects_tampered_or_wrong_size() {
        let d = b"installer bytes";
        assert_eq!(verify_asset(&asset(d), b"installer bytez"), Err(UpdateError::HashMismatch));
        assert!(matches!(verify_asset(&asset(d), b"short"), Err(UpdateError::SizeMismatch { .. })));
    }

    #[test]
    fn requires_digest_and_size() {
        let d = b"x";
        let mut a = asset(d);
        a.sha256 = None;
        assert_eq!(verify_asset(&a, d), Err(UpdateError::NoDigest));
        let mut a = asset(d);
        a.size = 0;
        assert_eq!(verify_asset(&a, d), Err(UpdateError::NoSize));
    }

    #[test]
    fn blocks_bad_hosts() {
        let d = b"x";
        for url in [
            "https://evil.com/x.exe",
            "https://github.com@evil.com/x.exe",
            "http://github.com/x.exe",
            "https://github.com.evil.com/x.exe",
        ] {
            let mut a = asset(d);
            a.url = url.into();
            assert!(matches!(verify_asset(&a, d), Err(UpdateError::BlockedHost(_))), "{url}");
        }
    }

    #[test]
    fn picks_setup_first() {
        let mk = |n: &str| Asset { name: n.into(), url: String::new(), size: 1, sha256: None };
        let v = vec![mk("PoE 1.6.3.exe"), mk("PoE Setup 1.6.3.exe"), mk("notes.txt")];
        assert_eq!(pick_asset(&v).unwrap().name, "PoE Setup 1.6.3.exe");
        assert!(pick_asset(&[mk("notes.txt")]).is_none());
    }

    #[test]
    fn compares_versions() {
        assert!(is_newer("v1.6.3", "1.6.2"));
        assert!(is_newer("1.10.0", "1.9.9"));
        assert!(!is_newer("1.6.2", "1.6.2"));
        assert!(!is_newer("1.6", "1.6.0"));
        assert!(!is_newer("garbage", "1.0.0"));
    }
}
