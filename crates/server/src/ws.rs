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
/// wallet mutation actually changed them.
fn persist_if_changed(state: &AppState, player_id: PlayerId, before: (u32, UnlockedPipsDto)) {
    let uid = state
        .player_to_user
        .lock()
        .ok()
        .and_then(|m| m.get(&player_id).copied());
    let Some(uid) = uid else { return };
    let after = world_player_summary(state, player_id);
    if after.0 != before.0 || after.1 != before.1 {
        let _ = state.db.set_user_credits_and_pips(uid, after.0, &after.1);
    }
}

/// Saves the player's latest credits, pips, and xp on disconnect.
fn persist_player_progress(state: &AppState, user_id: i64, player_id: PlayerId) {
    if let Ok(world) = state.world.lock() {
        if let Some(p) = world.player(player_id) {
            let credits = p.credits.max(0.0) as u32;
            let eco = p.eco_score;
            let pips = p.unlocked_pips.clone();
            let _ = state
                .db
                .set_user_credits_pips_and_xp(user_id, credits, &pips, p.xp, eco);
        }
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
        loop {
            interval.tick().await;
            // Inputs were already applied via `apply_client_msg` on receipt.
            let step_events = state
                .world
                .lock()
                .map(|mut world| world.step(&[]))
                .unwrap_or_default();
            tick += 1;

            // Snapshot every connected client (player viewport culling).
            let senders: Vec<(PlayerId, UnboundedSender<ServerMsg>)> = state
                .client_senders
                .lock()
                .map(|m| m.iter().map(|(k, v)| (*k, v.clone())).collect())
                .unwrap_or_default();

            for (player_id, tx) in senders {
                let snapshot = {
                    let Ok(world) = state.world.lock() else {
                        continue;
                    };
                    let (vw, vh) = world
                        .player(player_id)
                        .map(|p| p.viewport)
                        .unwrap_or(DEFAULT_VIEWPORT);
                    world.build_snapshot_for_player(player_id, vw, vh, &step_events.events)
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
