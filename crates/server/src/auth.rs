//! Authentication REST handlers: Google OAuth2/OIDC with tokeninfo
//! verification, one-click Dev/Sandbox mock mode, guest sessions, and
//! profile/logout endpoints (`SPEC.md` §5.2).

use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::Json;
use green_tech_protocol::AuthConfigDto;
use green_tech_protocol::AuthSessionDto;
use green_tech_protocol::ProfileResponseDto;
use serde_json::json;

use crate::db::DbError;
use crate::state::AppState;

/// Extracts the session token from `Authorization: Bearer <token>` or the
/// `x-session-token` header.
pub fn extract_session_token(headers: &HeaderMap) -> Option<String> {
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        if let Some(token) = auth.strip_prefix("Bearer ").map(str::trim) {
            if !token.is_empty() {
                return Some(token.to_string());
            }
        }
    }
    headers
        .get("x-session-token")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
}

fn err(status: StatusCode, message: &str) -> (StatusCode, Json<serde_json::Value>) {
    (status, Json(json!({ "error": message })))
}

/// Maps a persistence error to its HTTP status (`DbError` contract).
fn db_err(e: DbError) -> (StatusCode, Json<serde_json::Value>) {
    match e {
        DbError::BadRequest(_) => err(StatusCode::BAD_REQUEST, &e.to_string()),
        DbError::Internal(_) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// `GET /api/auth/config` — tells the client which sign-in mode is active.
pub async fn auth_config_handler(State(state): State<AppState>) -> Json<AuthConfigDto> {
    Json(AuthConfigDto {
        google_client_id: state.config.google_client_id.clone(),
        mock_google_enabled: state.config.google_client_id.is_none(),
    })
}

/// `POST /api/auth/guest` — instant guest session (optional display name).
pub async fn guest_login_handler(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> Result<Json<AuthSessionDto>, (StatusCode, Json<serde_json::Value>)> {
    let display_name = body
        .as_ref()
        .and_then(|Json(v)| v.get("display_name"))
        .and_then(|v| v.as_str());
    let session = state
        .db
        .create_guest_user(display_name)
        .map_err(db_err)?;
    Ok(Json(session))
}

/// Result of verifying a Google ID token: the OIDC identity claims we need.
struct GoogleIdentity {
    sub: String,
    email: String,
    name: String,
    picture: Option<String>,
}

/// Verifies a Google ID token via the `oauth2.googleapis.com/tokeninfo`
/// endpoint, checking `aud` against our client id (`SPEC.md` §5.2.2).
async fn verify_google_id_token(client_id: &str, credential: &str) -> Option<GoogleIdentity> {
    let url = format!(
        "https://oauth2.googleapis.com/tokeninfo?id_token={}",
        urlencoding_lite(credential)
    );
    let resp = reqwest::get(&url).await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let info: serde_json::Value = resp.json().await.ok()?;
    if info.get("aud")?.as_str()? != client_id {
        return None;
    }
    Some(GoogleIdentity {
        sub: info.get("sub")?.as_str()?.to_string(),
        email: info
            .get("email")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown@gmail.com")
            .to_string(),
        name: info
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Eco Hero")
            .to_string(),
        picture: info
            .get("picture")
            .and_then(|v| v.as_str())
            .map(String::from),
    })
}

/// Percent-encodes the few characters that may appear in a JWT but are not
/// URL-safe, without pulling in an extra crate.
fn urlencoding_lite(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'+' | b'=' | b'&' | b'%' | b'?' | b'#' => out.push_str(&format!("%{b:02X}")),
            _ => out.push(b as char),
        }
    }
    out
}

/// `POST /api/auth/google` — real OIDC mode (`credential`) when configured
/// (mock login strictly disabled then), otherwise Dev/Sandbox mock mode
/// (`mock_email` / `mock_name`). Guest-to-Google linking rides on
/// `link_session_token` or the session header.
pub async fn google_login_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<AuthSessionDto>, (StatusCode, Json<serde_json::Value>)> {
    let link_token = payload
        .get("link_session_token")
        .and_then(|v| v.as_str())
        .map(String::from)
        .or_else(|| extract_session_token(&headers));

    let identity = match state.config.google_client_id.as_deref() {
        // Real OIDC mode: a `credential` is mandatory; missing or unverified
        // credentials are rejected (never fall back to the mock identity).
        Some(client_id) => {
            let credential = payload
                .get("credential")
                .and_then(|v| v.as_str())
                .filter(|c| !c.trim().is_empty())
                .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing credential"))?;
            verify_google_id_token(client_id, credential)
                .await
                .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "invalid google id token"))?
        }
        // Dev/Sandbox mock Google sign-in (only when no client id is set).
        None => GoogleIdentity {
            sub: format!(
                "google-mock:{}",
                payload
                    .get("mock_email")
                    .and_then(|v| v.as_str())
                    .unwrap_or("eco.hero@gmail.com")
                    .to_lowercase()
            ),
            email: payload
                .get("mock_email")
                .and_then(|v| v.as_str())
                .unwrap_or("eco.hero@gmail.com")
                .to_string(),
            name: payload
                .get("mock_name")
                .and_then(|v| v.as_str())
                .unwrap_or("Eco Hero")
                .to_string(),
            picture: None,
        },
    };

    let session = state
        .db
        .upsert_google_user(
            &identity.sub,
            &identity.email,
            &identity.name,
            identity.picture.as_deref(),
            link_token.as_deref(),
        )
        .map_err(db_err)?;
    Ok(Json(session))
}

/// `GET /api/profile` — session user + profile + recent transactions.
pub async fn profile_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ProfileResponseDto>, (StatusCode, Json<serde_json::Value>)> {
    let token = extract_session_token(&headers)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing session token"))?;
    let response = state
        .db
        .get_profile_response(&token)
        .map_err(db_err)?;
    response
        .map(Json)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "invalid session token"))
}

/// `POST /api/auth/logout` — deletes the session row.
pub async fn logout_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let token = extract_session_token(&headers)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing session token"))?;
    state
        .db
        .logout_session(&token)
        .map_err(db_err)?;
    Ok(Json(json!({ "ok": true })))
}
