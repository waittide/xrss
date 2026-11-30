use axum::extract::FromRequestParts;
use axum::http::header::{AUTHORIZATION, COOKIE};
use axum::http::request::Parts;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use xrss_core::DomainError;
use xrss_core::domain::user::User;

use crate::AppState;
use crate::error::ApiError;

pub const AUTH_COOKIE_NAME: &str = "xrss_token";

pub struct AuthUser(pub User);

pub struct AdminUser(pub User);

fn extract_cookie(parts: &Parts, name: &str) -> Option<String> {
    let raw = parts.headers.get(COOKIE)?.to_str().ok()?;
    for item in raw.split(';') {
        let trimmed = item.trim();
        if let Some((k, v)) = trimmed.split_once('=')
            && k.trim() == name
            && !v.trim().is_empty()
        {
            return Some(v.trim().to_string());
        }
    }
    None
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // 1. Miniflux X-Auth-Token header (API key)
        if let Some(api_key) = parts
            .headers
            .get("x-auth-token")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let user = state.auth.authenticate_api_key(api_key).await?;
            return Ok(AuthUser(user));
        }

        // 2. Authorization header (Bearer JWT or Basic auth)
        if let Some(auth_header) = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
        {
            if let Some(token) = auth_header
                .strip_prefix("Bearer ")
                .or_else(|| auth_header.strip_prefix("bearer "))
            {
                let user = state.auth.authenticate_jwt(token.trim()).await?;
                return Ok(AuthUser(user));
            }
            if let Some(encoded) = auth_header
                .strip_prefix("Basic ")
                .or_else(|| auth_header.strip_prefix("basic "))
            {
                let decoded = BASE64_STANDARD
                    .decode(encoded.trim())
                    .map_err(|_| DomainError::Unauthorized("invalid basic auth header".into()))?;
                let pair = String::from_utf8(decoded)
                    .map_err(|_| DomainError::Unauthorized("invalid basic auth utf-8".into()))?;
                let (username, password) = pair
                    .split_once(':')
                    .ok_or_else(|| DomainError::Unauthorized("invalid basic auth format".into()))?;
                let user = state.auth.authenticate_basic(username, password).await?;
                return Ok(AuthUser(user));
            }
        }

        // 3. Fallback cookie (Web SPA session)
        if let Some(cookie_token) = extract_cookie(parts, AUTH_COOKIE_NAME) {
            let user = state.auth.authenticate_jwt(&cookie_token).await?;
            return Ok(AuthUser(user));
        }

        Err(ApiError(DomainError::Unauthorized(
            "authentication required".into(),
        )))
    }
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let AuthUser(user) = AuthUser::from_request_parts(parts, state).await?;
        if !user.is_admin() {
            return Err(ApiError(DomainError::Forbidden(
                "administrator privileges required".into(),
            )));
        }
        Ok(AdminUser(user))
    }
}
