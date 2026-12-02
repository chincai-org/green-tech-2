//! In-game store REST handlers: catalog, idempotent checkout (Stripe, Sandbox
//! test cards, Carbon Credits), Stripe webhook with HMAC-SHA256 raw-body
//! signature verification, cosmetic equip, and battle pass tier claims
//! (`SPEC.md` §5.3).

use axum::body::Bytes;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::Json;
use green_tech_protocol::get_sku;
use green_tech_protocol::CheckoutRequest;
use green_tech_protocol::CheckoutResponse;
use green_tech_protocol::EquipRequest;
use green_tech_protocol::PaymentMethod;
use green_tech_protocol::ProfileDto;
use green_tech_protocol::ShopCatalogDto;
use green_tech_protocol::UserDto;
use hmac::Hmac;
use hmac::Mac;
use serde_json::json;
use sha2::Sha256;

use crate::auth::extract_session_token;
use crate::db::DbError;
use crate::state::AppState;

fn err(status: StatusCode, message: &str) -> (StatusCode, Json<serde_json::Value>) {
    (status, Json(json!({ "error": message })))
}

/// Maps a persistence error to its HTTP status: client rejections become
/// 400 BAD_REQUEST, internal failures 500 (`DbError` contract).
fn db_err(e: DbError) -> (StatusCode, Json<serde_json::Value>) {
    match e {
        DbError::BadRequest(_) => err(StatusCode::BAD_REQUEST, &e.to_string()),
        DbError::Internal(_) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// `GET /api/shop/catalog` — full static SKU catalog + battle pass track.
pub async fn catalog_handler() -> Json<ShopCatalogDto> {
    Json(green_tech_protocol::get_sku_catalog())
}

/// Resolves the authenticated user from request headers, returning the raw
/// session token alongside the DB user id.
fn require_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(String, i64, UserDto), (StatusCode, Json<serde_json::Value>)> {
    let token = extract_session_token(headers)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing session token"))?;
    let (user, _profile) = state
        .db
        .get_session_user(&token)
        .map_err(db_err)?
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "invalid session token"))?;
    Ok((token, user.id, user))
}

