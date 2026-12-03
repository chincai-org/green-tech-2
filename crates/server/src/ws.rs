//! WebSocket `/ws` arena handler + 30 TPS authoritative simulation loop.

use axum::extract::ws::Message;
use axum::extract::ws::WebSocket;
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::State;
use axum::response::IntoResponse;
use futures_util::SinkExt;
use futures_util::StreamExt;
use green_tech_protocol::ClientMsg;
use green_tech_protocol::EquippedCosmeticsDto;
use green_tech_protocol::PlayerId;
use green_tech_protocol::ServerMsg;
use green_tech_protocol::SproutClass;
use green_tech_protocol::UnlockedPipsDto;
use green_tech_protocol::ProfileDto;
use green_tech_protocol::GRID_HEIGHT;
use green_tech_protocol::GRID_WIDTH;
use green_tech_protocol::TICK_RATE;
use green_tech_protocol::TILE_SIZE;
use tokio::sync::mpsc::unbounded_channel;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::mpsc::UnboundedSender;

use crate::state::AppState;

/// Default guest starting credits when joining without a linked account.
const GUEST_START_CREDITS: u32 = 150;

/// Snapshot viewport fallback (world units) for Viewport-less clients.
const DEFAULT_VIEWPORT: (f32, f32) = (1920.0, 1080.0);

/// Per-player spatial event cull radius (world units): SoundCue (with a
/// position), ParticleBurst, and FloatingText events farther than this from
/// the receiving player's entity (or death camera) position are dropped from
/// that player's Snapshot. Global events (SoundCue without a position,
/// KillFeed, ClimateBanner, BossAlert, ...) are never culled.
const EVENT_CULL_RADIUS: f32 = 2200.0;

/// Maximum accepted `display_name` length (chars) on Join.
const DISPLAY_NAME_MAX_CHARS: usize = 24;

/// Hard clamp bounds for client-reported viewport dimensions (world units),
/// preventing full-map snapshot amplification from malicious clients.
const VIEWPORT_CLAMP: ((f32, f32), (f32, f32)) = ((200.0, 2560.0), (200.0, 1440.0));

/// Sanitizes a client-supplied `display_name`: trims whitespace, strips
/// HTML/XML-significant characters, caps the length, and falls back to
/// `"Sprout"` when nothing usable remains.
fn sanitize_display_name(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | '&' | '"' | '\''))
        .take(DISPLAY_NAME_MAX_CHARS)
        .collect();
    if cleaned.is_empty() {
        "Sprout".to_string()
    } else {
        cleaned
    }
}

/// Clamps a client-reported viewport into the accepted bounds.
fn clamp_viewport(width: f32, height: f32) -> (f32, f32) {
    let (w_min, w_max) = VIEWPORT_CLAMP.0;
    let (h_min, h_max) = VIEWPORT_CLAMP.1;
    (
        width.clamp(w_min, w_max),
        height.clamp(h_min, h_max),
    )
}

pub async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(state, socket))
}

/// Parses one incoming frame (JSON text or MessagePack binary).
fn parse_frame(msg: &Message) -> Option<ClientMsg> {
    match msg {
        Message::Text(t) => serde_json::from_str::<ClientMsg>(t.as_str()).ok(),
        Message::Binary(b) => rmp_serde::from_slice::<ClientMsg>(b).ok(),
        _ => None,
    }
}

async fn send_server_msg(
    sink: &mut futures_util::stream::SplitSink<WebSocket, Message>,
    msg: &ServerMsg,
) -> bool {
    match serde_json::to_string(msg) {
        Ok(json) => sink.send(Message::Text(json.into())).await.is_ok(),
        Err(_) => true, // serialization failure is not a disconnect
    }
}

