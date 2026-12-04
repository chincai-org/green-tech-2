//! Green Tech 2: Eco-Wars — Axum router, static client serving, and the
//! Phase 3 integration test suite (`cargo test -p green-tech-server`).

pub mod almanac;
pub mod auth;
pub mod db;
pub mod director;
pub mod shop;
pub mod state;
pub mod ws;

use axum::http::{header, HeaderValue};
use axum::middleware::{self, Next};
use axum::routing::get;
use axum::routing::post;
use axum::Json;
use axum::Router;
use serde_json::json;
use state::AppState;

/// Default HTTP port when `PORT` is unset.
pub const DEFAULT_PORT: u16 = 3000;

/// Forces every response (HTML, JS, CSS, assets) to bypass browser caching
/// so a deploy is never served stale from disk cache.
async fn no_store_cache_control(
    req: axum::extract::Request,
    next: Next,
) -> axum::response::Response {
    let mut res = next.run(req).await;
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store, no-cache, must-revalidate"),
    );
    res
}

/// Builds the full application router (`/ws`, `/api/*`, static `client/`).
pub fn build_router(state: AppState) -> Router {
    let mut router = Router::new()
        .route("/ws", get(ws::ws_handler))
        .route(
            "/api/health",
            get(|| async { Json(json!({ "status": "ok" })) }),
        )
        .route("/api/auth/config", get(auth::auth_config_handler))
        .route("/api/auth/guest", post(auth::guest_login_handler))
        .route("/api/auth/google", post(auth::google_login_handler))
        .route("/api/auth/logout", post(auth::logout_handler))
        .route("/api/profile", get(auth::profile_handler))
        .route("/api/shop/catalog", get(shop::catalog_handler))
        .route("/api/shop/checkout", post(shop::checkout_handler))
        .route("/api/shop/sandbox-complete", post(shop::checkout_handler))
        .route("/api/shop/equip", post(shop::equip_handler))
        .route(
            "/api/shop/battle-pass/claim",
            post(shop::claim_battle_pass_handler),
        )
        .route("/api/webhook/stripe", post(shop::stripe_webhook_handler))
        .route("/api/almanac", get(almanac_handler))
        .route("/api/ratings", get(ratings_handler))
        .fallback_service(tower_http::services::ServeDir::new(
            &state.config.client_dir,
        ));
    // Dev-only Director Mode surface (mounted solely under GT2_DEV_TEST=1;
    // the handler re-checks the env itself as defense in depth).
    if std::env::var("GT2_DEV_TEST")
        .map(|v| v == "1")
        .unwrap_or(false)
    {
        router =
            router.route("/api/dev/director", post(director::dev_director_handler));
    }
    router
        .layer(middleware::from_fn(no_store_cache_control))
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(state)
}

async fn almanac_handler(
    axum::extract::State(state): axum::extract::State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<axum::Json<almanac::AlmanacResponse>, (axum::http::StatusCode, axum::Json<serde_json::Value>)> {
    let token = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            (
                axum::http::StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({ "error": "missing session token" })),
            )
        })?;
    let mut resp = state.db.get_almanac_response(token).map_err(|e| {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(serde_json::json!({ "error": e.to_string() })),
        )
    })?;
    let Some(resp) = resp.as_mut() else {
        return Err((
            axum::http::StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({ "error": "invalid session token" })),
        ));
    };
    // Live discovery visibility (07 §5): merge this user's in-match
    // accumulation (entries + secret badges earned this match) into the
    // SQLite-backed response so the Almanac reflects discoveries
    // IMMEDIATELY, without waiting for the disconnect flush.
    if let Ok(uid) = state.db.get_session_user_id(token) {
        if let (Some(uid), Ok(live)) = (uid, state.match_discoveries.lock()) {
            live.merge_live_into_response(uid, resp);
        }
    }
    Ok(axum::Json(resp.clone()))
}

