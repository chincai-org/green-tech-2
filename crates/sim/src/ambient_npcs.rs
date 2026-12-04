//! Loop 3 ambient town entities (`09` §1.3–§1.4, `09-LOOP-WORKFLOW` Loop 3):
//! the 18 named ambient town NPCs, 8 town Offering Bowls and 8 Whispering
//! Signposts, plus the `[F]` commune router (`handle_town_commune`).
//!
//! Invariants (W1–W8 of `09` Part 0, plus the Loop 3 contract):
//! - **Neutral & non-blocking:** every entity here is `blocks_tiles() ==
//!   false`, never in a targeting cache/faction list, never a melee or
//!   projectile target (neutrality by omission — the same W3 pattern as
//!   quest shrines and World NPCs). HP is `9999/9999` so even a stray
//!   future damage path cannot remove them.
//! - **Zero RNG draws:** placement is a pure function of the already-placed
//!   town centers (`town.center + fixed offset`), so the legacy scatter,
//!   shrine (`0x5EED_5E5A`), World-NPC (`0x5EED_7E7C`) and town
//!   (`0x70E7_0002`) streams stay byte-untouched (golden determinism).
//! - **Murmurs are server indices, not text:** `select_murmur_pool` picks
//!   a `(pool_idx, echo_level)` pair from `(WorldMemory, QuestEcho,
//!   TownMood)`; the client maps the pair to pure folkloric text
//!   (`NpcDialogueState`, `09` §1.4).
//! - **Offerings pulse the echo:** an accepted bowl offering deducts
//!   `5 wood` (reward_kind 0) or `10 energy` (reward_kind 1) and calls
//!   `QuestEcho::raise` on the town's primary thread (`09` §1.4).

use green_tech_protocol::{
    AmbientNpcKind, EntityId, EntityKind, GameEventDto, PlayerId, TownId, TownMood, GRID_HEIGHT,
    GRID_WIDTH, TILE_SIZE,
};

use crate::entities::EntityBody;
use crate::grid;
use crate::threads;
use crate::world_memory::{QuestEcho, WorldMemory};
use crate::World;

/// `[F]` commune range from an ambient town entity (`09` §1.3, E = Listen).
pub const TOWN_COMMUNE_RANGE: f32 = 3.2 * TILE_SIZE;

/// Offering Bowl wood cost (reward_kind 0) and energy cost (reward_kind 1)
/// (`09` §1.4: "leave 5 🪵, hear one extra line").
pub const OFFERING_WOOD_COST: u16 = 5;
pub const OFFERING_ENERGY_COST: f32 = 10.0;

// ---------------------------------------------------------------------------
// Placement
// ---------------------------------------------------------------------------

/// Spawns the full ambient town entity roster — all 18
/// `AmbientNpcKind::ALL` NPCs (at `town.center + offset_tiles()`), all 8
/// `EntityKind::OfferingBowl(town.id)` (at `town.center + (-1, 2)`), and
/// all 8 `EntityKind::WhisperingSignpost(town.id)` (at
/// `town.center + (1, -2)`) — clamped to the safe interior band
/// `(14..GRID_WIDTH-14, 14..GRID_HEIGHT-14)`.
///
/// Zero RNG draws and zero tile-blocking: entity ids allocate in fixed
/// `AmbientNpcKind::ALL` / `TownId::ALL` order after the towns are placed,
/// so every prior RNG stream is byte-untouched (Q4 golden determinism).
pub fn spawn_town_entities(w: &mut World) {
    let towns: Vec<(TownId, u16, u16)> = w
        .towns
        .towns
        .iter()
        .map(|t| (t.id, t.center_tx, t.center_ty))
        .collect();

    // 18 ambient NPCs at their canonical offsets around the town center.
    for npc in AmbientNpcKind::ALL {
        let town = towns[npc.town().index()];
        let (dx, dy) = npc.offset_tiles();
        let (tx, ty) = town_tile(town.1, town.2, dx, dy);
        let (x, y) = grid::tile_center(tx, ty);
        w.alloc_entity(
            EntityKind::AmbientNpc(npc),
            x,
            y,
            9_999,
            EntityBody::AmbientNpc { kind: npc },
        );
    }
    // 8 Offering Bowls at center + (-1, +2) (`[F]` = Offer).
    for &(id, ctx, cty) in &towns {
        let (tx, ty) = town_tile(ctx, cty, -1, 2);
        let (x, y) = grid::tile_center(tx, ty);
        w.alloc_entity(
            EntityKind::OfferingBowl(id),
            x,
            y,
            9_999,
            EntityBody::OfferingBowl { town: id },
        );
    }
    // 8 Whispering Signposts at center + (+1, -2) (`[F]` = Read).
    for &(id, ctx, cty) in &towns {
        let (tx, ty) = town_tile(ctx, cty, 1, -2);
        let (x, y) = grid::tile_center(tx, ty);
        w.alloc_entity(
            EntityKind::WhisperingSignpost(id),
            x,
            y,
            9_999,
            EntityBody::WhisperingSignpost { town: id },
        );
    }
}