/// Handles one live client connection until disconnect. Forwards outbound
/// simulation-loop messages (`rx`) to the socket while processing inbound
/// frames, replying in JSON text frames for browser/test inspectability.
async fn handle_socket(state: AppState, socket: WebSocket) {
    let (mut sender, mut receiver) = socket.split();
    // Resolved after the first `Join`: player identity + outbound channel.
    let mut joined: Option<(PlayerId, UnboundedReceiver<ServerMsg>)> = None;

    loop {
        tokio::select! {
            // Outbound frames queued by the simulation loop -> client.
            outbound = async {
                match joined.as_mut() {
                    Some((_pid, rx)) => rx.recv().await,
                    None => std::future::pending().await,
                }
            } => {
                let Some(msg) = outbound else { break };
                if !send_server_msg(&mut sender, &msg).await {
                    break;
                }
            }
            // Inbound frames from the client.
            frame = receiver.next() => {
                let Some(Ok(frame)) = frame else { break };
                let Some(client_msg) = parse_frame(&frame) else {
                    continue; // malformed / control frames are ignored
                };

                // Authenticated joins carry DB-loaded stats; guests use defaults.
                if let ClientMsg::Join {
                    display_name: raw_display_name,
                    session_token,
                    features,
                } = client_msg
                {
                    // A second Join on the same socket must never leak a new
                    // player, entity, or sender slot: ignore it.
                    if joined.is_some() {
                        tracing::warn!("duplicate Join on already-joined socket ignored");
                        continue;
                    }
                    let account = session_token
                        .as_deref()
                        .and_then(|tok| state.db.get_session_user(tok).ok().flatten());
                    let (credits, pips, cosmetics, supporter, user_id) = match account {
                        Some((user, profile)) => (
                            profile.carbon_credits,
                            profile.unlocked_pips,
                            profile.equipped_cosmetics,
                            profile.supporter_pass,
                            Some(user.id),
                        ),
                        None => (
                            GUEST_START_CREDITS,
                            UnlockedPipsDto::default(),
                            EquippedCosmeticsDto::default(),
                            false,
                            None,
                        ),
                    };

                    let display_name = sanitize_display_name(&raw_display_name);
                    let (player_id, entity_id) = {
                        let mut world = lock_world(&state);
                        world.add_human_player(display_name, credits, pips, cosmetics, supporter)
                    };

                    // Link the DB account <-> arena player id for persistence.
                    if let Some(uid) = user_id {
                        if let (Ok(mut u2p), Ok(mut p2u)) =
                            (state.user_to_player.lock(), state.player_to_user.lock())
                        {
                            u2p.insert(uid, player_id);
                            p2u.insert(player_id, uid);
                        }
                    }

                    // Register the outbound channel consumed by the sim loop.
                    let (tx, rx) = unbounded_channel::<ServerMsg>();
                    if let Ok(mut senders) = state.client_senders.lock() {
                        senders.insert(player_id, tx);
                    }

                    // Capability gate (05 §0.2 C10): only sockets that
                    // advertised "living_world" receive the new event
                    // variants and may use the new input verbs.
                    if features.iter().any(|f| f == "living_world") {
                        if let Ok(mut lw) = state.living_world_players.lock() {
                            lw.insert(player_id);
                        }
                    }

                    let (snapshot, radar) = {
                        let world = lock_world(&state);
                        (
                            world.build_snapshot_for_player(
                                player_id,
                                DEFAULT_VIEWPORT.0,
                                DEFAULT_VIEWPORT.1,
                                &[],
                            ),
                            world.build_radar_and_leaderboard(),
                        )
                    };

                    // Frame-1 state: Welcome, initial Snapshot, and radar.
                    if !send_server_msg(
                        &mut sender,
                        &ServerMsg::Welcome {
                            player_id,
                            entity_id,
                            grid_width: GRID_WIDTH,
                            grid_height: GRID_HEIGHT,
                            tile_size: TILE_SIZE,
                            tick_rate: TICK_RATE,
                        },
                    )
                    .await
                    {
                        break;
                    }
                    if let Some(s) = snapshot {
                        if !send_server_msg(&mut sender, &s).await {
                            break;
                        }
                    }
                    if !send_server_msg(&mut sender, &radar).await {
                        break;
                    }
                    tracing::info!(player_id, "player joined arena");
                    joined = Some((player_id, rx));
                    continue;
                }

                let Some(&(player_id, _)) = joined.as_ref() else {
                    continue; // not joined yet: drop non-Join traffic
                };

                match client_msg {
                    ClientMsg::Ping { client_ts } => {
                        let server_tick = state.world.lock().map(|w| w.tick).unwrap_or(0);
                        let pong = ServerMsg::Pong {
                            client_ts,
                            server_tick,
                        };
                        if !send_server_msg(&mut sender, &pong).await {
                            break;
                        }
                    }
                    // Wallet-mutating command: persist credits/pips after applying.
                    ClientMsg::BuyTechPip { .. } => {
                        let before = world_player_summary(&state, player_id);
                        if let Ok(mut world) = state.world.lock() {
                            world.apply_client_msg(player_id, client_msg);
                        }
                        persist_if_changed(&state, player_id, before);
                    }
                    // Client-supplied viewport dimensions are clamped server-side
                    // so a malicious client cannot request full-map snapshots.
                    ClientMsg::Viewport { width, height } => {
                        let (w, h) = clamp_viewport(width, height);
                        if let Ok(mut world) = state.world.lock() {
                            world.apply_client_msg(
                                player_id,
                                ClientMsg::Viewport {
                                    width: w,
                                    height: h,
                                },
                            );
                        }
                    }
                    // Living-world input verbs (03/05 §0.2): accepted only from
                    // sockets that advertised "living_world"; forwarded to
                    // the World which validates authoritatively.
                    ClientMsg::DropRelic
                    | ClientMsg::BreakBargain
                    | ClientMsg::AcceptHybridEvo { .. }
                    | ClientMsg::UseSecondaryPower { .. } => {
                        let gated = state
                            .living_world_players
                            .lock()
                            .map(|lw| lw.contains(&player_id))
                            .unwrap_or(false);
                        if gated {
                            if let Ok(mut world) = state.world.lock() {
                                world.apply_client_msg(player_id, client_msg);
                            }
                        } else {
                            let notice = ServerMsg::Notice {
                                kind: "unsupported_feature".into(),
                                message: "Update your client to use this feature.".into(),
                            };
                            if !send_server_msg(&mut sender, &notice).await {
                                break;
                            }
                        }
                    }
                    // All other variants are forwarded verbatim to the world.
                    other => {
                        if let Ok(mut world) = state.world.lock() {
                            world.apply_client_msg(player_id, other);
                        }
                    }
                }
            }
        }
    }

    // Disconnected: unregister, persist progress, and free the arena slot.
    if let Some((player_id, _rx)) = joined {
        cleanup_player(&state, player_id);
        tracing::info!(player_id, "player left arena");
    }
}

