//! Logica updaterului (portata din lib/update.js): alegerea asset-ului, host allowlist,
//! verificare dimensiune + SHA-256 + semnatura Minisign, comparare de versiuni. Pura, fara retea si fara Tauri.
use base64::Engine as _;
use minisign_verify::{PublicKey, Signature};
use sha2::{Digest, Sha256};

pub const ALLOWED_HOSTS: [&str; 2] = ["github.com", "objects.githubusercontent.com"];
pub const MAX_DOWNLOAD_BYTES: u64 = 400 * 1024 * 1024;
pub const MAX_SIGNATURE_BYTES: u64 = 16 * 1024;

/// Cheia publica Minisign pentru semnarea update-urilor (continutul fisierului `.pub` generat de
/// `tauri signer generate`, adica base64). Cheia privata corespunzatoare NU se afla in repo.
pub const UPDATE_PUBKEY_B64: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDk5NkIxRTlCNEYwMTRFN0QKUldSOVRnRlBteDVybVlmakkxWGc2bVBZOC8xbnM3NHhIZnhEbWhUNFdjaHh0bWhOMkZNak9rdmgK";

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
    NoSignature,
    BadSignature,
    SignatureTooLarge(u64),
    BadKey,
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
            Self::NoSignature => {
                write!(f, "Release has no signature (.sig) - refusing to run an unverified binary")
            }
            Self::BadSignature => write!(f, "Update signature is invalid - download aborted"),
            Self::SignatureTooLarge(n) => write!(f, "Signature asset too large ({n} bytes)"),
            Self::BadKey => write!(f, "Built-in update public key is invalid"),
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

/// Asset-ul de semnatura pentru un asset dat: `<nume>.sig` (acelasi release).
pub fn find_signature_asset<'a>(assets: &'a [Asset], asset: &Asset) -> Option<&'a Asset> {
    let want = format!("{}.sig", asset.name).to_ascii_lowercase();
    assets.iter().find(|a| a.name.to_ascii_lowercase() == want)
}

/// Verifica URL-ul si dimensiunea asset-ului `.sig` (inainte de download).
pub fn check_signature_meta(sig: &Asset) -> Result<(), UpdateError> {
    let host = host_of(&sig.url).unwrap_or_default();
    if !ALLOWED_HOSTS.contains(&host.as_str()) {
        return Err(UpdateError::BlockedHost(host));
    }
    if sig.size == 0 {
        return Err(UpdateError::NoSignature);
    }
    if sig.size > MAX_SIGNATURE_BYTES {
        return Err(UpdateError::SignatureTooLarge(sig.size));
    }
    Ok(())
}

fn decode_pubkey(pubkey: &str) -> Result<PublicKey, UpdateError> {
    let t = pubkey.trim();
    if t.starts_with("untrusted comment:") {
        return PublicKey::decode(t).map_err(|_| UpdateError::BadKey);
    }
    let clean: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let raw = base64::engine::general_purpose::STANDARD
        .decode(clean)
        .map_err(|_| UpdateError::BadKey)?;
    let text = std::str::from_utf8(&raw).map_err(|_| UpdateError::BadKey)?;
    PublicKey::decode(text.trim()).map_err(|_| UpdateError::BadKey)
}

fn decode_signature(sig: &str) -> Result<Signature, UpdateError> {
    let t = sig.trim();
    if t.starts_with("untrusted comment:") {
        return Signature::decode(t).map_err(|_| UpdateError::BadSignature);
    }
    let clean: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let raw = base64::engine::general_purpose::STANDARD
        .decode(clean)
        .map_err(|_| UpdateError::BadSignature)?;
    let text = std::str::from_utf8(&raw).map_err(|_| UpdateError::BadSignature)?;
    Signature::decode(text.trim()).map_err(|_| UpdateError::BadSignature)
}

/// Verifica semnatura Minisign peste `data` cu o cheie publica data (`.pub` Tauri in base64 sau
/// text Minisign). Accepta `.sig` in formatul Tauri (base64, cu newline final) sau text Minisign brut.
/// Intoarce trusted comment-ul semnaturii (ex. `timestamp:... file:... version:...`).
pub fn verify_signature_bytes(pubkey: &str, sig: &str, data: &[u8]) -> Result<String, UpdateError> {
    let pk = decode_pubkey(pubkey)?;
    let signature = decode_signature(sig)?;
    pk.verify(data, &signature, false).map_err(|_| UpdateError::BadSignature)?;
    Ok(signature.trusted_comment().to_string())
}