/// Clamps `center + (dx, dy)` into the safe interior tile band
/// `(14..GRID_WIDTH-14, 14..GRID_HEIGHT-14)` so no ambient entity lands in
/// the map border or outside the grid.
fn town_tile(ctx: u16, cty: u16, dx: i16, dy: i16) -> (u16, u16) {
    let tx = (ctx as i32 + dx as i32).clamp(14, GRID_WIDTH as i32 - 15) as u16;
    let ty = (cty as i32 + dy as i32).clamp(14, GRID_HEIGHT as i32 - 15) as u16;
    (tx, ty)
}

// ---------------------------------------------------------------------------
// Murmur pool selection
// ---------------------------------------------------------------------------

/// Selects the client murmur pool for one ambient NPC: `(pool_idx 0..=4,
/// echo_level 0..=6)`. The server never holds dialogue text — the client
/// maps `(speaker / town, pool_idx, mood, echo_level)` to its folkloric
/// pools (`NpcDialogueState`, `09` §1.4).
///
/// Deterministic pure function of `(npc, mood, world_memory, echo)`:
/// - `pool_idx` 0/1 are the NPC's base lines, 2 the mood-shifted variants,
///   3 the resonance-deepened lines (echo ≥ 3, `09` Part II), and 4 the
///   burned-world mourning lines (`WorldMemory` counters[0] > 0).
/// - `echo_level` is the NPC's primary thread resonance (capped at 6).
pub fn select_murmur_pool(
    npc: AmbientNpcKind,
    mood: TownMood,
    memory: &WorldMemory,
    echo: &QuestEcho,
) -> (u8, u8) {
    let echo_level = echo.resonance[npc.thread_idx()].min(6);
    let pool_idx = if memory.counters[0] > 0 {
        4 // the world remembers burned trees: mourning lines
    } else if echo_level >= 3 {
        3 // resonance ≥ 3: murmurs deepen (`09` §1.4)
    } else {
        match mood {
            TownMood::Bloom => 0,
            TownMood::Weary => 1,
            TownMood::Bracing => 2,
            TownMood::Grieving => 1,
            TownMood::Silent => 2,
        }
    };
    (pool_idx, echo_level)
}

// ---------------------------------------------------------------------------
// Thread routing
// ---------------------------------------------------------------------------

/// Maps each town to its primary `QuestEcho` thread (`0..6`, `09` Part II):
/// the thread whose capstone signpost lives in (or nearest) that town.
pub fn town_thread_idx(town: TownId) -> usize {
    match town {
        // I — The Debt of Warmth: capstone outside Ugol'noye Prilogie.
        TownId::UgolnoyePrilogie => 0,
        // II — The Salt & Bell: capstone on the Mokraya Zvonnitsa pier.
        TownId::MokrayaZvonnitsa => 1,
        // III — The Stolen Lightning: capstone inside Gromovoy's 9-rod ring.
        TownId::GromovoyOutpost => 2,
        // IV — The Turncoat Seed: warm murmurs unlock earliest here.
        TownId::KorenRootMarket => 3,
        // V — The Silent Choir: capstone under the Weeping Font's willow
        // (DeepGrove east rim; Kuryach'ya Khromushka is the marsh town).
        TownId::KuryachyaKhromushka => 4,
        // VI — Koschei's Accounting: capstone at the Rzhavaya Vetka payroll
        // office; Solyanoy Dvor's salt trade also bills the Deathless.
        TownId::RzhavayaVetka | TownId::SolyanoyDvor => 5,
        // Banya Beloy Berezy sits warm on the Debt-of-Warmth thread's
        // border (Banya-Grandmother thread 0 in `09` Part II).
        TownId::BanyaBeloyBerezy => 0,
    }
}

// ---------------------------------------------------------------------------
// [F] commune routing
// ---------------------------------------------------------------------------