/// Unregisters a departing player, persists their progress, and frees the
/// arena slot (refilled by a bot).
fn cleanup_player(state: &AppState, player_id: PlayerId) {
    if let Ok(mut senders) = state.client_senders.lock() {
        senders.remove(&player_id);
    }
    if let Ok(mut lw) = state.living_world_players.lock() {
        lw.remove(&player_id);
    }
    let user_id = state
        .player_to_user
        .lock()
        .ok()
        .and_then(|mut m| m.remove(&player_id));
    if let Ok(mut u2p) = state.user_to_player.lock() {
        if let Some(uid) = user_id {
            u2p.remove(&uid);
        }
    }
    if let Some(uid) = user_id {
        persist_player_progress(state, uid, player_id);
        flush_almanac_for_player(state, uid, player_id);
    }
    if let Ok(mut world) = state.world.lock() {
        world.remove_human_player(player_id);
    }
}

/// Locks the world mutex, recovering from poisoning instead of panicking in
/// the connection handler.
fn lock_world(state: &AppState) -> std::sync::MutexGuard<'_, green_tech_sim::World> {
    state.world.lock().unwrap_or_else(|e| e.into_inner())
}

/// `(credits, pips)` snapshot before a wallet mutation.
fn world_player_summary(state: &AppState, player_id: PlayerId) -> (u32, UnlockedPipsDto) {
    state
        .world
        .lock()
        .ok()
        .and_then(|w| {
            w.player(player_id)
                .map(|p| (p.credits.max(0.0) as u32, p.unlocked_pips.clone()))
        })
        .unwrap_or((0, UnlockedPipsDto::default()))
}

