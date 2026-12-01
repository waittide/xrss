use std::net::{IpAddr, ToSocketAddrs};
use std::sync::Arc;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use md5::{Digest as Md5DigestTrait, Md5};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::sync::LazyLock;
use tokio::sync::Semaphore;
use url::Url;
use uuid::Uuid;

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::user::UserRole;

fn fill_os_random(dest: &mut [u8]) {
    getrandom::fill(dest).expect("OS CSPRNG unavailable");
}

pub fn generate_random_secret_hex() -> String {
    let mut bytes = [0u8; 32];
    fill_os_random(&mut bytes);
    hex::encode(bytes)
}

pub fn generate_api_key_token() -> String {
    let mut bytes = [0u8; 32];
    fill_os_random(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn compute_fever_api_key(username: &str, password: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(username.as_bytes());
    hasher.update(b":");
    hasher.update(password.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn sha256_hex(input: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input);
    hex::encode(hasher.finalize())
}

/// Short non-reversible fingerprint of a user's stored password hash used to invalidate
/// previously issued JWTs immediately after a password change without requiring a schema change.
pub fn password_fingerprint(password_hash: &str) -> String {
    let full = sha256_hex(password_hash.as_bytes());
    full[..16].to_string()
}

pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn validate_remote_url(raw: &str, allow_private_ips: bool) -> DomainResult<Url> {
    let url = Url::parse(raw.trim())
        .map_err(|e| DomainError::Validation(format!("invalid URL '{raw}': {e}")))?;
    match url.scheme() {
        "http" | "https" => {}
        other => {
            return Err(DomainError::Validation(format!(
                "unsupported URL scheme: {other}"
            )));
        }
    }
    let host = url
        .host_str()
        .ok_or_else(|| DomainError::Validation("URL missing host".into()))?;
    if !allow_private_ips {
        let lower = host.to_ascii_lowercase();
        if lower == "localhost"
            || lower.ends_with(".localhost")
            || lower.ends_with(".local")
            || lower == "metadata.google.internal"
        {
            return Err(DomainError::Validation(format!(
                "refusing to fetch private host: {host}"
            )));
        }
        if let Ok(ip) = host.trim_matches(['[', ']']).parse::<IpAddr>()
            && is_private_ip(ip)
        {
            return Err(DomainError::Validation(format!(
                "refusing to fetch private IP: {ip}"
            )));
        }
    }
    Ok(url)
}

/// Validates URL syntax, scheme, blocklisted hostnames, literal private IPs, and
/// synchronously resolves DNS to reject domains pointing at private/loopback addresses.
pub fn validate_remote_url_with_dns_sync(raw: &str, allow_private_ips: bool) -> DomainResult<Url> {
    let url = validate_remote_url(raw, allow_private_ips)?;
    if allow_private_ips {
        return Ok(url);
    }
    let Some(host) = url.host_str() else {
        return Err(DomainError::Validation("URL missing host".into()));
    };
    let clean_host = host.trim_matches(['[', ']']);
    if clean_host.parse::<IpAddr>().is_ok() {
        return Ok(url);
    }
    let port = url.port_or_known_default().unwrap_or(80);
    let addrs = (clean_host, port).to_socket_addrs().map_err(|e| {
        DomainError::Network(format!("DNS resolution failed for {clean_host}: {e}"))
    })?;
    let mut resolved_any = false;
    for sock in addrs {
        resolved_any = true;
        if is_private_ip(sock.ip()) {
            return Err(DomainError::Validation(format!(
                "refusing to fetch host '{clean_host}' resolving to private IP {}",
                sock.ip()
            )));
        }
    }
    if !resolved_any {
        return Err(DomainError::Network(format!(
            "DNS returned no addresses for {clean_host}"
        )));
    }
    Ok(url)
}

/// Async version of `validate_remote_url_with_dns_sync` using Tokio DNS lookup.
pub async fn validate_remote_url_with_dns(raw: &str, allow_private_ips: bool) -> DomainResult<Url> {
    let url = validate_remote_url(raw, allow_private_ips)?;
    if allow_private_ips {
        return Ok(url);
    }
    let Some(host) = url.host_str() else {
        return Err(DomainError::Validation("URL missing host".into()));
    };
    let clean_host = host.trim_matches(['[', ']']);
    if clean_host.parse::<IpAddr>().is_ok() {
        return Ok(url);
    }
    let port = url.port_or_known_default().unwrap_or(80);
    let addrs = tokio::net::lookup_host((clean_host, port))
        .await
        .map_err(|e| {
            DomainError::Network(format!("DNS resolution failed for {clean_host}: {e}"))
        })?;
    let mut resolved_any = false;
    for sock in addrs {
        resolved_any = true;
        if is_private_ip(sock.ip()) {
            return Err(DomainError::Validation(format!(
                "refusing to fetch host '{clean_host}' resolving to private IP {}",
                sock.ip()
            )));
        }
    }
    if !resolved_any {
        return Err(DomainError::Network(format!(
            "DNS returned no addresses for {clean_host}"
        )));
    }
    Ok(url)
}

/// Builds a `reqwest::redirect::Policy` that caps redirect hops and re-validates every hop
/// against SSRF rules (including DNS resolution) when `allow_private_ips` is false.
pub fn ssrf_safe_redirect_policy(
    max_hops: usize,
    allow_private_ips: bool,
) -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(move |attempt| {
        if attempt.previous().len() >= max_hops {
            return attempt.error("too many redirects");
        }
        if !allow_private_ips
            && let Err(err) = validate_remote_url_with_dns_sync(attempt.url().as_str(), false)
        {
            return attempt.error(err.to_string());
        }
        attempt.follow()
    })
}

fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || (v4.octets()[0] == 100 && (v4.octets()[1] & 0b1100_0000) == 64)
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_unique_local()
                || v6.is_unicast_link_local()
                || v6
                    .to_ipv4_mapped()
                    .is_some_and(|v4| is_private_ip(IpAddr::V4(v4)))
        }
    }
}