async fn ratings_handler(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<axum::Json<almanac::RatingsResponse>, (axum::http::StatusCode, axum::Json<serde_json::Value>)> {
    let resp = state.db.get_ratings_response(25).map_err(|e| {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(serde_json::json!({ "error": e.to_string() })),
        )
    })?;
    Ok(axum::Json(resp))
}

// ---------------------------------------------------------------------------
// Phase 3 integration tests (SPEC.md §6.3): auth/ledger/WS round-trip.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use futures_util::SinkExt;
    use futures_util::StreamExt;
    use green_tech_protocol::ServerMsg;
    use tokio_tungstenite::connect_async;
    use tokio_tungstenite::tungstenite::Message;

    use super::*;
    use crate::state::AppConfig;

    async fn test_setup() -> (Router, AppState) {
        let db = db::Database::open_in_memory().expect("in-memory db");
        let state = AppState::new(db, AppConfig::for_test());
        let router = build_router(state.clone());
        ws::spawn_simulation_loop(state.clone());
        (router, state)
    }

    async fn post_json(
        router: &Router,
        uri: &str,
        body: serde_json::Value,
    ) -> (u16, serde_json::Value) {
        post_json_auth(router, uri, body, None).await
    }

    async fn post_json_auth(
        router: &Router,
        uri: &str,
        body: serde_json::Value,
        token: Option<&str>,
    ) -> (u16, serde_json::Value) {
        let mut builder = axum::http::Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json");
        if let Some(tok) = token {
            builder = builder.header("authorization", format!("Bearer {tok}"));
        }
        let res = tower::ServiceExt::oneshot(
            router.clone(),
            builder
                .body(axum::body::Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
        let status = res.status().as_u16();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let json = serde_json::from_slice(&bytes).unwrap_or(json!(null));
        (status, json)
    }

    async fn get_profile(router: &Router, token: &str) -> (u16, serde_json::Value) {
        let res = tower::ServiceExt::oneshot(
            router.clone(),
            axum::http::Request::builder()
                .method("GET")
                .uri("/api/profile")
                .header("authorization", format!("Bearer {token}"))
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
        let status = res.status().as_u16();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let json = serde_json::from_slice(&bytes).unwrap_or(json!(null));
        (status, json)
    }

    /// Guest creation -> earning credits & a cosmetic -> guest-to-Google
    /// account upgrade preserving credits + cosmetics (SPEC.md §6.3.1).
    #[tokio::test]
    async fn test_google_oauth_and_guest_upgrade() {
        let (router, _state) = test_setup().await;

        // Guest login.
        let (status, guest) = post_json(&router, "/api/auth/guest", json!({})).await;
        assert_eq!(status, 200, "guest login: {guest}");
        let token = guest["session_token"].as_str().unwrap().to_string();
        assert!(guest["user"]["is_guest"].as_bool().unwrap());

        // Earn credits with a sandbox Credit pack purchase.
        let (status, pack) = post_json_auth(
            &router,
            "/api/shop/checkout",
            json!({
                "sku": "credits_pack_1000",
                "idem_key": "guest-upgrade-pack-1",
                "payment_method": "sandbox_card",
                "card_number": "4242424242424242"
            }),
            Some(&token),
        )
        .await;
        assert_eq!(status, 200, "credit pack purchase: {pack}");

        // Buy a cosmetic skin.
        let (status, skin) = post_json_auth(
            &router,
            "/api/shop/checkout",
            json!({
                "sku": "skin_solar_knight",
                "idem_key": "guest-upgrade-skin-1",
                "payment_method": "sandbox_card",
                "card_number": "4242424242424242"
            }),
            Some(&token),
        )
        .await;
        assert_eq!(status, 200, "skin purchase: {skin}");

        let (status, before) = get_profile(&router, &token).await;
        assert_eq!(status, 200);
        let credits_before = before["profile"]["carbon_credits"].as_u64().unwrap();
        let owned_before: Vec<String> = before["profile"]["owned_cosmetics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        assert!(owned_before.contains(&"skin_solar_knight".to_string()));
        assert!(
            credits_before > 150,
            "guest earned credits: {credits_before}"
        );

        // Guest-to-Google upgrade via link_session_token.
        let (status, upgraded) = post_json(
            &router,
            "/api/auth/google",
            json!({
                "mock_email": "eco.hero@gmail.com",
                "mock_name": "Eco Hero",
                "link_session_token": token
            }),
        )
        .await;
        assert_eq!(status, 200, "google upgrade: {upgraded}");
        assert_eq!(upgraded["user"]["is_guest"], false);
        assert!(upgraded["user"]["google_sub"]
            .as_str()
            .unwrap()
            .starts_with("google-mock:"));

        // Credits + cosmetics preserved after the upgrade.
        let google_token = upgraded["session_token"].as_str().unwrap().to_string();
        let (status, after) = get_profile(&router, &google_token).await;
        assert_eq!(status, 200);
        assert_eq!(
            after["profile"]["carbon_credits"].as_u64().unwrap(),
            credits_before,
            "credits preserved across upgrade"
        );
        let owned_after: Vec<String> = after["profile"]["owned_cosmetics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        assert!(owned_after.contains(&"skin_solar_knight".to_string()));
    }

    /// Sandbox purchases, idempotency replay (single grant), card decline,
    /// and equipping cosmetics (SPEC.md §6.3.2).
    #[tokio::test]
    async fn test_shop_idempotency_and_decline() {
        let (router, _state) = test_setup().await;

        // Logged-in buyer.
        let (_, guest) = post_json(&router, "/api/auth/guest", json!({})).await;
        let token = guest["session_token"].as_str().unwrap().to_string();

        // Buy supporter_pass + a skin with the success test card.
        let purchases = [
            ("supporter_pass", "idem-supporter-pass-1"),
            ("skin_solar_knight", "idem-skin-solar-knight-1"),
        ];
        for (sku, idem) in purchases {
            let body = json!({
                "sku": sku,
                "idem_key": idem,
                "payment_method": "sandbox_card",
                "card_number": "4242424242424242"
            });
            let (status, first) =
                post_json_auth(&router, "/api/shop/checkout", body.clone(), Some(&token)).await;
            assert_eq!(status, 200, "purchase {sku}: {first}");

            // Idempotency: replay the exact same idem_key -> granted ONCE.
            let (status, replay) =
                post_json_auth(&router, "/api/shop/checkout", body, Some(&token)).await;
            assert_eq!(status, 200, "replay {sku}: {replay}");
        }

        let (status, profile) = get_profile(&router, &token).await;
        assert_eq!(status, 200);
        let owned: Vec<String> = profile["profile"]["owned_cosmetics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        assert_eq!(
            owned.iter().filter(|s| *s == "skin_solar_knight").count(),
            1,
            "idempotent replay must not double-grant"
        );
        assert!(
            profile["profile"]["supporter_pass"].as_bool().unwrap(),
            "supporter pass entitlement"
        );

        // Declined card -> HTTP 402 + structured "card_declined".
        let (status, decline) = post_json_auth(
            &router,
            "/api/shop/checkout",
            json!({
                "sku": "skin_solar_knight",
                "idem_key": "idem-declined-card-1",
                "payment_method": "sandbox_card",
                "card_number": "4000000000000002"
            }),
            Some(&token),
        )
        .await;
        assert_eq!(status, 402, "decline: {decline}");
        assert_eq!(decline["error"].as_str().unwrap(), "card_declined");

        // Equip the owned skin into the equipped loadout.
        let (status, equip) = post_json_auth(
            &router,
            "/api/shop/equip",
            json!({
                "category": "skin",
                "item_id": "skin_solar_knight"
            }),
            Some(&token),
        )
        .await;
        assert_eq!(status, 200, "equip: {equip}");
        let (status, after) = get_profile(&router, &token).await;
        assert_eq!(status, 200);
        assert_eq!(
            after["profile"]["equipped_cosmetics"]["skin"]
                .as_str()
                .unwrap(),
            "skin_solar_knight"
        );
    }

    /// Live `/ws` gameplay loop: Join -> Input -> PlaceStructure ->
    /// PrimaryAction -> BuyTechPip, asserting Welcome + Snapshot frames
    /// (SPEC.md §6.3.3).
    #[tokio::test]
    async fn test_websocket_gameplay_loop() {
        let (_router, state) = test_setup().await;
        let router = build_router(state.clone());
        ws::spawn_simulation_loop(state.clone());

        // Bind on an ephemeral port.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, router.into_make_service()).await;
        });

        let (mut ws, _resp) = connect_async(format!("ws://{addr}/ws")).await.unwrap();

        // Join the arena (guest, no session token) with a hostile display
        // name: HTML-injection characters must be stripped and the length
        // must be capped at 24 chars (falling back to "Sprout" when empty).
        const MALICIOUS_NAME: &str = "  <script>alert('x&y')\"'</script>AAAAABBBBBCCCCCDDDDDEEEEE  ";
        let join = ClientMsgJson::join(MALICIOUS_NAME, None);
        ws.send(Message::Text(join.clone().into())).await.unwrap();

        // Expect the Welcome handshake frame.
        let welcome = read_server_msg(&mut ws).await;
        let first_player_id = match &welcome {
            ServerMsg::Welcome {
                grid_width,
                grid_height,
                tick_rate,
                player_id,
                ..
            } => {
                assert_eq!(*grid_width, green_tech_protocol::GRID_WIDTH);
                assert_eq!(*grid_height, green_tech_protocol::GRID_HEIGHT);
                assert_eq!(*tick_rate, 30);
                *player_id
            }
            other => panic!("expected Welcome, got {other:?}"),
        };

        // The world-stored display name must be the sanitized form: HTML
        // chars stripped, trimmed, and capped at 24 chars (with no fallback
        // since content remains after sanitization).
        let sanitized_name = {
            let world = state.world.lock().unwrap();
            world
                .players()
                .get(&first_player_id)
                .map(|p| p.display_name.clone())
                .unwrap_or_default()
        };
        assert_eq!(
            sanitized_name,
            "scriptalert(xy)/scriptAA",
            "display_name must be HTML-stripped, trimmed, and capped at 24 chars"
        );
        assert!(
            sanitized_name.chars().count() <= 24,
            "sanitized display_name must not exceed 24 chars"
        );

        // An empty (whitespace-only) name must fall back to "Sprout".
        // (Run after the duplicate-Join assertions so the human-player count
        // stays at 1 when it is checked.)
        let fallback_probe = async {
            let (mut ws2, _resp) =
                connect_async(format!("ws://{addr}/ws")).await.unwrap();
            ws2.send(Message::Text(ClientMsgJson::join("   ", None).into()))
                .await
                .unwrap();
            let welcome2 = read_server_msg(&mut ws2).await;
            let second_player_id = match welcome2 {
                ServerMsg::Welcome { player_id, .. } => player_id,
                other => panic!("expected Welcome, got {other:?}"),
            };
            let fallback_name = {
                let world = state.world.lock().unwrap();
                world
                    .players()
                    .get(&second_player_id)
                    .map(|p| p.display_name.clone())
                    .unwrap_or_default()
            };
            let _ = ws2.close(None).await;
            fallback_name
        };

        // A duplicate Join on the SAME socket must be ignored: it must not
        // spawn a second player/entity/sender. The only observable frames
        // remain snapshots/radar addressed to the ORIGINAL player id.
        ws.send(Message::Text(join.into())).await.unwrap();
        let human_players_after_dup = state
            .world
            .lock()
            .map(|w| {
                let human = w
                    .players()
                    .values()
                    .filter(|p| !p.is_bot)
                    .count();
                // All outbound senders must still address the first player id.
                let sender_ids_ok = state
                    .client_senders
                    .lock()
                    .map(|m| m.keys().all(|&pid| pid == first_player_id))
                    .unwrap_or(false);
                (human, sender_ids_ok)
            })
            .unwrap_or((usize::MAX, false));
        let (human_players, senders_address_first) = human_players_after_dup;
        assert_eq!(
            human_players, 1,
            "duplicate Join must not create a second player"
        );
        assert!(
            senders_address_first,
            "duplicate Join must not leak a sender for a second player"
        );

        // Now verify the whitespace-only fallback name via the deferred probe.
        let fallback_name = fallback_probe.await;
        assert_eq!(fallback_name, "Sprout", "empty name falls back to Sprout");

        // Movement input.
        ws.send(Message::Text(
            ClientMsgJson::input(1, 0.5, -0.5, false, 0.0).into(),
        ))
        .await
        .unwrap();

        // Place a sapling.
        ws.send(Message::Text(
            ClientMsgJson::place_structure(green_tech_protocol::HotbarSlot::Slot1Sapling, 100, 100)
                .into(),
        ))
        .await
        .unwrap();

        // Chop / melee toward the placed sapling tile.
        ws.send(Message::Text(
            ClientMsgJson::primary_action(100.0 * 64.0, 100.0 * 64.0).into(),
        ))
        .await
        .unwrap();

        // Buy a GROVE tech pip.
        ws.send(Message::Text(
            ClientMsgJson::buy_tech_pip(green_tech_protocol::TechBranch::Grove).into(),
        ))
        .await
        .unwrap();

        // A Snapshot frame must arrive from the 30 TPS loop within a deadline.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut got_snapshot = false;
        while std::time::Instant::now() < deadline && !got_snapshot {
            match tokio::time::timeout(std::time::Duration::from_secs(5), read_server_msg(&mut ws))
                .await
            {
                Ok(ServerMsg::Snapshot { .. }) => got_snapshot = true,
                Ok(_) => continue,
                Err(_) => panic!("timed out waiting for Snapshot"),
            }
        }
        assert!(got_snapshot, "expected a Snapshot frame from the sim loop");

        let _ = ws.close(None).await;
        server.abort();
    }

    /// When `GOOGLE_CLIENT_ID` is configured, mock Google login is strictly
    /// disabled: a payload with `mock_email`/`mock_name` (no credential)
    /// returns 401 instead of falling back to a mock identity.
    #[tokio::test]
    async fn test_mock_google_login_rejected_when_client_id_set() {
        let db = db::Database::open_in_memory().expect("in-memory db");
        let mut config = AppConfig::for_test();
        config.google_client_id = Some("real-client-id.apps.googleusercontent.com".to_string());
        let state = AppState::new(db, config);
        let router = build_router(state.clone());

        // No credential at all -> 401, never a mock session.
        let (status, body) = post_json(
            &router,
            "/api/auth/google",
            json!({
                "mock_email": "attacker@gmail.com",
                "mock_name": "Not Real"
            }),
        )
        .await;
        assert_eq!(
            status, 401,
            "mock login must be rejected when google_client_id is set: {body}"
        );

        // Empty-string credential -> 401 as well.
        let (status, body) = post_json(
            &router,
            "/api/auth/google",
            json!({
                "credential": "",
                "mock_email": "attacker@gmail.com"
            }),
        )
        .await;
        assert_eq!(status, 401, "empty credential rejected: {body}");

        // A non-empty but invalid credential fails verification (401), not a
        // mock fallback. `verify_google_id_token` hits the network; the fake
        // token is rejected there (aud mismatch / bad request).
        let (status, body) = post_json(
            &router,
            "/api/auth/google",
            json!({
                "credential": "fake-id-token",
                "mock_email": "attacker@gmail.com"
            }),
        )
        .await;
        assert_eq!(status, 401, "invalid credential rejected: {body}");
    }

    /// Hardening rejections surface as HTTP 400: equipping a cosmetic into
    /// the wrong category slot and claiming a battle pass tier without
    /// enough battle pass XP are client errors, not server faults.
    #[tokio::test]
    async fn test_bad_request_rejections_for_equip_mismatch_and_battle_pass_xp() {
        let (router, _state) = test_setup().await;

        let (_, guest) = post_json(&router, "/api/auth/guest", json!({})).await;
        let token = guest["session_token"].as_str().unwrap().to_string();

        // Buy the battle pass (premium unlocked) and a skin.
        for (sku, idem) in [
            ("battle_pass_s1", "idem-bp-hardening-1"),
            ("skin_daisy", "idem-skin-hardening-1"),
        ] {
            let (status, body) = post_json_auth(
                &router,
                "/api/shop/checkout",
                json!({
                    "sku": sku,
                    "idem_key": idem,
                    "payment_method": "sandbox_card",
                    "card_number": "4242424242424242"
                }),
                Some(&token),
            )
            .await;
            assert_eq!(status, 200, "purchase {sku}: {body}");
        }

        // Owned skin, but the wrong slot: 400 with a mismatch error.
        let (status, body) = post_json_auth(
            &router,
            "/api/shop/equip",
            json!({ "category": "tree", "item_id": "skin_daisy" }),
            Some(&token),
        )
        .await;
        assert_eq!(status, 400, "equip mismatch must be 400: {body}");
        assert!(body["error"].as_str().unwrap().contains("does not match"));

        // Matching slot still works.
        let (status, _) = post_json_auth(
            &router,
            "/api/shop/equip",
            json!({ "category": "skin", "item_id": "skin_daisy" }),
            Some(&token),
        )
        .await;
        assert_eq!(status, 200);

        // Battle pass premium held but zero battle pass XP: claim is 400.
        let (status, body) = post_json_auth(
            &router,
            "/api/shop/battle-pass/claim",
            json!({ "tier": 1 }),
            Some(&token),
        )
        .await;
        assert_eq!(status, 400, "tier claim without XP must be 400: {body}");
        assert_eq!(body["error"].as_str().unwrap(), "insufficient battle pass XP");
    }

    /// JSON-text helpers building raw `ClientMsg` wire payloads.
    struct ClientMsgJson;
    impl ClientMsgJson {
        fn join(display_name: &str, session_token: Option<&str>) -> String {
            serde_json::to_string(&green_tech_protocol::ClientMsg::Join {
                display_name: display_name.to_string(),
                session_token: session_token.map(str::to_string),
                features: Vec::new(),
            })
            .unwrap()
        }
        fn input(seq: u32, mx: f32, my: f32, sprint: bool, aim: f32) -> String {
            serde_json::to_string(&green_tech_protocol::ClientMsg::Input {
                seq,
                move_x: mx,
                move_y: my,
                sprint,
                aim_angle: aim,
            })
            .unwrap()
        }
        fn place_structure(
            slot: green_tech_protocol::HotbarSlot,
            tile_x: u16,
            tile_y: u16,
        ) -> String {
            serde_json::to_string(&green_tech_protocol::ClientMsg::PlaceStructure {
                slot,
                tile_x,
                tile_y,
            })
            .unwrap()
        }
        fn primary_action(world_x: f32, world_y: f32) -> String {
            serde_json::to_string(&green_tech_protocol::ClientMsg::PrimaryAction {
                world_x,
                world_y,
            })
            .unwrap()
        }
        fn buy_tech_pip(branch: green_tech_protocol::TechBranch) -> String {
            serde_json::to_string(&green_tech_protocol::ClientMsg::BuyTechPip { branch }).unwrap()
        }
    }

    async fn read_server_msg(
        ws: &mut tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
        >,
    ) -> ServerMsg {
        while let Some(Ok(msg)) = ws.next().await {
            if let Message::Text(t) = msg {
                if let Ok(m) = serde_json::from_str::<ServerMsg>(&t) {
                    return m;
                }
            }
        }
        panic!("socket closed before a ServerMsg arrived");
    }
}
