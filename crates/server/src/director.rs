//! The dev-only scripted Director HTTP surface: `POST /api/dev/director`
//! (QA staging for the Director Mode Audit, `.pi/extensions/director-mode.ts`).
//!
//! The route is only mounted (and the handler only ever acts) when
//! `GT2_DEV_TEST=1`, so none of this exists on a production deploy. The
//! handler resolves the acting human player, applies
//! [`green_tech_sim::director::DirectorCommand`]s through the single
//! authoritative `World::apply_director` path, and can seed Almanac
//! discoveries/trophies through the normal match-end flush so the hidden /
//! endgame layers (shrines, cryptids, relics, hybrids, climate, combo, and
//! the Almanac book) can be staged and screenshot-verified without a full
//! organic run.

use std::collections::HashMap;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use green_tech_protocol::PlayerId;
use green_tech_sim::director::{DirectorCommand, DirectorOutcome};
use serde::Deserialize;
use serde_json::json;

use crate::almanac::MatchDiscoveries;
use crate::state::AppState;

/// `GT2_DEV_TEST=1` gate: dev-only endpoints exist only when explicitly
/// armed (defense in depth — both the router mount and the handler check).
fn dev_test_enabled() -> bool {
    std::env::var("GT2_DEV_TEST")
        .map(|v| v == "1")
        .unwrap_or(false)
}

/// `POST /api/dev/director` request body. `commands` are raw
/// `serde_json::Value` objects in the wire shape of `DirectorCommand`
/// (`{ "type": "set_level", "level": 10 }`): any command whose type needs a
/// `player_id` may omit it (or pass `0`) and it is injected with the
/// resolved player before deserialization.
#[derive(Debug, Default, Deserialize)]
#[allow(dead_code)] // fields are read via the raw body in the handler
struct DirectorRequest {
    player_id: Option<PlayerId>,
    user_id: Option<i64>,
    commands: Option<Vec<serde_json::Value>>,
    seed_almanac: Option<SeedAlmanacReq>,
}

/// `seed_almanac`: pre-seed the Almanac book/trophies/counters for the
/// resolved user so the Almanac tab renders discovered/earned rows without
/// an organic run.
#[derive(Debug, Default, Deserialize)]
#[allow(dead_code)]
struct SeedAlmanacReq {
    entries: Option<Vec<String>>,
    trophies: Option<Vec<String>>,
    secret_trophies: Option<Vec<String>>,
    counters: Option<HashMap<String, i64>>,
}

/// Command types that never take a `player_id` (global world steering).
fn command_is_playerless(cmd_type: &str) -> bool {
    matches!(cmd_type, "set_climate" | "force_climate_event")
}