/// `POST /api/shop/checkout` — idempotent purchase. In real Stripe mode returns
/// a hosted Checkout redirect URL; in Sandbox mode fulfills instantly, honoring
/// the Stripe test-card decline numbers.
pub async fn checkout_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CheckoutRequest>,
) -> Result<Json<CheckoutResponse>, (StatusCode, Json<serde_json::Value>)> {
    let (_token, user_id, _user) = require_user(&state, &headers)?;
    let sku = get_sku(&req.sku).ok_or_else(|| {
        err(
            StatusCode::BAD_REQUEST,
            &format!("unknown sku: {}", req.sku),
        )
    })?;

    // Real Stripe mode: create a Stripe Checkout Session via REST API and
    // return its hosted checkout_url (`SPEC.md` §5.3).
    if let Some(secret) = state.config.stripe_secret_key.as_deref() {
        if req.payment_method == PaymentMethod::Stripe {
            let cents = sku.price_usd_cents.ok_or_else(|| {
                err(
                    StatusCode::BAD_REQUEST,
                    "credit-only SKU cannot use Stripe checkout",
                )
            })?;
            let success_url = format!("{}/?checkout=success", state.config.public_base_url);
            let cancel_url = format!("{}/?checkout=cancel", state.config.public_base_url);
            let params = [
                ("mode", "payment".to_string()),
                ("success_url", success_url),
                ("cancel_url", cancel_url),
                ("line_items[0][quantity]", "1".to_string()),
                ("line_items[0][price_data][currency]", "usd".to_string()),
                ("line_items[0][price_data][unit_amount]", cents.to_string()),
                (
                    "line_items[0][price_data][product_data][name]",
                    sku.display_name.to_string(),
                ),
                ("metadata[user_id]", user_id.to_string()),
                ("metadata[sku]", req.sku.clone()),
                ("metadata[idem_key]", req.idem_key.clone()),
            ];
            let resp = reqwest::Client::new()
                .post("https://api.stripe.com/v1/checkout/sessions")
                .bearer_auth(secret)
                .form(&params)
                .send()
                .await
                .map_err(|e| err(StatusCode::BAD_GATEWAY, &format!("stripe request: {e}")))?;
            if !resp.status().is_success() {
                return Err(err(StatusCode::BAD_GATEWAY, "stripe session creation failed"));
            }
            let body: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| err(StatusCode::BAD_GATEWAY, &format!("stripe json: {e}")))?;
            let checkout_url = body
                .get("url")
                .and_then(|v| v.as_str())
                .ok_or_else(|| err(StatusCode::BAD_GATEWAY, "stripe response missing url"))?
                .to_string();
            return Ok(Json(CheckoutResponse::CheckoutUrl {
                sku: req.sku,
                checkout_url,
            }));
        }
    }

    // Sandbox test cards: 4000 0000 0000 0002 (and any ...0002 suffix) decline.
    let card_digits = req
        .card_number
        .as_deref()
        .map(|c| c.replace([' ', '-'], ""))
        .unwrap_or_default();
    let card_declined = card_digits.len() >= 4
        && (card_digits == "4000000000000002" || card_digits.ends_with("0002"));

    let tx_type = if req.payment_method == PaymentMethod::Credits {
        "credit_purchase"
    } else {
        "sandbox_checkout"
    };

    match state
        .db
        .process_checkout(
            user_id,
            &req.sku,
            &req.idem_key,
            tx_type,
            sku.price_usd_cents.unwrap_or(0) as i64,
            card_declined,
        )
        .map_err(db_err)?
    {
        Ok(completed) => {
            // Push the new wallet + cosmetics into the live arena entity, if any.
            // The wallet sync only applies when this SKU changes Carbon
            // Credits (credit packs / credit purchases / credit-granting
            // passes): a pure USD cosmetic grant must never overwrite the
            // player's live in-match credits.
            let touches_credits = matches!(req.sku.as_str(), "credits_pack_1000" | "credits_pack_5000" | "supporter_pass" | "battle_pass_s1")
                || (req.payment_method == PaymentMethod::Credits);
            if touches_credits {
                if let Ok(profile) = state.db.get_profile(user_id) {
                    state.sync_user_credits(user_id, profile.carbon_credits);
                }
            }
            if let Ok(profile) = state.db.get_profile(user_id) {
                state.sync_user_cosmetics(user_id, profile.equipped_cosmetics);
            }
            Ok(Json(completed))
        }
        Err(decline) => Err((
            StatusCode::PAYMENT_REQUIRED,
            Json(serde_json::to_value(&decline).unwrap_or_else(|_| json!({}))),
        )),
    }
}

/// Verifies the `Stripe-Signature` header (`t=<ts>,v1=<hex>`) over the raw body
/// using HMAC-SHA256 with the webhook signing secret. Timestamp freshness is
/// enforced (replay window ±300 seconds) to block replayed captured events.
fn verify_stripe_signature(secret: &str, body: &[u8], header: &str) -> bool {
    let mut timestamp = String::new();
    let mut provided: Option<String> = None;
    for part in header.split(',') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("t=") {
            timestamp = v.to_string();
        } else if let Some(v) = part.strip_prefix("v1=") {
            provided = Some(v.to_string());
        }
    }
    let Some(provided) = provided else {
        return false;
    };
    // Freshness: reject stale or future-dated timestamps beyond the replay
    // window so a captured event cannot be replayed later.
    let now_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let Ok(t) = timestamp.parse::<i64>() else {
        return false;
    };
    if (now_unix - t).abs() > 300 {
        return false;
    }
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);
    let expected = hex::encode(mac.finalize().into_bytes());
    expected.len() == provided.len()
        && expected
            .as_bytes()
            .iter()
            .zip(provided.as_bytes())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
}