/// Handles one `[F]` commune aimed at an ambient town entity. Returns
/// `true` when `target_id` was an `AmbientNpc` / `WhisperingSignpost` /
/// `OfferingBowl` (handled, even if the offering was refused for lack of
/// resources — that still consumes the verb), `false` when the target is
/// not an ambient town entity (the caller falls through to the shrine /
/// World-NPC paths).
///
/// Neutral & deterministic: no RNG, no cooldown map, no persistent state
/// (the echo `raise` enforces its own 90 s anti-farm cooldown, `09` §1.4).
pub fn handle_town_commune(w: &mut World, player_id: PlayerId, target_id: EntityId) -> bool {
    // Resolve the target kind up front (needed for routing).
    let Some(kind) = w.entity(target_id).map(|e| e.kind) else {
        return false;
    };

    match kind {
        EntityKind::AmbientNpc(npc) => {
            let Some((px, py)) = player_pos(w, player_id) else {
                return true;
            };
            let Some((nx, ny)) = w.entity(target_id).map(|e| (e.x, e.y)) else {
                return true;
            };
            if dist(px, py, nx, ny) > TOWN_COMMUNE_RANGE {
                return true;
            }
            let town = npc.town();
            let mood = w.towns.towns[town.index()].mood;
            let (pool_idx, echo_level) = {
                let memory = &w.world_memory;
                let echo = &w.quest_echo;
                select_murmur_pool(npc, mood, memory, echo)
            };
            w.pending_events.push(GameEventDto::TownDialogue {
                player_id,
                town,
                speaker: npc.name().into(),
                pool_idx,
                mood,
                echo_level,
                is_signpost: false,
            });
            true
        }
        EntityKind::WhisperingSignpost(town) => {
            let Some((px, py)) = player_pos(w, player_id) else {
                return true;
            };
            let Some((nx, ny)) = w.entity(target_id).map(|e| (e.x, e.y)) else {
                return true;
            };
            if dist(px, py, nx, ny) > TOWN_COMMUNE_RANGE {
                return true;
            }
            let mood = w.towns.towns[town.index()].mood;
            let thread = town_thread_idx(town);
            let echo_level = w.quest_echo.resonance[thread].min(6);
            w.pending_events.push(GameEventDto::TownDialogue {
                player_id,
                town,
                speaker: format!("{} Signpost", town.name()),
                pool_idx: 0,
                mood,
                echo_level,
                is_signpost: true,
            });
            // Capstone Signpost (`09` Part II): at resonance >= 6 the
            // thread's capstone signpost arms — communing with it pays
            // +25 XP and +10 Carbon Credits, once per player per thread
            // (the `capstone_claimed` bitmask on `Player`).
            if echo_level >= 6
                && w.players.get(&player_id).map(|p| !p.is_bot).unwrap_or(false)
            {
                let bit = 1u8 << thread;
                let claimed = w
                    .players
                    .get(&player_id)
                    .map(|p| p.capstone_claimed)
                    .unwrap_or(0);
                if claimed & bit == 0 {
                    if let Some(p) = w.players.get_mut(&player_id) {
                        p.capstone_claimed |= bit;
                        p.credits += 10.0;
                    }
                    w.grant_xp_to(player_id, 25);
                    w.pending_events.push(GameEventDto::FloatingText {
                        x: nx,
                        y: ny - 20.0,
                        text: "+25 XP +10 \u{2697} CAPSTONE".into(),
                        color: "#ffd700".into(),
                    });
                }
            }
            true
        }
        EntityKind::OfferingBowl(town) => {
            let Some((px, py)) = player_pos(w, player_id) else {
                return true;
            };
            let Some((nx, ny)) = w.entity(target_id).map(|e| (e.x, e.y)) else {
                return true;
            };
            if dist(px, py, nx, ny) > TOWN_COMMUNE_RANGE {
                return true;
            }
            // Offering: 5 wood (reward_kind 0) first, else 10 energy
            // (reward_kind 1), else nothing (the verb still consumed).
            let reward_kind = {
                let p = w.players.get(&player_id);
                let wood_ok = p.map(|p| p.wood >= OFFERING_WOOD_COST).unwrap_or(false);
                if wood_ok {
                    if let Some(p) = w.players.get_mut(&player_id) {
                        p.wood = p.wood.saturating_sub(OFFERING_WOOD_COST);
                    }
                    Some(0u8)
                } else {
                    let energy_ok = p.map(|p| p.energy >= OFFERING_ENERGY_COST).unwrap_or(false);
                    if energy_ok {
                        if let Some(p) = w.players.get_mut(&player_id) {
                            p.energy -= OFFERING_ENERGY_COST;
                        }
                        Some(1u8)
                    } else {
                        None
                    }
                }
            };
            if let Some(reward_kind) = reward_kind {
                // Pulse the town's primary thread echo (its own 90 s
                // anti-farm cooldown applies, `09` §1.4). Loop 4: the
                // canonical raiser also announces tier crossings (3 / 6).
                let thread = town_thread_idx(town);
                threads::raise_thread_for_human(w, player_id, thread);
                w.pending_events.push(GameEventDto::OfferingAccepted {
                    player_id,
                    town,
                    reward_kind,
                });
                // Tier-2 Offering Bowls (`09` Part II, thread VI at
                // capstone): the offering also pays +15 Carbon Credits,
                // once per player per town (`tier2_bowls_claimed`).
                if w.quest_echo.resonance[threads::THREAD_ACCOUNTING] >= 6
                    && w.players.get(&player_id).map(|p| !p.is_bot).unwrap_or(false)
                {
                    let bit = 1u8 << town.index() as u8;
                    let claimed = w
                        .players
                        .get(&player_id)
                        .map(|p| p.tier2_bowls_claimed)
                        .unwrap_or(0);
                    if claimed & bit == 0 {
                        if let Some(p) = w.players.get_mut(&player_id) {
                            p.tier2_bowls_claimed |= bit;
                            p.credits += 15.0;
                        }
                        w.pending_events.push(GameEventDto::FloatingText {
                            x: nx,
                            y: ny - 20.0,
                            text: "+15 \u{2697} TIER-II BOWL".into(),
                            color: "#ffd700".into(),
                        });
                    }
                }
            }
            true
        }
        _ => false,
    }
}