/// `POST /api/dev/director`: applies scripted director commands against
/// the authoritative world and (optionally) seeds the Almanac.
pub async fn dev_director_handler(
    State(state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> (StatusCode, Json<serde_json::Value>) {
    // Defense in depth: even if the route were somehow mounted, the
    // handler never acts outside GT2_DEV_TEST=1.
    if !dev_test_enabled() {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "not found" })),
        );
    }

    let req: DirectorRequest =
        serde_json::from_value(body).unwrap_or_default();

    // Resolve the acting player: explicit player_id (must be a live human),
    // else the user's mapped player, else the latest human in the arena.
    let (resolved_player, resolved_user) = {
        let Ok(world) = state.world.lock() else {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "world mutex poisoned" })),
            );
        };
        let by_pid = req.player_id.filter(|&pid| {
            world
                .players()
                .get(&pid)
                .map(|p| !p.is_bot)
                .unwrap_or(false)
        });
        let by_uid = req.user_id.and_then(|uid| {
            state
                .user_to_player
                .lock()
                .ok()
                .and_then(|m| m.get(&uid).copied())
        });
        let latest_human = world
            .players()
            .iter()
            .filter(|(_, p)| !p.is_bot)
            .last()
            .map(|(&pid, _)| pid);
        let player = if req.player_id.is_some() {
            // An explicit player_id must be a live human; an invalid one
            // resolves to no player (no silent latest-human fallback).
            by_pid
        } else {
            by_uid.or(latest_human)
        };
        let user = req.user_id.or_else(|| {
            player.and_then(|pid| {
                state
                    .player_to_user
                    .lock()
                    .ok()
                    .and_then(|m| m.get(&pid).copied())
            })
        });
        (player, user)
    };

    // Apply every command synchronously under the world lock. Commands
    // whose type expects a player_id but omit it (or send 0) are injected
    // with the resolved player so scripts stay terse.
    let mut outcomes: Vec<DirectorOutcome> = Vec::new();
    if let Some(commands) = req.commands {
        let Ok(mut world) = state.world.lock() else {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "world mutex poisoned" })),
            );
        };
        for mut cmd_value in commands {
            let cmd_type = cmd_value
                .get("type")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string();
            let needs_player = !command_is_playerless(&cmd_type);
            let missing_player = cmd_value
                .get("player_id")
                .map(|p| p.is_null() || p.as_u64() == Some(0))
                .unwrap_or(true);
            if needs_player && missing_player {
                match resolved_player {
                    Some(pid) => {
                        if let Some(obj) = cmd_value.as_object_mut() {
                            obj.insert(
                                "player_id".into(),
                                serde_json::Value::from(pid),
                            );
                        }
                    }
                    None => {
                        outcomes.clear();
                        return (
                            StatusCode::BAD_REQUEST,
                            Json(json!({
                                "error": "no human player to resolve player_id"
                            })),
                        );
                    }
                }
            }
            match serde_json::from_value::<DirectorCommand>(cmd_value) {
                Ok(cmd) => match world.apply_director(cmd) {
                    Ok(outcome) => outcomes.push(outcome),
                    Err(e) => {
                        outcomes.clear();
                        return (
                            StatusCode::BAD_REQUEST,
                            Json(json!({ "error": e })),
                        );
                    }
                },
                Err(e) => outcomes.push(DirectorOutcome {
                    summary: format!("invalid command: {e}"),
                    x: None,
                    y: None,
                }),
            }
        }
    }

    // Seed the Almanac (book entries, secret badges, counters, and explicit
    // trophies) through the normal match-end flush so the write-path
    // separation (05 §3.4) is preserved.
    let mut almanac_seeded = false;
    if let Some(seed) = req.seed_almanac {
        let Some(uid) = resolved_user else {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "no user_id for almanac seeding" })),
            );
        };
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        let mut m = MatchDiscoveries::new();
        for entry in seed.entries.unwrap_or_default() {
            m.discoveries.insert((uid, entry));
        }
        for slug in seed.secret_trophies.unwrap_or_default() {
            m.secret_quests.insert((uid, slug));
        }
        if let Some(counters) = seed.counters {
            let deltas = m.counters.entry(uid).or_default();
            for (key, value) in counters {
                if value >= 0 {
                    deltas.insert(key, value as u32);
                }
            }
        }
        let telemetry = match resolved_player {
            Some(pid) => match state.world.lock() {
                Ok(world) => build_match_telemetry(&world, pid),
                Err(_) => crate::almanac::MatchTelemetry {
                    placement_percentile: 0.5,
                    peak_combo_rank: 0,
                    carbon_earned: 0.0,
                    carbon_lost: 0.0,
                    credits_per_min: 0.0,
                    territory_score: 0.0,
                    objective_score: 0.0,
                    survival_integrity: 0.5,
                    peak_flow_speed: 0.0,
                    longest_chain: 0,
                    relics_stolen: 0,
                    bosses_redirected: 0,
                    kills: 0,
                    deaths: 0,
                },
            },
            None => crate::almanac::MatchTelemetry {
                placement_percentile: 0.5,
                peak_combo_rank: 0,
                carbon_earned: 0.0,
                carbon_lost: 0.0,
                credits_per_min: 0.0,
                territory_score: 0.0,
                objective_score: 0.0,
                survival_integrity: 0.5,
                peak_flow_speed: 0.0,
                longest_chain: 0,
                relics_stolen: 0,
                bosses_redirected: 0,
                kills: 0,
                deaths: 0,
            },
        };
        let match_key = format!("dev-director-{uid}-{now_ms}");
        let flush_ok = state
            .db
            .flush_match_end(&match_key, uid, now_ms, &m, &telemetry)
            .is_ok();
        // Explicit trophy ids (outside the match-stream feat set) are
        // granted directly through the almanac write lock.
        let mut trophy_ok = true;
        if let Some(trophies) = seed.trophies {
            if let Ok(conn) = state.db.lock_for_almanac() {
                for trophy in trophies {
                    let _ = conn
                        .execute(
                            "INSERT OR IGNORE INTO almanac_trophies \
                             (user_id, trophy_id, earned_at) VALUES (?1, ?2, ?3)",
                            rusqlite::params![uid, trophy, now_ms],
                        )
                        .map_err(|e| e.to_string());
                }
            } else {
                trophy_ok = false;
            }
        }
        almanac_seeded = flush_ok && trophy_ok;
    }

    (
        StatusCode::OK,
        Json(json!({
            "ok": true,
            "player_id": resolved_player,
            "user_id": resolved_user,
            "outcomes": outcomes,
            "almanac_seeded": almanac_seeded,
        })),
    )
}