fn verify_argon2_raw(plain: &str, hash: &str) -> DomainResult<bool> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| DomainError::Persistence(format!("invalid password hash: {e}")))?;
    Ok(Argon2::default()
        .verify_password(plain.as_bytes(), &parsed)
        .is_ok())
}

fn hash_argon2_raw(plain: &str) -> DomainResult<String> {
    Argon2::default()
        .hash_password(plain.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| DomainError::Persistence(format!("password hashing failed: {e}")))
}

#[derive(Clone)]
pub struct PasswordService {
    semaphore: Arc<Semaphore>,
}

impl Default for PasswordService {
    fn default() -> Self {
        let permits = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 8))
            .unwrap_or(4);
        Self {
            semaphore: Arc::new(Semaphore::new(permits)),
        }
    }
}

impl PasswordService {
    pub async fn hash(&self, plain: &str) -> DomainResult<String> {
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|_| DomainError::Internal("password semaphore closed".into()))?;
        let plain_owned = plain.to_owned();
        tokio::task::spawn_blocking(move || hash_argon2_raw(&plain_owned))
            .await
            .map_err(|e| DomainError::Internal(format!("password hash task failed: {e}")))?
    }

    pub async fn verify(&self, plain: &str, hash: &str) -> DomainResult<bool> {
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|_| DomainError::Internal("password semaphore closed".into()))?;
        let plain_owned = plain.to_owned();
        let hash_owned = hash.to_owned();
        tokio::task::spawn_blocking(move || verify_argon2_raw(&plain_owned, &hash_owned))
            .await
            .map_err(|e| DomainError::Internal(format!("password verify task failed: {e}")))?
    }
}

#[derive(Debug, Clone)]
pub struct AuthClaims {
    pub user_id: i64,
    pub username: String,
    pub role: UserRole,
    pub jti: String,
    pub pwd_fp: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct JwtPayload {
    sub: String,
    username: String,
    role: String,
    jti: String,
    #[serde(default)]
    pwd_fp: String,
    iat: u64,
    exp: u64,
}

#[derive(Clone)]
pub struct JwtTokenService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    ttl_seconds: u64,
}

impl JwtTokenService {
    pub fn try_new(secret: &str, ttl_seconds: u64) -> DomainResult<Self> {
        let encoding_key = EncodingKey::from_secret(secret.as_bytes())
            .map_err(|e| DomainError::Validation(format!("invalid JWT secret: {e}")))?;
        let decoding_key = DecodingKey::from_secret(secret.as_bytes())
            .map_err(|e| DomainError::Validation(format!("invalid JWT secret: {e}")))?;
        Ok(Self {
            encoding_key,
            decoding_key,
            ttl_seconds,
        })
    }

    pub fn issue(
        &self,
        user_id: i64,
        username: &str,
        role: UserRole,
        pwd_fp: &str,
    ) -> DomainResult<String> {
        let now = jsonwebtoken::get_current_timestamp();
        let payload = JwtPayload {
            sub: user_id.to_string(),
            username: username.to_string(),
            role: role.as_str().to_string(),
            jti: Uuid::new_v4().to_string(),
            pwd_fp: pwd_fp.to_string(),
            iat: now,
            exp: now.saturating_add(self.ttl_seconds),
        };
        encode(&Header::new(Algorithm::HS256), &payload, &self.encoding_key)
            .map_err(|e| DomainError::Internal(format!("JWT encode error: {e}")))
    }

    pub fn verify(&self, token: &str) -> DomainResult<AuthClaims> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;
        let data = decode::<JwtPayload>(token, &self.decoding_key, &validation)
            .map_err(|e| DomainError::Unauthorized(format!("invalid token: {e}")))?;
        let user_id: i64 = data
            .claims
            .sub
            .parse()
            .map_err(|_| DomainError::Unauthorized("invalid subject in token".into()))?;
        let role = UserRole::parse(&data.claims.role)?;
        Ok(AuthClaims {
            user_id,
            username: data.claims.username,
            role,
            jti: data.claims.jti,
            pwd_fp: data.claims.pwd_fp,
        })
    }
}

type HmacSha256 = Hmac<Sha256>;