/// `POST /api/webhook/stripe` — verifies the raw-body HMAC-SHA256 signature and
/// fulfills `checkout.session.completed` events idempotently.
pub async fn stripe_webhook_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let secret_verified = if let Some(secret) = state.config.stripe_webhook_secret.as_deref() {
        let signature = headers
            .get("stripe-signature")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing stripe signature"))?;
        if !verify_stripe_signature(secret, &body, signature) {
            return Err(err(StatusCode::UNAUTHORIZED, "invalid stripe signature"));
        }
        true
    } else {
        false
    };
    let event: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "invalid json body"))?;
    let event_type = event.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if event_type != "checkout.session.completed" {
        return Ok(Json(json!({ "received": true, "type": event_type })));
    }
    let session = event
        .get("data")
        .and_then(|d| d.get("object"))
        .ok_or_else(|| err(StatusCode::BAD_REQUEST, "missing event object"))?;
    let metadata = session
        .get("metadata")
        .ok_or_else(|| err(StatusCode::BAD_REQUEST, "missing event metadata"))?;
    let user_id: i64 = metadata
        .get("user_id")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| err(StatusCode::BAD_REQUEST, "missing user_id metadata"))?;
    if !secret_verified {
        let (_token, authed_uid, _user) = require_user(&state, &headers)?;
        if authed_uid != user_id {
            return Err(err(StatusCode::FORBIDDEN, "webhook user_id mismatch"));
        }
    }
    let sku = metadata
        .get("sku")
        .and_then(|v| v.as_str())
        .ok_or_else(|| err(StatusCode::BAD_REQUEST, "missing sku metadata"))?;
    let idem_key = metadata
        .get("idem_key")
        .and_then(|v| v.as_str())
        .ok_or_else(|| err(StatusCode::BAD_REQUEST, "missing idem_key metadata"))?;
    let amount = session
        .get("amount_total")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    match state
        .db
        .process_checkout(user_id, sku, idem_key, "stripe_checkout", amount, false)
        .map_err(db_err)?
    {
        Ok(CheckoutResponse::Completed {
            credits_granted,
            ..
        }) => {
            // Only push the wallet into the live arena entity when this SKU
            // actually changes Carbon Credits: a pure USD cosmetic grant
            // must never overwrite the player's live in-match credits.
            let touches_credits = credits_granted > 0
                || matches!(
                    sku,
                    "supporter_pass" | "battle_pass_s1" | "credits_pack_1000"
                        | "credits_pack_5000"
                );
            if touches_credits {
                if let Ok(profile) = state.db.get_profile(user_id) {
                    state.sync_user_credits(user_id, profile.carbon_credits);
                }
            }
            Ok(Json(json!({
                "fulfilled": true,
                "credits_granted": credits_granted
            })))
        }
        Ok(_) => Ok(Json(json!({ "fulfilled": false }))),
        Err(decline) => Ok(Json(json!({ "fulfilled": false, "reason": decline.error }))),
    }
}

/// `POST /api/shop/equip` — equips an owned cosmetic into its slot and pushes
/// the change into the player's live arena entity.
pub async fn equip_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<EquipRequest>,
) -> Result<Json<ProfileDto>, (StatusCode, Json<serde_json::Value>)> {
    let (_token, user_id, _user) = require_user(&state, &headers)?;
    let profile = state
        .db
        .equip_cosmetic(user_id, req.category, &req.item_id)
        .map_err(db_err)?;
    state.sync_user_cosmetics(user_id, profile.equipped_cosmetics.clone());
    Ok(Json(profile))
}

/// `POST /api/shop/claim-battle-pass` — claims one premium tier reward.
pub async fn claim_battle_pass_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<ProfileDto>, (StatusCode, Json<serde_json::Value>)> {
    let (_token, user_id, _user) = require_user(&state, &headers)?;
    let tier: u8 = payload
        .get("tier")
        .and_then(|v| v.as_u64())
        .and_then(|t| u8::try_from(t).ok())
        .ok_or_else(|| err(StatusCode::BAD_REQUEST, "missing or invalid tier"))?;
    let profile = state
        .db
        .claim_battle_pass_tier(user_id, tier)
        .map_err(db_err)?;
    state.sync_user_cosmetics(user_id, profile.equipped_cosmetics.clone());
    state.sync_user_credits(user_id, profile.carbon_credits);
    Ok(Json(profile))
}

#[cfg(test)]
mod tests {
    use super::verify_stripe_signature;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn sign_for(secret: &str, ts: i64, body: &[u8]) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(ts.to_string().as_bytes());
        mac.update(b".");
        mac.update(body);
        let hex: String = mac
            .finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        format!("t={ts},v1={hex}")
    }

    #[test]
    fn stripe_signature_verifies_fresh_and_rejects_stale_or_tampered() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let secret = "whsec_test_secret";
        let body = br#"{"id":"evt_1","type":"checkout.session.completed"}"#;

        let fresh_sig = sign_for(secret, now, body);
        assert!(verify_stripe_signature(secret, body, &fresh_sig));

        // Stale > 300s must fail replay check.
        let stale_sig = sign_for(secret, now - 600, body);
        assert!(!verify_stripe_signature(secret, body, &stale_sig));

        // Tampered body must fail HMAC check.
        assert!(!verify_stripe_signature(secret, br#"{"tampered":true}"#, &fresh_sig));
    }
}