/// Telemetry projection from the authoritative world state (the same
/// derivation as the disconnect flush, simplified for a dev-staged match).
fn build_match_telemetry(
    world: &green_tech_sim::World,
    player_id: PlayerId,
) -> crate::almanac::MatchTelemetry {
    use crate::almanac::MatchTelemetry;
    let Some(p) = world.player(player_id) else {
        return MatchTelemetry {
            placement_percentile: 0.5,
            peak_combo_rank: 0,
            carbon_earned: 0.0,
            carbon_lost: 0.0,
            credits_per_min: 0.0,
            territory_score: 0.0,
            objective_score: 0.0,
            survival_integrity: 0.5,
            peak_flow_speed: 0.0,
            longest_chain: 0,
            relics_stolen: 0,
            bosses_redirected: 0,
            kills: 0,
            deaths: 0,
        };
    };
    let mut scores: Vec<u32> = world
        .players()
        .values()
        .map(green_tech_sim::economy::eco_score)
        .collect();
    scores.sort_unstable();
    let my_score = green_tech_sim::economy::eco_score(p);
    let rank = scores.iter().filter(|&&s| s < my_score).count();
    let placement_percentile = if scores.len() > 1 {
        rank as f64 / (scores.len() - 1) as f64
    } else {
        1.0
    };
    let t = &p.heat.telemetry;
    let match_mins = (world.tick as f64 / 30.0 / 60.0).max(1.0);
    MatchTelemetry {
        placement_percentile,
        peak_combo_rank: t.peak_rank,
        carbon_earned: p.credits.max(0.0) as f64,
        carbon_lost: 0.0,
        credits_per_min: p.credits.max(0.0) as f64 / match_mins,
        territory_score: 0.0,
        objective_score: (t.bosses_redirected as f64 / 4.0).clamp(0.0, 1.0),
        survival_integrity: 1.0 / (1.0 + p.deaths as f64),
        peak_flow_speed: 0.0,
        longest_chain: t.longest_chain,
        relics_stolen: t.relics_stolen,
        bosses_redirected: t.bosses_redirected,
        kills: p.kills,
        deaths: p.deaths,
    }
}

