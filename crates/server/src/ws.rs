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

                    // Link the DB account <-> arena player id for persistence,
                    // load the Talisman Echo mask, and seed zero-kill
                    // eligibility (06 §5.3 / §6.2).
                    if let Some(uid) = user_id {
                        if let (Ok(mut u2p), Ok(mut p2u)) =
                            (state.user_to_player.lock(), state.player_to_user.lock())
                        {
                            u2p.insert(uid, player_id);
                            p2u.insert(player_id, uid);
                        }
                        // Talisman Echo (06 §2.3): one DB read at Join (never
                        // in the 30 TPS loop) — the mask of already-earned
                        // secret badges rides the world player so a first
                        // commune at the matching shrine grants the 50%
                        // Echo blessing. Guests (no account) pass 0.
                        let mask =
                            state.db.earned_talismans_mask_for_user(uid).unwrap_or(0);
                        lock_world(&state).set_player_earned_talismans(player_id, mask);
                        // 60-bit Almanac mask (08 §1.2): one DB read at Join
                        // (never in the 30 TPS loop) — the discovered-entry
                        // bitmask rides the world player as a join-time
                        // initial condition so mid-match unlocks OR onto it.
                        // Guests (no account) pass 0.
                        let almanac_mask =
                            state.db.almanac_mask_for_user(uid).unwrap_or(0);
                        lock_world(&state).set_player_almanac_mask(player_id, almanac_mask);
                        // Naturalist's Vow seeding (06 §6.2): every linked
                        // human starts zero-kill eligible; any attributed
                        // kill removes them.
                        if let Ok(mut acc) = state.match_discoveries.lock() {
                            acc.zero_kills.insert(uid);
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
                        let snapshot = world.build_snapshot_for_player(
                            player_id,
                            DEFAULT_VIEWPORT.0,
                            DEFAULT_VIEWPORT.1,
                            &[],
                        );
                        let mut radar = world.build_radar_and_leaderboard();
                        // Frame-1 radar carries this player's secret pins
                        // too (07 §3).
                        append_viewer_secret_points(&mut radar, &world, player_id);
                        (snapshot, radar)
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
                    | ClientMsg::UseSecondaryPower { .. }
                    | ClientMsg::Commune { .. } => {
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
            // Secret-quest badges (06 §5.3 item 4): drain this player's
            // completions alongside the other fields.
            m.secret_quests.retain(|(uid, slug)| {
                if *uid == user_id {
                    mine.secret_quests.insert((*uid, slug.clone()));
                    false
                } else {
                    true
                }
            });
            // Lifetime counter deltas (06 §5.3 item 4): the whole per-user
            // map moves to the flush.
            if let Some(deltas) = m.counters.remove(&user_id) {
                mine.counters.insert(user_id, deltas);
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
                    // beyond EVENT_CULL_RADIUS of this player's camera, and
                    // route owner-only events (QuestDialogue) to the owning
                    // player alone (06 §5.3 item 5).
                    let culled_events: Vec<green_tech_protocol::GameEventDto> =
                        match camera_pos.get(&player_id) {
                            Some(&(cx, cy)) => step_events
                                .events
                                .iter()
                                .filter(|e| {
                                    keep_event_for_player(e, cx, cy)
                                        && keep_owner_routed_event(e, player_id)
                                })
                                .cloned()
                                .collect(),
                            // No camera known yet (e.g. fresh join before the
                            // first step): keep everything (owner routing
                            // still applies).
                            None => step_events
                                .events
                                .iter()
                                .filter(|e| keep_owner_routed_event(e, player_id))
                                .cloned()
                                .collect(),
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

            // Radar/leaderboard broadcast every 15 ticks. The base radar is
            // shared, but the secret pins (discovered shrines, world NPC
            // points) are appended PER VIEWER so undiscovered shrines and
            // the unseen Watchman post never cross the wire (07 §3).
            if tick.is_multiple_of(15) {
                let radar_senders: Vec<(PlayerId, UnboundedSender<ServerMsg>)> = state
                    .client_senders
                    .lock()
                    .map(|m| m.iter().map(|(k, v)| (*k, v.clone())).collect())
                    .unwrap_or_default();
                if !radar_senders.is_empty() {
                    let world = state.world.lock().ok();
                    let base = world
                        .as_deref()
                        .map(|w| w.build_radar_and_leaderboard());
                    if let (Some(w), Some(mut base)) = (world.as_deref(), base) {
                        for (pid, tx) in radar_senders {
                            append_viewer_secret_points(&mut base, w, pid);
                            let _ = tx.send(base.clone());
                        }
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
            GameEventDto::CryptidEvent {
                kind,
                phase,
                player,
                ..
            } => {
                // phase 2 (fading/reward resolved) counts as a resolution;
                // the attributed player feeds the lifetime counter ledger
                // (06 §5.3 item 3).
                if *phase == 2 {
                    if let Some(pid) = player {
                        if let Some(uid) = p2u.get(pid) {
                            let entry = kind.entry_id().to_string();
                            acc.cryptids_resolved
                                .entry(*uid)
                                .or_default()
                                .insert(entry.clone());
                            *acc.cryptid_counts
                                .entry(*uid)
                                .or_default()
                                .entry(entry.clone())
                                .or_insert(0) += 1;
                            *acc.counters
                                .entry(*uid)
                                .or_default()
                                .entry(entry)
                                .or_insert(0) += 1;
                        }
                    }
                }
            }
            GameEventDto::LuckyStump { player_id } => {
                // Jackpot counter (06 §5.3 item 3): feeds both the per-match
                // jackpot count and the lifetime `almanac_counters` ledger.
                if let Some(uid) = p2u.get(player_id) {
                    *acc.jackpots.entry(*uid).or_insert(0) += 1;
                    *acc.counters
                        .entry(*uid)
                        .or_default()
                        .entry("jackpot".to_string())
                        .or_insert(0) += 1;
                }
            }
            GameEventDto::QuestCompleted { player_id, quest } => {
                // Secret-quest badge (06 §5.3 item 3): granted once-ever at
                // the match-end flush.
                if let Some(uid) = p2u.get(player_id) {
                    acc.secret_quests
                        .insert((*uid, quest.entry_trophy().to_string()));
                }
            }
            GameEventDto::WatchmanDefeated { player_id } => {
                // Watchman's Oath badge (07 §5.2): the 6th secret deed rides
                // the exact once-ever `secret_quests` flush path.
                if let Some(uid) = p2u.get(player_id) {
                    acc.secret_quests
                        .insert((*uid, "trophy_secret_hollow_duel".to_string()));
                }
            }
            GameEventDto::ShrineDiscovered { player_id, quest } => {
                // Shrine discovery ledger (07 §5.4): one lifetime
                // `shrine_*` counter per match in which the shrine was
                // discovered.
                if let Some(uid) = p2u.get(player_id) {
                    acc.record_shrine_discovery(*uid, *quest);
                }
            }
            GameEventDto::KillFeed {
                killer,
                killer_id,
                ..
            } => {
                // Zero-kill tracking for the Naturalist's Vow: any kill by a
                // named human disqualifies them for this match. The
                // attributed `killer_id` path is exact (06 §5.3 item 3);
                // the display-name fallback covers legacy events.
                let uid = killer_id
                    .and_then(|pid| p2u.get(&pid).copied())
                    .or_else(|| resolve_user_by_name(state, &p2u, killer));
                if let Some(uid) = uid {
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

/// Appends the per-viewer secret minimap points to a radar broadcast
/// (`07` §3 wire decision): one `MinimapPointDto` per discovered shrine
/// (team 0) gated by the viewer's `discovered_shrines` bit `i`, plus the
/// world NPC points — the Pilgrim always (visible world life), the
/// Watchman post only after the viewer's `watchman_seen` bit 0 is set.
/// Undiscovered shrines and the unseen Watchman are NEVER sent: secrets
/// stay secret on the wire (Q7/R5).
fn append_viewer_secret_points(
    radar: &mut ServerMsg,
    world: &green_tech_sim::World,
    player_id: PlayerId,
) {
    use green_tech_protocol::{EntityKind, MinimapPointDto, QuestShrineKind};
    let ServerMsg::RadarAndLeaderboard {
        minimap_points, ..
    } = radar
    else {
        return;
    };
    let discovered = world
        .player(player_id)
        .map(|p| p.discovered_shrines)
        .unwrap_or(0);
    for (i, kind) in QuestShrineKind::ALL.iter().enumerate() {
        if discovered & (1 << i) == 0 {
            continue; // undiscovered shrine: no pin (secret-keeping, Q7)
        }
        if let Some(shrine) = world.quests.shrines.get(i) {
            let (tile_x, tile_y) = green_tech_sim::grid::tile_of(shrine.x, shrine.y);
            minimap_points.push(MinimapPointDto {
                tile_x,
                tile_y,
                kind: EntityKind::QuestShrine(*kind),
                team: 0,
            });
        }
    }
    for npc in &world.world_npcs.npcs {
        let include = match npc.kind {
            green_tech_protocol::WorldNpcKind::MossboundPilgrim => true,
            green_tech_protocol::WorldNpcKind::HollowedWatchman => world
                .world_npcs
                .watchman_seen
                .get(&player_id)
                .is_some_and(|m| m & 1 != 0),
        };
        if !include {
            continue;
        }
        let (tile_x, tile_y) = green_tech_sim::grid::tile_of(npc.x, npc.y);
        minimap_points.push(MinimapPointDto {
            tile_x,
            tile_y,
            kind: EntityKind::WorldNpc(npc.kind),
            team: 0,
        });
    }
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

/// Owner-routed events (`06` §3 item 4 / `07` §1.1 item 6 / `09` §1.3):
/// `QuestDialogue` and `PilgrimDialogue` are replies to one commune, and the
/// Loop 3 `TownDialogue` murmur / `OfferingAccepted` bowl pulse are private
/// interactions with one town prop — all are delivered only on the owning
/// player's snapshot.
fn keep_owner_routed_event(
    e: &green_tech_protocol::GameEventDto,
    player_id: PlayerId,
) -> bool {
    use green_tech_protocol::GameEventDto;
    !matches!(
        e,
        GameEventDto::QuestDialogue { player_id: pid, .. }
            | GameEventDto::PilgrimDialogue { player_id: pid, .. }
            | GameEventDto::TownDialogue { player_id: pid, .. }
            | GameEventDto::OfferingAccepted { player_id: pid, .. }
            if *pid != player_id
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
    use super::{keep_event_for_player, keep_owner_routed_event, EVENT_CULL_RADIUS};
    use green_tech_protocol::{ClimateEvent, EntityKind, GameEventDto, TownId, TownMood};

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
                killer_id: None,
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

    /// `09` §1.3 / §1.4 (Loop 3): `TownDialogue` (folkloric murmur or
    /// signpost riddle) and `OfferingAccepted` (bowl pulse) are replies to
    /// one player's `[F]`/`[E]` interaction — owner-routed like
    /// `PilgrimDialogue`, never broadcast to other viewers.
    #[test]
    fn loop3_town_events_are_owner_routed() {
        const PLAYER: green_tech_protocol::PlayerId = 7;
        let other = PLAYER.wrapping_add(1);

        let dialogue = GameEventDto::TownDialogue {
            player_id: PLAYER,
            town: TownId::KorenRootMarket,
            speaker: "grandmother_turnip".into(),
            pool_idx: 3,
            mood: TownMood::Bloom,
            echo_level: 1,
            is_signpost: false,
        };
        assert!(keep_owner_routed_event(&dialogue, PLAYER));
        assert!(!keep_owner_routed_event(&dialogue, other));

        let signpost = GameEventDto::TownDialogue {
            player_id: PLAYER,
            town: TownId::MokrayaZvonnitsa,
            speaker: "signpost".into(),
            pool_idx: 0,
            mood: TownMood::Weary,
            echo_level: 2,
            is_signpost: true,
        };
        assert!(keep_owner_routed_event(&signpost, PLAYER));
        assert!(!keep_owner_routed_event(&signpost, other));

        let offering = GameEventDto::OfferingAccepted {
            player_id: PLAYER,
            town: TownId::GromovoyOutpost,
            reward_kind: 1,
        };
        assert!(keep_owner_routed_event(&offering, PLAYER));
        assert!(!keep_owner_routed_event(&offering, other));

        // The legacy owner-routed variants still gate the same way.
        let pilgrim = GameEventDto::PilgrimDialogue {
            player_id: PLAYER,
            offered_tithe: false,
        };
        assert!(keep_owner_routed_event(&pilgrim, PLAYER));
        assert!(!keep_owner_routed_event(&pilgrim, other));
    }
}

/// Spec tests 7–8 (`06` §8): the accumulate → flush secret-quest/counters
/// wiring and the Talisman Echo Join path.
#[cfg(test)]
mod quest_almanac_ws_tests {
    use super::{
        accumulate_discoveries, append_viewer_secret_points,
        flush_almanac_for_player, keep_owner_routed_event,
    };
    use crate::state::{AppConfig, AppState};
    use green_tech_protocol::{
        CryptidKind, EquippedCosmeticsDto, GameEventDto, PlayerId, QuestShrineKind,
        ServerMsg, UnlockedPipsDto,
    };

    /// A fresh AppState: in-memory DB, no simulation loop (tests drive the
    /// accumulate/flush helpers directly, exactly like the WS task would).
    fn test_state() -> AppState {
        let db = crate::db::Database::open_in_memory().expect("in-memory db");
        AppState::new(db, AppConfig::for_test())
    }

    /// Creates a linked guest user, joins the arena world for them, and
    /// wires the DB ↔ player maps like `handle_socket` does on Join
    /// (including the Talisman Echo load and zero-kill seeding).
    fn join_new_user(state: &AppState, match_no: u64) -> (i64, PlayerId) {
        // Distinct seed per simulated match.
        *state.world.lock().unwrap() = green_tech_sim::World::new(2026 + match_no);
        let session = state
            .db
            .create_guest_user(Some("Quest Tester"))
            .expect("guest user");
        join_session(state, session.user.id, &session.profile)
    }

    /// The SAME account re-joins a fresh match (a new world seed, as on a
    /// server restart): `create_guest_user` never runs again, the uid is
    /// stable, and the Join wiring (echo mask + zero-kill seed) re-applies.
    fn rejoin(state: &AppState, uid: i64, match_no: u64) -> PlayerId {
        *state.world.lock().unwrap() = green_tech_sim::World::new(2026 + match_no);
        let profile = state.db.get_profile(uid).expect("profile");
        let (_, player_id) = join_session(state, uid, &profile);
        player_id
    }

    /// Shared Join wiring for both paths (06 §5.3 item 1).
    fn join_session(
        state: &AppState,
        uid: i64,
        profile: &green_tech_protocol::ProfileDto,
    ) -> (i64, PlayerId) {
        let (player_id, _entity_id) = {
            let mut world = state.world.lock().unwrap();
            world.add_human_player(
                "Quest Tester".into(),
                profile.carbon_credits,
                profile.unlocked_pips.clone(),
                profile.equipped_cosmetics.clone(),
                profile.supporter_pass,
            )
        };
        state.user_to_player.lock().unwrap().insert(uid, player_id);
        state.player_to_user.lock().unwrap().insert(player_id, uid);
        // Join-time wiring (06 §5.3 item 1): the Talisman Echo mask load
        // and the zero-kill seed.
        let mask = state.db.earned_talismans_mask_for_user(uid).unwrap_or(0);
        state
            .world
            .lock()
            .unwrap()
            .set_player_earned_talismans(player_id, mask);
        // 60-bit Almanac mask (08 §1.2): same join-time wiring as the WS
        // Join path — the DB-derived mask is the player's initial condition.
        let almanac_mask = state.db.almanac_mask_for_user(uid).unwrap_or(0);
        state
            .world
            .lock()
            .unwrap()
            .set_player_almanac_mask(player_id, almanac_mask);
        state
            .match_discoveries
            .lock()
            .unwrap()
            .zero_kills
            .insert(uid);
        (uid, player_id)
    }

    /// Spec test 7 (`accumulate_and_flush_secret_quests`): synthetic
    /// `QuestCompleted` / `LuckyStump` / attributed `CryptidEvent` events
    /// flow through `accumulate_discoveries` → `flush_almanac_for_player`
    /// into `almanac_trophies` (once-ever) and `almanac_counters`
    /// (accumulating across matches), and the lifetime thresholds fire.
    #[test]
    fn accumulate_and_flush_secret_quests() {
        let state = test_state();
        let (uid, player_id) = join_new_user(&state, 1);

        // One match: a quest completion, a jackpot, and one attributed
        // cryptid_01 resolution.
        let events = vec![
            GameEventDto::QuestCompleted {
                player_id,
                quest: QuestShrineKind::AntlerGate,
            },
            GameEventDto::LuckyStump { player_id },
            GameEventDto::LuckyStump { player_id },
            GameEventDto::CryptidEvent {
                kind: CryptidKind::ZharPtitsa,
                phase: 2,
                x: 6400.0,
                y: 6400.0,
                player: Some(player_id),
            },
        ];
        accumulate_discoveries(&state, &events);

        // The accumulation is pure in-memory (zero DB writes mid-match).
        {
            let acc = state.match_discoveries.lock().unwrap();
            assert_eq!(
                acc.secret_quests,
                [(uid, "trophy_secret_antler_gate".to_string())]
                    .into_iter()
                    .collect()
            );
            assert_eq!(acc.jackpots.get(&uid), Some(&2));
            assert_eq!(acc.counters.get(&uid).and_then(|m| m.get("jackpot")), Some(&2));
            assert_eq!(
                acc.counters.get(&uid).and_then(|m| m.get("cryptid_01")),
                Some(&1)
            );
            assert_eq!(
                acc.cryptid_counts
                    .get(&uid)
                    .and_then(|m| m.get("cryptid_01")),
                Some(&1)
            );
            assert!(acc.cryptids_resolved
                .get(&uid)
                .map(|s| s.contains("cryptid_01"))
                .unwrap_or(false));
        }

        // Flush match 1: the secret badge is granted; the counters persist.
        flush_almanac_for_player(&state, uid, player_id);
        {
            let db = &state.db;
            let granted = db
                .earned_talismans_mask_for_user(uid)
                .expect("mask read");
            assert_eq!(granted, 1 << 1, "antler gate badge earned (bit 1)");
            let conn = db.lock_for_almanac().unwrap();
            let jackpots: i64 = conn
                .query_row(
                    "SELECT value FROM almanac_counters WHERE user_id = ?1 AND counter_key = 'jackpot'",
                    rusqlite::params![uid],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(jackpots, 2);
            let cryptid_01: i64 = conn
                .query_row(
                    "SELECT value FROM almanac_counters WHERE user_id = ?1 AND counter_key = 'cryptid_01'",
                    rusqlite::params![uid],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(cryptid_01, 1);
        }

        // Match 2 (a fresh join — the same account, new player id): 4 more
        // cryptid_01 resolutions + 1 jackpot. The badge grant stays
        // once-ever while the counters accumulate to the 10× threshold
        // (`trophy_ember_wing`).
        let player2 = rejoin(&state, uid, 2);
        let events2: Vec<GameEventDto> = (0..4)
            .map(|_| GameEventDto::CryptidEvent {
                kind: CryptidKind::ZharPtitsa,
                phase: 2,
                x: 6400.0,
                y: 6400.0,
                player: Some(player2),
            })
            .chain(std::iter::once(GameEventDto::LuckyStump {
                player_id: player2,
            }))
            .chain(std::iter::once(GameEventDto::QuestCompleted {
                player_id: player2,
                quest: QuestShrineKind::AntlerGate,
            }))
            .collect();
        accumulate_discoveries(&state, &events2);
        flush_almanac_for_player(&state, uid, player2);

        {
            let db = &state.db;
            let conn = db.lock_for_almanac().unwrap();
            let cryptid_01: i64 = conn
                .query_row(
                    "SELECT value FROM almanac_counters WHERE user_id = ?1 AND counter_key = 'cryptid_01'",
                    rusqlite::params![uid],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(cryptid_01, 5, "5 cryptid_01 resolutions lifetime");
            let ember_wing: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM almanac_trophies WHERE user_id = ?1 AND trophy_id = 'trophy_ember_wing'",
                    rusqlite::params![uid],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(ember_wing, 0, "5 < 10 threshold: not yet granted");
            let antler_rows: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM almanac_trophies WHERE user_id = ?1 AND trophy_id = 'trophy_secret_antler_gate'",
                    rusqlite::params![uid],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(antler_rows, 1, "secret badge granted exactly once");
        }

        // Two more matches with 3 + 2 cryptid_01 resolutions: the lifetime
        // total crosses 10 and `trophy_ember_wing` grants.
        let player3 = rejoin(&state, uid, 3);
        let events3: Vec<GameEventDto> = (0..5)
            .map(|_| GameEventDto::CryptidEvent {
                kind: CryptidKind::ZharPtitsa,
                phase: 2,
                x: 6400.0,
                y: 6400.0,
                player: Some(player3),
            })
            .collect();
        accumulate_discoveries(&state, &events3);
        flush_almanac_for_player(&state, uid, player3);
        {
            let db = &state.db;
            let conn = db.lock_for_almanac().unwrap();
            let ember_wing: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM almanac_trophies WHERE user_id = ?1 AND trophy_id = 'trophy_ember_wing'",
                    rusqlite::params![uid],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(ember_wing, 1, "10 cryptid_01 lifetime grants ember_wing");
        }

        // A second user accumulates nothing from another player's events
        // (attribution is per-player).
        let (other_uid, other_pid) = join_new_user(&state, 4);
        let events4 = vec![GameEventDto::LuckyStump { player_id: other_pid }];
        accumulate_discoveries(&state, &events4);
        flush_almanac_for_player(&state, other_uid, other_pid);
        {
            let db = &state.db;
            let conn = db.lock_for_almanac().unwrap();
            let other_jackpots: i64 = conn
                .query_row(
                    "SELECT COALESCE(value, 0) FROM almanac_counters WHERE user_id = ?1 AND counter_key = 'jackpot'",
                    rusqlite::params![other_uid],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(other_jackpots, 1, "other user's own jackpot only");
        }

        // The flush is per-user: user 1's data was drained from the shared
        // map (their uid no longer appears anywhere).
        {
            let acc = state.match_discoveries.lock().unwrap();
            assert!(!acc.counters.contains_key(&uid));
            assert!(!acc.secret_quests.iter().any(|(u, _)| *u == uid));
            assert!(!acc.jackpots.contains_key(&uid));
        }
    }

    /// Spec test 8 (`talisman_echo_join`): a user with
    /// `trophy_secret_antler_gate` joins → the world player carries the
    /// echo bit; one commune at the Antler Gate grants the 50% Echo
    /// blessing; a second commune (same shrine, same match) does nothing
    /// further.
    #[test]
    fn talisman_echo_join() {
        let state = test_state();
        let (uid, player_id) = join_new_user(&state, 1);

        // Pre-earn the antler-gate badge out-of-match (a previous match's
        // flush), as `06` §2.3 assumes.
        {
            let mut m = crate::almanac::MatchDiscoveries::new();
            m.secret_quests
                .insert((uid, "trophy_secret_antler_gate".to_string()));
            let telemetry = crate::almanac::MatchTelemetry {
                placement_percentile: 0.5,
                peak_combo_rank: 0,
                carbon_earned: 0.0,
                carbon_lost: 0.0,
                credits_per_min: 0.0,
                territory_score: 0.0,
                objective_score: 0.0,
                survival_integrity: 1.0,
                peak_flow_speed: 0.0,
                longest_chain: 0,
                relics_stolen: 0,
                bosses_redirected: 0,
                kills: 0,
                deaths: 0,
            };
            state
                .db
                .flush_match_end("echo-pre", uid, 1000, &m, &telemetry)
                .expect("pre-match flush");
        }

        // Join a NEW match with the same account: the mask loads onto the
        // world player.
        let (player2, _eid2) = {
            let mut world = state.world.lock().unwrap();
            let (pid, eid) = world.add_human_player(
                "Echo Tester".into(),
                150,
                UnlockedPipsDto::default(),
                EquippedCosmeticsDto::default(),
                false,
            );
            let mask = state.db.earned_talismans_mask_for_user(uid).unwrap_or(0);
            assert_eq!(mask, 1 << 1, "antler gate badge → bit 1");
            world.set_player_earned_talismans(pid, mask);
            (pid, eid)
        };
        {
            let world = state.world.lock().unwrap();
            let p = world.player(player2).unwrap();
            assert_eq!(p.earned_talismans, 1 << 1, "world player carries the echo bit");
            assert_eq!(p.echo_ready, 1 << 1, "echo readiness mirrors the bit");
            // The player from the first join has no mask (guests before the
            // grant read 0): the world holds both without cross-talk.
            assert_eq!(world.player(player_id).unwrap().earned_talismans, 0);
        }

        // Walk to the Antler Gate and commune: one commune grants the 50%
        // Echo blessing (Leshy's Patience bit 1 << 1 + the Echo bit at
        // 1 << 6).
        let (shrine_id, shrine_x, shrine_y) = {
            let world = state.world.lock().unwrap();
            let shrine = world
                .quests
                .shrines
                .iter()
                .find(|s| s.kind == QuestShrineKind::AntlerGate)
                .copied()
                .expect("Antler Gate placed");
            (shrine.entity_id, shrine.x, shrine.y)
        };
        {
            let mut world = state.world.lock().unwrap();
            let eid = world.player(player2).unwrap().entity_id.unwrap();
            let e = world.entity_mut(eid).unwrap();
            e.x = shrine_x;
            e.y = shrine_y;
        }
        {
            let mut world = state.world.lock().unwrap();
            world.apply_client_msg(
                player2,
                green_tech_protocol::ClientMsg::Commune { shrine_id },
            );
        }
        {
            let world = state.world.lock().unwrap();
            let p = world.player(player2).unwrap();
            // Full blessing bit 1<<1 plus the Echo bit 1<<6 (bit << 5).
            assert_eq!(p.blessings, (1 << 1) | (1 << 6), "50% Echo blessing granted");
            let stage = world.quests.stage_of(player2, QuestShrineKind::AntlerGate);
            assert_eq!(stage, 1, "echo commune advanced the stage to 1");
        }

        // Second commune (same shrine, same match): the echo is one-shot —
        // the rate limit plus `echoes_used` make it a no-op (no double
        // grant, no stage regression).
        // Second commune (same shrine, same match) after the 30-tick
        // rate-limit window: the echo is one-shot (`echoes_used`), so it
        // neither re-grants the 50% blessing nor advances the stage (the
        // stage-II condition is unmet).
        {
            let mut world = state.world.lock().unwrap();
            for _ in 0..31 {
                world.step(&[]);
            }
        }
        {
            let mut world = state.world.lock().unwrap();
            world.apply_client_msg(
                player2,
                green_tech_protocol::ClientMsg::Commune { shrine_id },
            );
        }
        {
            let world = state.world.lock().unwrap();
            let p = world.player(player2).unwrap();
            assert_eq!(
                p.blessings,
                (1 << 1) | (1 << 6),
                "second commune does not double-grant"
            );
            let stage = world.quests.stage_of(player2, QuestShrineKind::AntlerGate);
            assert_eq!(stage, 1, "stage stays at 1 (stage II condition unmet)");
        }

        // The dialogue reply is owner-routed (06 §5.3 item 5): only the
        // communing player's snapshot sees it.
        let dialogue = GameEventDto::QuestDialogue {
            player_id: player2,
            quest: QuestShrineKind::AntlerGate,
            stage: 1,
        };
        assert!(keep_owner_routed_event(&dialogue, player2));
        assert!(!keep_owner_routed_event(
            &dialogue,
            player2.wrapping_add(1)
        ));
    }

    /// 07 §5.2 / §5.4: synthetic `WatchmanDefeated` and `ShrineDiscovered`
    /// events flow through `accumulate_discoveries` — the duel badge rides
    /// `secret_quests`, the shrine discovery rides the lifetime counter
    /// ledger, and the flush persists both.
    #[test]
    fn watchman_and_shrine_events_accumulate_and_flush() {
        let state = test_state();
        let (uid, player_id) = join_new_user(&state, 1);

        let events = vec![
            GameEventDto::WatchmanDefeated { player_id },
            GameEventDto::ShrineDiscovered {
                player_id,
                quest: QuestShrineKind::AntlerGate,
            },
        ];
        accumulate_discoveries(&state, &events);
        {
            let acc = state.match_discoveries.lock().unwrap();
            assert!(acc
                .secret_quests
                .contains(&(uid, "trophy_secret_hollow_duel".to_string())));
            assert_eq!(
                acc.counters
                    .get(&uid)
                    .and_then(|m| m.get("shrine_antler_gate")),
                Some(&1)
            );
        }
        flush_almanac_for_player(&state, uid, player_id);
        {
            let db = &state.db;
            let mask = db.earned_talismans_mask_for_user(uid).unwrap();
            assert_eq!(mask, 1 << 5, "hollow duel badge earned (bit 5)");
            let conn = db.lock_for_almanac().unwrap();
            let shrine: i64 = conn
                .query_row(
                    "SELECT value FROM almanac_counters WHERE user_id = ?1 AND counter_key = 'shrine_antler_gate'",
                    rusqlite::params![uid],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(shrine, 1, "shrine discovery ledger persisted");
        }
    }

    /// 07 §3: the per-viewer minimap gating — discovered shrine pins and
    /// world NPC points are appended per viewer; undiscovered shrines and
    /// the unseen Watchman post are NEVER sent. The Pilgrim (visible world
    /// life) always appears.
    #[test]
    fn viewer_secret_minimap_points_gated_per_player() {
        let state = test_state();
        let (uid, player_id) = join_new_user(&state, 1);
        // Second viewer joins the SAME world (a second human, distinct
        // player id — not a world-replacing rejoin).
        let session2 = state
            .db
            .create_guest_user(Some("Other Viewer"))
            .expect("second guest");
        let (other_uid, other_pid) = join_session(&state, session2.user.id, &session2.profile);
        assert_ne!(player_id, other_pid);
        let _ = (uid, other_uid);

        let (mut radar, base_len, pilgrim_pos, watchman_pos, antler_pos) = {
            let world = state.world.lock().unwrap();
            let radar = world.build_radar_and_leaderboard();
            let base_len = match &radar {
                ServerMsg::RadarAndLeaderboard { minimap_points, .. } => minimap_points.len(),
                _ => panic!("expected RadarAndLeaderboard"),
            };
            let pilgrim = world.world_npcs.npcs[0];
            let watchman = world.world_npcs.npcs[1];
            let antler = world
                .quests
                .shrines
                .iter()
                .find(|s| s.kind == QuestShrineKind::AntlerGate)
                .copied()
                .expect("Antler Gate placed");
            (radar, base_len, (pilgrim.x, pilgrim.y), (watchman.x, watchman.y), (antler.x, antler.y))
        };

        // Nothing discovered, Watchman unseen: only the base points (no
        // shrine pin, no Watchman pin — but the Pilgrim is always sent).
        append_viewer_secret_points(&mut radar, &state.world.lock().unwrap(), player_id);
        {
            let ServerMsg::RadarAndLeaderboard { minimap_points, .. } = &radar else {
                panic!("expected RadarAndLeaderboard")
            };
            let pilgrim_pts = minimap_points.len() - base_len;
            assert_eq!(pilgrim_pts, 1, "the Pilgrim is always appended");
            assert!(!minimap_points.iter().any(|p| {
                p.kind == green_tech_protocol::EntityKind::QuestShrine(QuestShrineKind::AntlerGate)
            }));
            assert!(!minimap_points.iter().any(|p| {
                p.kind
                    == green_tech_protocol::EntityKind::WorldNpc(
                        green_tech_protocol::WorldNpcKind::HollowedWatchman
                    )
            }));
        }

        // Discover the Antler Gate (bit 1) + the Watchman post (bit 0):
        // both pins appear, the other (undiscovered) shrines stay hidden.
        {
            let mut world = state.world.lock().unwrap();
            let p = world.player_mut(player_id).unwrap();
            p.discovered_shrines |= 1 << 1;
            world
                .world_npcs
                .watchman_seen
                .insert(player_id, 1);
        }
        let mut radar2 = state.world.lock().unwrap().build_radar_and_leaderboard();
        append_viewer_secret_points(&mut radar2, &state.world.lock().unwrap(), player_id);
        {
            let ServerMsg::RadarAndLeaderboard { minimap_points, .. } = &radar2 else {
                panic!("expected RadarAndLeaderboard")
            };
            assert_eq!(minimap_points.len(), base_len + 3, "antler + watchman + pilgrim");
            let pin_at = |(x, y): (f32, f32)| {
                let (tx, ty) = green_tech_sim::grid::tile_of(x, y);
                minimap_points
                    .iter()
                    .any(|p| p.tile_x == tx && p.tile_y == ty)
            };
            assert!(
                minimap_points.iter().any(|p| p
                    .kind
                    == green_tech_protocol::EntityKind::QuestShrine(
                        QuestShrineKind::AntlerGate
                    ) && p.team == 0)
            );
            assert!(
                minimap_points.iter().any(|p| p
                    .kind
                    == green_tech_protocol::EntityKind::WorldNpc(
                        green_tech_protocol::WorldNpcKind::HollowedWatchman
                    ) && p.team == 0)
            );
            assert!(pin_at(pilgrim_pos), "Pilgrim pin present");
            assert!(pin_at(watchman_pos), "Watchman pin present");
            assert!(pin_at(antler_pos), "Antler pin present");
            // The OTHER viewer (nothing discovered) sees none of the
            // secret pins — per-viewer gating, not a broadcast leak.
            let mut other_radar = state.world.lock().unwrap().build_radar_and_leaderboard();
            append_viewer_secret_points(&mut other_radar, &state.world.lock().unwrap(), other_pid);
            let ServerMsg::RadarAndLeaderboard { minimap_points, .. } = &other_radar else {
                panic!("expected RadarAndLeaderboard")
            };
            assert!(!minimap_points.iter().any(|p| p
                .kind
                == green_tech_protocol::EntityKind::QuestShrine(
                    QuestShrineKind::AntlerGate
                )));
            assert_eq!(
                minimap_points.len() - base_len,
                1,
                "the other viewer sees only the Pilgrim"
            );
        }

        // `PilgrimDialogue` is owner-routed (07 §1.1 item 6): only the
        // communing player's snapshot sees it.
        let dialogue = GameEventDto::PilgrimDialogue {
            player_id,
            offered_tithe: false,
        };
        assert!(keep_owner_routed_event(&dialogue, player_id));
        assert!(!keep_owner_routed_event(
            &dialogue,
            player_id.wrapping_add(1)
        ));
    }
}