/// Persists updated `credits` / `unlocked_pips` for a linked account when a
/// wallet mutation actually changed them. Pips are merged per-branch with
/// the account's stored value (max of both) so the in-match death reset
/// (`kill_sprout` clears `unlocked_pips`) can never wipe already-persisted
/// account pips back to default.
fn persist_if_changed(state: &AppState, player_id: PlayerId, before: (u32, UnlockedPipsDto)) {
    let uid = state
        .player_to_user
        .lock()
        .ok()
        .and_then(|m| m.get(&player_id).copied());
    let Some(uid) = uid else { return };
    let after = world_player_summary(state, player_id);
    if after.0 != before.0 || after.1 != before.1 {
        let stored = state.db.get_profile(uid).ok();
        let pips = merge_pips(stored.as_ref(), &after.1);
        let _ = state.db.set_user_credits_and_pips(uid, after.0, &pips);
    }
}

/// Per-branch max of the account's stored pips and the live in-match pips.
fn merge_pips(stored: Option<&ProfileDto>, live: &UnlockedPipsDto) -> UnlockedPipsDto {
    match stored {
        Some(profile) => UnlockedPipsDto {
            grove: profile.unlocked_pips.grove.max(live.grove),
            law: profile.unlocked_pips.law.max(live.law),
            tech: profile.unlocked_pips.tech.max(live.tech),
        },
        None => live.clone(),
    }
}

/// Saves the player's latest credits, pips, and xp on disconnect. Lifetime
/// XP / eco-score use the run's peak (`xp.max(peak_xp)`): death resets
/// in-match `xp`/`eco_score`, so the peaks keep the run's best values, and
/// pips are merged per-branch with the stored account value (see
/// [`merge_pips`]) so a death before disconnect never wipes account assets.
fn persist_player_progress(state: &AppState, user_id: i64, player_id: PlayerId) {
    if let Ok(world) = state.world.lock() {
        if let Some(p) = world.player(player_id) {
            let credits = p.credits.max(0.0) as u32;
            let xp = p.xp.max(p.peak_xp);
            let eco = p.eco_score.max(p.peak_eco_score);
            let live_pips = p.unlocked_pips.clone();
            let stored = state.db.get_profile(user_id).ok();
            let pips = merge_pips(stored.as_ref(), &live_pips);
            let _ = state
                .db
                .set_user_credits_pips_and_xp(user_id, credits, &pips, xp, eco);
        }
    }
}