// ---------------------------------------------------------------------------
// Dev-director tests (route gating + handler behavior).
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use serde_json::json;
    use tower::ServiceExt;

    use super::*;
    use crate::db::Database;
    use crate::state::{AppConfig, AppState};

    /// Isolated test-state guard: saves/restores `GT2_DEV_TEST` around each
    /// test body (env is process-global; other tests in this binary do not
    /// mount the dev route). Tests using it hold `ENV_LOCK` because env is
    /// shared across the parallel test threads.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    struct EnvGuard(Option<String>);
    impl EnvGuard {
        fn arm(value: Option<&str>) -> Self {
            let saved = std::env::var("GT2_DEV_TEST").ok();
            match value {
                Some(v) => std::env::set_var("GT2_DEV_TEST", v),
                None => std::env::remove_var("GT2_DEV_TEST"),
            }
            Self(saved)
        }
    }
    impl Drop for EnvGuard {
        fn drop(&mut self) {
            match self.0.take() {
                Some(v) => std::env::set_var("GT2_DEV_TEST", v),
                None => std::env::remove_var("GT2_DEV_TEST"),
            }
        }
    }

    fn test_state() -> AppState {
        let db = Database::open_in_memory().expect("in-memory db");
        AppState::new(db, AppConfig::for_test())
    }

    async fn post_director(
        state: AppState,
        body: serde_json::Value,
    ) -> (u16, serde_json::Value) {
        let res = ServiceExt::oneshot(
            build_test_router(state),
            Request::builder()
                .method("POST")
                .uri("/api/dev/director")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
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

    /// The public `build_router` shape with only the dev-director mount
    /// (mirrors the conditional `.route(...)` added to `build_router`).
    fn build_test_router(state: AppState) -> axum::Router {
        let mut router = axum::Router::<AppState>::new();
        if dev_test_enabled() {
            router =
                router.route("/api/dev/director", axum::routing::post(dev_director_handler));
        }
        router
            .with_state(state)
            .fallback(|| async { (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))) })
    }

    /// A guest user + a human player joined into the arena world, with the
    /// user <-> player maps wired (the resolution path the handler uses).
    fn state_with_human() -> (AppState, i64, PlayerId) {
        let state = test_state();
        let session = state
            .db
            .create_guest_user(Some("DirectorQA"))
            .expect("guest user");
        let uid = session.user.id;
        let (pid, _) = {
            let mut world = state.world.lock().unwrap();
            world.add_human_player(
                "DirectorQA".into(),
                100,
                Default::default(),
                Default::default(),
                false,
            )
        };
        state.user_to_player.lock().unwrap().insert(uid, pid);
        state.player_to_user.lock().unwrap().insert(pid, uid);
        (state, uid, pid)
    }

    /// `build_router` (the real one) must not serve `/api/dev/director`
    /// when `GT2_DEV_TEST` is unset — the route simply is not mounted (the
    /// ServeDir fallback answers POSTs to unknown paths with 405).
    #[tokio::test]
    async fn director_route_404_when_dev_test_disabled() {
        let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::arm(None);
        let state = test_state();
        let router = crate::build_router(state);

        let res = ServiceExt::oneshot(
            router,
            Request::builder()
                .method("POST")
                .uri("/api/dev/director")
                .header("content-type", "application/json")
                .body(Body::from(json!({}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);

        // And the GET form falls through to the static file fallback: 404.
        let state = test_state();
        let router = crate::build_router(state);
        let res = ServiceExt::oneshot(
            router,
            Request::builder()
                .method("GET")
                .uri("/api/dev/director")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    /// Even with the route mounted (GT2_DEV_TEST set later than the router
    /// build), the handler's own defense-in-depth gate 404s when the env is
    /// not "1" at call time.
    #[tokio::test]
    async fn handler_404_when_dev_test_disabled_at_call_time() {
        let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // Router built with the route up (simulate a stale mount)…
        let state = test_state();
        let router = {
            let _build_guard = EnvGuard::arm(Some("1"));
            build_test_router(state.clone())
        };
        // …but the env is not armed at request time.
        let _call_guard = EnvGuard::arm(None);
        let res = ServiceExt::oneshot(
            router,
            Request::builder()
                .method("POST")
                .uri("/api/dev/director")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "commands": [] }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    /// The full happy path: player resolution + `player_id` injection into
    /// a command that omits it, a `player_id: 0` command, world mutation,
    /// and the response envelope.
    #[tokio::test]
    async fn director_mutates_human_player_and_resolves_player_id() {
        let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::arm(Some("1"));
        let (state, uid, pid) = state_with_human();

        let (status, body) = post_director(
            state.clone(),
            json!({
                "commands": [
                    { "type": "set_level", "level": 10 },
                    { "type": "teleport", "player_id": 0, "x": 1000.0, "y": 1000.0 },
                    { "type": "set_climate", "carbon": 300.0, "temperature": 20.0 }
                ]
            }),
        )
        .await;
        assert_eq!(status, 200, "director call: {body}");
        assert_eq!(body["ok"], true);
        assert_eq!(body["player_id"].as_u64(), Some(pid));
        assert_eq!(body["user_id"].as_i64(), Some(uid));
        assert_eq!(body["outcomes"].as_array().map(Vec::len), Some(3));
        assert_eq!(
            body["outcomes"][0]["summary"]
                .as_str()
                .unwrap()
                .contains(&format!("level")),
            true
        );

        // The omitted player_id resolved to the joined human: level 10.
        {
            let world = state.world.lock().unwrap();
            assert_eq!(world.player(pid).unwrap().level, 10);
            let eid = world.player(pid).unwrap().entity_id.unwrap();
            assert_eq!(world.entity(eid).unwrap().x, 1000.0);
            assert_eq!(world.entity(eid).unwrap().y, 1000.0);
        }

        // Replay with an explicit (valid) player_id + a bot player_id that
        // must be rejected (falls back to no resolution error path only if
        // no other human exists — here the explicit valid id wins).
        let (status, body) = post_director(
            state.clone(),
            json!({
                "player_id": pid,
                "commands": [ { "type": "set_resources", "credits": 250.0 } ]
            }),
        )
        .await;
        assert_eq!(status, 200, "explicit player_id: {body}");
        let credits = {
            let world = state.world.lock().unwrap();
            world.player(pid).unwrap().credits
        };
        assert!((credits - 250.0).abs() < 1e-6, "credits={credits}");

        // An unknown player_id is rejected: no human match -> 400.
        let (status, body) = post_director(
            state,
            json!({
                "player_id": 99_999,
                "commands": [ { "type": "set_level", "level": 5 } ]
            }),
        )
        .await;
        assert_eq!(status, 400, "unknown player_id: {body}");
        assert_eq!(
            body["error"].as_str().unwrap(),
            "no human player to resolve player_id"
        );
    }

    /// A command whose `apply_director` fails (e.g. an explicit but
    /// nonexistent `player_id`) must surface as a 400 with the sim error,
    /// not a silent `error: ...` outcome under 200 OK.
    #[tokio::test]
    async fn director_command_error_returns_bad_request() {
        let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::arm(Some("1"));
        let (state, _uid, _pid) = state_with_human();

        // The explicit nonzero player_id skips injection, so the command
        // reaches `apply_director` with an unknown player -> `no_player`.
        let (status, body) = post_director(
            state.clone(),
            json!({
                "commands": [
                    { "type": "set_level", "level": 5 },
                    { "type": "set_level", "player_id": 99_999, "level": 5 }
                ]
            }),
        )
        .await;
        assert_eq!(status, 400, "apply_director error: {body}");
        assert_eq!(body["error"].as_str().unwrap(), "no_player");

        // No side effect from the earlier successful command in the same
        // batch is observable here: the failed command's error response
        // aborts the script before returning any outcomes envelope.
        let (status, body) = post_director(
            state,
            json!({
                "commands": [
                    { "type": "set_level", "player_id": 99_999, "level": 7 }
                ]
            }),
        )
        .await;
        assert_eq!(status, 400, "apply_director error: {body}");
        assert_eq!(body["error"].as_str().unwrap(), "no_player");
        assert!(body.get("outcomes").is_none(), "{body}");
    }

    /// `seed_almanac` writes discoveries, trophies, secret badges, and
    /// counters for the resolved user; without a resolvable user it 400s.
    #[tokio::test]
    async fn director_seeds_almanac_entries_trophies_and_counters() {
        let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::arm(Some("1"));
        let (state, uid, pid) = state_with_human();

        let (status, body) = post_director(
            state.clone(),
            json!({
                "seed_almanac": {
                    "entries": ["relic_01", "cryptid_01", "combo_01"],
                    "trophies": ["trophy_first_quill", "trophy_leshy_confidant"],
                    "secret_trophies": ["trophy_secret_antler_gate"],
                    "counters": { "cryptid_01": 3, "jackpot": 5 }
                }
            }),
        )
        .await;
        assert_eq!(status, 200, "seed_almanac: {body}");
        assert_eq!(body["almanac_seeded"], true, "seed_almanac: {body}");
        assert_eq!(body["player_id"].as_u64(), Some(pid));
        assert_eq!(body["user_id"].as_i64(), Some(uid));
        let _ = pid;

        // The book entries landed for this user.
        let entries: Vec<String> = {
            let conn = state.db.lock_for_almanac().unwrap();
            let mut stmt = conn
                .prepare(
                    "SELECT entry_id FROM almanac_discoveries \
                     WHERE user_id = ?1 ORDER BY entry_id",
                )
                .unwrap();
            stmt.query_map(rusqlite::params![uid], |r| r.get::<_, String>(0))
                .unwrap()
                .map(|r| r.unwrap())
                .collect()
        };
        assert_eq!(
            entries,
            vec![
                "combo_01".to_string(),
                "cryptid_01".to_string(),
                "relic_01".to_string()
            ]
        );

        // The explicit trophies + the secret badge landed.
        let trophies: Vec<String> = {
            let conn = state.db.lock_for_almanac().unwrap();
            let mut stmt = conn
                .prepare(
                    "SELECT trophy_id FROM almanac_trophies \
                     WHERE user_id = ?1 ORDER BY trophy_id",
                )
                .unwrap();
            stmt.query_map(rusqlite::params![uid], |r| r.get::<_, String>(0))
                .unwrap()
                .map(|r| r.unwrap())
                .collect()
        };
        assert!(trophies.contains(&"trophy_first_quill".to_string()));
        assert!(trophies.contains(&"trophy_leshy_confidant".to_string()));
        assert!(trophies.contains(&"trophy_secret_antler_gate".to_string()));

        // The lifetime counters landed.
        let jackpot: i64 = {
            let conn = state.db.lock_for_almanac().unwrap();
            conn.query_row(
                "SELECT value FROM almanac_counters \
                 WHERE user_id = ?1 AND counter_key = 'jackpot'",
                rusqlite::params![uid],
                |r| r.get(0),
            )
            .unwrap()
        };
        assert_eq!(jackpot, 5);

        // No resolvable user -> 400 with the dedicated error.
        let (status, body) = post_director(
            test_state(),
            json!({ "seed_almanac": { "entries": ["relic_01"] } }),
        )
        .await;
        assert_eq!(status, 400, "seed without user: {body}");
        assert_eq!(
            body["error"].as_str().unwrap(),
            "no user_id for almanac seeding"
        );
    }
}
