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
use crate::state::AppState;

fn err(status: StatusCode, message: &str) -> (StatusCode, Json<serde_json::Value>) {
    (status, Json(json!({ "error": message })))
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
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e))?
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
    let (token, user_id, _user) = require_user(&state, &headers)?;
    let sku = get_sku(&req.sku).ok_or_else(|| {
        err(
            StatusCode::BAD_REQUEST,
            &format!("unknown sku: {}", req.sku),
        )
    })?;

    // Real Stripe mode: hand back a hosted Checkout URL for the client to open.
    if state.config.stripe_secret_key.is_some() && req.payment_method == PaymentMethod::Stripe {
        let checkout_url = format!(
            "{}/api/shop/stripe-start?sku={}&idem_key={}",
            state.config.public_base_url, req.sku, req.idem_key
        );
        return Ok(Json(CheckoutResponse::CheckoutUrl {
            sku: req.sku,
            checkout_url,
        }));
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
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e))?
    {
        Ok(completed) => {
            // Push the new wallet + cosmetics into the live arena entity, if any.
            if let Ok(Some((_, profile))) = state.db.get_session_user(&token) {
                state.sync_user_credits(user_id, profile.carbon_credits);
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
/// using HMAC-SHA256 with the webhook signing secret.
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
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e))?
    {
        Ok(CheckoutResponse::Completed {
            credits_granted, ..
        }) => Ok(Json(json!({
            "fulfilled": true,
            "credits_granted": credits_granted
        }))),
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
        .map_err(|e| err(StatusCode::BAD_REQUEST, &e))?;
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
        .map_err(|e| err(StatusCode::BAD_REQUEST, &e))?;
    state.sync_user_cosmetics(user_id, profile.equipped_cosmetics.clone());
    state.sync_user_credits(user_id, profile.carbon_credits);
    Ok(Json(profile))
}