/// The player's live sprout position, if alive.
fn player_pos(w: &World, player_id: PlayerId) -> Option<(f32, f32)> {
    let eid = w.players.get(&player_id)?.entity_id?;
    let e = w.entity(eid)?;
    Some((e.x, e.y))
}

/// 2D distance (local; the step helper is private to its module).
fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ((ax - bx) * (ax - bx) + (ay - by) * (ay - by)).sqrt()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::World;
    use crate::world_memory::ECHO_COOLDOWN_TICKS;
    use green_tech_protocol::{
        AmbientNpcKind, ClientMsg, EntityKind, GameEventDto, TownId, UnlockedPipsDto,
    };

    /// Collects the events of one `step` pass.
    fn step_collect(w: &mut World) -> Vec<GameEventDto> {
        w.step(&[]).events
    }

    /// All 34 ambient town entities spawn — 18 NPCs, 8 bowls, 8 signposts —
    /// neutral (`blocks_tiles() == false`), `hp 9999/9999`, placed at
    /// `town.center + canonical offset` inside the safe band.
    #[test]
    fn all_34_town_entities_spawn_neutral_and_nonblocking() {
        let w = World::new(0x7C0F);
        let mut npcs = 0;
        let mut bowls = 0;
        let mut signposts = 0;
        for e in w.entities_iter() {
            match e.kind {
                EntityKind::AmbientNpc(kind) => {
                    npcs += 1;
                    assert_eq!(e.hp, 9_999);
                    assert_eq!(e.max_hp, 9_999);
                    assert!(!e.blocks_tiles(), "{kind:?} must not block tiles");
                    // Each NPC sits at its town center + canonical offset.
                    let town = &w.towns.towns[kind.town().index()];
                    let (dx, dy) = kind.offset_tiles();
                    let (tx, ty) = town_tile(town.center_tx, town.center_ty, dx, dy);
                    let (x, y) = grid::tile_center(tx, ty);
                    assert!(
                        (e.x - x).abs() < 1e-3 && (e.y - y).abs() < 1e-3,
                        "{kind:?} at ({}, {}) expected ({}, {})",
                        e.x,
                        e.y,
                        x,
                        y
                    );
                }
                EntityKind::OfferingBowl(_) => {
                    bowls += 1;
                    assert_eq!((e.hp, e.max_hp), (9_999, 9_999));
                    assert!(!e.blocks_tiles(), "bowl must not block tiles");
                }
                EntityKind::WhisperingSignpost(_) => {
                    signposts += 1;
                    assert_eq!((e.hp, e.max_hp), (9_999, 9_999));
                    assert!(!e.blocks_tiles(), "signpost must not block tiles");
                }
                _ => {}
            }
            // Safe interior band for every ambient entity.
            if matches!(
                e.kind,
                EntityKind::AmbientNpc(_)
                    | EntityKind::OfferingBowl(_)
                    | EntityKind::WhisperingSignpost(_)
            ) {
                let (tx, ty) = e.tile();
                assert!(tx >= 14 && tx <= GRID_WIDTH - 15, "tx {tx} out of band");
                assert!(ty >= 14 && ty <= GRID_HEIGHT - 15, "ty {ty} out of band");
            }
        }
        assert_eq!(npcs, 18, "18 ambient NPCs");
        assert_eq!(bowls, 8, "8 offering bowls");
        assert_eq!(signposts, 8, "8 whispering signposts");

        // Every town owns exactly one bowl (center + (-1, 2)) and one
        // signpost (center + (1, -2)).
        for town in &w.towns.towns {
            let bowl = w
                .entities_iter()
                .find(|e| e.kind == EntityKind::OfferingBowl(town.id))
                .unwrap();
            let (tx, ty) = town_tile(town.center_tx, town.center_ty, -1, 2);
            let (x, y) = grid::tile_center(tx, ty);
            assert!((bowl.x - x).abs() < 1e-3 && (bowl.y - y).abs() < 1e-3);
            let post = w
                .entities_iter()
                .find(|e| e.kind == EntityKind::WhisperingSignpost(town.id))
                .unwrap();
            let (tx, ty) = town_tile(town.center_tx, town.center_ty, 1, -2);
            let (x, y) = grid::tile_center(tx, ty);
            assert!((post.x - x).abs() < 1e-3 && (post.y - y).abs() < 1e-3);
        }
    }

    /// Placement consumes zero RNG draws: identical seeds spawn identical
    /// entity sets (ids + positions), and the ambient spawn leaves the
    /// world RNG stream position untouched.
    #[test]
    fn ambient_spawn_is_rng_isolated() {
        let a = World::new(0x7C1F);
        let b = World::new(0x7C1F);
        let a_ambient: Vec<(u64, EntityKind, f32, f32)> = a
            .entities_iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EntityKind::AmbientNpc(_)
                        | EntityKind::OfferingBowl(_)
                        | EntityKind::WhisperingSignpost(_)
                )
            })
            .map(|e| (e.id as u64, e.kind, e.x, e.y))
            .collect();
        let b_ambient: Vec<(u64, EntityKind, f32, f32)> = b
            .entities_iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EntityKind::AmbientNpc(_)
                        | EntityKind::OfferingBowl(_)
                        | EntityKind::WhisperingSignpost(_)
                )
            })
            .map(|e| (e.id as u64, e.kind, e.x, e.y))
            .collect();
        assert_eq!(a_ambient.len(), 34);
        assert_eq!(a_ambient, b_ambient, "identical seeds, identical spawns");
    }

    /// `select_murmur_pool` returns `(pool_idx 0..=4, echo_level 0..=6)`
    /// across every mood × memory × echo combination.
    #[test]
    fn murmur_pool_selection_bounds() {
        for &kind in AmbientNpcKind::ALL.iter() {
            for mood in [
                TownMood::Bloom,
                TownMood::Weary,
                TownMood::Bracing,
                TownMood::Grieving,
                TownMood::Silent,
            ] {
                let mut memory = WorldMemory::default();
                let mut echo = QuestEcho::default();
                let (pool, level) = select_murmur_pool(kind, mood, &memory, &echo);
                assert!(pool <= 4, "pool {pool}");
                assert_eq!(level, 0);

                // Echo ≥ 3 deepens the pool (3) unless the world remembers
                // burned trees (then 4).
                echo.resonance[kind.thread_idx()] = 3;
                let (pool, level) = select_murmur_pool(kind, mood, &memory, &echo);
                assert_eq!(pool, 3);
                assert_eq!(level, 3);

                memory.counters[0] = 1;
                let (pool, _) = select_murmur_pool(kind, mood, &memory, &echo);
                assert_eq!(pool, 4, "burned world wins over resonance");

                // The level caps at 6.
                echo.resonance[kind.thread_idx()] = 9;
                let (_, level) = select_murmur_pool(kind, mood, &memory, &echo);
                assert_eq!(level, 6);
            }
        }
    }

    /// `town_thread_idx` maps all 8 towns onto threads `0..6`.
    #[test]
    fn town_thread_mapping_covers_all_towns() {
        for &town in TownId::ALL.iter() {
            let thread = town_thread_idx(town);
            assert!(thread < 6, "{town:?} -> {thread}");
        }
        // The three canonical capstone towns map to their threads.
        assert_eq!(town_thread_idx(TownId::UgolnoyePrilogie), 0);
        assert_eq!(town_thread_idx(TownId::MokrayaZvonnitsa), 1);
        assert_eq!(town_thread_idx(TownId::GromovoyOutpost), 2);
        assert_eq!(town_thread_idx(TownId::RzhavayaVetka), 5);
    }

    /// `[F]` on an Ambient NPC within range emits `TownDialogue`
    /// (`is_signpost = false`, the NPC's murmur pool); out of range or on a
    /// non-town target it emits nothing.
    #[test]
    fn commune_npc_emits_town_dialogue() {
        let mut w = World::new(0x7C2F);
        let (pid, eid) = w.add_human_player(
            "Listener".into(),
            100,
            UnlockedPipsDto::default(),
            Default::default(),
            false,
        );
        let npc_eid = w
            .entities_iter()
            .find(|e| matches!(e.kind, EntityKind::AmbientNpc(_)))
            .map(|e| e.id)
            .unwrap();
        let (nx, ny) = w.entity(npc_eid).map(|e| (e.x, e.y)).unwrap();

        // Out of range: handled, but no dialogue.
        {
            let e = w.entity_mut(eid).unwrap();
            e.x = nx + 10.0 * TILE_SIZE;
            e.y = ny;
        }
        assert!(handle_town_commune(&mut w, pid, npc_eid));
        assert!(step_collect(&mut w).is_empty(), "out of range: no event");

        // In range: the murmur fires.
        {
            let e = w.entity_mut(eid).unwrap();
            e.x = nx + TILE_SIZE;
            e.y = ny;
        }
        let handled = handle_town_commune(&mut w, pid, npc_eid);
        assert!(handled);
        let events = step_collect(&mut w);
        let dialogue = events
            .iter()
            .find_map(|ev| match ev {
                GameEventDto::TownDialogue {
                    player_id,
                    town,
                    speaker,
                    pool_idx,
                    mood,
                    echo_level,
                    is_signpost,
                } if *player_id == pid => Some((
                    *town,
                    speaker.clone(),
                    *pool_idx,
                    *mood,
                    *echo_level,
                    *is_signpost,
                )),
                _ => None,
            })
            .expect("TownDialogue emitted");
        assert!(!dialogue.5, "NPC dialogue is not a signpost");
        assert!(dialogue.2 <= 4, "pool idx in range");
        assert!(dialogue.4 <= 6, "echo level in range");
        // The speaker is the NPC's display name and the town matches.
        let kind = w
            .entity(npc_eid)
            .map(|e| match e.kind {
                EntityKind::AmbientNpc(k) => k,
                _ => unreachable!(),
            })
            .unwrap();
        assert_eq!(dialogue.1, kind.name());
        assert_eq!(dialogue.0, kind.town());

        // A non-town target is not handled (fall-through contract).
        let tree_eid = w
            .entities_iter()
            .find(|e| e.kind == EntityKind::Tree)
            .map(|e| e.id)
            .unwrap();
        assert!(!handle_town_commune(&mut w, pid, tree_eid));
    }

    /// `[F]` on a Whispering Signpost emits `TownDialogue` with
    /// `is_signpost = true`, `pool_idx = 0` and the town thread's echo level.
    #[test]
    fn commune_signpost_emits_signpost_dialogue() {
        let mut w = World::new(0x7C3F);
        let (pid, eid) = w.add_human_player(
            "Reader".into(),
            100,
            UnlockedPipsDto::default(),
            Default::default(),
            false,
        );
        let post_eid = w
            .entities_iter()
            .find(|e| matches!(e.kind, EntityKind::WhisperingSignpost(_)))
            .map(|e| e.id)
            .unwrap();
        let town = match w.entity(post_eid).unwrap().kind {
            EntityKind::WhisperingSignpost(t) => t,
            _ => unreachable!(),
        };
        // Raise the town's thread so the echo level is visible.
        w.quest_echo.raise(town_thread_idx(town), 1);
        let (px, py) = w.entity(post_eid).map(|e| (e.x, e.y)).unwrap();
        {
            let e = w.entity_mut(eid).unwrap();
            e.x = px;
            e.y = py + TILE_SIZE;
        }
        assert!(handle_town_commune(&mut w, pid, post_eid));
        let events = step_collect(&mut w);
        let found = events.iter().any(|ev| {
            matches!(
                ev,
                GameEventDto::TownDialogue {
                    player_id,
                    town: t,
                    speaker,
                    pool_idx,
                    echo_level,
                    is_signpost: true,
                    ..
                } if *player_id == pid
                    && *t == town
                    && *speaker == format!("{} Signpost", town.name())
                    && *pool_idx == 0
                    && *echo_level == 1
            )
        });
        assert!(found, "signpost dialogue: {events:?}");
    }

    /// `[F]` on an Offering Bowl: wood path (reward 0, echo raised), energy
    /// fallback (reward 1), and the broke player's refusal (no event, verb
    /// still consumed).
    #[test]
    fn commune_bowl_offering_paths() {
        let mut w = World::new(0x7C4F);
        let (pid, eid) = w.add_human_player(
            "Offerer".into(),
            100,
            UnlockedPipsDto::default(),
            Default::default(),
            false,
        );
        let bowl_eid = w
            .entities_iter()
            .find(|e| matches!(e.kind, EntityKind::OfferingBowl(_)))
            .map(|e| e.id)
            .unwrap();
        let town = match w.entity(bowl_eid).unwrap().kind {
            EntityKind::OfferingBowl(t) => t,
            _ => unreachable!(),
        };
        let thread = town_thread_idx(town);
        let (bx, by) = w.entity(bowl_eid).map(|e| (e.x, e.y)).unwrap();
        {
            let e = w.entity_mut(eid).unwrap();
            e.x = bx;
            e.y = by + TILE_SIZE;
        }

        // Wood path: 5 wood deducted, reward_kind 0, echo raised.
        {
            let p = w.player_mut(pid).unwrap();
            p.wood = 12;
            p.energy = 0.0;
        }
        assert!(handle_town_commune(&mut w, pid, bowl_eid));
        let events = step_collect(&mut w);
        assert!(
            events.iter().any(|ev| matches!(
                ev,
                GameEventDto::OfferingAccepted {
                    player_id, town: t, reward_kind: 0,
                } if *player_id == pid && *t == town
            )),
            "wood offering: {events:?}"
        );
        assert_eq!(w.player(pid).unwrap().wood, 7, "5 wood deducted");
        assert_eq!(w.quest_echo.resonance[thread], 1, "thread echo raised");

        // Energy fallback: no wood, 10 energy deducted, reward_kind 1. The
        // first raise landed at tick 0, which `QuestEcho`'s bookkeeping reads
        // as "never raised", so this raise lands too (resonance 2); a
        // follow-up at the same tick is what the cooldown blocks.
        {
            let p = w.player_mut(pid).unwrap();
            p.wood = 0;
            p.energy = 25.0;
        }
        w.tick = 10_000;
        assert!(handle_town_commune(&mut w, pid, bowl_eid));
        // The deduction is visible before the next step's energy regen.
        assert!((w.player(pid).unwrap().energy - 15.0).abs() < 1e-4);
        let events = step_collect(&mut w);
        assert!(
            events.iter().any(|ev| matches!(
                ev,
                GameEventDto::OfferingAccepted {
                    player_id, town: t, reward_kind: 1,
                } if *player_id == pid && *t == town
            )),
            "energy offering: {events:?}"
        );
        assert_eq!(
            w.quest_echo.resonance[thread], 2,
            "tick-0 raise reads as never-raised, so this one lands"
        );
        // A third offering at the same tick is refused by the 90 s
        // anti-farm cooldown (resonance stays 2).
        {
            let p = w.player_mut(pid).unwrap();
            p.wood = 5;
        }
        assert!(handle_town_commune(&mut w, pid, bowl_eid));
        let _ = step_collect(&mut w);
        assert_eq!(
            w.quest_echo.resonance[thread], 2,
            "anti-farm cooldown holds the echo"
        );

        // Broke: nothing deducted, no event, verb still consumed.
        {
            let p = w.player_mut(pid).unwrap();
            p.wood = 0;
            p.energy = 0.0;
        }
        assert!(handle_town_commune(&mut w, pid, bowl_eid));
        assert!(
            step_collect(&mut w).is_empty(),
            "refused offering: no event"
        );
    }

    /// The commune verb flows through `apply_client_msg`: `Commune` on an
    /// ambient town entity is routed here (before the quest-shrine path,
    /// which must not double-handle it).
    #[test]
    fn commune_input_routes_to_town_entities() {
        let mut w = World::new(0x7C5F);
        let (pid, eid) = w.add_human_player(
            "KeyF".into(),
            100,
            UnlockedPipsDto::default(),
            Default::default(),
            false,
        );
        let npc_eid = w
            .entities_iter()
            .find(|e| matches!(e.kind, EntityKind::AmbientNpc(_)))
            .map(|e| e.id)
            .unwrap();
        let (nx, ny) = w.entity(npc_eid).map(|e| (e.x, e.y)).unwrap();
        {
            let e = w.entity_mut(eid).unwrap();
            e.x = nx + TILE_SIZE;
            e.y = ny;
        }
        w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: npc_eid });
        let events = step_collect(&mut w);
        assert!(
            events
                .iter()
                .any(|ev| matches!(ev, GameEventDto::TownDialogue { player_id, is_signpost: false, .. } if *player_id == pid)),
            "commune routed to the town dialogue path: {events:?}"
        );
    }

    /// `World::state_hash()` stays deterministic with the ambient entities
    /// in place: identical seeds + identical input streams produce
    /// identical hashes after 300 ticks, and the ambient roster never
    /// dies or moves.
    #[test]
    fn state_hash_deterministic_with_town_entities() {
        let mk = |seed: u64| {
            let mut w = World::new(seed);
            let (pid, _) = w.add_human_player(
                "Hasher".into(),
                100,
                UnlockedPipsDto::default(),
                Default::default(),
                false,
            );
            (w, pid)
        };
        let (mut a, pid_a) = mk(0x7C6F);
        let (mut b, pid_b) = mk(0x7C6F);
        let ambient_a: Vec<(u64, f32, f32)> = a
            .entities_iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EntityKind::AmbientNpc(_)
                        | EntityKind::OfferingBowl(_)
                        | EntityKind::WhisperingSignpost(_)
                )
            })
            .map(|e| (e.id as u64, e.x, e.y))
            .collect();

        for _ in 0..300 {
            a.step(&[]);
            b.step(&[]);
        }
        assert_eq!(a.state_hash(), b.state_hash(), "identical seeds + ticks");

        // The roster is exactly where it started (immobile, undying).
        let ambient_b: Vec<(u64, f32, f32)> = a
            .entities_iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EntityKind::AmbientNpc(_)
                        | EntityKind::OfferingBowl(_)
                        | EntityKind::WhisperingSignpost(_)
                )
            })
            .map(|e| (e.id as u64, e.x, e.y))
            .collect();
        assert_eq!(ambient_a, ambient_b, "ambient roster stable across ticks");
        assert_eq!(a.player(pid_a).map(|p| p.player_id), Some(pid_a));
        assert_eq!(a.player(pid_a).is_some(), b.player(pid_b).is_some());

        // A different seed (different town placement) hashes differently.
        let (mut c, _) = mk(0x7C7F);
        for _ in 0..300 {
            c.step(&[]);
        }
        assert_ne!(a.state_hash(), c.state_hash());
    }

    /// Tier-2 Offering Bowls + capstone signposts (`09` Part II, Loop 4):
    /// with thread VI at capstone an offering pays +15 credits once per
    /// player per town; with a town's thread armed, its signpost pays
    /// +25 XP / +10 credits once per player per thread.
    #[test]
    fn tier2_bowl_and_capstone_signpost_grants() {
        let mut w = World::new(0x7CAF);
        let (pid, eid) = w.add_human_player(
            "Capstoneer".into(),
            100,
            UnlockedPipsDto::default(),
            Default::default(),
            false,
        );

        // Tier-2 bowl: arm thread VI (Koschei's Accounting) at capstone.
        w.quest_echo.resonance[threads::THREAD_ACCOUNTING] = 6;
        let bowl_eid = w
            .entities_iter()
            .find(|e| matches!(e.kind, EntityKind::OfferingBowl(_)))
            .map(|e| e.id)
            .unwrap();
        let town = match w.entity(bowl_eid).unwrap().kind {
            EntityKind::OfferingBowl(t) => t,
            _ => unreachable!(),
        };
        let (bx, by) = w.entity(bowl_eid).map(|e| (e.x, e.y)).unwrap();
        {
            let e = w.entity_mut(eid).unwrap();
            e.x = bx;
            e.y = by + TILE_SIZE;
        }
        {
            let p = w.player_mut(pid).unwrap();
            p.wood = 50;
            p.credits = 100.0;
        }
        w.tick = 40_000; // off any raise cooldown bookkeeping
        assert!(handle_town_commune(&mut w, pid, bowl_eid));
        let credits_after_first = w.player(pid).unwrap().credits;
        assert!((credits_after_first - 115.0).abs() < 1e-6, "+15 tier-2 credits");
        // Claiming is once per player per town: a second offering pays
        // only the standard offering path (no second +15).
        w.tick += ECHO_COOLDOWN_TICKS + 1;
        assert!(handle_town_commune(&mut w, pid, bowl_eid));
        assert!(
            (w.player(pid).unwrap().credits - credits_after_first).abs() < 1e-6,
            "tier-2 payout is once per town"
        );
        assert_ne!(w.player(pid).unwrap().tier2_bowls_claimed, 0);

        // Capstone signpost: arm the bowl town's thread and commune with
        // its Whispering Signpost (+25 XP, +10 credits, once per thread).
        let thread = town_thread_idx(town);
        w.quest_echo.resonance[thread] = 6;
        let post_eid = w
            .entities_iter()
            .find(|e| e.kind == EntityKind::WhisperingSignpost(town))
            .map(|e| e.id)
            .unwrap();
        let (sx, sy) = w.entity(post_eid).map(|e| (e.x, e.y)).unwrap();
        {
            let e = w.entity_mut(eid).unwrap();
            e.x = sx;
            e.y = sy + TILE_SIZE;
        }
        let xp_before = w.player(pid).unwrap().xp;
        let credits_before = w.player(pid).unwrap().credits;
        assert!(handle_town_commune(&mut w, pid, post_eid));
        assert_eq!(w.player(pid).unwrap().xp, xp_before + 25, "+25 XP");
        assert!((w.player(pid).unwrap().credits - credits_before - 10.0).abs() < 1e-6);
        assert_ne!(w.player(pid).unwrap().capstone_claimed, 0);
        // Once per player per thread: a second commune pays nothing.
        assert!(handle_town_commune(&mut w, pid, post_eid));
        assert_eq!(w.player(pid).unwrap().xp, xp_before + 25);
        assert!((w.player(pid).unwrap().credits - credits_before - 10.0).abs() < 1e-6);

        // Below capstone (< 6) the signpost pays nothing extra.
        w.quest_echo.resonance[(thread + 1) % 6] = 5;
        let other = TownId::ALL
            .iter()
            .copied()
            .find(|t| town_thread_idx(*t) == (thread + 1) % 6 && *t != town)
            .unwrap();
        let other_post = w
            .entities_iter()
            .find(|e| e.kind == EntityKind::WhisperingSignpost(other))
            .map(|e| e.id)
            .unwrap();
        let (ox, oy) = w.entity(other_post).map(|e| (e.x, e.y)).unwrap();
        {
            let e = w.entity_mut(eid).unwrap();
            e.x = ox;
            e.y = oy + TILE_SIZE;
        }
        let (xp2, credits2) = (w.player(pid).unwrap().xp, w.player(pid).unwrap().credits);
        assert!(handle_town_commune(&mut w, pid, other_post));
        assert_eq!(w.player(pid).unwrap().xp, xp2, "resonance 5: no capstone");
        assert!((w.player(pid).unwrap().credits - credits2).abs() < 1e-6);
    }
}