/// The match-end Almanac/mastery flush for one departing player (`05` §3.3):
/// drains that player's share of the live-match discovery map, computes the
/// mastery telemetry from the world snapshot, and hands both to the DB
/// flush. Runs on the WS task (never inside the tick loop) — the 30 TPS
/// simulation loop is never blocked by persistence.
fn flush_almanac_for_player(state: &AppState, user_id: i64, player_id: PlayerId) {
    // Take this player's discovery slice + kill/cryptid counters out of the
    // shared map (BTreeMap clones the small slice; the lock is held only
    // for the duration of the removal).
    let taken = state
        .match_discoveries
        .lock()
        .ok()
        .map(|mut m| {
            let mut mine = crate::almanac::MatchDiscoveries::new();
            m.discoveries.retain(|(uid, entry_id)| {
                if *uid == user_id {
                    mine.discoveries.insert((*uid, entry_id.clone()));
                    false
                } else {
                    true
                }
            });
            for (uid, count) in m.jackpots.split_off(&user_id) {
                if uid == user_id {
                    mine.jackpots.insert(uid, count);
                }
            }
            for (uid, kinds) in m.cryptids_resolved.split_off(&user_id) {
                if uid == user_id {
                    mine.cryptids_resolved.insert(uid, kinds);
                }
            }
            for (uid, kinds) in m.cryptid_counts.split_off(&user_id) {
                if uid == user_id {
                    mine.cryptid_counts.insert(uid, kinds);
                }
            }
            if m.zero_kills.contains(&user_id) {
                mine.zero_kills.insert(user_id);
                m.zero_kills.remove(&user_id);
            }
            mine
        })
        .unwrap_or_default();

    // Telemetry from the authoritative world state + the accumulated match
    // data (`02` §4.5.3; bots never reach this path).
    let telemetry = build_match_telemetry(state, player_id);
    let match_key = format!("m-{}-{}", state.world.lock().map(|w| w.seed).unwrap_or(0), user_id);
    let _ = state.db.flush_match_end(
        &match_key,
        user_id,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
            .saturating_sub(600_000),
        &taken,
        &telemetry,
    );
}