static IMG_SRC_PROXY_DQ_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(<img\b[^>]*\ssrc\s*=\s*)"(https?://[^"]+)""#).expect("valid regex")
});
static IMG_SRC_PROXY_SQ_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(<img\b[^>]*\ssrc\s*=\s*)'(https?://[^']+)'").expect("valid regex")
});

/// Signs and verifies URLs for the `/api/v1/proxy/{sig}/{encoded_url}` media proxy endpoint.
#[derive(Clone)]
pub struct MediaProxySigner {
    key: [u8; 32],
}

impl MediaProxySigner {
    pub fn new(server_secret: &str) -> Self {
        let mut sha = Sha256::new();
        sha.update(b"xrss:media-proxy:v1:");
        sha.update(server_secret.as_bytes());
        let digest = sha.finalize();
        let mut key = [0u8; 32];
        key.copy_from_slice(&digest);
        Self { key }
    }

    pub fn sign_url(&self, raw_url: &str) -> (String, String) {
        let encoded = URL_SAFE_NO_PAD.encode(raw_url.as_bytes());
        let sig = self.compute_sig(&encoded);
        (sig, encoded)
    }

    pub fn verify_and_decode(&self, sig: &str, encoded: &str) -> DomainResult<String> {
        let expected = self.compute_sig(encoded);
        if !constant_time_eq(sig, &expected) {
            return Err(DomainError::Unauthorized(
                "invalid media proxy signature".into(),
            ));
        }
        let bytes = URL_SAFE_NO_PAD
            .decode(encoded.as_bytes())
            .map_err(|_| DomainError::Validation("invalid base64url in proxy path".into()))?;
        String::from_utf8(bytes)
            .map_err(|_| DomainError::Validation("invalid utf-8 url in proxy path".into()))
    }

    pub fn build_proxy_path(&self, raw_url: &str) -> String {
        let (sig, encoded) = self.sign_url(raw_url);
        format!("/api/v1/proxy/{sig}/{encoded}")
    }

    pub fn rewrite_html_images(&self, html: &str) -> String {
        let step1 = IMG_SRC_PROXY_DQ_RE.replace_all(html, |caps: &regex::Captures<'_>| {
            let proxied = self.build_proxy_path(&caps[2]);
            format!(r#"{}"{proxied}""#, &caps[1])
        });
        IMG_SRC_PROXY_SQ_RE
            .replace_all(&step1, |caps: &regex::Captures<'_>| {
                let proxied = self.build_proxy_path(&caps[2]);
                format!("{}'{proxied}'", &caps[1])
            })
            .into_owned()
    }

    fn compute_sig(&self, encoded: &str) -> String {
        let mut mac =
            HmacSha256::new_from_slice(&self.key).expect("HMAC-SHA256 accepts any key size");
        mac.update(encoded.as_bytes());
        let bytes = mac.finalize().into_bytes();
        URL_SAFE_NO_PAD.encode(&bytes[..16])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn password_hash_and_verify_roundtrip() {
        let svc = PasswordService::default();
        let hash = svc.hash("s3cr3t-pass").await.unwrap();
        assert!(svc.verify("s3cr3t-pass", &hash).await.unwrap());
        assert!(!svc.verify("wrong-pass", &hash).await.unwrap());
    }

    #[test]
    fn jwt_issue_and_verify_roundtrip() {
        let jwt = JwtTokenService::try_new("test-secret-key-0123456789abcdef", 3600).unwrap();
        let fp = password_fingerprint("$argon2id$dummy");
        let token = jwt.issue(42, "alice", UserRole::Admin, &fp).unwrap();
        let claims = jwt.verify(&token).unwrap();
        assert_eq!(claims.user_id, 42);
        assert_eq!(claims.username, "alice");
        assert_eq!(claims.pwd_fp, fp);
        assert_eq!(claims.role, UserRole::Admin);
    }

    #[test]
    fn ssrf_guard_blocks_loopback_unless_allowed() {
        assert!(validate_remote_url("http://127.0.0.1:8080/feed.xml", false).is_err());
        assert!(validate_remote_url("http://localhost/feed.xml", false).is_err());
        assert!(validate_remote_url("http://127.0.0.1:8080/feed.xml", true).is_ok());
        assert!(validate_remote_url("https://example.com/rss.xml", false).is_ok());
    }

    #[test]
    fn media_proxy_signer_verifies_and_rewrites_images() {
        let signer = MediaProxySigner::new("super-secret-server-key");
        let (sig, encoded) = signer.sign_url("https://cdn.example.com/a.png");
        let decoded = signer.verify_and_decode(&sig, &encoded).unwrap();
        assert_eq!(decoded, "https://cdn.example.com/a.png");
        assert!(signer.verify_and_decode("tampered", &encoded).is_err());

        let rewritten = signer
            .rewrite_html_images(r#"<p><img src="https://cdn.example.com/a.png" alt="a"></p>"#);
        assert!(rewritten.contains("/api/v1/proxy/"));
        assert!(!rewritten.contains("https://cdn.example.com/a.png"));
    }
}