/// Verifica semnatura cu cheia publica incorporata in binar.
pub fn verify_update_signature(sig: &str, data: &[u8]) -> Result<String, UpdateError> {
    verify_signature_bytes(UPDATE_PUBKEY_B64, sig, data)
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

    // Vector fix generat cu `tauri signer sign` si o cheie de TEST (nu cheia reala de release).
    const TEST_PAYLOAD: &[u8] = b"path-of-expedition update test payload 2.0.3";
    const TEST_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDU1MzJFNkUxRkE5OEIzN0IKUldSN3M1ajY0ZVl5Vlk2SmJNMEpKU1BPL2J0LzRIaEdoUE82cjJoK1p5alRHbGRNL2ZxOEY5WS8K";
    const TEST_SIG: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVSN3M1ajY0ZVl5Vlk5c3FZdTVOMlg0YUFRSVoyOWRqdWVxNHdaS1NueXl2a0FocURWemM4a2k4NEY0TGJlRUpIUFUveHM4WWEva2xuTC91QWpYQnhUZHRXRklGYmg3VVFJPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3ODU4NDM1CWZpbGU6cGF5bG9hZC5iaW4JdmVyc2lvbjo5LjkuOQpFaXdHMEQrL3lYZTVTTFQ5MzJWdmZ0SUVORXdrSS94YkhZVmVyeWpZTkVyd0RxT2NIcWlWaEdSNlp5dGF3akNZd1Y0UmpEVjNaNUFlbDZ3UytRRUZBUT09Cg==";

    #[test]
    fn builtin_update_key_is_valid() {
        assert!(decode_pubkey(UPDATE_PUBKEY_B64).is_ok());
    }

    #[test]
    fn verifies_tauri_minisign_signature() {
        let tc = verify_signature_bytes(TEST_PUBKEY, TEST_SIG, TEST_PAYLOAD).unwrap();
        assert!(tc.contains("file:payload.bin"), "{tc}");
        assert!(tc.contains("version:9.9.9"), "{tc}");
        // accepta si text Minisign brut (nu doar base64)
        let raw_sig = String::from_utf8(
            base64::engine::general_purpose::STANDARD.decode(TEST_SIG).unwrap(),
        )
        .unwrap();
        assert!(verify_signature_bytes(TEST_PUBKEY, &raw_sig, TEST_PAYLOAD).is_ok());
    }

    #[test]
    fn rejects_tampered_payload_or_signature_or_wrong_key() {
        assert_eq!(
            verify_signature_bytes(TEST_PUBKEY, TEST_SIG, b"tampered payload"),
            Err(UpdateError::BadSignature)
        );
        assert_eq!(
            verify_signature_bytes(TEST_PUBKEY, "not-a-signature!!", TEST_PAYLOAD),
            Err(UpdateError::BadSignature)
        );
        // semnatura facuta cu cheia de test nu trece de cheia reala incorporata in binar
        assert_eq!(
            verify_update_signature(TEST_SIG, TEST_PAYLOAD),
            Err(UpdateError::BadSignature)
        );
    }

    #[test]
    fn finds_signature_asset_and_checks_meta() {
        let mk = |n: &str, url: &str, size: u64| Asset {
            name: n.into(),
            url: url.into(),
            size,
            sha256: None,
        };
        let exe = mk(
            "Path of Expedition_2.0.3_x64-setup.exe",
            "https://github.com/iulicafarafrica/PathOfExpedition2/releases/download/v2.0.3/setup.exe",
            100,
        );
        let sig = mk(
            "Path of Expedition_2.0.3_x64-setup.exe.sig",
            "https://github.com/iulicafarafrica/PathOfExpedition2/releases/download/v2.0.3/setup.exe.sig",
            476,
        );
        let assets = vec![exe.clone(), sig.clone()];
        assert_eq!(find_signature_asset(&assets, &exe).unwrap().name, sig.name);
        assert!(pick_asset(&assets).unwrap().name.ends_with(".exe"));
        assert!(find_signature_asset(&assets[..1], &exe).is_none());
        assert!(check_signature_meta(&sig).is_ok());
        let mut bad = sig.clone();
        bad.url = "https://evil.com/x.sig".into();
        assert!(matches!(check_signature_meta(&bad), Err(UpdateError::BlockedHost(_))));
        let mut big = sig.clone();
        big.size = MAX_SIGNATURE_BYTES + 1;
        assert_eq!(check_signature_meta(&big), Err(UpdateError::SignatureTooLarge(big.size)));
        let mut empty = sig;
        empty.size = 0;
        assert_eq!(check_signature_meta(&empty), Err(UpdateError::NoSignature));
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