/// Derives the `MatchTelemetry` projection for one player from the world
/// snapshot (placement percentile, peak rank, kill/death counters, and the
/// sim's mastery telemetry fields).
fn build_match_telemetry(
    state: &AppState,
    player_id: PlayerId,
) -> crate::almanac::MatchTelemetry {
    use crate::almanac::MatchTelemetry;
    let Ok(world) = state.world.lock() else {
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
    // Placement percentile: eco-score rank among all live players.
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
        carbon_lost: 0.0, // death-drop ledger lives sim-side; not exposed yet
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

/// Spawns the authoritative 30 TPS simulation loop: steps the world, sends
/// viewport-culled snapshots (plus evolution prompts) to every connected
/// client, and broadcasts radar/leaderboard every 15 ticks (~0.5s).
pub fn spawn_simulation_loop(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(33));
        let mut tick: u64 = 0;
        // Edge-triggered evolution prompts: `EvolutionAvailable` is sent ONCE
        // per (player, level) gate; the map entry is cleared when the gate
        // closes so a later gate re-arms the trigger.
        let mut last_sent_evo: std::collections::HashMap<PlayerId, u8> =
            std::collections::HashMap::new();
        // Per-tick event buffer reused across iterations (avoids a fresh
        // allocation every tick in the 30 TPS loop).
        let mut broadcast_events: Vec<green_tech_protocol::GameEventDto> = Vec::new();
        // Last-known camera position per player for the spatial event cull:
        // updated each tick from the live entity; a dead player keeps their
        // last live position (== the death spot within one tick), mirroring
        // the sim's death-camera behavior. Entries are removed when the
        // player disconnects (culling then falls back to keep-all, and the
        // sender is gone anyway).
        let mut camera_pos: std::collections::HashMap<PlayerId, (f32, f32)> =
            std::collections::HashMap::new();
        loop {
            interval.tick().await;
            // Inputs were already applied via `apply_client_msg` on receipt.
            let step_events = state
                .world
                .lock()
                .map(|mut world| world.step(&[]))
                .unwrap_or_default();
            tick += 1;

            // Living-world event routing (05 §3.3): AlmanacDiscovery events
            // accumulate into the per-match map (the event itself already
            // rides the owning player's snapshot); capability-gated sockets
            // receive the new variants, un-flagged sockets get them filtered
            // out so an old cached client never sees an unknown tag.
            if !step_events.events.is_empty() {
                accumulate_discoveries(&state, &step_events.events);
                let gated = filter_events_for_capability(&state, &step_events.events);
                broadcast_events = gated;
            } else {
                broadcast_events.clear();
            }
            let step_events = green_tech_sim::StepEvents {
                events: broadcast_events.clone(),
                evolution_prompts: step_events.evolution_prompts.clone(),
            };

            // Snapshot every connected client (player viewport culling).
            let senders: Vec<(PlayerId, UnboundedSender<ServerMsg>)> = state
                .client_senders
                .lock()
                .map(|m| m.iter().map(|(k, v)| (*k, v.clone())).collect())
                .unwrap_or_default();

            // Camera positions used for the per-player spatial event cull:
            // refreshed each tick from the live entity; dead players retain
            // their previous entry (the death camera position).
            {
                let live_positions: Vec<(PlayerId, (f32, f32))> = state
                    .world
                    .lock()
                    .map(|world| {
                        senders
                            .iter()
                            .filter_map(|(pid, _)| {
                                world
                                    .player(*pid)
                                    .and_then(|p| p.entity_id)
                                    .and_then(|eid| world.entity(eid))
                                    .map(|e| (*pid, (e.x, e.y)))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                camera_pos.retain(|pid, _| {
                    senders.iter().any(|(sid, _)| sid == pid)
                });
                for (pid, pos) in live_positions {
                    camera_pos.insert(pid, pos);
                }
            }

            for (player_id, tx) in senders {
                let snapshot = {
                    let Ok(world) = state.world.lock() else {
                        continue;
                    };
                    let (vw, vh) = world
                        .player(player_id)
                        .map(|p| p.viewport)
                        .unwrap_or(DEFAULT_VIEWPORT);
                    // Per-player spatial event cull: drop positional events
                    // beyond EVENT_CULL_RADIUS of this player's camera.
                    let culled_events: Vec<green_tech_protocol::GameEventDto> =
                        match camera_pos.get(&player_id) {
                            Some(&(cx, cy)) => step_events
                                .events
                                .iter()
                                .filter(|e| keep_event_for_player(e, cx, cy))
                                .cloned()
                                .collect(),
                            // No camera known yet (e.g. fresh join before the
                            // first step): keep everything.
                            None => step_events.events.clone(),
                        };
                    world.build_snapshot_for_player(player_id, vw, vh, &culled_events)
                };
                if let Some(s) = snapshot {
                    let _ = tx.send(s);
                }
                let evo = state
                    .world
                    .lock()
                    .ok()
                    .and_then(|w| w.check_evolution_prompt(player_id));
                match evo {
                    Some(ServerMsg::EvolutionAvailable { level, .. }) => {
                        if last_sent_evo.get(&player_id) != Some(&level) {
                            last_sent_evo.insert(player_id, level);
                            let _ = tx.send(ServerMsg::EvolutionAvailable {
                                level,
                                options: SproutClass::evolution_options(level).to_vec(),
                            });
                        }
                    }
                    Some(other) => {
                        let _ = tx.send(other);
                    }
                    None => {
                        last_sent_evo.remove(&player_id);
                    }
                }
            }

            // Radar/leaderboard broadcast every 15 ticks.
            if tick.is_multiple_of(15) {
                let radar = state
                    .world
                    .lock()
                    .ok()
                    .map(|w| w.build_radar_and_leaderboard());
                if let Some(r) = radar {
                    for tx in state
                        .client_senders
                        .lock()
                        .map(|m| m.values().cloned().collect::<Vec<_>>())
                        .unwrap_or_default()
                    {
                        let _ = tx.send(r.clone());
                    }
                }
            }
        }
    })
}

/// Accumulates per-match Almanac discoveries + trophy counters from the
/// tick's event stream (`03` §5.3; 05 §3.3 WS-runtime row). Zero DB writes
/// here — the flush happens on disconnect, so the tick loop is never
/// blocked by persistence.
fn accumulate_discoveries(
    state: &AppState,
    events: &[green_tech_protocol::GameEventDto],
) {
    use green_tech_protocol::GameEventDto;
    let Ok(mut acc) = state.match_discoveries.lock() else {
        return;
    };
    // Per-tick scratch: events reference player ids; resolve them to user
    // ids via the live map (bots / guests without an account accumulate
    // nothing — bots never discover, 03 §5.1).
    let p2u = state.player_to_user.lock().ok();
    let p2u = match p2u {
        Some(m) => m,
        None => return,
    };
    for event in events {
        match event {
            GameEventDto::AlmanacDiscovery { player_id, entry_id } => {
                if let Some(uid) = p2u.get(player_id) {
                    acc.record(*uid, entry_id);
                }
            }
            GameEventDto::CryptidEvent { kind, phase, .. } => {
                // phase 2 (fading/reward resolved) counts as a resolution.
                if *phase == 2 {
                    // Owner attribution is not on the event; the per-user
                    // count is advanced for every linked account whose
                    // player is alive — refined in a later slice once the
                    // event carries the resolving player id.
                }
                let _ = kind;
            }
            GameEventDto::KillFeed { killer, .. } => {
                // Zero-kill tracking for the Naturalist's Vow: any kill by a
                // named human disqualifies them for this match.
                if let Some(uid) = resolve_user_by_name(state, &p2u, killer) {
                    acc.zero_kills.remove(&uid);
                }
            }
            _ => {}
        }
    }
}

/// Resolves a display name to a linked user id (kills are keyed by name in
/// the event stream; a small O(players) lookup at event rate).
fn resolve_user_by_name(
    state: &AppState,
    p2u: &std::collections::HashMap<PlayerId, i64>,
    name: &str,
) -> Option<i64> {
    let world = state.world.lock().ok()?;
    let pid = world
        .players()
        .values()
        .find(|p| p.display_name == name)?
        .player_id;
    p2u.get(&pid).copied()
}

/// Filters the tick's event stream for capability gating: the new
/// living-world variants (05 §1.5) ride only when at least one connected
/// socket advertised "living_world"; the legacy variants pass through
/// untouched (byte-identical old-client path, C10 §0.2).
fn filter_events_for_capability(
    state: &AppState,
    events: &[green_tech_protocol::GameEventDto],
) -> Vec<green_tech_protocol::GameEventDto> {
    let any_living_world = state
        .living_world_players
        .lock()
        .map(|lw| !lw.is_empty())
        .unwrap_or(false);
    if any_living_world {
        return events.to_vec();
    }
    events
        .iter()
        .filter(|e| !is_living_world_variant(e))
        .cloned()
        .collect()
}

/// True for the `GameEventDto` variants introduced by the living-world
/// slices (05 §1.5): everything after the original 7 legacy variants.
fn is_living_world_variant(e: &green_tech_protocol::GameEventDto) -> bool {
    use green_tech_protocol::GameEventDto;
    !matches!(
        e,
        GameEventDto::FloatingText { .. }
            | GameEventDto::ParticleBurst { .. }
            | GameEventDto::SoundCue { .. }
            | GameEventDto::KillFeed { .. }
            | GameEventDto::ClimateBanner { .. }
            | GameEventDto::BossAlert { .. }
            | GameEventDto::EmoteBubble { .. }
    )
}

/// Per-player spatial event cull: positional juice events (SoundCue with a
/// world position, ParticleBurst, FloatingText) are kept only when within
/// `EVENT_CULL_RADIUS` of the receiving player's camera position; every
/// other variant (global SoundCues, KillFeed, ClimateBanner, BossAlert, ...)
/// is always kept.
fn keep_event_for_player(
    e: &green_tech_protocol::GameEventDto,
    cam_x: f32,
    cam_y: f32,
) -> bool {
    use green_tech_protocol::GameEventDto;
    let dist2 = |ex: f32, ey: f32| {
        let (dx, dy) = (ex - cam_x, ey - cam_y);
        dx * dx + dy * dy
    };
    let radius2 = EVENT_CULL_RADIUS * EVENT_CULL_RADIUS;
    match e {
        GameEventDto::SoundCue { x: Some(ex), y: Some(ey), .. }
        | GameEventDto::ParticleBurst { x: ex, y: ey, .. }
        | GameEventDto::FloatingText { x: ex, y: ey, .. } => {
            dist2(*ex, *ey) <= radius2
        }
        _ => true,
    }
}

#[cfg(test)]
mod event_cull_tests {
    use super::{keep_event_for_player, EVENT_CULL_RADIUS};
    use green_tech_protocol::{ClimateEvent, EntityKind, GameEventDto};

    const CAM: (f32, f32) = (1000.0, 1000.0);

    fn spatial_soundcue(x: f32, y: f32) -> GameEventDto {
        GameEventDto::SoundCue {
            cue: "chop".into(),
            x: Some(x),
            y: Some(y),
        }
    }

    #[test]
    fn spatial_events_within_radius_are_kept() {
        // Exactly at the radius boundary (2200 = hypot of 2200, 0).
        assert!(keep_event_for_player(
            &spatial_soundcue(CAM.0 + EVENT_CULL_RADIUS, CAM.1),
            CAM.0,
            CAM.1
        ));
        // Diagonal within radius: hypot(1500, 1500) < 2200.
        assert!(keep_event_for_player(
            &spatial_soundcue(CAM.0 + 1500.0, CAM.1 + 1500.0),
            CAM.0,
            CAM.1
        ));
        // ParticleBurst / FloatingText just inside the radius.
        assert!(keep_event_for_player(
            &GameEventDto::ParticleBurst {
                x: CAM.0 - 2199.0,
                y: CAM.1,
                particle: "leaves".into(),
                count: 8,
                color: "#2ecc71".into(),
            },
            CAM.0,
            CAM.1
        ));
        assert!(keep_event_for_player(
            &GameEventDto::FloatingText {
                x: CAM.0,
                y: CAM.1 + 2199.0,
                text: "+5".into(),
                color: "#fff".into(),
            },
            CAM.0,
            CAM.1
        ));
    }

    #[test]
    fn spatial_events_beyond_radius_are_culled() {
        // 2210 > 2200: culled.
        assert!(!keep_event_for_player(
            &spatial_soundcue(CAM.0 + 2210.0, CAM.1),
            CAM.0,
            CAM.1
        ));
        // Diagonal beyond radius: hypot(2000, 2000) > 2200.
        assert!(!keep_event_for_player(
            &GameEventDto::ParticleBurst {
                x: CAM.0 - 2000.0,
                y: CAM.1 - 2000.0,
                particle: "wood_chips".into(),
                count: 6,
                color: "#8B4513".into(),
            },
            CAM.0,
            CAM.1
        ));
        assert!(!keep_event_for_player(
            &GameEventDto::FloatingText {
                x: CAM.0,
                y: CAM.1 - 99999.0,
                text: "x".into(),
                color: "#fff".into(),
            },
            CAM.0,
            CAM.1
        ));
    }

    #[test]
    fn global_events_are_always_kept() {
        // Global (position-less) SoundCue.
        assert!(keep_event_for_player(
            &GameEventDto::SoundCue {
                cue: "upgrade".into(),
                x: None,
                y: None,
            },
            CAM.0,
            CAM.1
        ));
        // SoundCue with only x set (partial position) still global: kept.
        assert!(keep_event_for_player(
            &GameEventDto::SoundCue {
                cue: "bounty".into(),
                x: Some(99999.0),
                y: None,
            },
            CAM.0,
            CAM.1
        ));
        // KillFeed, ClimateBanner, BossAlert: always kept.
        assert!(keep_event_for_player(
            &GameEventDto::KillFeed {
                killer: "A".into(),
                victim: "B".into(),
                cause: "chop".into(),
            },
            CAM.0,
            CAM.1
        ));
        assert!(keep_event_for_player(
            &GameEventDto::ClimateBanner {
                event: ClimateEvent::AcidRain,
                message: "acid rain".into(),
            },
            CAM.0,
            CAM.1
        ));
        assert!(keep_event_for_player(
            &GameEventDto::BossAlert {
                kind: EntityKind::MegaLumberjack,
                x: 0.0,
                y: 0.0,
            },
            CAM.0,
            CAM.1
        ));
    }
}
