//! The 30 TPS tick pipeline: input application, AI (bots, police officers,
//! Lumberjacks), movement, tree/structure growth, climate integration, the
//! wave director, projectiles, and the snapshot/DTO builders the server
//! broadcasts (`SPEC.md` §4).
//!
//! Execution order inside one [`World::step`] is fixed so that replays are
//! bit-exact; all RNG draws happen in deterministic (slot/id-ordered)
//! iteration order.

use green_tech_protocol::{
    xp_for_level, BotPersonality, ClientMsg, Direction, EntityId, EntityKind, EntitySnapshotDto,
    GameEventDto, HotbarSlot, LeaderboardEntryDto, MinimapPointDto, PlayerId, ProjectileDto,
    ProjectileKind, QuestShrineKind, ServerMsg, SproutClass, TreeStage, TreeStrain,
    UnlockedPipsDto, WorldNpcKind, EVOLUTION_LEVELS, TILE_SIZE,
};

use crate::config::*;
use crate::entities::{EntityBody, Knockback, Player, PlayerInputCmd, Projectile, StepEvents};
use crate::grid::{self, tile_center};
use crate::World;
use crate::TargetEntry;
use crate::{ai_bots, ai_lumberjacks, almanac_buffs, ambient_npcs, boss_theatre, chains, combat, cryptids, economy, living_world, momentum,
    pathfind, strains, threads};

/// The 12 cryptid kinds in canonical order (deterministic spawn evaluation).
fn cryptid_kinds() -> [green_tech_protocol::CryptidKind; 12] {
    use green_tech_protocol::CryptidKind;
    [
        CryptidKind::ZharPtitsa,
        CryptidKind::BabaYagaHut,
        CryptidKind::Rusalka,
        CryptidKind::KoscheiDuck,
        CryptidKind::Domovoi,
        CryptidKind::AlbinoStag,
        CryptidKind::BeetleSwarm,
        CryptidKind::MeteorCrater,
        CryptidKind::GhostSapling,
        CryptidKind::LeshyShadow,
        CryptidKind::Sirin,
        CryptidKind::Vodyanoy,
    ]
}

/// Carbon Credit cost of placing a bounty on a rival Sprout.
const BOUNTY_COST: f32 = 50.0;

// --- Pyro-Sawyer / Shield Harvester / boss-barrage tuning (local) ------
/// Pyro-Sawyer `ScorchBolt` stand-off band: fires when the target is in
/// [min, max] range (max = PYRO_SAWYER_RANGE).
const PYRO_SAWYER_MIN_RANGE: f32 = 280.0;
/// ScorchBolt: 1.5x damage multiplier vs trees/structures.
const SCORCH_BOLT_STRUCTURE_FACTOR: f32 = 1.5;
/// Shield Harvester: shield regen per second out of combat (full HP).
const SHIELD_REGEN_PER_SEC: u16 = 20;
const SHIELD_HARVESTER_SLAM_WINDUP_SECS: f32 = 0.9;
const SHIELD_HARVESTER_SLAM_DAMAGE: u16 = 45;
/// Slam triggers when 2+ targets stand within the slam radius.
const SHIELD_HARVESTER_SLAM_TARGETS: usize = 2;
/// Boss radial `BossSawblade` barrage cadence and blade count.
const BOSS_SAW_BARRAGE_SECS: f32 = 6.0;
const BOSS_SAW_BARRAGE_BLADES: usize = 10;
/// Power Core drop chance from Pyro-Sawyers / Shield Harvesters.
const POWER_CORE_DROP_CHANCE: f32 = 0.35;
/// Gale Chakram: total projectile life 0.95 s; the return leg starts once
/// `life` drops below this many seconds (0.45 s after launch).
const GALE_CHAKRAM_RETURN_AFTER_SECS: f32 = 0.5;
/// Arc Bolt chain: up to 3 extra targets within this radius of the impact.
const ARC_BOLT_CHAIN_RADIUS: f32 = 220.0;
const ARC_BOLT_CHAIN_TARGETS: usize = 3;
/// Arc Bolt chain: damage fraction retained per hop.
const ARC_BOLT_CHAIN_FALLOFF: f32 = 0.7;
/// Arc Bolt: `overclock_secs` set on nearby friendly turrets/stations.
const ARC_BOLT_OVERCLOCK_SECS: f32 = 5.0;
const ARC_BOLT_OVERCLOCK_RATE: f32 = 1.5;
/// Thorn Lance: root duration on hit.
const THORN_LANCE_ROOT_SECS: f32 = 1.5;

/// 1 Hz live strain auras (`03` §2 table 2): the effect one strain tree
/// radiates to entities inside its per-strain radius.
#[derive(Clone, Copy, PartialEq)]
enum StrainAura {
    /// Gaia Cherry: +1 HP/s on nearby allied structures.
    HealStructures(u16),
    /// Bramble Thorn: +2 HP/s on nearby allied walls.
    HealWalls(u16),
    /// Frost Pine: 1.2 s chill (0.75 slow factor) on Lumberjack-faction
    /// enemies.
    Chill,
    /// Spore-Cap Ash: 1 poison stack on Lumberjack-faction enemies.
    PoisonStack,
    /// Weeping Willow: water-film (2.0 s `statuses.wet`) on Lumberjacks.
    Wet,
    /// Golden Ginkgo: +1 energy/s to the owner inside the aura.
    OwnerEnergy,
    /// Volt Birch / Charcoal Bonsai: EcoTurret fire-cadence boost.
    TurretHaste,
}

/// Spore-Cap Ash aura: seconds of poison from one stack (60 ticks).
const SPORE_AURA_POISON_SECS: f32 = 60.0 / 30.0;
/// Volt Birch / Charcoal Bonsai aura: extra action-timer ticks per second
/// burned off allied EcoTurret fire cadence (fire-rate boost).
const TURRET_HASTE_TICKS: u32 = 5;

/// Corridor + damage parameters for the dash-line ability variants
/// (Leaf Dash / Razor Dash / Razor Dash+ / Phantom Dash).
#[derive(Clone, Copy)]
struct DashStrike<'a> {
    eid: EntityId,
    player_id: PlayerId,
    px: f32,
    py: f32,
    dx: f32,
    dy: f32,
    damage: u16,
    cause: &'a str,
}

/// Center + damage parameters for the EMP-burst ability variants
/// (EMP Vine-Net / EMP+ / Eco-Surge).
#[derive(Clone, Copy)]
struct EmpBurst {
    eid: EntityId,
    player_id: PlayerId,
    px: f32,
    py: f32,
    radius: f32,
    damage: u16,
    stun_secs: f32,
}

#[inline]
fn normalize(x: f32, y: f32) -> (f32, f32) {
    // Guard against NaN/Inf client input: non-finite components are zeroed
    // before the length computation so the result is always finite.
    let x = if x.is_finite() { x } else { 0.0 };
    let y = if y.is_finite() { y } else { 0.0 };
    let len = (x * x + y * y).sqrt();
    if len < 1e-5 {
        (0.0, 0.0)
    } else {
        (x / len, y / len)
    }
}

/// Display name for a Lumberjack-faction entity (KillFeed victim, snapshot
/// label).
fn lumberjack_display_name(kind: EntityKind) -> &'static str {
    match kind {
        EntityKind::RegularLumberjack => "Lumberjack",
        EntityKind::ChainsawBrute => "Chainsaw Brute",
        EntityKind::BulldozerMech => "Bulldozer Mech",
        EntityKind::CeoPolluterBoss => "CEO Polluter",
        EntityKind::MegaLumberjack => "MEGA-LUMBERJACK",
        EntityKind::PyroSawyer => "Pyro-Sawyer",
        EntityKind::ShieldHarvester => "Shield Harvester",
        _ => "Lumberjack",
    }
}

/// Sanitizes one client-supplied `f32` (aim angles, world coordinates,
/// viewport dims): non-finite values are replaced with `0.0` so NaN/Inf
/// never enters the deterministic world state.
#[inline]
fn finite_or_zero(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

#[inline]
fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ((ax - bx) * (ax - bx) + (ay - by) * (ay - by)).sqrt()
}

impl World {
    // =====================================================================
    // Server-facing input bridge
    // =====================================================================

    /// Applies one client message from `player_id` to the authoritative world.
    pub fn apply_client_msg(&mut self, player_id: PlayerId, msg: ClientMsg) {
        match msg {
            ClientMsg::Input {
                seq,
                move_x,
                move_y,
                sprint,
                aim_angle,
            } => {
                if let Some(p) = self.players.get_mut(&player_id) {
                    let (mx, my) = normalize(move_x, move_y);
                    p.input_seq = seq;
                    p.last_input = PlayerInputCmd {
                        player_id,
                        seq,
                        move_x: mx,
                        move_y: my,
                        sprint,
                        aim_angle: finite_or_zero(aim_angle),
                    };
                }
            }
            ClientMsg::PrimaryAction { world_x, world_y } => {
                self.perform_primary_action(
                    player_id,
                    finite_or_zero(world_x),
                    finite_or_zero(world_y),
                );
            }
            ClientMsg::PlaceStructure {
                slot,
                tile_x,
                tile_y,
            } => {
                // Dead players cannot build (and must not spend resources).
                if self
                    .players
                    .get(&player_id)
                    .map(|p| p.entity_id.is_none())
                    .unwrap_or(true)
                {
                    return;
                }
                let (target_x, target_y) = grid::tile_center(tile_x, tile_y);
                let (player_x, player_y) = self
                    .players
                    .get(&player_id)
                    .and_then(|p| p.entity_id)
                    .and_then(|eid| self.entity(eid))
                    .map(|e| (e.x, e.y))
                    .unwrap_or((target_x, target_y));
                let is_bot = self
                    .players
                    .get(&player_id)
                    .map(|p| p.is_bot)
                    .unwrap_or(false);
                match self.spawn_structure(player_id, slot, tile_x, tile_y) {
                    Ok(_) => {
                        // Plant is a world sound at the placement; structure
                        // build cues stay UI-private to the builder.
                        let cue = if slot == HotbarSlot::Slot1Sapling {
                            "plant"
                        } else {
                            "upgrade"
                        };
                        self.pending_events.push(GameEventDto::SoundCue {
                            cue: cue.into(),
                            x: if slot == HotbarSlot::Slot1Sapling {
                                Some(target_x)
                            } else {
                                None
                            },
                            y: if slot == HotbarSlot::Slot1Sapling {
                                Some(target_y)
                            } else {
                                None
                            },
                        });
                        self.pending_events.push(GameEventDto::ParticleBurst {
                            x: target_x,
                            y: target_y,
                            particle: "leaves".into(),
                            count: 10,
                            color: "#2ecc71".into(),
                        });
                    }
                    Err(reason) => {
                        if !is_bot {
                            let text = match reason {
                                "insufficient_wood" | "grove_pips_required" => "Need more Wood!",
                                "insufficient_biomass" | "no_upgrade_cost" => "Need more Biomass!",
                                "too_far" => "Too far away!",
                                "tile_occupied" => "Tile occupied!",
                                "cooldown_active" => "Cooldown!",
                                "cap_reached" => "Cap reached!",
                                _ => "Cannot build here!",
                            };
                            self.pending_events.push(GameEventDto::FloatingText {
                                x: player_x,
                                y: player_y,
                                text: text.into(),
                                color: "#ff6b6b".into(),
                            });
                        }
                    }
                }
            }
            ClientMsg::UseAbility { world_x, world_y } => {
                self.perform_use_ability(
                    player_id,
                    finite_or_zero(world_x),
                    finite_or_zero(world_y),
                );
            }
            ClientMsg::UseSecondaryPower { world_x, world_y } => {
                self.perform_use_secondary_power(
                    player_id,
                    finite_or_zero(world_x),
                    finite_or_zero(world_y),
                );
            }
            ClientMsg::BuyTechPip { branch } => {
                // Dead players cannot buy pips (no spending while dead).
                if self
                    .players
                    .get(&player_id)
                    .map(|p| p.entity_id.is_none())
                    .unwrap_or(true)
                {
                    return;
                }
                if let Some(p) = self.players.get_mut(&player_id) {
                    if economy::buy_pip(p, branch).is_some() {
                        self.metrics.tech_pips_bought += 1;
                        self.pending_events.push(GameEventDto::SoundCue {
                            cue: "upgrade".into(),
                            x: None,
                            y: None,
                        });
                    }
                }
            }
            ClientMsg::SelectEvolution { target_class } => {
                let ok = self
                    .players
                    .get(&player_id)
                    .map(|p| {
                        p.pending_evolution.is_some()
                            && economy::validate_evolution(p, target_class).is_ok()
                    })
                    .unwrap_or(false);
                if ok {
                    self.evolve_player(player_id, target_class);
                }
            }
            ClientMsg::PlaceBounty { target_player_id } => {
                // Dead players cannot place bounties (no spending while dead).
                if self
                    .players
                    .get(&player_id)
                    .map(|p| p.entity_id.is_none())
                    .unwrap_or(true)
                {
                    return;
                }
                let has_credits = self
                    .players
                    .get(&player_id)
                    .map(|p| p.credits >= BOUNTY_COST)
                    .unwrap_or(false);
                let target_exists = self.players.contains_key(&target_player_id);
                let already = self
                    .bounties
                    .iter()
                    .any(|&(pc, tg, _)| pc == player_id && tg == target_player_id);
                if has_credits && target_exists && !already {
                    self.bounties
                        .push((player_id, target_player_id, BOUNTY_COST as u32));
                    if let Some(p) = self.players.get_mut(&player_id) {
                        p.credits -= BOUNTY_COST;
                    }
                    self.pending_events.push(GameEventDto::SoundCue {
                        cue: "bounty".into(),
                        x: None,
                        y: None,
                    });
                }
            }
            ClientMsg::SendEmote { emote_id } => {
                // Dead players cannot emote.
                if self
                    .players
                    .get(&player_id)
                    .map(|p| p.entity_id.is_none())
                    .unwrap_or(true)
                {
                    return;
                }
                self.pending_events.push(GameEventDto::EmoteBubble {
                    player_id,
                    emote_id,
                });
            }
            ClientMsg::Viewport { width, height } => {
                let (width, height) = (finite_or_zero(width), finite_or_zero(height));
                if let Some(p) = self.players.get_mut(&player_id) {
                    p.viewport = (width.max(200.0), height.max(200.0));
                }
            }
            ClientMsg::Join { .. } | ClientMsg::Ping { .. } => {}

            // --- Living-world input verbs (03; server only forwards, the
            // sim validates authoritatively) ------------------------------
            ClientMsg::DropRelic => {
                self.drop_relic(player_id);
            }
            ClientMsg::BreakBargain => {
                self.begin_break_bargain(player_id);
            }
            ClientMsg::AcceptHybridEvo { accept } => {
                self.accept_hybrid_evo(player_id, accept);
            }
            ClientMsg::Commune { shrine_id } => {
                // Commune routing by entity kind: ambient town entities
                // (`09` §1.4, Loop 3 — NPC murmur / signpost riddle / bowl
                // offering) handle the verb first; `WorldNpc(_)` → the World
                // NPC director (Pilgrim dialogue/Tithe, Watchman duel
                // challenge); Loop-6 relic props (the toll stump, the Ash
                // Kiln bottle feeding, the defector trade) next; anything
                // else falls through to the Quest Shrine path (`06` §1.3).
                if !ambient_npcs::handle_town_commune(self, player_id, shrine_id)
                    && !self.relic_quests_loop6_commune(player_id)
                    && !self.relic_quests_loop7_commune(player_id)
                    && !self.relic_quests_loop8_commune(player_id)
                    && !self.relic_quests_stupa_kiln_gratitude(player_id)
                    && !self.relic_quests_hearth_pay_biomass(player_id)
                {
                    let is_world_npc = self
                        .entity(shrine_id)
                        .map(|e| e.kind.world_npc_kind().is_some())
                        .unwrap_or(false);
                    if is_world_npc {
                        let mut npcs = std::mem::take(&mut self.world_npcs);
                        npcs.commune(self, player_id, shrine_id);
                        self.world_npcs = npcs;
                    } else {
                        let mut quests = std::mem::take(&mut self.quests);
                        quests.commune(self, player_id, shrine_id);
                        self.quests = quests;
                    }
                }
            }
        }
    }

    // =====================================================================
    // Primary action (E / left-click)
    // =====================================================================

    /// Spawn Grace gate (`07` §5.5): true when the target Sprout is inside
    /// its 5 s grace window. Blocking damage sources: bot-owned turret /
    /// officer / mortar projectiles (owner is a bot player) and hostile
    /// (Lumberjack-faction) projectiles/melee. Human PvP melee stays live.
    fn sprout_in_spawn_grace(&self, id: EntityId) -> bool {
        self.entity(id)
            .map(|e| match &e.body {
                EntityBody::Sprout { spawn_grace_ticks, .. } => *spawn_grace_ticks > 0,
                _ => false,
            })
            .unwrap_or(false)
    }

    /// Whether `pid` is a bot player (grace blocks bot-owned fire).
    fn player_is_bot(&self, pid: PlayerId) -> bool {
        self.players.get(&pid).map(|p| p.is_bot).unwrap_or(false)
    }

    /// Raider/Stalker/ApexStalker melee-preference check (`07` task fix):
    /// true when a `Tree`, `OvergrowthPatch`, or enemy structure is within
    /// melee reach (`dist <= reach + e.radius()`) AND closer to
    /// `(target_x, target_y)` than any enemy unit (enemy Sprout or
    /// Lumberjack-faction entity) — the dart line is blocked, so the swing
    /// resolves as a chop/break instead.
    fn has_closer_chop_target(
        &self,
        eid: EntityId,
        player_id: PlayerId,
        origin: (f32, f32),
        aim: (f32, f32),
        reach: f32,
    ) -> bool {
        let (px, py) = origin;
        let (target_x, target_y) = aim;
        let mut best_chop: Option<f32> = None;
        let mut best_enemy: Option<f32> = None;
        for &id in &self.grid.query_radius(px, py, reach + TILE_SIZE) {
            if id == eid {
                continue;
            }
            let Some(e) = self.entity(id) else { continue };
            if dist(px, py, e.x, e.y) > reach + e.radius() {
                continue;
            }
            let is_chop = e.kind == EntityKind::Tree
                || e.kind == EntityKind::OvergrowthPatch
                || (e.kind.is_structure()
                    && e.body.owner().map(|o| o != player_id).unwrap_or(false));
            let is_enemy = e.kind.is_lumberjack_faction()
                || (e.kind == EntityKind::Sprout
                    && e.body.owner().map(|o| o != player_id).unwrap_or(false));
            let d_click = dist(e.x, e.y, target_x, target_y);
            if is_chop {
                best_chop = Some(best_chop.map_or(d_click, |b: f32| b.min(d_click)));
            }
            if is_enemy {
                best_enemy = Some(best_enemy.map_or(d_click, |b: f32| b.min(d_click)));
            }
        }
        match (best_chop, best_enemy) {
            (Some(c), Some(en)) => c < en,
            (Some(_), None) => true,
            _ => false,
        }
    }

    /// Chop a nearby tree / overgrowth patch, melee a nearby Lumberjack or
    /// enemy Sprout, or fire a Seed Dart (Raider lineage).
    pub fn perform_primary_action(&mut self, player_id: PlayerId, target_x: f32, target_y: f32) {
        let p = match self.players.get(&player_id).cloned() {
            Some(p) => p,
            None => return,
        };
        let eid = match p.entity_id {
            Some(e) => e,
            None => return,
        };
        let (px, py, melee_cd, melee_dmg, class) = match self.entity(eid) {
            Some(e) => match &e.body {
                EntityBody::Sprout { sprout_class, .. } => {
                    let dmg = sprout_class.melee_power();
                    let cd = match &e.body {
                        EntityBody::Sprout { melee_cooldown, .. } => *melee_cooldown,
                        _ => 1.0,
                    };
                    (e.x, e.y, cd, dmg, *sprout_class)
                }
                _ => return,
            },
            None => return,
        };
        // Per-level melee growth: +3% damage per level above 1.
        let level_scale = 1.0 + LEVEL_MELEE_DMG_PER_LEVEL * (p.level.saturating_sub(1)) as f32;
        let melee_dmg = ((melee_dmg as f32) * level_scale).round() as u16;
        // Firebird Frenzy: +50% melee/chop damage while active (LORE.md §3.2).
        let firebird_active = self
            .entity(eid)
            .and_then(|e| match &e.body {
                EntityBody::Sprout { firebird_until, .. } => *firebird_until,
                _ => None,
            })
            .map(|u| self.tick < u)
            .unwrap_or(false);
        let melee_dmg = if firebird_active {
            ((melee_dmg as f32) * (1.0 + FIREBIRD_DMG_BONUS)).round() as u16
        } else {
            melee_dmg
        };
        // Kiln-Forged Bark (Q-3 blessing, `06` §4.3): +12% / +6% Echo melee
        // damage vs the Lumberjack faction. Applied when the swing resolves
        // against an LJ target (below) so PvP damage stays untouched.
        let kiln_bonus = self.kiln_forged_melee_bonus(player_id);
        // Almanac Blessings — the Lumberjack-faction damage family (08 §2,
        // cap +10.0%): hybrid_02 +3% vs the faction, cryptid_04 +5% vs
        // boss-tier, strain_09 +4% vs Pyro-Sawyers, fever_05 +8% vs the
        // Mega while the Alert is live. Applied per-target below, gated on
        // the target kind so PvP melee stays untouched (08 §1.5 band).
        let ab_melee = self.almanac_bonuses(player_id);

        // Ranged primary for the Stalker line — unless a choppable/breakable
        // thing is inside melee reach and closer to the aim point than any
        // enemy unit (then the swing chops/breaks instead of firing,
        // `07` task fix: Raiders melee trees, overgrowth, and enemy
        // structures that stand between them and their dart line).
        let reach = MELEE_REACH * 2.5;
        let melee_preferred = matches!(
            class,
            SproutClass::Raider | SproutClass::Stalker | SproutClass::ApexStalker
        ) && melee_cd <= 0.0
            && self.has_closer_chop_target(eid, player_id, (px, py), (target_x, target_y), reach);
        if matches!(
            class,
            SproutClass::Raider | SproutClass::Stalker | SproutClass::ApexStalker
        ) && melee_cd <= 0.0
            && p.energy >= SEED_DART_ENERGY as f32
            && !melee_preferred
        {
            let (dx, dy) = normalize(target_x - px, target_y - py);
            self.fire_projectile(
                player_id,
                ProjectileKind::SeedDart,
                px,
                py,
                dx,
                dy,
                SEED_DART_SPEED,
                SEED_DART_DAMAGE,
                0.7,
                false,
                None,
                None,
                false,
            );
            if class != SproutClass::Raider {
                // Dual darts for tier 2+.
                let (dx, dy) = rotate(dx, dy, 0.09);
                self.fire_projectile(
                    player_id,
                    ProjectileKind::SeedDart,
                    px,
                    py,
                    dx,
                    dy,
                    SEED_DART_SPEED,
                    SEED_DART_DAMAGE,
                    0.7,
                    false,
                    None,
                    None,
                    false,
                );
            }
            if class == SproutClass::ApexStalker {
                // Seed Burst (DESIGN.md §4): the tier-3 Apex Stalker's primary
                // fires SEED_BURST_PROJECTILES spread darts.
                let spread = 0.09;
                let mut angle = -spread;
                for _ in 0..(SEED_BURST_PROJECTILES - 2) {
                    let (dx, dy) = rotate(dx, dy, angle);
                    self.fire_projectile(
                        player_id,
                        ProjectileKind::SeedDart,
                        px,
                        py,
                        dx,
                        dy,
                        SEED_DART_SPEED,
                        SEED_DART_DAMAGE,
                        0.7,
                        false,
                        None,
                        None,
                        false,
                    );
                    angle += spread;
                }
            }
            if let Some(p) = self.players.get_mut(&player_id) {
                p.energy -= SEED_DART_ENERGY as f32;
            }
            if let Some(e) = self.entity_mut(eid) {
                if let EntityBody::Sprout { melee_cooldown, .. } = &mut e.body {
                    *melee_cooldown = RANGED_COOLDOWN;
                }
            }
            return;
        }

        if melee_cd > 0.0 {
            return;
        }

        // Loop 5 (`09` Part III): melee-swing relic hooks. A swing over a
        // fresh burn pit scoops the Live Ember (relic_02); a swing within
        // the catch window catches the swallowed Duck (relic_01).
        self.relic_quests_swing_at_pit(player_id, px, py);
        self.relic_quests_catch_duck(player_id);
        // Loop 8 (`09` Part III relic_15): an attack breaks the song-pull
        // passivity.
        self.relic_quests_on_combat_action(player_id);
        // Loop 6 (`09` Part III): a swing at the Yava-Tree accelerates its
        // reverse aging (relic_06); a swing with the full second bottle
        // over a burn scar smashes the cloud (relic_07 climax).
        if self.relic_quests_chop_yava(player_id) {
            return;
        }
        if self.relic_quests_smash_bottle(player_id, px, py) {
            // The bottle breaks — the swing resolves on the quest surface
            // only (no chop on the scar).
            return;
        }

        // Find the best melee target within extended reach (~2.75 tiles).
        let aoe = matches!(class, SproutClass::GaiaTitan);
        let mut targets: Vec<(EntityId, EntityKind, f32, f32)> = Vec::new();
        for &id in &self.grid.query_radius(px, py, reach + TILE_SIZE) {
            if id == eid {
                continue;
            }
            if let Some(e) = self.entity(id) {
                let is_tree = e.kind == EntityKind::Tree;
                let is_over = e.kind == EntityKind::OvergrowthPatch;
                let is_lj = e.kind.is_lumberjack_faction();
                let is_enemy_sprout = e.kind == EntityKind::Sprout
                    && e.body.owner().map(|o| o != player_id).unwrap_or(false);
                // Enemy structures are valid melee targets (siege swings).
                let is_enemy_structure = e.kind.is_structure()
                    && e.body.owner().map(|o| o != player_id).unwrap_or(false);
                // The Awakened Watchman is duel-targetable (by its
                // challenger only — the damage arm re-checks; `07` §2.4).
                let is_awakened_watchman = matches!(
                    e.kind,
                    EntityKind::WorldNpc(WorldNpcKind::HollowedWatchman)
                ) && self.world_npcs.is_awakened_watchman(id);
                if (is_tree
                    || is_over
                    || is_lj
                    || is_enemy_sprout
                    || is_enemy_structure
                    || is_awakened_watchman)
                    && dist(px, py, e.x, e.y) <= reach + e.radius()
                {
                    targets.push((id, e.kind, e.x, e.y));
                }
            }
        }
        // Prefer the candidate closest to the click point.
        targets.sort_by(|a, b| {
            dist(a.2, a.3, target_x, target_y)
                .partial_cmp(&dist(b.2, b.3, target_x, target_y))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let take = if aoe {
            targets.len()
        } else {
            targets.len().min(1)
        };
        let mut hit_any = false;
        for &(id, kind, tx, ty) in targets.iter().take(take) {
            hit_any = true;
            match kind {
                EntityKind::Tree => self.chop_tree(id, &p),
                EntityKind::OvergrowthPatch => self.harvest_overgrowth(id, &p),
                EntityKind::WorldNpc(_) => {
                    // The Awakened Watchman is duel-damageable by its
                    // challenger only (`07` §2.4); the Pilgrim and the
                    // dormant post are neutral and take nothing (W3).
                    let defeated;
                    {
                        let mut npcs = std::mem::take(&mut self.world_npcs);
                        defeated = npcs.watchman_take_damage(self, player_id, melee_dmg);
                        self.world_npcs = npcs;
                    }
                    if defeated {
                        self.pending_events.push(GameEventDto::FloatingText {
                            x: tx,
                            y: ty,
                            text: format!("-{melee_dmg}"),
                            color: "#cfe8ff".into(),
                        });
                    }
                }
                _ if kind.is_structure() => {
                    // Enemy-structure melee siege: same routing as the
                    // projectile siege path (removal + wood-chip burst +
                    // salvage for the attacker).
                    // relic_08 (Overclocked Chainsaw Tooth): +4% chop damage
                    // vs structures (the harvest-adjacent structure axis,
                    // 08 §2.1 bit 7; capped with the harvest family).
                    let siege_dmg = ((melee_dmg as f32)
                        * (1.0 + ab_melee.relic08_structure_chop_dmg))
                        .round() as u16;
                    let mut killed = false;
                    if let Some(e) = self.entity_mut(id) {
                        e.last_hit_by = Some(eid);
                        killed = e.take_damage(siege_dmg);
                    }
                    if killed {
                        self.on_structure_destroyed_by_projectile(id, player_id, false);
                    }
                    self.pending_events.push(GameEventDto::FloatingText {
                        x: tx,
                        y: ty,
                        text: format!("-{siege_dmg}"),
                        color: "#ffffff".into(),
                    });
                    self.pending_events.push(GameEventDto::ParticleBurst {
                        x: tx,
                        y: ty,
                        particle: "wood_chip".into(),
                        count: 8,
                        color: "#fbbf24".into(),
                    });
                }
                _ => {
                    let mut killed = false;
                    // Kiln-Forged Bark + Almanac Blessings apply only vs
                    // the Lumberjack faction.
                    let mut dmg_mult = 1.0 + kiln_bonus;
                    if kind.is_lumberjack_faction() {
                        let mut almanac_lj = ab_melee.hybrid02_lumberjack_melee;
                        if kind.is_boss() {
                            almanac_lj += ab_melee.cryptid04_boss_dmg;
                        }
                        if kind == EntityKind::PyroSawyer {
                            almanac_lj += ab_melee.strain09_pyro_dmg;
                        }
                        if kind == EntityKind::MegaLumberjack && self.climate.is_mega_alert() {
                            almanac_lj += ab_melee.fever05_mega_alert_dmg;
                        }
                        dmg_mult += almanac_lj.min(almanac_buffs::caps::LUMBERJACK_DMG);
                    }
                    // relic_11 (08 §2): +5% damage vs Wet enemies (the
                    // Weeping Willow water-film primer pays off here).
                    if self
                        .entity(id)
                        .map(|e| e.statuses.wet > 0.0)
                        .unwrap_or(false)
                    {
                        dmg_mult +=
                            ab_melee.relic11_wet_dmg.min(almanac_buffs::caps::WET_DMG);
                    }
                    let dmg = ((melee_dmg as f32) * dmg_mult).round() as u16;
                    if let Some(e) = self.entity_mut(id) {
                        e.last_hit_by = Some(eid);
                        killed = e.take_damage(dmg);
                    }
                    if kind.is_lumberjack_faction() {
                        if let Some(e) = self.entity_mut(id) {
                            combat::apply_knockback(e, px, py);
                        }
                        if killed {
                            self.kill_lumberjack(id, Some(player_id));
                        }
                    } else if killed {
                        self.kill_sprout(id, Some(player_id), "melee");
                    }
                    self.pending_events.push(GameEventDto::FloatingText {
                        x: tx,
                        y: ty,
                        text: format!("-{dmg}"),
                        color: "#ffffff".into(),
                    });
                    self.pending_events.push(GameEventDto::ParticleBurst {
                        x: tx,
                        y: ty,
                        particle: "sparks".into(),
                        count: 8,
                        color: "#ff6b6b".into(),
                    });
                }
            }
        }
        if hit_any {
            // Grace ends on aggression (`07` §5.5): landing outgoing melee
            // damage zeroes the attacker's own spawn grace.
            if let Some(e) = self.entity_mut(eid) {
                if let EntityBody::Sprout { spawn_grace_ticks, .. } = &mut e.body {
                    *spawn_grace_ticks = 0;
                }
            }
            if let Some(e) = self.entity_mut(eid) {
                if let EntityBody::Sprout { melee_cooldown, overdrive_secs, .. } = &mut e.body {
                    // Overdrive: +35% attack rate (cooldowns tick 1.35x
                    // faster, equivalent to a 1/1.35 set value).
                    // relic_06 (Hourglass Bark, 08 §2.1): chop cooldown
                    // −3% — your personal clock stays a shade fast.
                    *melee_cooldown = MELEE_COOLDOWN
                        / (1.0
                            + if *overdrive_secs > 0.0 { 0.35 } else { 0.0 }
                            + ab_melee.relic06_chop_cooldown_reduction);
                }
            }
            self.pending_events.push(GameEventDto::SoundCue {
                cue: "chop".into(),
                x: Some(target_x),
                y: Some(target_y),
            });
        }
        if !hit_any {
            // E-tap Axe-Parry (`02` §2.2, wired `06` §4.2): a whiffed swing
            // is a parry attempt. A hostile projectile within
            // `MELEE_REACH × 1.25` and a ±45° frontal arc is deflected:
            // ownership flips to the parrying player, velocity ×1.25,
            // redirected at the nearest Lumberjack-faction entity. The
            // trade costs the swing (0.5 s melee cooldown).
            let (facing_dx, facing_dy) = {
                let (nx, ny) = normalize(target_x - px, target_y - py);
                (nx, ny)
            };
            let parry_reach = MELEE_REACH * 1.25;
            let mut parried: Option<usize> = None;
            for (i, pr) in self.projectiles.iter().enumerate() {
                if !pr.hostile {
                    continue;
                }
                let d = dist(pr.x, pr.y, px, py);
                if d > parry_reach + pr.radius {
                    continue;
                }
                // Frontal arc ±45°: the vector from the sprout toward the
                // projectile dotted with the facing direction (you deflect
                // what you swing toward).
                let (ix, iy) = if d > 1e-5 {
                    ((pr.x - px) / d, (pr.y - py) / d)
                } else {
                    (0.0, -1.0)
                };
                if ix * facing_dx + iy * facing_dy >= std::f32::consts::FRAC_1_SQRT_2 * 0.99 {
                    parried = Some(i);
                    break;
                }
            }
            if let Some(idx) = parried {
                // Redirect at the nearest Lumberjack-faction entity within
                // 12 tiles (manual aim fallback: keep the reflect-normal).
                let (mut ndx, mut ndy) = (facing_dx, facing_dy);
                let mut best_d = TILE_SIZE * 12.0;
                for e in self.entities_iter() {
                    if !e.kind.is_lumberjack_faction() {
                        continue;
                    }
                    let d = dist(e.x, e.y, px, py);
                    if d < best_d {
                        best_d = d;
                        let (nx, ny) = normalize(e.x - px, e.y - py);
                        ndx = nx;
                        ndy = ny;
                    }
                }
                let (pxx, pyy) = (px, py);
                if let Some(pr) = self.projectiles.get_mut(idx) {
                    let speed = pr.speed() * 1.25;
                    pr.owner = player_id;
                    pr.hostile = false;
                    pr.x = pxx;
                    pr.y = pyy;
                    pr.vx = ndx * speed;
                    pr.vy = ndy * speed;
                }
                // Storm-Touched parry-window bonus (`06` §4.3) extends the
                // 7-tick window (+2 full / +1 Echo); hybrid_05 (Perun's
                // Storm-Warden, 08 §2.5) adds +1 tick more (hard,
                // non-percentage).
                let window = PARRY_WINDOW_TICKS
                    + self.storm_touched_parry_bonus(player_id)
                    + self.almanac_bonuses(player_id).hybrid05_parry_extra_ticks;
                let until = self.tick + window as u64;
                if let Some(e) = self.entity_mut(eid) {
                    if let EntityBody::Sprout { parry_until, .. } = &mut e.body {
                        *parry_until = Some(until);
                    }
                }
                // Parry costs the swing (02 §2.2: no melee refund).
                if let Some(e) = self.entity_mut(eid) {
                    if let EntityBody::Sprout { melee_cooldown, .. } = &mut e.body {
                        *melee_cooldown = 0.5;
                    }
                }
                self.pending_events.push(GameEventDto::ParryLanded {
                    player_id,
                    x: px,
                    y: py,
                });
                // Loop 4 (`09` Part II, thread III): every human parry
                // feeds the Stolen Lightning's echo (bot-inert, Q9-7; the
                // raiser checks).
                threads::raise_thread_for_human(self, player_id, threads::THREAD_LIGHTNING);
                // Loop 7 (`09` Part III relic_09): a Gaia-Bloom parry on
                // the beat at the triangle center awakens the choir.
                self.relic_quests_on_parry(player_id, px, py);
                // Q-4 Storm Stone hook (`06` §4.2): parries within 6 tiles
                // of the stone count toward stage II.
                let mut quests = std::mem::take(&mut self.quests);
                quests.on_parry_landed(self, player_id, px, py);
                self.quests = quests;
                return;
            }
        }
        if !hit_any && !p.is_bot {
            // Out-of-reach hint: a choppable thing is near the click point,
            // so nudge the human player closer instead of a silent whiff.
            let near = self
                .grid
                .query_radius(target_x, target_y, TILE_SIZE * 5.5)
                .iter()
                .any(|&id| {
                    self.entity(id).is_some_and(|e| {
                        (e.kind == EntityKind::Tree
                            || e.kind == EntityKind::OvergrowthPatch
                            || e.kind.is_lumberjack_faction())
                            && dist(e.x, e.y, target_x, target_y) <= TILE_SIZE * 5.5
                    })
                });
            if near {
                if self.tick.is_multiple_of(24) {
                    // Throttled to once per 0.8s so holding click out of
                    // range doesn't stack identical floating texts.
                    self.pending_events.push(GameEventDto::FloatingText {
                        x: px,
                        y: py - 24.0,
                        text: "Walk closer to hit!".into(),
                        color: "#ffd166".into(),
                    });
                }
                if let Some(e) = self.entity_mut(eid) {
                    if let EntityBody::Sprout { melee_cooldown, .. } = &mut e.body {
                        *melee_cooldown = 0.25;
                    }
                }
            }
        }
    }

    /// Chops `tree_id` with `player`: every hit grants partial wood, XP,
    /// and juice; the killing hit pays the full-harvest bonus.
    fn chop_tree(&mut self, tree_id: EntityId, player: &Player) {
        // Loop 8 (`09` Part III relic_16): the Midnight Fern is
        // invulnerable while healthy — chops land only while it wilts
        // (Cool / Gaia Bloom clear skies).
        if self.relic_quests_fern_blocks_chop(tree_id) {
            self.pending_events.push(GameEventDto::FloatingText {
                x: self.entity(tree_id).map(|e| e.x).unwrap_or(0.0),
                y: self.entity(tree_id).map(|e| e.y).unwrap_or(0.0) - 16.0,
                text: "\u{1f33f} THE FERN IS STILL GREEN".into(),
                color: "#b39ddb".into(),
            });
            return;
        }
        let (stage, blessed, regrowing, x, y) = match self.entity(tree_id) {
            Some(e) => match e.body {
                EntityBody::Tree { stage, blessed, regrow_in, .. } => {
                    (stage, blessed, regrow_in.is_some(), e.x, e.y)
                }
                _ => return,
            },
            None => return,
        };
        // An Ancient World Tree mid-regrowth is inert: chopping it again
        // would re-kill it and instantly restore full HP (infinite wood
        // exploit), so the killing-blow logic below never runs for it.
        if regrowing {
            return;
        }
        let gaia = self.climate.is_gaia_bloom();
        let (wood, biomass) = economy::harvest_yield(player, stage, gaia);
        // Font's Purity blessing (`06` §2.1 / §4.3): biomass yield ×1.20
        // (full) / ×1.10 (Echo), floor-rounded. Wood is untouched.
        let font_bonus = self.font_purity_biomass_mult(player.player_id);
        // Almanac Blessings — the harvest family (08 §2, cap +8.0%):
        // fever_01 +5% during Gaia Bloom, cryptid_07 +4% on
        // OvergrowthPatch biomass (applied at its own site).
        let ab_harvest = self.almanac_bonuses(player.player_id);
        let mut almanac_harvest = 0.0f32;
        if gaia {
            almanac_harvest += ab_harvest.fever01_gaia_harvest;
        }
        let harvest_mult = 1.0 + almanac_harvest.min(almanac_buffs::caps::HARVEST);
        let (wood, biomass) = (
            ((wood as f32) * harvest_mult).round() as u16,
            ((biomass as f32) * font_bonus * harvest_mult).floor() as u16,
        );
        let melee_dmg = player.sprout_class.melee_power();
        // Punchy 2-hit Young Tree / 3-hit Mature Tree chopping.
        let tree_dmg = (melee_dmg.saturating_mul(3)).max(55);
        let killed = self
            .entity_mut(tree_id)
            .map(|e| e.take_damage(tree_dmg))
            .unwrap_or(false);

        // Lucky Critical Chops (LORE.md §3.1): 15% on grown trees; blessed
        // trees stack a further 2x. Drawn after the damage roll above so
        // determinism is preserved in slot order.
        let crit = stage != TreeStage::Sapling && self.rng.next_f32() < LUCKY_CRIT_CHANCE;

        // Per-hit partial yield: every hit pays, not just the killing blow.
        let mut hit_wood = (wood / 4).max(2);
        let mut hit_bio = if stage == TreeStage::Mature
            || stage == TreeStage::AncientWorldTree
            || stage == TreeStage::GoldenEcoShrine
        {
            1
        } else {
            0
        };
        let mut hit_xp = (XP_HARVEST / 4).max(3);
        if crit {
            let mult = if blessed {
                LUCKY_CRIT_MULT * 2.0
            } else {
                LUCKY_CRIT_MULT
            };
            hit_wood = (((hit_wood as f32) * mult).floor() as u16).min(WOOD_CAP);
            hit_bio = ((hit_bio as f32) * mult).floor() as u16;
            hit_xp = (hit_xp as f32 * mult).floor() as u32;
            self.pending_events.push(GameEventDto::FloatingText {
                x,
                y: y - 16.0,
                text: format!("\u{26a1} LUCKY CRIT! +{hit_wood}\u{1fab5}"),
                color: "#ffd700".into(),
            });
            self.pending_events.push(GameEventDto::ParticleBurst {
                x,
                y,
                particle: "spark".into(),
                count: 12,
                color: "#ffd700".into(),
            });
        }
        if let Some(p) = self.players.get_mut(&player.player_id) {
            economy::grant(p, hit_wood, hit_bio);
        }
        self.grant_xp_to(player.player_id, hit_xp);
        self.pending_events.push(GameEventDto::FloatingText {
            x,
            y,
            text: format!("+{hit_wood} \u{1fab5}"),
            color: "#f5c542".into(),
        });
        self.pending_events.push(GameEventDto::ParticleBurst {
            x,
            y,
            particle: "wood_chips".into(),
            count: 8,
            color: "#8b5a2b".into(),
        });
        self.pending_events.push(GameEventDto::SoundCue {
            cue: "chop".into(),
            x: Some(x),
            y: Some(y),
        });

        if !killed {
            return;
        }

        // Firebird Feather drop (LORE.md §3.2): 10% on tree fell; the
        // Feather relic doubles it to 20% (relic_02). Almanac relic_02
        // (Firebird Feather blessing, 08 §2.1): +2% frenzy drop chance.
        let feather_chance = self
            .players
            .get(&player.player_id)
            .and_then(|p| p.entity_id)
            .and_then(|eid| self.entity(eid))
            .and_then(|e| match &e.body {
                EntityBody::Sprout { relic_frame, .. } => {
                    Some(relic_frame.relic == Some(green_tech_protocol::RelicId::FirebirdFeather))
                }
                _ => None,
            })
            .map(|held| {
                if held {
                    FIREBIRD_FEATHER_DROP_CHANCE
                } else {
                    FIREBIRD_DROP_CHANCE
                }
            })
            .unwrap_or(FIREBIRD_DROP_CHANCE)
            + self
                .almanac_bonuses(player.player_id)
                .relic02_frenzy_drop_chance;
        if self.rng.next_f32() < feather_chance {
            self.grant_firebird_frenzy(player.player_id, x, y);
        }

        // Tree-fell relic drop (03 §1.1): 0.8% on Mature/Ancient fell.
        if matches!(
            stage,
            TreeStage::Mature | TreeStage::AncientWorldTree | TreeStage::GoldenEcoShrine
        ) {
            self.try_drop_relic(
                RELIC_TREE_FELL_CHANCE,
                x,
                y,
                player.level as u16,
            );
        }

        // Killing blow: full-harvest bonus.
        if let Some(p) = self.players.get_mut(&player.player_id) {
            economy::grant(p, wood / 2, biomass);
        }
        self.metrics.trees_harvested += 1;
        // Loop 6 (relic_05 debt): half the fell yield is repaid into the
        // Witch's Toll ledger (3 fells, up to 100 wood).
        self.relic_quests_on_tree_felled(player.player_id, wood);
        // Loop 6 (relic_06 climax): felling the Hourglass Sapling claims
        // the Hourglass Bark.
        self.relic_quests_on_hourglass_sapling_felled(player.player_id, tree_id);
        // Loop 8 (relic_15 climax): felling the tied Weeping Willow
        // claims the Silk Ribbon.
        self.relic_quests_on_willow_felled(player.player_id, tree_id);
        // Loop 8 (relic_16 climax): felling the Midnight Fern while it
        // wilts claims the fern.
        self.relic_quests_on_fern_felled(player.player_id, tree_id);
        // strain_08 (Blood-Alder, 08 §2.2): +3 XP per tree harvest (flat).
        self.grant_xp_to(
            player.player_id,
            XP_HARVEST.saturating_add(ab_harvest.strain08_flat_tree_xp),
        );
        // Q-3 Ash Kiln hook (`06` §4.2): chopping trees within 10 tiles of
        // the kiln counts toward stage III (3 chops, then commune).
        {
            let mut quests = std::mem::take(&mut self.quests);
            quests.on_tree_chopped(self, player.player_id, x, y);
            self.quests = quests;
        }
        // combo_04 — the Domino Timber Cascade (`06` §6.1): felling a
        // Mature+ tree by chop resolves the archetype for the chopper (the
        // aimed-crush setup only exists on the killing blow).
        if matches!(
            stage,
            TreeStage::Mature | TreeStage::AncientWorldTree | TreeStage::GoldenEcoShrine
        ) {
            self.emit_combo_discovery(player.player_id, 4);
            // Loop 7 (`09` Part III relic_10): the domino-fell trunk's
            // weather-matched shadow crossing the Lucky Stump disc
            // claims the crossing (the fall direction is the trunk
            // offset from the chopper).
            if let Some(pe) = self
                .players
                .get(&player.player_id)
                .and_then(|p| p.entity_id)
                .and_then(|eid| self.entity(eid))
            {
                let (dx, dy) = (x - pe.x, y - pe.y);
                self.relic_quests_on_domino_fell(player.player_id, x, y, dx, dy);
            }
        }
        if stage == TreeStage::AncientWorldTree {
            if let Some(e) = self.entity_mut(tree_id) {
                if let EntityBody::Tree { regrow_in, .. } = &mut e.body {
                    *regrow_in = Some(ANCIENT_REGROW_SECS);
                }
                // Leave it at 1 HP so the fell is visible but the full HP
                // restore only happens when the regrow timer expires in
                // `step_trees` (no instant re-chop loop).
                e.hp = 1;
            }
        } else {
            self.climate.tree_died();
            self.remove_entity(tree_id);
        }
        self.pending_events.push(GameEventDto::ParticleBurst {
            x,
            y,
            particle: "wood_chips".into(),
            count: 16,
            color: "#8b5a2b".into(),
        });
    }

    /// Harvests an overgrowth patch for instant biomass, with a 25%
    /// Leshy's Lucky Stump / Mystery Chest roll (LORE.md §3.3).
    fn harvest_overgrowth(&mut self, patch_id: EntityId, player: &Player) {
        let (x, y) = match self.entity(patch_id) {
            Some(e) => (e.x, e.y),
            None => return,
        };
        self.remove_entity(patch_id);
        // Font's Purity blessing (`06` §2.1 / §4.3): biomass ×1.20 full /
        // ×1.10 Echo, floor-rounded. cryptid_07 (Golden Beetle Swarm,
        // 08 §2.3): OvergrowthPatch biomass harvest +4% (harvest family,
        // cap +8.0%).
        let font_bonus = self.font_purity_biomass_mult(player.player_id);
        let ab_over = self.almanac_bonuses(player.player_id);
        let overgrowth_mult = 1.0
            + ab_over
                .cryptid07_overgrowth_harvest
                .min(almanac_buffs::caps::HARVEST);
        let yield_bio =
            ((OVERGROWTH_BIOMASS_YIELD as f32) * font_bonus * overgrowth_mult).floor() as u16;
        if let Some(p) = self.players.get_mut(&player.player_id) {
            economy::grant(p, 0, yield_bio);
        }
        self.grant_xp_to(player.player_id, OVERGROWTH_XP);
        self.pending_events.push(GameEventDto::FloatingText {
            x,
            y,
            text: format!("+{yield_bio} biomass"),
            color: "#2e8b57".into(),
        });
        // Q-5 Weeping Font hook (`06` §4.2): harvesting within 8 tiles of
        // the font counts toward stage II (5 harvests, then commune).
        {
            let mut quests = std::mem::take(&mut self.quests);
            quests.on_overgrowth_harvested(self, player.player_id, x, y);
            self.quests = quests;
        }

        // Leshy's Lucky Stump: 25% jackpot, one of four uniform rewards.
        // relic_03 (Leshy's Compass, 08 §2.1): jackpot +2%.
        let jackpot_chance = STUMP_JACKPOT_CHANCE
            + ab_over
                .relic03_jackpot_chance
                .min(almanac_buffs::caps::ECONOMY);
        if self.rng.next_f32() < jackpot_chance {
            // Jackpot counter fix (`06` §6.2): every jackpot arm exit emits
            // `LuckyStump` so the lifetime ledger accumulates.
            self.pending_events.push(GameEventDto::LuckyStump {
                player_id: player.player_id,
            });
            // Loop 5 (`09` Part III relic_01): a DeepGrove jackpot rolls
            // pale eggshell shards toward the Golden Egg chain (a live
            // Koschei's Duck registers as the chain's duck).
            {
                let (jtx, jty) = grid::tile_of(x, y);
                let in_grove =
                    matches!(cryptids::biome_at(self.seed, jtx, jty), cryptids::Biome::DeepGrove);
                let duck = self
                    .entities_iter()
                    .find(|e| {
                        e.kind == EntityKind::Cryptid(
                            green_tech_protocol::CryptidKind::KoscheiDuck,
                        )
                    })
                    .map(|e| e.id);
                if in_grove {
                    if let Some(duck) = duck {
                        self.relic_quests_collect_shard(player.player_id, duck, x, y);
                    }
                }
            }
            // Stump Jackpot relic share (03 §1.1): the jackpot roll has a
            // 20% chance to award a *relic* instead of the 1/4 reward.
            if self.rng.next_f32() < STUMP_JACKPOT_RELIC_CHANCE {
                self.try_drop_relic(1.0, x, y, player.level as u16);
                self.pending_events.push(GameEventDto::FloatingText {
                    x,
                    y: y - 12.0,
                    text: "\u{1f52e} LESHY'S CURIOSITY!".into(),
                    color: "#ffd700".into(),
                });
            } else {
            match self.rng.next_u64() % 4 {
                0 => {
                    if let Some(p) = self.players.get_mut(&player.player_id) {
                        p.wood = (p.wood.saturating_add(45)).min(WOOD_CAP);
                    }
                    self.pending_events.push(GameEventDto::FloatingText {
                        x,
                        y: y - 12.0,
                        text: "\u{1fab5} STUMP JACKPOT! +45\u{1fab5}".into(),
                        color: "#ffd700".into(),
                    });
                }
                1 => {
                    if let Some(p) = self.players.get_mut(&player.player_id) {
                        p.credits += 35.0;
                    }
                    self.pending_events.push(GameEventDto::FloatingText {
                        x,
                        y: y - 12.0,
                        text: "\u{2697} GOLDEN ACORN! +35\u{2697}".into(),
                        color: "#ffd700".into(),
                    });
                }
                2 => {
                    if let Some(eid) = self.players.get(&player.player_id).and_then(|p| p.entity_id)
                    {
                        if let Some(e) = self.entity_mut(eid) {
                            e.hp = e.max_hp;
                        }
                    }
                    if let Some(p) = self.players.get_mut(&player.player_id) {
                        p.energy = 100.0;
                    }
                    self.pending_events.push(GameEventDto::FloatingText {
                        x,
                        y: y - 12.0,
                        text: "\u{1f496} LESHY'S BLESSING! FULL HP!".into(),
                        color: "#ffd700".into(),
                    });
                }
                _ => {
                    self.pending_events.push(GameEventDto::FloatingText {
                        x,
                        y: y - 12.0,
                        text: "\u{1f525} FIREBIRD FEATHER!".into(),
                        color: "#ff7b25".into(),
                    });
                    self.grant_firebird_frenzy(player.player_id, x, y);
                }
            }
            } // (else branch: the classic 1/4 jackpot)
            self.pending_events.push(GameEventDto::ParticleBurst {
                x,
                y,
                particle: "pollen".into(),
                count: 14,
                color: "#ffd700".into(),
            });
            self.pending_events.push(GameEventDto::SoundCue {
                cue: "upgrade".into(),
                x: Some(x),
                y: Some(y),
            });
        }
    }

    // =====================================================================
    // Space ability
    // =====================================================================

    /// Activates the class `Space` ability of `player_id` toward
    /// `(target_x, target_y)`.
    pub fn perform_use_ability(&mut self, player_id: PlayerId, target_x: f32, target_y: f32) {
        let p = match self.players.get(&player_id).cloned() {
            Some(p) => p,
            None => return,
        };
        let eid = match p.entity_id {
            Some(e) => e,
            None => return,
        };
        let (px, py, ability_cd, class) = match self.entity(eid) {
            Some(e) => match &e.body {
                EntityBody::Sprout {
                    sprout_class,
                    ability_cooldown,
                    ..
                } => (e.x, e.y, *ability_cooldown, *sprout_class),
                _ => return,
            },
            None => return,
        };
        if ability_cd > 0.0 || p.energy < ABILITY_ENERGY_COST as f32 {
            return;
        }
        if let Some(p) = self.players.get_mut(&player_id) {
            p.energy -= ABILITY_ENERGY_COST as f32;
        }
        // Loop 7 (`09` Part III relic_09): the cast is recorded for the
        // Volt-Birch choir (beat window + phrase order + the duet).
        self.relic_quests_on_ability_cast(player_id);
        // Loop 8 (`09` Part III relic_15): a cast breaks the song-pull
        // passivity.
        self.relic_quests_on_combat_action(player_id);
        // Loop 8 (`09` Part III relic_16): a Gaia-class ability (Eco
        // Surge / Gaia Surge) fired at the NW crossroad within the
        // rain-break window counts toward the dual collision.
        if self.relic_quests_stage1_fern(player_id) {
            self.relic_quests_on_gaia_surge(player_id, self.relic_quests_rain_break_tick());
        }
        // relic_04 (Echoing Acorn, 08 §2.1): ability cooldowns −2%.
        let relic04_cd_reduction = self
            .almanac_bonuses(player_id)
            .relic04_ability_cooldown_reduction;
        if let Some(e) = self.entity_mut(eid) {
            if let EntityBody::Sprout {
                ability_cooldown,
                overdrive_secs,
                ..
            } = &mut e.body
            {
                // Overdrive: +35% attack rate on ability cooldowns too.
                *ability_cooldown = class.ability_cooldown_secs()
                    / (1.0
                        + if *overdrive_secs > 0.0 { 0.35 } else { 0.0 }
                        + relic04_cd_reduction);
            }
        }
        let (dx, dy) = normalize(target_x - px, target_y - py);
        // Base ability aura radius (5 tiles); EMP+ (Bio-Architect) widens
        // to EMP_PLUS_RADIUS_TILES.
        let aura_r = TILE_SIZE * 5.0;
        match class {
            SproutClass::Sproutling => {
                // Leaf Dash: quick directional lunge + 25 AoE leaf-burst
                // damage along the path.
                self.begin_dash(eid, dx, dy);
                self.dash_damage(DashStrike {
                    eid,
                    player_id,
                    px,
                    py,
                    dx,
                    dy,
                    damage: LEAF_DASH_DAMAGE,
                    cause: "leaf_dash",
                });
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px + dx * 32.0,
                    y: py + dy * 32.0,
                    particle: "leaves".into(),
                    count: 14,
                    color: "#6ee7b7".into(),
                });
                self.pending_events.push(GameEventDto::FloatingText {
                    x: px,
                    y: py - 24.0,
                    text: "\u{1f33f} LEAF DASH!".into(),
                    color: "#6ee7b7".into(),
                });
            }
            SproutClass::Warden => {
                // Overgrowth: mature nearby Saplings + heal 35 HP.
                self.overgrowth_mature_saplings(player_id, px, py, aura_r);
                if let Some(e) = self.entity_mut(eid) {
                    e.hp = (e.hp + OVERGROWTH_HEAL).min(e.max_hp);
                }
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px,
                    y: py,
                    particle: "leaves".into(),
                    count: 12,
                    color: "#2e8b57".into(),
                });
            }
            SproutClass::GroveWarden => {
                // Overgrowth+: mature nearby Saplings, heal 60 HP, and
                // repair nearby owned structures for +40 HP.
                self.overgrowth_mature_saplings(player_id, px, py, aura_r);
                let repaired = self.repair_owned_structures(
                    player_id,
                    px,
                    py,
                    aura_r,
                    OVERGROWTH_PLUS_STRUCTURE_REPAIR,
                );
                if let Some(e) = self.entity_mut(eid) {
                    e.hp = (e.hp + OVERGROWTH_PLUS_HEAL).min(e.max_hp);
                }
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px,
                    y: py,
                    particle: "leaves".into(),
                    count: 16,
                    color: "#2e8b57".into(),
                });
                self.pending_events.push(GameEventDto::FloatingText {
                    x: px,
                    y: py - 24.0,
                    text: "\u{1f333} OVERGROWTH+".into(),
                    color: "#2e8b57".into(),
                });
                if repaired > 0 {
                    self.pending_events.push(GameEventDto::FloatingText {
                        x: px,
                        y: py - 40.0,
                        text: format!("+{repaired} HP"),
                        color: "#7c521d".into(),
                    });
                }
            }
            SproutClass::BioEngineer => {
                // EMP Vine-Net: stun enemies within 5 tiles (2.0s) + 30 dmg
                // + overcharge nearby owned structures.
                self.emp_burst(EmpBurst {
                    eid,
                    player_id,
                    px,
                    py,
                    radius: aura_r,
                    damage: EMP_NET_DAMAGE,
                    stun_secs: EMP_NET_STUN_SECS,
                });
                self.overcharge_owned_structures(player_id, px, py, aura_r);
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px,
                    y: py,
                    particle: "vine_net".into(),
                    count: 16,
                    color: "#8a2be2".into(),
                });
            }
            SproutClass::BioArchitect => {
                // EMP+: wider 7-tile radius, 2.5s stun, 45 dmg, and +50 HP
                // repairs on nearby owned turrets/stations.
                let emp_r = TILE_SIZE * EMP_PLUS_RADIUS_TILES;
                self.emp_burst(EmpBurst {
                    eid,
                    player_id,
                    px,
                    py,
                    radius: emp_r,
                    damage: EMP_PLUS_DAMAGE,
                    stun_secs: EMP_PLUS_STUN_SECS,
                });
                self.repair_owned_turrets_and_stations(
                    player_id,
                    px,
                    py,
                    emp_r,
                    EMP_PLUS_STRUCTURE_REPAIR,
                );
                self.overcharge_owned_structures(player_id, px, py, emp_r);
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px,
                    y: py,
                    particle: "vine_net".into(),
                    count: 22,
                    color: "#a855f7".into(),
                });
                self.pending_events.push(GameEventDto::FloatingText {
                    x: px,
                    y: py - 24.0,
                    text: "\u{26a1} EMP+".into(),
                    color: "#a855f7".into(),
                });
            }
            SproutClass::EcoMogul => {
                // Eco-Surge: EMP stun 2.5s + 50 dmg, +8 Carbon Credits per
                // enemy hit, and +25 energy on cast.
                let hits = self.emp_burst(EmpBurst {
                    eid,
                    player_id,
                    px,
                    py,
                    radius: aura_r,
                    damage: 50,
                    stun_secs: EMP_PLUS_STUN_SECS,
                });
                if hits > 0 {
                    let gain = ECO_SURGE_CREDITS_PER_HIT * (hits as f32);
                    if let Some(p) = self.players.get_mut(&player_id) {
                        p.credits += gain;
                    }
                    self.pending_events.push(GameEventDto::FloatingText {
                        x: px,
                        y: py - 24.0,
                        text: format!("+{gain:.0} \u{2697} ECO-SURGE"),
                        color: "#ffd700".into(),
                    });
                }
                if let Some(p) = self.players.get_mut(&player_id) {
                    p.energy = (p.energy + ECO_SURGE_ENERGY).min(100.0);
                }
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px,
                    y: py,
                    particle: "vine_net".into(),
                    count: 20,
                    color: "#22d3ee".into(),
                });
            }
            SproutClass::Raider => {
                // Razor Dash: 45 damage along the dash line.
                self.begin_dash(eid, dx, dy);
                self.dash_damage(DashStrike {
                    eid,
                    player_id,
                    px,
                    py,
                    dx,
                    dy,
                    damage: RAZOR_DASH_DAMAGE,
                    cause: "razor_dash",
                });
            }
            SproutClass::Stalker => {
                // Razor Dash+: 65 damage along the path + 3 Seed Darts in a
                // forward fan.
                self.begin_dash(eid, dx, dy);
                self.dash_damage(DashStrike {
                    eid,
                    player_id,
                    px,
                    py,
                    dx,
                    dy,
                    damage: RAZOR_DASH_PLUS_DAMAGE,
                    cause: "razor_dash",
                });
                self.fire_dart_fan(player_id, px, py, dx, dy, RAZOR_DASH_DARTS);
            }
            SproutClass::ApexStalker => {
                // Phantom Dash: 85 damage + 3s invisibility + 5 Seed Darts
                // in a fan.
                self.begin_dash(eid, dx, dy);
                if let Some(e) = self.entity_mut(eid) {
                    e.statuses.invisible = PHANTOM_INVIS_SECS;
                }
                self.dash_damage(DashStrike {
                    eid,
                    player_id,
                    px,
                    py,
                    dx,
                    dy,
                    damage: PHANTOM_DASH_DAMAGE,
                    cause: "razor_dash",
                });
                self.fire_dart_fan(player_id, px, py, dx, dy, PHANTOM_DASH_DARTS);
            }
            SproutClass::GaiaTitan => {
                // Titan Stomp: 90 AoE damage + 2.5s root + 3 free saplings
                // + knockback.
                let targets = self.grid.query_radius(px, py, aura_r);
                for id in targets {
                    if id == eid {
                        continue;
                    }
                    let (is_lj, owner_other) = match self.entity(id) {
                        Some(e) => (
                            e.kind.is_lumberjack_faction(),
                            e.kind == EntityKind::Sprout
                                && e.body.owner().map(|o| o != player_id).unwrap_or(false),
                        ),
                        None => (false, false),
                    };
                    if is_lj || owner_other {
                        let mut killed = false;
                        if let Some(e) = self.entity_mut(id) {
                            e.last_hit_by = Some(eid);
                            e.statuses.rooted = TITAN_STOMP_ROOT_SECS;
                            killed = e.take_damage(TITAN_STOMP_DAMAGE);
                        }
                        // Knockback: Sprouts ride the impulse channel;
                        // Lumberjack-faction bodies (no impulse channel)
                        // take a one-shot `moveBy` displacement away from
                        // the stomp epicenter.
                        if self
                            .entity(id)
                            .map(|e| e.kind == EntityKind::Sprout)
                            .unwrap_or(false)
                        {
                            if let Some(e) = self.entity_mut(id) {
                                combat::apply_knockback(e, px, py);
                            }
                        } else if let Some(e) = self.entity_mut(id) {
                            let (kx, ky) = grid::clamp_to_world(
                                e.x + (e.x - px).signum() * TITAN_STOMP_KNOCKBACK_UNITS,
                                e.y + (e.y - py).signum() * TITAN_STOMP_KNOCKBACK_UNITS,
                                e.radius(),
                            );
                            let old_tile = e.tile();
                            e.x = kx;
                            e.y = ky;
                            let new_tile = e.tile();
                            if old_tile != new_tile {
                                self.grid.remove(old_tile.0, old_tile.1, id);
                                self.grid.insert(new_tile.0, new_tile.1, id);
                            }
                        }
                        if killed {
                            if is_lj {
                                self.kill_lumberjack(id, Some(player_id));
                            } else {
                                self.kill_sprout(id, Some(player_id), "titan_stomp");
                            }
                        }
                    }
                }
                let (tx, ty) = grid::tile_of(px, py);
                for _ in 0..TITAN_STOMP_SAPLINGS {
                    let ox = tx.saturating_sub(1);
                    let oy = ty.saturating_sub(1);
                    if let Some((sx, sy)) = self.find_free_tile_near(ox, oy, 3) {
                        if self.spawn_sapling(Some(player_id), sx, sy).is_some() {
                            self.metrics.trees_planted += 1;
                            self.grant_xp_to(player_id, XP_PLANT);
                        }
                    }
                }
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px,
                    y: py,
                    particle: "stomp".into(),
                    count: 24,
                    color: "#8b4513".into(),
                });
            }
        }
        self.pending_events.push(GameEventDto::SoundCue {
            cue: "ability".into(),
            x: Some(px),
            y: Some(py),
        });
    }

    /// Damages every enemy within the dash corridor from `(px, py)` along
    /// `(dx, dy)`, resolving kills through the standard kill paths.
    // =====================================================================
    // Secondary power (right-click)
    // =====================================================================

    /// Fires the lineage secondary power of `player_id` toward
    /// `(world_x, world_y)`: Thorn Lance (Guardian line), Arc Bolt (Bio
    /// line, chain lightning + structure overclock), or Gale Chakram
    /// (Stalker line, returning boomerang disc).
    pub fn perform_use_secondary_power(&mut self, player_id: PlayerId, target_x: f32, target_y: f32) {
        let p = match self.players.get(&player_id).cloned() {
            Some(p) => p,
            None => return,
        };
        let eid = match p.entity_id {
            Some(e) => e,
            None => return,
        };
        let (px, py, secondary_cd, class) = match self.entity(eid) {
            Some(e) => match &e.body {
                EntityBody::Sprout {
                    sprout_class,
                    secondary_cooldown,
                    ..
                } => (e.x, e.y, *secondary_cooldown, *sprout_class),
                _ => return,
            },
            None => return,
        };
        if secondary_cd > 0.0 || p.energy < SECONDARY_POWER_ENERGY_COST as f32 {
            return;
        }
        if let Some(p) = self.players.get_mut(&player_id) {
            p.energy -= SECONDARY_POWER_ENERGY_COST as f32;
        }
        if let Some(e) = self.entity_mut(eid) {
            if let EntityBody::Sprout {
                secondary_cooldown,
                ..
            } = &mut e.body
            {
                *secondary_cooldown = SECONDARY_POWER_COOLDOWN_SECS;
            }
        }
        let (dx, dy) = normalize(target_x - px, target_y - py);

        match class {
            SproutClass::Sproutling
            | SproutClass::Warden
            | SproutClass::GroveWarden
            | SproutClass::GaiaTitan => {
                // Thorn Lance: piercing root-lance; hit enemies are rooted
                // 1.5 s and nearby friendly trees/structures heal +25 HP.
                self.fire_projectile(
                    player_id,
                    ProjectileKind::ThornLance,
                    px,
                    py,
                    dx,
                    dy,
                    THORN_LANCE_SPEED,
                    THORN_LANCE_DAMAGE,
                    TILE_SIZE * 9.0 / THORN_LANCE_SPEED,
                    false,
                    None,
                    None,
                    false,
                );
                let heal_ids: Vec<EntityId> = self
                    .grid
                    .query_radius(px, py, TILE_SIZE * 5.0)
                    .into_iter()
                    .filter(|&id| self.entity(id).is_some_and(|e| {
                        (e.kind == EntityKind::Tree || e.kind.is_structure())
                            && e.body.owner() == Some(player_id)
                    }))
                    .collect();
                for id in heal_ids {
                    if let Some(e) = self.entity_mut(id) {
                        e.hp = (e.hp + 25).min(e.max_hp);
                    }
                }
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px,
                    y: py,
                    particle: "leaves".into(),
                    count: 10,
                    color: "#7cfc00".into(),
                });
                self.pending_events.push(GameEventDto::SoundCue {
                    cue: "thorn_lance".into(),
                    x: Some(px),
                    y: Some(py),
                });
            }
            SproutClass::BioEngineer
            | SproutClass::BioArchitect
            | SproutClass::EcoMogul => {
                // Arc Bolt: chain lightning handled on impact; the bolt
                // overclocks nearby friendly turrets/stations on hit too.
                self.fire_projectile(
                    player_id,
                    ProjectileKind::ArcBolt,
                    px,
                    py,
                    dx,
                    dy,
                    ARC_BOLT_SPEED,
                    ARC_BOLT_DAMAGE,
                    TILE_SIZE * 10.0 / ARC_BOLT_SPEED,
                    false,
                    None,
                    None,
                    false,
                );
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px,
                    y: py,
                    particle: "sparks".into(),
                    count: 12,
                    color: "#00e5ff".into(),
                });
                self.pending_events.push(GameEventDto::SoundCue {
                    cue: "arc_bolt".into(),
                    x: Some(px),
                    y: Some(py),
                });
            }
            SproutClass::Raider
            | SproutClass::Stalker
            | SproutClass::ApexStalker => {
                // Gale Chakram: a returning disc — the projectile steers back
                // toward the caster after 0.45 s so it hits on both passes.
                self.fire_projectile(
                    player_id,
                    ProjectileKind::GaleChakram,
                    px,
                    py,
                    dx,
                    dy,
                    GALE_CHAKRAM_SPEED,
                    GALE_CHAKRAM_DAMAGE,
                    0.95,
                    false,
                    None,
                    None,
                    false,
                );
                // Brief haste while the disc is in flight: a 1.5 s window
                // of the Overdrive speed bonus (and cleared slows).
                if let Some(e) = self.entity_mut(eid) {
                    e.statuses.slowed = 0.0;
                    if let EntityBody::Sprout { overdrive_secs, .. } = &mut e.body {
                        *overdrive_secs = (*overdrive_secs).max(1.5);
                    }
                }
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: px,
                    y: py,
                    particle: "sparks".into(),
                    count: 8,
                    color: "#b0e0e6".into(),
                });
                self.pending_events.push(GameEventDto::SoundCue {
                    cue: "chakram".into(),
                    x: Some(px),
                    y: Some(py),
                });
            }
        }
    }

    fn dash_damage(&mut self, s: DashStrike<'_>) {
        let DashStrike {
            eid,
            player_id,
            px,
            py,
            dx,
            dy,
            damage,
            cause,
        } = s;
        let r = DASH_DURATION_SECS * WALK_SPEED * DASH_SPEED_MULTIPLIER;
        let mut hits: Vec<EntityId> = Vec::new();
        for &id in &self.grid.query_radius(
            px + dx * r * 0.5,
            py + dy * r * 0.5,
            r * 0.5 + TILE_SIZE,
        ) {
            if id == eid {
                continue;
            }
            if let Some(e) = self.entity(id) {
                if e.kind.is_lumberjack_faction()
                    || (e.kind == EntityKind::Sprout
                        && e.body.owner().map(|o| o != player_id).unwrap_or(false))
                {
                    hits.push(id);
                }
            }
        }
        for id in hits {
            let mut killed = false;
            if let Some(e) = self.entity_mut(id) {
                e.last_hit_by = Some(eid);
                killed = e.take_damage(damage);
            }
            if killed {
                if self
                    .entity(id)
                    .map(|e| e.kind.is_lumberjack_faction())
                    .unwrap_or(false)
                {
                    self.kill_lumberjack(id, Some(player_id));
                } else {
                    self.kill_sprout(id, Some(player_id), cause);
                }
            }
        }
    }

    /// Fires `count` Seed Darts in a forward fan from `(px, py)` along
    /// `(dx, dy)` (ability darts cost no energy).
    fn fire_dart_fan(
        &mut self,
        player_id: PlayerId,
        px: f32,
        py: f32,
        dx: f32,
        dy: f32,
        count: u8,
    ) {
        if count == 0 {
            return;
        }
        // Symmetric fan centered on the dash direction.
        let spread = 0.11;
        let half = ((count - 1) as f32) * 0.5;
        for i in 0..count {
            let angle = (i as f32 - half) * spread;
            let (fdx, fdy) = rotate(dx, dy, angle);
            self.fire_projectile(
                player_id,
                ProjectileKind::SeedDart,
                px,
                py,
                fdx,
                fdy,
                SEED_DART_SPEED,
                SEED_DART_DAMAGE,
                0.7,
                false,
                None,
                None,
                false,
            );
        }
    }

    /// Overgrowth effect: instantly matures Saplings owned by `player_id`
    /// within `radius` of `(px, py)`. Returns the number matured.
    fn overgrowth_mature_saplings(
        &mut self,
        player_id: PlayerId,
        px: f32,
        py: f32,
        radius: f32,
    ) -> usize {
        let targets = self.grid.query_radius(px, py, radius);
        let mut matured = 0;
        for id in targets {
            let owner = self
                .entity(id)
                .and_then(|e| e.body.owner())
                .filter(|o| *o == player_id);
            if owner.is_some() {
                if let Some(e) = self.entity_mut(id) {
                    if let EntityBody::Tree {
                        stage,
                        age,
                        growth_total,
                        regrow_in,
                        ..
                    } = &mut e.body
                    {
                        if *stage == TreeStage::Sapling && regrow_in.is_none() {
                            // Overgrowth matures the sapling outright
                            // (DESIGN.md §4 Warden: "instantly
                            // matures"), not just one stage to Young.
                            *stage = TreeStage::Mature;
                            e.max_hp = TreeStage::Mature.hp();
                            e.hp = e.max_hp;
                            *age = TREE_MATURE_AGE_SECS;
                            *growth_total = 0.0;
                            matured += 1;
                        }
                    }
                }
            }
        }
        matured
    }

    /// Repairs every structure owned by `player_id` within `radius` of
    /// `(px, py)` for `amount` HP. Returns the total HP restored.
    fn repair_owned_structures(
        &mut self,
        player_id: PlayerId,
        px: f32,
        py: f32,
        radius: f32,
        amount: u16,
    ) -> u16 {
        let targets = self.grid.query_radius(px, py, radius);
        let mut healed = 0;
        for id in targets {
            let is_friendly_structure = self
                .entity(id)
                .map(|e| e.kind.is_structure() && e.body.owner() == Some(player_id))
                .unwrap_or(false);
            if !is_friendly_structure {
                continue;
            }
            if let Some(e) = self.entity_mut(id) {
                let before = e.hp;
                e.hp = e.hp.saturating_add(amount).min(e.max_hp);
                healed += e.hp - before;
            }
        }
        healed
    }

    /// Repairs only turrets and police stations owned by `player_id`
    /// (EMP+ target set). Returns the total HP restored.
    fn repair_owned_turrets_and_stations(
        &mut self,
        player_id: PlayerId,
        px: f32,
        py: f32,
        radius: f32,
        amount: u16,
    ) -> u16 {
        let targets = self.grid.query_radius(px, py, radius);
        let mut healed = 0;
        for id in targets {
            let is_target = self
                .entity(id)
                .map(|e| {
                    matches!(
                        e.kind,
                        EntityKind::EcoTurret
                            | EntityKind::SeedMortar
                            | EntityKind::PoliceStation
                            | EntityKind::SwatBarracks
                            | EntityKind::EcoRangerOutpost
                    ) && e.body.owner() == Some(player_id)
                })
                .unwrap_or(false);
            if !is_target {
                continue;
            }
            if let Some(e) = self.entity_mut(id) {
                let before = e.hp;
                e.hp = e.hp.saturating_add(amount).min(e.max_hp);
                healed += e.hp - before;
            }
        }
        healed
    }

    /// EMP burst: stuns and damages every enemy within `radius` of
    /// `(px, py)`. Bulldozer Mechs use their longer EMP stun. Returns the
    /// number of enemies hit.
    fn emp_burst(&mut self, s: EmpBurst) -> usize {
        let EmpBurst {
            eid,
            player_id,
            px,
            py,
            radius,
            damage,
            stun_secs,
        } = s;
        let targets = self.grid.query_radius(px, py, radius);
        let mut hits = 0;
        for id in targets {
            if id == eid {
                continue;
            }
            let mut killed = false;
            if let Some(e) = self.entity_mut(id) {
                let enemy = e.kind.is_lumberjack_faction()
                    || (e.kind == EntityKind::Sprout
                        && e.body.owner().map(|o| o != player_id).unwrap_or(false));
                if enemy {
                    e.statuses.stunned = stun_secs;
                    if let EntityBody::Lumberjack {
                        kind: EntityKind::BulldozerMech,
                        ..
                    } = &e.body
                    {
                        e.statuses.stunned = EMP_BULLDOZER_STUN_SECS;
                    }
                    e.last_hit_by = Some(eid);
                    killed = e.take_damage(damage);
                    hits += 1;
                }
            }
            if killed {
                if self
                    .entity(id)
                    .map(|e| e.kind.is_lumberjack_faction())
                    .unwrap_or(false)
                {
                    self.kill_lumberjack(id, Some(player_id));
                } else {
                    self.kill_sprout(id, Some(player_id), "emp_net");
                }
            }
        }
        hits
    }

    /// EMP overcharge: grants nearby owned structures the
    /// +50% fire-rate overcharge window.
    fn overcharge_owned_structures(
        &mut self,
        player_id: PlayerId,
        px: f32,
        py: f32,
        radius: f32,
    ) {
        let targets = self.grid.query_radius(px, py, radius);
        for id in targets {
            let is_friendly_structure = self
                .entity(id)
                .map(|e| e.kind.is_structure() && e.body.owner() == Some(player_id))
                .unwrap_or(false);
            if is_friendly_structure {
                if let Some(e) = self.entity_mut(id) {
                    e.statuses.overcharged = EMP_OVERCHARGE_SECS;
                }
            }
        }
    }

    fn begin_dash(&mut self, eid: EntityId, dx: f32, dy: f32) {
        let speed = WALK_SPEED * DASH_SPEED_MULTIPLIER;
        if let Some(e) = self.entity_mut(eid) {
            e.statuses.dashing = DASH_DURATION_SECS;
            if let EntityBody::Sprout { knockback, .. } = &mut e.body {
                *knockback = Some(Knockback {
                    vx: dx * speed,
                    vy: dy * speed,
                    ticks_remaining: 10,
                    total_ticks: 10,
                });
            }
        }
    }

    // =====================================================================
    // Kill resolution
    // =====================================================================

    /// Resolves a dead Lumberjack: drops, XP, boss carbon relief, removal.
    /// `killer` is credited when known, else the nearest living player.
    pub(crate) fn kill_lumberjack(&mut self, id: EntityId, killer: Option<PlayerId>) {
        let kind = match self.entity(id).map(|e| e.kind) {
            Some(k) if k.is_lumberjack_faction() => k,
            _ => return,
        };
        let (x, y) = self.entity(id).map(|e| (e.x, e.y)).unwrap_or((0.0, 0.0));
        let (drop_wood, drop_biomass, drop_credits) = lumberjack_drop(kind);
        let credited = killer.or_else(|| self.nearest_player_entity(x, y));
        // Almanac economy family (08 §2, cap +6.0%): relic_05 +2%,
        // relic_03 +2%, strain_03 +2%, relic_16 +1%, relic_13 +3% — credit
        // gain multiplier applied where credits accrue.
        let economy_mult = 1.0
            + self
                .almanac_bonuses(credited.unwrap_or(u64::MAX))
                .economy_mult
                .min(almanac_buffs::caps::ECONOMY);
        if let Some(pid) = credited {
            if let Some(p) = self.players.get_mut(&pid) {
                economy::grant(p, drop_wood, drop_biomass);
                p.credits += (drop_credits as f32) * economy_mult;
            }
            self.grant_xp_to(pid, lumberjack_kill_xp(kind));
            self.record_kill_streak(pid);
        }
        // Loop 4 (`09` Part II): boss-faction kills feed the threads — a
        // slain Pyro-Sawyer bills the Debt of Warmth (I); Bulldozer Mechs,
        // the CEO Polluter and the Mega-Lumberjack feed Koschei's
        // Accounting (VI). Human-only (Q9-7; the raiser checks).
        let thread = match kind {
            EntityKind::PyroSawyer => Some(threads::THREAD_WARMTH),
            EntityKind::BulldozerMech
            | EntityKind::CeoPolluterBoss
            | EntityKind::MegaLumberjack => Some(threads::THREAD_ACCOUNTING),
            _ => None,
        };
        if let (Some(t), Some(pid)) = (thread, credited) {
            threads::raise_thread_for_human(self, pid, t);
        }
        // Juicy kill feedback: golden loot floating text + leaf burst.
        self.pending_events.push(GameEventDto::FloatingText {
            x,
            y,
            text: format!("+{}\u{1fab5} +{}\u{1f33f} +{}\u{2697}", drop_wood, drop_biomass, drop_credits),
            color: "#ffd700".into(),
        });
        // Firebird Feather drop (LORE.md §3.2): 10% on Lumberjack kill;
        // the Firebird Feather relic doubles it to 20% (relic_02).
        // Almanac relic_02 (08 §2.1): +2% frenzy drop chance.
        if let Some(pid) = credited {
            let firebird_chance = self
                .players
                .get(&pid)
                .and_then(|p| p.entity_id)
                .and_then(|eid| self.entity(eid))
                .and_then(|e| match &e.body {
                    EntityBody::Sprout { relic_frame, .. } => {
                        Some(relic_frame.relic == Some(green_tech_protocol::RelicId::FirebirdFeather))
                    }
                    _ => None,
                })
                .map(|held| {
                    if held {
                        FIREBIRD_FEATHER_DROP_CHANCE
                    } else {
                        FIREBIRD_DROP_CHANCE
                    }
                })
                .unwrap_or(FIREBIRD_DROP_CHANCE)
                + self.almanac_bonuses(pid).relic02_frenzy_drop_chance;
            if self.rng.next_f32() < firebird_chance {
                self.grant_firebird_frenzy(pid, x, y);
            }
        }
        self.pending_events.push(GameEventDto::ParticleBurst {
            x,
            y,
            particle: "leaves".into(),
            count: 14,
            color: "#ffd700".into(),
        });
        self.metrics.lumberjacks_killed += 1;

        // --- Relic drop sources (03 §1.1) ------------------------------------
        // Mega-Lumberjack first death: guaranteed. CEO: 40%. Chainsaw Brute:
        // 3%. Stump jackpots and tree fells roll in their own call sites.
        if kind == EntityKind::MegaLumberjack && !self.mega_relic_dropped {
            self.mega_relic_dropped = true;
            self.try_drop_relic(1.0, x, y, self.relic_rank(credited));
        } else if kind == EntityKind::CeoPolluterBoss {
            self.try_drop_relic(RELIC_CEO_KILL_CHANCE, x, y, self.relic_rank(credited));
        } else if kind == EntityKind::ChainsawBrute {
            self.try_drop_relic(RELIC_BRUTE_KILL_CHANCE, x, y, self.relic_rank(credited));
        }

        // --- Power Core drops (evolution loop) ----------------------------
        // Pyro-Sawyers and Shield Harvesters roll a Power Core pickup at
        // their death spot (Overdrive / ShieldCell / TeslaCharge).
        if (kind == EntityKind::PyroSawyer || kind == EntityKind::ShieldHarvester)
            && self.rng.next_f32() < POWER_CORE_DROP_CHANCE
        {
            let roll = self.rng.next_u64() % 3;
            let core_kind = match roll {
                0 => green_tech_protocol::PowerCoreKind::Overdrive,
                1 => green_tech_protocol::PowerCoreKind::ShieldCell,
                _ => green_tech_protocol::PowerCoreKind::TeslaCharge,
            };
            self.spawn_power_core(core_kind, x, y);
        }

        // --- Catastrophe Carbon Kill-Relay (04 §2.3.6) ----------------------
        // Every polluter slain during the 30 s window counts double toward
        // the escape: boss relief ×2; non-boss polluters pay a share keyed
        // to their emission rate. Guarded against double relief per kill.
        if self.climate.is_catastrophe()
            && !self.fever_objectives.kill_reliefs.contains(&id)
        {
            self.fever_objectives.kill_reliefs.insert(id);
            let relief = if kind.is_boss() {
                boss_carbon_relief(kind) * CATACLYSM_KILL_RELIEF_MULT
            } else {
                lumberjack_emission_per_sec(kind) * KILL_RELIEF_EMISSION_WINDOW_SECS
                    * CATACLYSM_KILL_RELIEF_MULT
            };
            if relief > 0.0 {
                self.climate.relieve_carbon(relief);
                self.pending_events.push(GameEventDto::FloatingText {
                    x,
                    y: y - 18.0,
                    text: format!("\u{2744}\u{fe0f} KILL-RELAY -{relief:.0} SMOKE"),
                    color: "#a8e6ff".into(),
                });
            }
            if let Some(pid) = credited {
                self.fever_objectives.record_contribution(
                    pid,
                    living_world::ContributionKind::PolluterKill,
                );
            }
        }

        // --- Mega directional topple (04 §2.2 climax kill) -----------------
        // He topples in his facing direction: a 3.5-tile kill zone dealing
        // MEGA_TOPPLE_DAMAGE + knockback to everything it covers.
        if kind == EntityKind::MegaLumberjack {
            let (fx, fy) = self
                .entity(id)
                .map(|e| (e.angle.cos(), e.angle.sin()))
                .unwrap_or((0.0, 1.0));
            let zone_len = MEGA_TOPPLE_RANGE_TILES * TILE_SIZE;
            let zone_w = TILE_SIZE;
            let victims: Vec<EntityId> = self
                .entities_iter()
                .filter(|e| e.id != id)
                .filter(|e| {
                    e.kind == EntityKind::Sprout || e.kind.is_lumberjack_faction()
                })
                .filter(|e| {
                    let rx = e.x - x;
                    let ry = e.y - y;
                    let along = rx * fx + ry * fy;
                    let across = rx * -fy + ry * fx;
                    along >= 0.0
                        && along <= zone_len
                        && across.abs() <= zone_w * 0.5 + e.radius()
                })
                .map(|e| e.id)
                .collect();
            for vid in victims {
                let mut killed = false;
                if let Some(e) = self.entity_mut(vid) {
                    e.last_hit_by = Some(id);
                    killed = e.take_damage(MEGA_TOPPLE_DAMAGE);
                }
                if let Some(e) = self.entity_mut(vid) {
                    combat::apply_knockback(e, x, y);
                }
                if killed {
                    if self
                        .entity(vid)
                        .map(|e| e.kind == EntityKind::Sprout)
                        .unwrap_or(false)
                    {
                        self.kill_sprout(vid, None, "mega_topple");
                    } else {
                        self.kill_lumberjack(vid, None);
                    }
                }
            }
            self.pending_events.push(GameEventDto::TelegraphPainted {
                kind: green_tech_protocol::TELEGRAPH_CONE,
                x,
                y,
                radius: zone_len,
                fill_secs: 1.0,
            });
        }

        // --- Boss barks B3 (CEO dies) / B7 (Mega dies) --------------------
        if kind == EntityKind::CeoPolluterBoss {
            self.emit_boss_bark(boss_theatre::BARK_CEO_DIES);
        } else if kind == EntityKind::MegaLumberjack {
            self.emit_boss_bark(boss_theatre::BARK_MEGA_DIES);
        }

        if kind.is_boss() {
            self.metrics.boss_kills += 1;
            self.climate.relieve_carbon(boss_carbon_relief(kind));
            // combo_05 — the Guild-Bribe / Pied-Piper Exploit (`06` §6.1):
            // a credited boss kill resolves the boss-kiting archetype.
            if let Some(pid) = credited {
                self.emit_combo_discovery(pid, 5);
            }
            self.pending_events.push(GameEventDto::KillFeed {
                killer: credited
                    .and_then(|pid| self.players.get(&pid).map(|p| p.display_name.clone()))
                    .unwrap_or_else(|| "The Grove".into()),
                victim: lumberjack_display_name(kind).into(),
                cause: "boss".into(),
                killer_id: credited,
            });
        }
        // --- Q-3 Ash Kiln hook (`06` §4.2): a PyroSawyer dying within 12
        // tiles of the kiln advances the killer's stage II (the guardian
        // spawn guarantees availability). Human-only (Q5: bots never
        // commune, so their stage is 0 and this no-ops).
        if kind == EntityKind::PyroSawyer {
            let mut quests = std::mem::take(&mut self.quests);
            quests.on_lumberjack_death(self, kind, x, y, credited);
            self.quests = quests;
        }

        // Notify the WaveDirector BEFORE removal so wave/boss spawn pacing
        // never starves (every Lumberjack death must decrement the director).
        self.director.observe_count(kind, -1);
        // Loop 8 (`09` Part III relic_14): when the last Bulldozer Mech
        // dies, the raid ends — the Domovoi's trial/invoice/resignation
        // resolution runs on the raid end.
        if kind == EntityKind::BulldozerMech
            && !self
                .entities_iter()
                .any(|e| e.kind == EntityKind::BulldozerMech && e.id != id)
        {
            self.relic_quests_on_bulldozer_raid_ended();
            // The abandonment witness: any clustered builder who stayed
            // away through the raid resolves the resignation now.
            let pids: Vec<PlayerId> =
                self.relic_quests.per_player.keys().copied().collect();
            for pid in pids {
                self.relic_quests_hearth_try_resign_excluding(pid, Some(id));
            }
        }
        self.remove_entity(id);
    }

    /// Nearest living player's id to `(x, y)`.
    fn nearest_player_entity(&self, x: f32, y: f32) -> Option<PlayerId> {
        self.entities_iter()
            .filter(|e| e.kind == EntityKind::Sprout)
            .filter_map(|e| e.body.owner().map(|o| (o, dist(e.x, e.y, x, y))))
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(pid, _)| pid)
    }

    // =====================================================================
    // Living-world helpers (relics, cryptid capture, fever objectives)
    // =====================================================================

    /// Spawns a ground `RelicDrop` at `(x, y)` after a gated roll, crediting
    /// the finder-tell events. Deterministic (one RNG gate draw + one tier
    /// roll, consumed only when the gate passes).
    fn try_drop_relic(&mut self, gate_chance: f32, x: f32, y: f32, rank: u16) -> Option<green_tech_protocol::RelicId> {
        let relic = living_world::roll_relic_drop(&mut self.rng, gate_chance, rank);
        if let Some(relic) = relic {
            self.relic_drops.drop(relic, x, y, self.tick);
            self.pending_events.push(GameEventDto::ParticleBurst {
                x,
                y,
                particle: "relic_glint".into(),
                count: 10,
                color: "#ffd700".into(),
            });
        }
        relic
    }

    /// The rank input for relic rolls: spread across the victim/killer's
    /// XP level so deterministic picks vary per source.
    fn relic_rank(&self, pid: Option<PlayerId>) -> u16 {
        pid.and_then(|p| self.players.get(&p))
            .map(|p| p.level as u16)
            .unwrap_or(0)
    }

    /// Drops the victim's equipped relic at their feet on death (`03` §1.1:
    /// killing the holder is the only reliable way to take a relic).
    fn drop_victim_relic(&mut self, victim_pid: PlayerId, x: f32, y: f32) {
        let Some(eid) = self.players.get(&victim_pid).and_then(|p| p.entity_id) else {
            return;
        };
        let relic = self.entity_mut(eid).and_then(|e| match &mut e.body {
            EntityBody::Sprout { relic_frame, .. } => relic_frame.relic.take(),
            _ => None,
        });
        if let Some(relic) = relic {
            self.relic_drops.drop(relic, x, y, self.tick);
            self.pending_events.push(GameEventDto::RelicDropped {
                player_id: victim_pid,
                relic,
                x,
                y,
            });
            // Telemetry: a relic changed hands by force (bounty ledger).
            if let Some(p) = self.players.get_mut(&victim_pid) {
                p.heat.telemetry.relics_stolen =
                    p.heat.telemetry.relics_stolen.saturating_add(1);
            }
        }
    }

    /// Removes a dead Police Officer and frees its spawn slot on the owning
    /// station, so the station can keep producing replacement officers
    /// instead of permanently leaking slots when officers die in combat.
    fn remove_police_officer(&mut self, officer_id: EntityId) {
        let station_id = match self.entity(officer_id).map(|e| &e.body) {
            Some(EntityBody::PoliceOfficer { station_id, .. }) => *station_id,
            // Not an officer (or already gone): do NOT delete an arbitrary
            // entity — just return so a non-officer id is never removed.
            _ => return,
        };
        if let Some(e) = self.entity_mut(station_id) {
            if let EntityBody::Structure {
                spawned_officers, ..
            } = &mut e.body
            {
                *spawned_officers = (*spawned_officers).saturating_sub(1);
            }
        }
        self.remove_entity(officer_id);
    }

    /// Resolves a dead Sprout: bounty payout, respawn timer, bot respawn.
    pub(crate) fn kill_sprout(
        &mut self,
        id: EntityId,
        killer: Option<PlayerId>,
        cause: &str,
    ) {
        let victim_pid = match self.entity(id).and_then(|e| e.body.owner()) {
            Some(p) => p,
            None => return,
        };
        let victim_name = self
            .players
            .get(&victim_pid)
            .map(|p| p.display_name.clone())
            .unwrap_or_default();
        let (x, y) = self.entity(id).map(|e| (e.x, e.y)).unwrap_or((0.0, 0.0));

        // --- Koschei's Hollow Needle (relic_01): death refusal -------------
        // Consult `NeedleState::try_refuse` BEFORE the death resolves: on
        // success the victim survives at 30% HP, rooted 5 s, bankrupted of
        // credits and 60% of wood, and the refusal cracks the needle
        // (5 cracks -> the relic shatters and is gone).
        let has_needle = self
            .players
            .get(&victim_pid)
            .and_then(|p| p.entity_id)
            .and_then(|eid| self.entity(eid))
            .and_then(|e| match &e.body {
                EntityBody::Sprout { relic_frame, .. } => {
                    Some(relic_frame.relic == Some(green_tech_protocol::RelicId::HollowNeedle))
                }
                _ => None,
            })
            .unwrap_or(false);
        if has_needle && self.entity(id).map(|e| e.hp).unwrap_or(0) == 0 {
            let (mut credits, mut wood) = self
                .players
                .get(&victim_pid)
                .map(|p| (p.credits, p.wood))
                .unwrap_or((0.0, 0));
            let refusal = self
                .players
                .get_mut(&victim_pid)
                .map(|p| {
                    let tick = self.tick;
                    let n = &mut p.needle;
                    n.try_refuse(tick, &mut credits, &mut wood)
                });
            if let Some(Some(_)) = refusal {
                // Survive: 30% HP, rooted 5 s, bankruptcy applied.
                let cracked = self.players.get(&victim_pid).map(|p| p.needle.cracks).unwrap_or(0);
                if let Some(e) = self.entity_mut(id) {
                    e.hp = (e.max_hp as f32 * NEEDLE_REFUSAL_HP_FRAC).round().max(1.0) as u16;
                    e.statuses.rooted = NEEDLE_REFUSAL_ROOT_SECS;
                }
                if let Some(p) = self.players.get_mut(&victim_pid) {
                    p.credits = credits;
                    p.wood = wood;
                    p.heat.heat += NEEDLE_REFUSAL_HEAT_SPIKE;
                }
                self.pending_events.push(GameEventDto::RelicProc {
                    player_id: victim_pid,
                    relic: green_tech_protocol::RelicId::HollowNeedle,
                    text: format!("\u{1fa81} THE NEEDLE HOLDS! ({cracked}/{NEEDLE_CRACKS_TO_SHATTER} cracks)"),
                });
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x,
                    y,
                    particle: "spark".into(),
                    count: 12,
                    color: "#ff4d4d".into(),
                });
                // 5 cracks: the needle shatters (relic gone, death stands).
                if cracked >= NEEDLE_CRACKS_TO_SHATTER {
                    if let Some(eid) = self.players.get(&victim_pid).and_then(|p| p.entity_id) {
                        if let Some(e) = self.entity_mut(eid) {
                            if let EntityBody::Sprout { relic_frame, .. } = &mut e.body {
                                relic_frame.relic = None;
                            }
                        }
                    }
                    self.pending_events.push(GameEventDto::BargainBroken {
                        player_id: victim_pid,
                        relic: green_tech_protocol::RelicId::HollowNeedle,
                    });
                } else {
                    // Refused death: no bounty payout, no respawn.
                    return;
                }
            }
        }

        if let Some(k) = killer {
            if k != victim_pid {
                if let Some(p) = self.players.get_mut(&k) {
                    p.kills += 1;
                }
                self.record_kill_streak(k);
                let progress = self
                    .players
                    .get(&victim_pid)
                    .map(|p| p.xp.saturating_sub(xp_for_level(p.level).unwrap_or(0)))
                    .unwrap_or(0);
                self.grant_xp_to(k, (progress as f32 * KILL_XP_VICTIM_PROGRESS_FRACTION) as u32);
            }
        }
        // Bounty payout: full amount to the killer, then remove it.
        let mut paid = 0u32;
        self.bounties.retain(|&(_placer, target, amount)| {
            if target == victim_pid {
                paid = amount;
                false
            } else {
                true
            }
        });
        if paid > 0 {
            if let Some(k) = killer {
                if let Some(p) = self.players.get_mut(&k) {
                    p.credits += paid as f32;
                }
            }
            self.pending_events.push(GameEventDto::SoundCue {
                cue: "bounty".into(),
                x: None,
                y: None,
            });
            // combo_08 — the Golden Goose Ransom (`06` §6.1: collecting a
            // bounty payout resolves the ransom archetype for the killer).
            if let Some(k) = killer {
                self.emit_combo_discovery(k, 8);
            }
        }

        if let Some(p) = self.players.get_mut(&victim_pid) {
            p.deaths += 1;
            // Death breaks the kill streak (Loop 2 milestones).
            p.kill_streak = 0;
            // Record the run's high-water marks BEFORE resetting: the
            // account layer persists `xp.max(peak_xp)` / eco_score peaks so
            // a death right before disconnect never loses the run's best.
            p.peak_xp = p.peak_xp.max(p.xp);
            p.peak_eco_score = p.peak_eco_score.max(p.eco_score);
            // Death resets in-match progression (level, class, tech pips,
            // resources, combat meters) — a fresh Sproutling run on respawn.
            // Lifetime/account assets are preserved: `credits`, `cosmetics`,
            // `supporter_badge`, `kills`, `deaths`, and the peak marks above.
            p.xp = 0;
            p.level = 1;
            p.sprout_class = SproutClass::Sproutling;
            p.pending_evolution = None;
            p.unlocked_pips = UnlockedPipsDto::default();
            p.wood = if p.is_bot { START_WOOD } else { HUMAN_START_WOOD };
            p.biomass = if p.is_bot { START_BIOMASS } else { HUMAN_START_BIOMASS };
            p.combo = chains::ComboChainState::default();
            p.heat = chains::PlayerHeat::default();
            p.eco_score = 0;
            p.entity_id = None;
        }
        // A queued evolution prompt for the victim is moot post-reset.
        self.pending_evolutions.retain(|&pid| pid != victim_pid);
        // The victim's owned world assets die with them: structures and
        // officers are removed, owned trees revert to wild (same policy as
        // `remove_human_player`'s `cleanup_player_entities`).
        self.cleanup_player_entities(victim_pid);
        // relic_01 (Koschei's Hollow Needle, 08 §2.1): respawn delay −15%
        // (3.0 s → 2.55 s, floor 2.0 s).
        let respawn_delay = {
            let base = RESPAWN_SECS + self.rng.next_f32() * 2.0;
            let mult = 1.0
                - self
                    .almanac_bonuses(victim_pid)
                    .relic01_respawn_mult
                    .min(0.15);
            (base * mult).max(2.0)
        };
        self.respawn_timers.insert(victim_pid, respawn_delay);
        self.metrics.sprout_kills += 1;
        self.last_death_pos.insert(victim_pid, (x, y));
        // Loop 5 (`09` Part III relic_04): a human death freezes the
        // 600-tick position ring buffer into a Hollow Echo ring (120 s).
        // Called before the drop/reset so the recorded path is intact.
        self.relic_quests_on_human_death(victim_pid, x, y);
        // Death drop: the equipped relic always falls at the victim's feet
        // (`03` §1.1 — the theft loop; cursed bargains included).
        self.drop_victim_relic(victim_pid, x, y);
        self.remove_entity(id);

        let killer_name = killer
            .and_then(|pid| self.players.get(&pid).map(|p| p.display_name.clone()))
            .unwrap_or_else(|| "The Withering".into());
        self.pending_events.push(GameEventDto::KillFeed {
            killer: killer_name,
            victim: victim_name,
            cause: cause.into(),
            killer_id: killer,
        });
        self.pending_events.push(GameEventDto::ParticleBurst {
            x,
            y,
            particle: "sprout_pop".into(),
            count: 18,
            color: "#9ccc65".into(),
        });
    }

    /// Kill-streak milestones (Loop 2): every kill of a Lumberjack or enemy
    /// Sprout advances the killer's consecutive streak; milestones at
    /// 3/5/10/15/25 burst a golden floating text at the killer's position.
    fn record_kill_streak(&mut self, pid: PlayerId) {
        let streak = self
            .players
            .get_mut(&pid)
            .map(|p| {
                p.kill_streak = p.kill_streak.saturating_add(1);
                p.kill_streak
            })
            .unwrap_or(0);
        let text = match streak {
            3 => Some("\u{1f525} 3x STREAK!"),
            5 => Some("\u{26a1} 5x UNSTOPPABLE!"),
            10 => Some("\u{1f451} 10x FOREST LEGEND!"),
            15 => Some("\u{1f31f} 15x MYTHIC GUARDIAN!"),
            25 => Some("\u{1f4a5} 25x ECO-GOD!"),
            _ => None,
        };
        if let Some(text) = text {
            let (x, y) = self
                .players
                .get(&pid)
                .and_then(|p| p.entity_id)
                .and_then(|eid| self.entity(eid).map(|e| (e.x, e.y - 24.0)))
                .unwrap_or((0.0, 0.0));
            self.pending_events.push(GameEventDto::FloatingText {
                x,
                y,
                text: text.into(),
                color: "#ffd700".into(),
            });
        }
    }

    /// Grants XP to a player, raising evolution gates and level telemetry.
    /// combo_09 (Biome Reader, 08 §2.6): +2% XP gain (xp family,
    /// cap +6.0%).
    pub(crate) fn grant_xp_to(&mut self, player_id: PlayerId, amount: u32) {
        let xp_mult = 1.0
            + self
                .almanac_bonuses(player_id)
                .combo09_xp_mult
                .min(almanac_buffs::caps::XP);
        let amount = ((amount as f32) * xp_mult).round() as u32;
        let levels = self
            .players
            .get_mut(&player_id)
            .map(|p| economy::grant_xp(p, amount))
            .unwrap_or_default();
        if levels.is_empty() {
            return;
        }
        self.metrics.level_ups += levels.len() as u32;
        let level = *levels.last().unwrap();
        // Keep the overhead Sprout entity's level in lockstep with the
        // player's authoritative level (snapshot uses the body's value),
        // and grow the entity with the per-level stat package: +8 max HP
        // per level above 1 (stacked on the class base) and +15 HP heal so
        // every level-up feels rewarding.
        if let Some(eid) = self.players.get(&player_id).and_then(|p| p.entity_id) {
            if let Some(entity) = self.entity_mut(eid) {
                if let EntityBody::Sprout { level: body_level, .. } = &mut entity.body {
                    *body_level = level;
                }
                // +8 max HP per level above 1 (on top of the class base) and
                // a +15 HP heal so every level-up feels rewarding.
                let bonus = (levels.len() as u16) * LEVEL_UP_MAX_HP;
                entity.max_hp = entity.max_hp.saturating_add(bonus);
                entity.hp = entity
                    .hp
                    .saturating_add(LEVEL_UP_HEAL)
                    .min(entity.max_hp);
            }
        }
        // Celebratory level-up fanfare at the sprout's position.
        if let Some((px, py)) = self
            .players
            .get(&player_id)
            .and_then(|p| p.entity_id)
            .and_then(|eid| self.entity(eid).map(|e| (e.x, e.y)))
        {
            self.pending_events.push(GameEventDto::FloatingText {
                x: px,
                y: py - 20.0,
                text: format!("\u{2b06} LEVEL {level}! +{LEVEL_UP_MAX_HP} Max HP"),
                color: "#ffd700".into(),
            });
            self.pending_events.push(GameEventDto::ParticleBurst {
                x: px,
                y: py,
                particle: "pollen".into(),
                count: 18,
                color: "#ffd700".into(),
            });
            self.pending_events.push(GameEventDto::SoundCue {
                cue: "level_up".into(),
                x: None,
                y: None,
            });
        }
        // P0 multi-level jump: a single large XP grant can cross several
        // levels, so the gate must be raised from the crossed set — the
        // earliest unpicked gate matching the current class tier (tier 0 ->
        // level 5, tier 1 -> 10, tier 2 -> 15). Bots pick instantly, which
        // advances their tier inside the loop so a later gate crossed by the
        // same grant still opens.
        for &lvl in &levels {
            if !EVOLUTION_LEVELS.contains(&lvl) {
                continue;
            }
            let gate = self
                .players
                .get(&player_id)
                .filter(|p| p.pending_evolution.is_none())
                .and_then(|p| EVOLUTION_LEVELS.get(p.sprout_class.tier() as usize).copied());
            if gate != Some(lvl) {
                continue;
            }
            if let Some(p) = self.players.get_mut(&player_id) {
                p.pending_evolution = Some(lvl);
            }
            self.pending_evolutions.push(player_id);
            // Bots choose instantly, humans get the prompt.
            if self.players.get(&player_id).map(|p| p.is_bot).unwrap_or(false) {
                let target = self
                    .players
                    .get(&player_id)
                    .and_then(|p| p.personality)
                    .and_then(|pers| ai_bots::choose_evolution(pers, lvl));
                if let Some(target) = target {
                    if let Some(p) = self.players.get_mut(&player_id) {
                        p.pending_evolution = None;
                    }
                    self.evolve_player(player_id, target);
                }
            }
        }
    }

    // =====================================================================
    // Projectiles
    // =====================================================================

    /// Materializes a projectile (id assignment + telemetry).
    #[allow(clippy::too_many_arguments)]
    fn fire_projectile(
        &mut self,
        owner: PlayerId,
        kind: ProjectileKind,
        x: f32,
        y: f32,
        dir_x: f32,
        dir_y: f32,
        speed: f32,
        damage: u16,
        life: f32,
        hostile: bool,
        slow: Option<(f32, f32)>,
        aoe_radius: Option<f32>,
        sprout_sapling: bool,
    ) {
        let mut p = combat::spawn_projectile(owner, kind, x, y, dir_x, dir_y, speed, damage, life);
        p.id = self.next_projectile_id;
        self.next_projectile_id += 1;
        p.slow = slow;
        p.aoe_radius = aoe_radius;
        p.hostile = hostile;
        p.sprout_sapling = sprout_sapling;
        self.projectiles.push(p);
        self.metrics.projectiles_fired += 1;
    }

    /// Arc Bolt chain lightning: up to 3 extra enemy targets within
    /// `radius` of the impact point, each taking decaying damage.
    fn arc_bolt_chain(&mut self, owner: PlayerId, x: f32, y: f32, radius: f32) {
        let targets: Vec<EntityId> = self
            .grid
            .query_radius(x, y, radius)
            .into_iter()
            .filter(|&id| {
                self.entity(id).is_some_and(|e| {
                    let enemy = e.kind.is_lumberjack_faction()
                        || (e.kind == EntityKind::Sprout
                            && e.body.owner() != Some(owner))
                        || (e.kind.is_structure()
                            && e.body.owner().is_some()
                            && e.body.owner() != Some(owner))
                        || (e.kind == EntityKind::PoliceOfficer
                            && e.body.owner().is_some()
                            && e.body.owner() != Some(owner));
                    enemy
                })
            })
            .collect();
        let mut dmg = ARC_BOLT_DAMAGE;
        let mut chained = 0usize;
        for id in targets {
            if chained >= ARC_BOLT_CHAIN_TARGETS {
                break;
            }
            chained += 1;
            dmg = ((dmg as f32) * ARC_BOLT_CHAIN_FALLOFF).round() as u16;
            let mut killed = false;
            if let Some(e) = self.entity_mut(id) {
                e.last_hit_by = Some(0);
                killed = e.take_damage(dmg);
            }
            if killed {
                if self
                    .entity(id)
                    .map(|e| e.kind.is_lumberjack_faction())
                    .unwrap_or(false)
                {
                    self.kill_lumberjack(id, Some(owner));
                } else if self
                    .entity(id)
                    .map(|e| e.kind == EntityKind::Sprout)
                    .unwrap_or(false)
                {
                    self.kill_sprout(id, Some(owner), "projectile");
                } else if self
                    .entity(id)
                    .map(|e| e.kind == EntityKind::PoliceOfficer)
                    .unwrap_or(false)
                {
                    self.remove_police_officer(id);
                } else if self
                    .entity(id)
                    .map(|e| e.kind.is_structure())
                    .unwrap_or(false)
                {
                    self.on_structure_destroyed_by_projectile(id, owner, false);
                } else {
                    self.remove_entity(id);
                }
            }
        }
    }

    /// Spawns a Power Core pickup (one of the 3 kinds) with its TTL.
    pub(crate) fn spawn_power_core(
        &mut self,
        kind: green_tech_protocol::PowerCoreKind,
        x: f32,
        y: f32,
    ) -> EntityId {
        let (x, y) = grid::clamp_to_world(x, y, TILE_SIZE * 0.5);
        let id = self.alloc_entity(
            EntityKind::PowerCore(kind),
            x,
            y,
            1,
            EntityBody::PowerCore {
                kind,
                ttl: POWER_CORE_TTL_SECS,
            },
        );
        let _ = id;
        self.power_cores_live += 1;
        self.pending_events.push(GameEventDto::ParticleBurst {
            x,
            y,
            particle: "pollen".into(),
            count: 8,
            color: "#ffd700".into(),
        });
        self.pending_events.push(GameEventDto::SoundCue {
            cue: "power_core".into(),
            x: Some(x),
            y: Some(y),
        });
        id
    }

    /// Steps all Power Core pickups: TTL countdown, despawn, and pickup by
    /// any Sprout entering the collect radius (Overdrive speed/attack buff,
    /// ShieldCell shield, TeslaCharge energy + cooldown reset).
    fn step_power_cores(&mut self) {
        // Fast path: no live cores (the common case) skips the arena scan.
        if self.power_cores_live == 0 {
            return;
        }
        let core_ids: Vec<EntityId> = self
            .entities_iter()
            .filter(|e| matches!(e.kind, EntityKind::PowerCore(_)))
            .map(|e| e.id)
            .collect();
        for cid in core_ids {
            // Pick the nearest collecting Sprout deterministically (id order).
            let mut picked_up = false;
            if let Some(e) = self.entity(cid) {
                let (x, y) = (e.x, e.y);
                let near = self.grid.query_radius(x, y, POWER_CORE_PICKUP_RADIUS);
                for &sid in &near {
                    let Some(sprout) = self.entity(sid) else { continue };
                    if sprout.kind != EntityKind::Sprout {
                        continue;
                    }
                    if dist(x, y, sprout.x, sprout.y) > POWER_CORE_PICKUP_RADIUS {
                        continue;
                    }
                    let owner = match sprout.body.owner() {
                        Some(o) => o,
                        None => continue,
                    };
                    let kind = match e.kind {
                        EntityKind::PowerCore(k) => k,
                        _ => continue,
                    };
                    // Apply the pickup effect to the collecting Sprout.
                    match kind {
                        green_tech_protocol::PowerCoreKind::Overdrive => {
                            if let Some(se) = self.entity_mut(sid) {
                                if let EntityBody::Sprout { overdrive_secs, .. } =
                                    &mut se.body
                                {
                                    *overdrive_secs = OVERDRIVE_DURATION_SECS;
                                }
                            }
                        }
                        green_tech_protocol::PowerCoreKind::ShieldCell => {
                            if let Some(se) = self.entity_mut(sid) {
                                se.shield = (se.shield + 80).min(160);
                            }
                        }
                        green_tech_protocol::PowerCoreKind::TeslaCharge => {
                            if let Some(p) = self.players.get_mut(&owner) {
                                p.energy = (p.energy + 50.0).min(100.0);
                            }
                            if let Some(se) = self.entity_mut(sid) {
                                if let EntityBody::Sprout {
                                    secondary_cooldown,
                                    ability_cooldown,
                                    hotbar_cooldowns,
                                    ..
                                } = &mut se.body
                                {
                                    *secondary_cooldown = 0.0;
                                    *ability_cooldown = 0.0;
                                    *hotbar_cooldowns = [0.0; 5];
                                }
                            }
                        }
                    }
                    self.pending_events.push(GameEventDto::SoundCue {
                        cue: "power_core".into(),
                        x: Some(x),
                        y: Some(y),
                    });
                    self.pending_events.push(GameEventDto::ParticleBurst {
                        x,
                        y,
                        particle: "spark".into(),
                        count: 12,
                        color: "#ffd700".into(),
                    });
                    let label = match kind {
                        green_tech_protocol::PowerCoreKind::Overdrive => {
                            "\u{26a1} OVERDRIVE!"
                        }
                        green_tech_protocol::PowerCoreKind::ShieldCell => {
                            "\u{1f6e1}\u{fe0f} +80 SHIELD"
                        }
                        green_tech_protocol::PowerCoreKind::TeslaCharge => {
                            "\u{26a1} +50 ENERGY"
                        }
                    };
                    self.pending_events.push(GameEventDto::FloatingText {
                        x,
                        y: y - 16.0,
                        text: label.into(),
                        color: "#ffd700".into(),
                    });
                    // Loop 6 (`09` Part III relic_05): a core collected by
                    // a toll payer within 3 tiles of the Ferryman's Post
                    // completes the delivery (the Witch's Toll awakening).
                    self.relic_quests_deliver_power_core(owner);
                    // Loop 7 (`09` Part III relic_11): a core collected
                    // within the StormStone 12-tile radius during Smog Haze
                    // counts toward the tithe ledger.
                    self.relic_quests_deliver_power_core_loop7(owner);
                    picked_up = true;
                    break;
                }
            }
            if picked_up {
                self.remove_entity(cid);
                self.power_cores_live = self.power_cores_live.saturating_sub(1);
                continue;
            }
            // TTL decay (id order keeps this deterministic).
            if let Some(e) = self.entity_mut(cid) {
                if let EntityBody::PowerCore { ttl, .. } = &mut e.body {
                    *ttl -= DT;
                    if *ttl <= 0.0 {
                        self.remove_entity(cid);
                        self.power_cores_live = self.power_cores_live.saturating_sub(1);
                    }
                }
            }
        }
    }

    /// Removes a structure killed by a projectile (Seed Mortar siege):
    /// world removal + wood-chip burst, and `+10` Wood salvage for the
    /// attacker when the shot was not Lumberjack-faction (siege reward).
    fn on_structure_destroyed_by_projectile(
        &mut self,
        sid: EntityId,
        attacker: PlayerId,
        hostile: bool,
    ) {
        let (x, y) = self.entity(sid).map(|e| (e.x, e.y)).unwrap_or((0.0, 0.0));
        self.remove_entity(sid);
        self.pending_events.push(GameEventDto::ParticleBurst {
            x,
            y,
            particle: "wood_chip".into(),
            count: 10,
            color: "#fbbf24".into(),
        });
        if !hostile {
            if let Some(pl) = self.players.get_mut(&attacker) {
                pl.wood = pl.wood.saturating_add(10);
            }
            self.pending_events.push(GameEventDto::FloatingText {
                x,
                y: y - 16.0,
                text: "+10\u{1fab5} SIEGE!".into(),
                color: "#fbbf24".into(),
            });
        }
    }

    /// Steps all projectiles one `DT` and resolves impacts.
    fn step_projectiles(&mut self) {
        let mut dead: Vec<usize> = Vec::new();
        // Loop 5: Scorch Bolt expiry sites (relic_02 burn scars), drained
        // after the movement loop.
        let mut scorch_expiries: Vec<(f32, f32)> = Vec::new();
        // Gale Chakram homing phase: after 0.45 s of flight the disc
        // boomerangs back toward its caster (hitting enemies both ways).
        // Deterministic: steer purely from projectile + caster state.
        let caster_pos: Vec<(usize, f32, f32)> = self
            .projectiles
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind == ProjectileKind::GaleChakram)
            .filter_map(|(i, p)| {
                self.players
                    .get(&p.owner)
                    .and_then(|pl| pl.entity_id)
                    .and_then(|eid| self.entity(eid))
                    .map(|e| (i, e.x, e.y))
            })
            .collect();
        for (i, p) in self.projectiles.iter_mut().enumerate() {
            p.x += p.vx * DT;
            p.y += p.vy * DT;
            p.life -= DT;
            // Chakram return leg: life <= 0.5 (0.45 s out at 0.95 s total)
            // flips the velocity toward the caster at constant speed.
            if p.kind == ProjectileKind::GaleChakram
                && p.life <= GALE_CHAKRAM_RETURN_AFTER_SECS
            {
                if let Some(&(_, cx, cy)) = caster_pos.iter().find(|(ci, _, _)| *ci == i) {
                    let speed = p.speed();
                    let (dx, dy) = normalize(cx - p.x, cy - p.y);
                    p.vx = dx * speed;
                    p.vy = dy * speed;
                }
            }
            if p.life <= 0.0
                || p.x < 0.0
                || p.y < 0.0
                || p.x > WORLD_SIZE
                || p.y > WORLD_SIZE
            {
                dead.push(i);
                // Loop 5 (`09` Part III relic_02): an expired Scorch Bolt
                // still sears a burn-scar pit where it falls (collected
                // after the loop to keep the iterator borrow clean).
                if p.kind == ProjectileKind::ScorchBolt {
                    scorch_expiries.push((p.x, p.y));
                }
            }
        }
        for (sx, sy) in scorch_expiries {
            self.relic_quests_on_scorch_bolt_impact(sx, sy);
        }
        // Resolve hits in index order for determinism.
        let snapshot: Vec<Projectile> = self.projectiles.clone();
        for (i, p) in snapshot.iter().enumerate() {
            if dead.contains(&i) {
                continue;
            }
            let near = self.grid.query_radius(p.x, p.y, p.radius + TILE_SIZE);
            let mut hit: Option<(EntityId, u64)> = None; // (id, owner)
            for &id in &near {
                if let Some(e) = self.entity(id) {
                    if p.hostile {
                        // Hostile shots hit friendly entities (sprouts/
                        // structures/officers); ScorchBolt also torches Trees.
                        let friendly = e.kind == EntityKind::Sprout
                            || e.kind == EntityKind::PoliceOfficer
                            || e.kind.is_structure()
                            || (p.kind == ProjectileKind::ScorchBolt
                                && e.kind == EntityKind::Tree);
                        if friendly && dist(p.x, p.y, e.x, e.y) <= p.radius + e.radius() {
                            hit = Some((id, e.body.owner().unwrap_or(0)));
                            break;
                        }
                    } else {
                        let in_range =
                            dist(p.x, p.y, e.x, e.y) <= p.radius + e.radius();
                        // Friendly turret/police shots hit Lumberjacks, enemy
                        // Sprouts (owner-relative PvP defense), enemy
                        // buildings (owner-relative siege), and enemy Police
                        // Officers (base-versus-base PvP).
                        let enemy_sprout = e.kind == EntityKind::Sprout
                            && e.body.owner() != Some(p.owner);
                        let enemy_structure = e.kind.is_structure()
                            && e.body.owner().is_some()
                            && e.body.owner() != Some(p.owner);
                        let enemy_officer = e.kind == EntityKind::PoliceOfficer
                            && e.body.owner().is_some()
                            && e.body.owner() != Some(p.owner);
                        if (e.kind.is_lumberjack_faction()
                            || enemy_sprout
                            || enemy_structure
                            || enemy_officer)
                            && in_range
                        {
                            hit = Some((id, 0));
                            break;
                        }
                    }
                }
            }
            let Some((id, _owner)) = hit else { continue };
            dead.push(i);
            let p = *p;
            // Loop 5 (`09` Part III relic_02): a landed Scorch Bolt sears
            // a burn-scar pit at the impact site.
            if p.kind == ProjectileKind::ScorchBolt {
                self.relic_quests_on_scorch_bolt_impact(p.x, p.y);
            }

            // AoE: Seed Mortar blast.
            if let Some(aoe) = p.aoe_radius {
                let blocked_by_spawn_grace = p.hostile || self.player_is_bot(p.owner);
                let targets = self.grid.query_radius(p.x, p.y, aoe);
                for tid in targets {
                    let Some(e) = self.entity_mut(tid) else { continue };
                    let enemy = if p.hostile {
                        e.kind == EntityKind::Sprout
                            || e.kind == EntityKind::PoliceOfficer
                            || e.kind.is_structure()
                    } else {
                        e.kind.is_lumberjack_faction()
                            || (e.kind == EntityKind::Sprout
                                && e.body.owner() != Some(p.owner))
                            || (e.kind.is_structure()
                                && e.body.owner().is_some()
                                && e.body.owner() != Some(p.owner))
                            || (e.kind == EntityKind::PoliceOfficer
                                && e.body.owner().is_some()
                                && e.body.owner() != Some(p.owner))
                    };
                    if enemy {
                        // Spawn Grace (`07` §5.5): graced Sprouts shrug off
                        // bot-owned / hostile AoE blasts too.
                        if blocked_by_spawn_grace
                            && kind_is_sprout(e.kind)
                            && matches!(
                                &e.body,
                                EntityBody::Sprout { spawn_grace_ticks, .. } if *spawn_grace_ticks > 0
                            )
                        {
                            continue;
                        }
                        e.last_hit_by = Some(p.id);
                        let kind = e.kind;
                        let killed = e.take_damage(p.damage);
                        if killed && kind.is_lumberjack_faction() {
                            self.kill_lumberjack(tid, Some(p.owner));
                        } else if killed && kind == EntityKind::Sprout {
                            self.kill_sprout(tid, Some(p.owner), "projectile");
                        } else if killed && kind == EntityKind::PoliceOfficer {
                            self.remove_police_officer(tid);
                        } else if killed && kind.is_structure() {
                            self.on_structure_destroyed_by_projectile(tid, p.owner, p.hostile);
                        }
                    }
                }
                if p.sprout_sapling && {
                    // relic_13 (Yaga's Stupa, 08 §2.1): mortar sapling-sprout
                    // chance +3% (25% → 28%).
                    let chance = MORTAR_SAPLING_CHANCE
                        + self
                            .almanac_bonuses(p.owner)
                            .relic13_mortar_sprout_chance
                            .min(almanac_buffs::caps::ECONOMY);
                    self.rng.next_f32() < chance
                } {
                    let (tx, ty) = grid::tile_of(p.x, p.y);
                    if let Some((sx, sy)) = self.find_free_tile_near(tx, ty, 2) {
                        self.spawn_sapling(Some(p.owner), sx, sy);
                        // combo_03 — the Offensive Terraforming Loop (`06`
                        // §6.1: a mortar shell sprouting a sapling resolves
                        // the archetype for its owner).
                        self.emit_combo_discovery(p.owner, 3);
                    }
                }
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: p.x,
                    y: p.y,
                    particle: "mortar_blast".into(),
                    count: 14,
                    color: p.color.to_string(),
                });
                continue;
            }

            // Direct hit.
            // Spawn Grace (`07` §5.5): a graced Sprout takes no damage from
            // bot-owned turret/projectile fire or hostile (Lumberjack
            // faction) shots. The projectile still dies on impact.
            if (p.hostile || self.player_is_bot(p.owner))
                && self.sprout_in_spawn_grace(id)
                && self.entity(id).map(|e| e.kind == EntityKind::Sprout).unwrap_or(false)
            {
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: p.x,
                    y: p.y,
                    particle: "sparks".into(),
                    count: 4,
                    color: "#ffffff".into(),
                });
                continue;
            }
            let mut killed = false;
            // ScorchBolt: 1.5x damage vs trees and structures.
            let scorch_target = p.kind == ProjectileKind::ScorchBolt
                && self
                    .entity(id)
                    .map(|e| e.kind == EntityKind::Tree || e.kind.is_structure())
                    .unwrap_or(false);
            // Thorn Lance roots hit enemies for 1.5 s.
            let mut thorn_rooted_lj = false;
            // relic_12 (08 §2): the *victim's* projectile damage taken is
            // −3% while it carries the Wet water-film (Weeping Willow /
            // Acid Rain priming).
            let victim_wet_reduction = self
                .entity(id)
                .filter(|e| e.statuses.wet > 0.0)
                .and_then(|e| e.body.owner())
                .map(|owner| {
                    self.almanac_bonuses(owner)
                        .relic12_wet_projectile_reduction
                        .min(almanac_buffs::caps::WET_DMG)
                })
                .unwrap_or(0.0);
            // Almanac status-duration-out family (08 §2, cap +12.0%):
            // relic_07 +5%, strain_06 +3%, combo_06 +4% — Wet/Poison/slow/
            // root durations from your own sources. combo_03 (Cryo-Net)
            // adds +0.2 s to freeze/root; combo_07 (Vine Snare) +0.15 s.
            let owner_bonuses = self.almanac_bonuses(p.owner);
            let status_out_mult = 1.0
                + owner_bonuses
                    .status_out_mult
                    .min(almanac_buffs::caps::STATUS_OUT);
            if let Some(e) = self.entity_mut(id) {
                e.last_hit_by = Some(p.id);
                if let Some((frac, secs)) = p.slow {
                    e.statuses.slowed = secs * status_out_mult;
                    e.statuses.slow_factor = frac;
                }
                if p.kind == ProjectileKind::ThornLance {
                    let root_secs = THORN_LANCE_ROOT_SECS * status_out_mult
                        + owner_bonuses.combo03_cryo_root_extra_secs
                        + owner_bonuses.combo07_snare_root_extra_secs;
                    e.statuses.rooted = root_secs;
                    if e.kind.is_lumberjack_faction() {
                        thorn_rooted_lj = true;
                    }
                }
                killed = e.take_damage(if scorch_target {
                    ((p.damage as f32) * SCORCH_BOLT_STRUCTURE_FACTOR).round() as u16
                } else if victim_wet_reduction > 0.0 {
                    ((p.damage as f32) * (1.0 - victim_wet_reduction)).round() as u16
                } else {
                    p.damage
                });
            }
            // combo_06 — the Cryo-Net Debt Prison (`06` §6.1): rooting a
            // Lumberjack with a friendly Thorn Lance resolves the control
            // archetype for its owner.
            if thorn_rooted_lj {
                self.emit_combo_discovery(p.owner, 6);
            }
            // Arc Bolt: chain lightning to up to 3 nearby enemies + overclock
            // friendly turrets/stations around the impact.
            if p.kind == ProjectileKind::ArcBolt {
                self.arc_bolt_chain(p.owner, p.x, p.y, ARC_BOLT_CHAIN_RADIUS);
                let near = self.grid.query_radius(p.x, p.y, ARC_BOLT_CHAIN_RADIUS);
                for sid in near {
                    let is_friendly_emplacement = self
                        .entity(sid)
                        .map(|e| {
                            (e.kind == EntityKind::EcoTurret
                                || e.kind == EntityKind::PoliceStation
                                || e.kind == EntityKind::SwatBarracks
                                || e.kind == EntityKind::EcoRangerOutpost)
                                && e.body.owner() == Some(p.owner)
                        })
                        .unwrap_or(false);
                    if is_friendly_emplacement {
                        if let Some(e) = self.entity_mut(sid) {
                            if let EntityBody::Structure { overclock_secs, .. } = &mut e.body {
                                *overclock_secs = (*overclock_secs)
                                    .max(ARC_BOLT_OVERCLOCK_SECS);
                            }
                        }
                    }
                }
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: p.x,
                    y: p.y,
                    particle: "sparks".into(),
                    count: 10,
                    color: "#00e5ff".into(),
                });
            }
            // Thorn Lance: heal nearby friendly trees/structures +25 HP on
            // impact (the caster's grove flourishes where the lance lands).
            if p.kind == ProjectileKind::ThornLance {
                let near = self.grid.query_radius(p.x, p.y, TILE_SIZE * 3.0);
                for hid in near {
                    let is_friendly_plant = self
                        .entity(hid)
                        .map(|e| {
                            (e.kind == EntityKind::Tree || e.kind.is_structure())
                                && e.body.owner() == Some(p.owner)
                        })
                        .unwrap_or(false);
                    if is_friendly_plant {
                        if let Some(e) = self.entity_mut(hid) {
                            e.hp = (e.hp + 25).min(e.max_hp);
                        }
                    }
                }
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: p.x,
                    y: p.y,
                    particle: "leaves".into(),
                    count: 8,
                    color: "#7cfc00".into(),
                });
            }
            if killed {
                if self.entity(id).map(|e| e.kind.is_lumberjack_faction()).unwrap_or(false) {
                    self.kill_lumberjack(id, Some(p.owner));
                } else if self
                    .entity(id)
                    .map(|e| e.kind == EntityKind::Sprout)
                    .unwrap_or(false)
                {
                    self.kill_sprout(id, Some(p.owner), "projectile");
                } else if self
                    .entity(id)
                    .map(|e| e.kind == EntityKind::PoliceOfficer)
                    .unwrap_or(false)
                {
                    self.remove_police_officer(id);
                } else if self
                    .entity(id)
                    .map(|e| e.kind.is_structure())
                    .unwrap_or(false)
                {
                    self.on_structure_destroyed_by_projectile(id, p.owner, p.hostile);
                } else if self
                    .entity(id)
                    .map(|e| e.kind == EntityKind::Tree)
                    .unwrap_or(false)
                {
                    // ScorchBolt tree kill: same routing as a Lumberjack
                    // melee fell (climate tick + removal + chip burst).
                    // Loop 5 (`09` Part III relic_02): the tree's owner's
                    // planted-tree burn counter advances (fire death).
                    if p.kind == ProjectileKind::ScorchBolt {
                        if let Some(owner) = self.entity(id).and_then(|e| e.body.owner()) {
                            self.relic_quests_on_planted_tree_burned(owner);
                        }
                    }
                    self.climate.tree_died();
                    let (tx, ty) = self.entity(id).map(|e| (e.x, e.y)).unwrap_or((p.x, p.y));
                    self.remove_entity(id);
                    self.pending_events.push(GameEventDto::ParticleBurst {
                        x: tx,
                        y: ty,
                        particle: "wood_chips".into(),
                        count: 16,
                        color: "#8b5a2b".into(),
                    });
                } else {
                    self.remove_entity(id);
                }
            }
        }
        dead.sort_unstable();
        dead.dedup();
        for &i in dead.iter().rev() {
            if i < self.projectiles.len() {
                self.projectiles.remove(i);
            }
        }
    }

    // =====================================================================
    // The tick pipeline
    // =====================================================================

    /// Advances the world one 1/30s tick. `inputs` may contain entries for
    /// any live player; unknown ids are ignored.
    pub fn step(&mut self, inputs: &[PlayerInputCmd]) -> StepEvents {
        // 1. Apply authoritative inputs. Also tick the continuous
        // input-quiet seconds for the combo_10 stillness Blessing reader
        // (08 §2.6; derived state, not hashed).
        for cmd in inputs {
            if let Some(p) = self.players.get_mut(&cmd.player_id) {
                p.input_seq = cmd.seq;
                p.last_input = *cmd;
            }
        }
        for p in self.players.values_mut() {
            if p.last_input.move_x == 0.0 && p.last_input.move_y == 0.0 {
                p.idle_secs = (p.idle_secs + DT).min(600.0);
            } else {
                p.idle_secs = 0.0;
            }
        }

        // 2. Rebuild the occupancy grid from live bodies.
        self.grid.rebuild_from(self.entities.iter().flatten().map(|e| (e.id, e.x, e.y)));
        self.lumberjack_cache = self
            .entities_iter()
            .filter(|e| e.kind.is_lumberjack_faction())
            .map(|e| (e.x, e.y))
            .collect();
        // Lumberjack targeting categories, cached the same way: one pass
        // over the arena instead of a per-Lumberjack full-arena scan in
        // `step_lumberjacks` (nearest search tie-breaks are unchanged —
        // entries stay in ascending id order).
        self.tree_cache = self
            .entities_iter()
            .filter(|e| e.kind == EntityKind::Tree)
            .map(TargetEntry::from_entity)
            .collect();
        self.structure_cache = self
            .entities_iter()
            .filter(|e| e.kind.is_structure())
            .map(TargetEntry::from_entity)
            .collect();
        self.sprout_cache = self
            .entities_iter()
            .filter(|e| e.kind == EntityKind::Sprout)
            .map(TargetEntry::from_entity)
            .collect();
        self.officer_cache = self
            .entities_iter()
            .filter(|e| e.kind == EntityKind::PoliceOfficer)
            .map(TargetEntry::from_entity)
            .collect();

        self.tick += 1;

        // Respawn countdowns tick for ALL dead players (humans and bots),
        // every tick, independent of the bot decision cadence.
        let respawn_ready: Vec<PlayerId> = {
            let dead: Vec<PlayerId> = self
                .respawn_timers
                .keys()
                .filter(|pid| {
                    self.players
                        .get(*pid)
                        .map(|p| p.entity_id.is_none())
                        .unwrap_or(false)
                })
                .copied()
                .collect();
            dead.into_iter()
                .filter_map(|pid| {
                    let t = self.respawn_timers.get_mut(&pid)?;
                    *t -= DT;
                    (*t <= 0.0).then_some(pid)
                })
                .collect()
        };
        for pid in respawn_ready {
            if let Some(eid) = self.spawn_sprout(pid) {
                // Spawn succeeded: retire the timer.
                self.respawn_timers.remove(&pid);
                // Respawn juice: leaf burst + banner at the new spawn point.
                let (x, y) = self
                    .entity(eid)
                    .map(|e| (e.x, e.y))
                    .unwrap_or((WORLD_SIZE * 0.5, WORLD_SIZE * 0.5));
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x,
                    y,
                    particle: "leaves".into(),
                    count: 16,
                    color: "#7dffa8".into(),
                });
                self.pending_events.push(GameEventDto::FloatingText {
                    x,
                    y: y - 20.0,
                    text: "\u{1f331} RESPAWNED!".into(),
                    color: "#7dffa8".into(),
                });
            } else {
                // No free spawn tile right now: retry in half a second so a
                // player can never get stuck permanently dead.
                if let Some(t) = self.respawn_timers.get_mut(&pid) {
                    *t = 0.5;
                }
            }
        }

        if self.tick.is_multiple_of(30) {
            self.refresh_solar_bonus_cache();
            self.refresh_bot_structure_counts();
        }
        // 16-stage deterministic tick order (05 §2.3). Climate now runs
        // BEFORE the cryptid director (03 §3.1 "after climate, before
        // bots"); the micro-climate overlay is a read-only consumer.
        self.step_climate();
        self.step_cryptids();
        // Quest shrine 1 Hz scan + almanac discovery wiring (`06` §4.1/§6.1).
        self.step_quest_and_discoveries();
        // World NPC directors (`07`): the Pilgrim circuit + the Watchman
        // state machine (both 1 Hz-gated inside) and Awakened-Watchman
        // combat (per-tick, phase-gated).
        self.step_world_npcs();
        self.step_relics_and_bargains();
        self.step_bots();
        self.step_sprouts();
        self.step_trees();
        self.step_strains();
        self.step_structures();
        self.step_lumberjack_theatre();
        self.step_projectiles();
        self.step_power_cores();
        self.step_chains_and_style();
        self.step_deaths_and_heat();
        self.step_fever_objectives();
        // Loop 5 (`09` Part III): the Relic Quest Director per-tick upkeep
        // (human-only, fast; empty with zero tracked humans).
        self.step_relic_quests();

        // Loop 4 (`09` Part II): shrine stage clears feed their thread's
        // echo — DrownedBell -> Salt & Bell (II), StormStone -> Stolen
        // Lightning (III), AntlerGate -> Turncoat Seed (IV), WeepingFont
        // -> Silent Choir (V). Event-driven so the commune path and the
        // Director's quest commands converge in one deterministic hook.
        let stage_clears: Vec<(PlayerId, QuestShrineKind)> = self
            .pending_events
            .iter()
            .filter_map(|ev| match ev {
                GameEventDto::QuestStageCleared { player_id, quest, .. } => {
                    Some((*player_id, *quest))
                }
                _ => None,
            })
            .collect();
        for (pid, quest) in stage_clears {
            let thread = match quest {
                QuestShrineKind::DrownedBell => Some(threads::THREAD_SALT_BELL),
                QuestShrineKind::StormStone => Some(threads::THREAD_LIGHTNING),
                QuestShrineKind::AntlerGate => Some(threads::THREAD_TURNCOAT_SEED),
                QuestShrineKind::WeepingFont => Some(threads::THREAD_SILENT_CHOIR),
                _ => None,
            };
            if let Some(t) = thread {
                threads::raise_thread_for_human(self, pid, t);
            }
        }

        StepEvents {
            events: std::mem::take(&mut self.pending_events),
            evolution_prompts: std::mem::take(&mut self.pending_evolutions),
        }
    }

    // =====================================================================
    // Bot AI
    // =====================================================================

    // =====================================================================
    // New-world stages: cryptids, relics, strains, chains, heat
    // =====================================================================

    /// Stage 5: the Cryptid Director (`03` §3.1 — after climate, before
    /// bots; no-ops with zero humans connected).
    fn step_cryptids(&mut self) {
        // The director only acts with humans present (bot-only lobbies stay
        // timing-stable for headless_bot_arena_3000_ticks).
        let humans = self.players.values().any(|p| !p.is_bot);
        self.cryptid_director.humans_connected = humans;
        if !humans {
            return;
        }
        // Dwell leashes + despawns + events, in deterministic id order.
        let live: Vec<u64> = self.cryptid_director.live.keys().copied().collect();
        for eid in live {
            let Some(remaining) = self.cryptid_director.dwell_remaining(eid, self.tick) else {
                continue;
            };
            // Fading phase over the last 10 s.
            if remaining <= 300 {
                if let Some(c) = self.cryptid_director.live.get_mut(&eid) {
                    c.phase = 2;
                }
            }
            if remaining == 0 {
                if let Some(kind) = self.cryptid_director.on_despawn(eid, self.tick) {
                    if let Some(e) = self.entity(eid) {
                        self.pending_events.push(GameEventDto::CryptidEvent {
                            kind,
                            phase: 3,
                            x: e.x,
                            y: e.y,
                            player: None,
                        });
                    }
                    self.remove_entity(eid);
                }
            }
        }
        // Spawn evaluations at a 1 Hz cadence: state-gated predicates only
        // (invariant 3 — you MAKE cryptids happen, you can't queue them).
        if self.tick.is_multiple_of(CRYPTID_EVAL_INTERVAL_TICKS) {
            for kind in cryptid_kinds() {
                // Rejection sampling: up to 8 tries, ≥ 20 tiles from every
                // player (invariant 2), biome-gated where the table says.
                let local_fever = boss_theatre::local_fever_at(
                    self.climate.temperature,
                    &self.fever_pockets,
                    0.0,
                    0.0,
                );
                if !self
                    .cryptid_director
                    .can_spawn(kind, self.climate.active_event, local_fever, self.tick)
                {
                    continue;
                }
                for _ in 0..8 {
                    let tx = self.rng.next_range(4, 196) as u16;
                    let ty = self.rng.next_range(4, 196) as u16;
                    let (x, y) = grid::tile_center(tx, ty);
                    let too_close = self
                        .entities_iter()
                        .filter(|e| e.kind == EntityKind::Sprout)
                        .any(|e| {
                            dist(e.x, e.y, x, y)
                                < CRYPTID_SPAWN_MIN_DIST_TILES * TILE_SIZE
                        });
                    if too_close {
                        continue;
                    }
                    if !self.grid.at(tx, ty).is_empty() {
                        continue;
                    }
                    let dwell = cryptids::dwell_secs(kind);
                    let eid = self.alloc_entity(
                        EntityKind::Cryptid(kind),
                        x,
                        y,
                        200,
                        EntityBody::Cryptid { kind },
                    );
                    if self.cryptid_director.on_spawn(eid, kind, dwell, self.tick) {
                        self.pending_events.push(GameEventDto::CryptidEvent {
                            kind,
                            phase: 0,
                            x,
                            y,
                            player: None,
                        });
                        // Loop 5 (`09` Part III relic_01): a spawned
                        // Koschei's Duck registers with the golden-egg
                        // chain (catch resolution target).
                        if kind == green_tech_protocol::CryptidKind::KoscheiDuck {
                            self.relic_quests_register_duck(eid);
                        }
                    } else {
                        self.remove_entity(eid);
                    }
                    break;
                }
            }
        }
    }

    /// 1 Hz quest-shrine scan + the `06` §6.1 almanac discovery wiring:
    /// the Q-4 Storm Stone attunement (via the QuestDirector), the biome
    /// cache + `combo_09` Biome Reader, and `combo_10` Silent Grove.
    /// Fever-event discoveries fire at the climate transition site
    /// (`step_climate`), hybrid accepts at `accept_hybrid_evo`, cryptid
    /// contact at the cryptid resolution sites. Bots never discover
    /// (`03` §5.1) and never touch quests (Q5).
    fn step_quest_and_discoveries(&mut self) {
        if !self.tick.is_multiple_of(30) {
            return;
        }
        // Q-4 attunement tracking (humans only, `06` §4.1).
        let mut quests = std::mem::take(&mut self.quests);
        quests.step_1hz(self);
        self.quests = quests;

        // Per-human 1 Hz biome cache + discovery scans.
        let ghost_saplings: Vec<(f32, f32)> = self
            .entities_iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EntityKind::Cryptid(green_tech_protocol::CryptidKind::GhostSapling)
                )
            })
            .map(|e| (e.x, e.y))
            .collect();
        let pids: Vec<PlayerId> = self
            .players
            .values()
            .filter(|p| !p.is_bot)
            .map(|p| p.player_id)
            .collect();
        for pid in pids {
            let Some(eid) = self.players.get(&pid).and_then(|p| p.entity_id) else {
                continue;
            };
            let Some(e) = self.entity(eid) else { continue };
            let (ex, ey) = (e.x, e.y);
            let (tx, ty) = grid::tile_of(ex, ey);
            let biome = cryptids::biome_at(self.seed, tx, ty) as u8;
            let idle = self
                .players
                .get(&pid)
                .map(|p| p.last_input.move_x == 0.0 && p.last_input.move_y == 0.0)
                .unwrap_or(false);
            if let Some(p) = self.players.get_mut(&pid) {
                p.current_biome = biome;
                p.biomes_visited |= 1 << biome;
            }
            // combo_09 (Secret — Biome Reader): the 4 core Heartland biome
            // bits (0..3) set — the 3 frontier-region bits (4..6) stay
            // future `09` territory and do not gate the discovery.
            let visited = self
                .players
                .get(&pid)
                .map(|p| p.biomes_visited)
                .unwrap_or(0);
            if (visited & 0b0000_1111) == 0b0000_1111 {
                if let Some(p) = self.players.get_mut(&pid) {
                    if p.combo_seen & (1 << 8) == 0 {
                        p.combo_seen |= 1 << 8;
                        // Mid-match Almanac Blessing unlock (08 §1.2): the
                        // same branch that pushes the event ORs the bit.
                        if let Some(bit) = almanac_buffs::entry_bit("combo_09") {
                            p.almanac_mask |= 1u64 << bit;
                        }
                        self.pending_events.push(GameEventDto::AlmanacDiscovery {
                            player_id: pid,
                            entry_id: "combo_09".into(),
                        });
                    }
                }
            }
            // combo_10 (Secret — Silent Grove): idle 90 continuous ticks
            // (3 s of 1 Hz scans) within 5 tiles of a live Ghost Sapling.
            let near_ghost = ghost_saplings
                .iter()
                .any(|&(gx, gy)| dist(ex, ey, gx, gy) <= 5.0 * TILE_SIZE);
            if let Some(p) = self.players.get_mut(&pid) {
                if idle && near_ghost {
                    p.silent_grove_ticks = p.silent_grove_ticks.saturating_add(30);
                } else {
                    p.silent_grove_ticks = 0;
                }
                if p.silent_grove_ticks >= 90 && p.combo_seen & (1 << 9) == 0 {
                    p.combo_seen |= 1 << 9;
                    // Mid-match Almanac Blessing unlock (08 §1.2).
                    if let Some(bit) = almanac_buffs::entry_bit("combo_10") {
                        p.almanac_mask |= 1u64 << bit;
                    }
                    self.pending_events.push(GameEventDto::AlmanacDiscovery {
                        player_id: pid,
                        entry_id: "combo_10".into(),
                    });
                }
            }
        }

        // Cryptid first-contact discoveries (`06` §6.1): contact = within
        // 8 tiles of a live cryptid of that kind; set `cryptid_seen` bit.
        let cryptids_live: Vec<(green_tech_protocol::CryptidKind, f32, f32)> = self
            .entities_iter()
            .filter_map(|e| match e.kind {
                EntityKind::Cryptid(k) => Some((k, e.x, e.y)),
                _ => None,
            })
            .collect();
        if !cryptids_live.is_empty() {
            let pids: Vec<PlayerId> = self
                .players
                .values()
                .filter(|p| !p.is_bot && p.entity_id.is_some())
                .map(|p| p.player_id)
                .collect();
            for pid in pids {
                let Some(eid) = self.players.get(&pid).and_then(|p| p.entity_id) else {
                    continue;
                };
                let Some(e) = self.entity(eid) else { continue };
                let (ex, ey) = (e.x, e.y);
                for (kind, cx, cy) in &cryptids_live {
                    let bit = 1u16 << (*kind as u16);
                    let seen = self
                        .players
                        .get(&pid)
                        .map(|p| p.cryptid_seen)
                        .unwrap_or(0);
                    if seen & bit != 0 {
                        continue;
                    }
                    if dist(ex, ey, *cx, *cy) <= 8.0 * TILE_SIZE {
                        let entry_id = kind.entry_id().to_string();
                        if let Some(p) = self.players.get_mut(&pid) {
                            p.cryptid_seen |= bit;
                            // Mid-match Almanac Blessing unlock (08 §1.2).
                            if let Some(bit) = almanac_buffs::entry_bit(&entry_id) {
                                p.almanac_mask |= 1u64 << bit;
                            }
                        }
                        self.pending_events.push(GameEventDto::AlmanacDiscovery {
                            player_id: pid,
                            entry_id,
                        });
                    }
                }
            }
        }
    }

    /// World NPC stepping (`07`): the 1 Hz director scan (discovery,
    /// resonance edges, Watchman timers) + per-tick Pilgrim movement and
    /// Awakened-Watchman combat.
    fn step_world_npcs(&mut self) {
        if self.tick.is_multiple_of(30) {
            let mut npcs = std::mem::take(&mut self.world_npcs);
            npcs.step_1hz(self);
            self.world_npcs = npcs;
        }
        let mut npcs = std::mem::take(&mut self.world_npcs);
        npcs.step_pilgrim(self);
        npcs.step_watchman_combat(self);
        self.world_npcs = npcs;
    }

    /// Stage 6: relic procs + Break-Bargain channels + ground-drop pickup
    /// magnetism (`03` §1; `02` §5.8 stage 1).
    fn step_relics_and_bargains(&mut self) {
        // Ground drops despawn; players walking over one pick it up
        // (1-slot swap; the displaced relic drops at their feet).
        let expired = self.relic_drops.prune(self.tick);
        let _ = expired;
        let drops: Vec<(u64, green_tech_protocol::RelicId, f32, f32)> = self
            .relic_drops
            .ground
            .values()
            .map(|g| (0, g.relic, g.x, g.y))
            .collect();
        let _ = drops;
        let ids: Vec<u64> = self.relic_drops.ground.keys().copied().collect();
        for gid in ids {
            let Some(g) = self.relic_drops.ground.get(&gid).copied() else {
                continue;
            };
            // Magnet: any sprout within 1.5 tiles picks it up.
            let mut claimed_by = None;
            for e in self.entities_iter() {
                if e.kind == EntityKind::Sprout
                    && dist(e.x, e.y, g.x, g.y) <= RELIC_PICKUP_RADIUS_TILES * TILE_SIZE
                {
                    claimed_by = e.body.owner();
                    break;
                }
            }
            let Some(pid) = claimed_by else { continue };
            let eid = self.players.get(&pid).and_then(|p| p.entity_id);
            let Some(eid) = eid else { continue };
            let displaced = {
                let Some(e) = self.entity_mut(eid) else { continue };
                let EntityBody::Sprout { relic_frame, .. } = &mut e.body else {
                    continue;
                };
                relic_frame.pick_up(g.relic)
            };
            self.relic_drops.ground.remove(&gid);
            self.pending_events.push(GameEventDto::RelicPickedUp {
                player_id: pid,
                relic: g.relic,
                x: g.x,
                y: g.y,
            });
            // Almanac discovery: first pickup of a relic is a discovery
            // (humans only — bots don't discover, 03 §5.1).
            if !self.players.get(&pid).map(|p| p.is_bot).unwrap_or(true) {
                // Mid-match Almanac Blessing unlock (08 §1.2): the same
                // branch that pushes the event ORs the bit.
                let entry_id = g.relic.entry_id().to_string();
                if let Some(p) = self.players.get_mut(&pid) {
                    if let Some(bit) = almanac_buffs::entry_bit(&entry_id) {
                        p.almanac_mask |= 1u64 << bit;
                    }
                }
                self.pending_events.push(GameEventDto::AlmanacDiscovery {
                    player_id: pid,
                    entry_id,
                });
            }
            if let Some(old) = displaced {
                let (x, y) = self.entity(eid).map(|e| (e.x, e.y)).unwrap_or((g.x, g.y));
                self.relic_drops.drop(old, x, y, self.tick);
            }
        }

        // Break-Bargain channels complete: the cursed relic is discarded
        // and the heat stops (interrupt handling: any damage cancels —
        // checked in the damage path via `cancel_bargain`).
        let completions: Vec<(PlayerId, u64)> = self
            .relic_drops
            .bargain_channels
            .iter()
            .filter(|(_, &end)| self.tick >= end)
            .map(|(&pid, &end)| (pid, end))
            .collect();
        for (pid, _) in completions {
            self.relic_drops.bargain_channels.remove(&pid);
            if let Some(eid) = self.players.get(&pid).and_then(|p| p.entity_id) {
                let broken = {
                    let Some(e) = self.entity_mut(eid) else { continue };
                    let EntityBody::Sprout { relic_frame, .. } = &mut e.body else {
                        continue;
                    };
                    relic_frame.break_bargain()
                };
                if let Some(relic) = broken {
                    self.pending_events.push(GameEventDto::BargainBroken {
                        player_id: pid,
                        relic,
                    });
                }
            }
        }

        // Cursed heat accrues into the bounty ledger (once per second).
        if self.tick.is_multiple_of(30) {
            let accruals: Vec<(PlayerId, f32)> = self
                .entities_iter()
                .filter(|e| e.kind == EntityKind::Sprout)
                .filter_map(|e| {
                    let EntityBody::Sprout { relic_frame, owner, .. } = &e.body else {
                        return None;
                    };
                    Some((*owner, relic_frame.heat_per_sec()))
                })
                .collect();
            for (pid, heat) in accruals {
                if let Some(p) = self.players.get_mut(&pid) {
                    p.heat.heat += heat;
                }
            }
        }
    }

    /// 1 Hz live strain auras (`03` §2 table 2, 08 §1.2 aura band).
    /// Called from [`World::step_strains`] only when at least one
    /// `Tree { strain: Some(_) }` exists. All effects are applied at
    /// 1-second cadence with `max`-style stacking (idempotent within a
    /// window), so two overlapping auras never double-dose a target.
    fn step_strain_auras(&mut self) {
        // Id-ordered snapshot of every live strain tree.
        let strains: Vec<(TreeStrain, f32, f32, Option<PlayerId>)> = self
            .entities_iter()
            .filter(|e| e.kind == EntityKind::Tree)
            .filter_map(|e| match &e.body {
                EntityBody::Tree { strain: Some(s), owner, .. } => {
                    Some((*s, e.x, e.y, *owner))
                }
                _ => None,
            })
            .collect();
        for (strain, sx, sy, owner) in strains {
            let (radius_tiles, effect) = match strain {
                // 6 tiles: +1 HP/s on nearby allied structures.
                TreeStrain::GaiaCherry => (6.0, StrainAura::HealStructures(1)),
                // 5 tiles: chill Lumberjack-faction enemies.
                TreeStrain::FrostPine => (5.0, StrainAura::Chill),
                // 5 tiles: 1 poison stack on Lumberjack-faction enemies.
                TreeStrain::SporeCapAsh => (5.0, StrainAura::PoisonStack),
                // 8 tiles: water-film on Lumberjacks (the C1 wet primer).
                TreeStrain::WeepingWillow => (8.0, StrainAura::Wet),
                // 3 tiles: +2 HP/s on nearby allied walls.
                TreeStrain::BrambleThorn => (3.0, StrainAura::HealWalls(2)),
                // 5 tiles: +1 energy/s to the owner standing in the aura.
                TreeStrain::GoldenGinkgo => (5.0, StrainAura::OwnerEnergy),
                // 5 tiles: 5 extra cooldown ticks/s on allied EcoTurrets.
                TreeStrain::VoltBirch | TreeStrain::CharcoalBonsai => {
                    (5.0, StrainAura::TurretHaste)
                }
                // BloodAlder / IronbarkOak: no live aura (harvest/armor
                // axes are consumed at their existing per-hit sites).
                TreeStrain::BloodAlder | TreeStrain::IronbarkOak => continue,
            };
            let radius = radius_tiles * TILE_SIZE;
            let near = self.grid.query_radius(sx, sy, radius);
            for tid in near {
                match effect {
                    StrainAura::HealStructures(dose) => {
                        if let Some(e) = self.entity_mut(tid) {
                            if e.kind.is_structure()
                                && e.body.owner() == owner
                                && e.hp < e.max_hp
                            {
                                e.hp = e.hp.saturating_add(dose).min(e.max_hp);
                            }
                        }
                    }
                    StrainAura::HealWalls(dose) => {
                        if let Some(e) = self.entity_mut(tid) {
                            let is_wall = matches!(
                                e.kind,
                                EntityKind::VineWall | EntityKind::PoisonThornWall
                            );
                            if is_wall
                                && e.body.owner() == owner
                                && e.hp < e.max_hp
                            {
                                e.hp = e.hp.saturating_add(dose).min(e.max_hp);
                            }
                        }
                    }
                    StrainAura::Chill => {
                        if let Some(e) = self.entity_mut(tid) {
                            if e.kind.is_lumberjack_faction() {
                                e.statuses.slowed = e.statuses.slowed.max(1.2);
                                e.statuses.slow_factor = 0.75;
                            }
                        }
                    }
                    StrainAura::PoisonStack => {
                        if let Some(e) = self.entity_mut(tid) {
                            if e.kind.is_lumberjack_faction() {
                                // 1 poison stack: 2.0 s (60 ticks) of
                                // wall-grade poison DPS, `max`-stacked so
                                // overlapping caps never double-dose.
                                e.statuses.poisoned =
                                    e.statuses.poisoned.max(SPORE_AURA_POISON_SECS);
                                e.statuses.poison_dps = e
                                    .statuses
                                    .poison_dps
                                    .max(WALL_POISON_DAMAGE_PER_SEC);
                            }
                        }
                    }
                    StrainAura::Wet => {
                        if let Some(e) = self.entity_mut(tid) {
                            if e.kind.is_lumberjack_faction() {
                                e.statuses.wet = e.statuses.wet.max(2.0);
                            }
                        }
                    }
                    StrainAura::OwnerEnergy => {
                        let is_owner_sprout = owner.is_some_and(|o| {
                            self.entity(tid)
                                .map(|e| e.kind == EntityKind::Sprout && e.body.owner() == Some(o))
                                .unwrap_or(false)
                        });
                        if is_owner_sprout {
                            if let Some(p) = self.players.get_mut(&owner.unwrap()) {
                                p.energy = (p.energy + 1.0).min(100.0);
                            }
                        }
                    }
                    StrainAura::TurretHaste => {
                        if let Some(e) = self.entity_mut(tid) {
                            if e.kind == EntityKind::EcoTurret && e.body.owner() == owner {
                                if let EntityBody::Structure { action_timer, .. } =
                                    &mut e.body
                                {
                                    // Tick the fire cadence forward 5 extra
                                    // ticks (5/30 s) per second: fire-rate
                                    // boost without instant-fire spikes.
                                    *action_timer =
                                        (*action_timer + TURRET_HASTE_TICKS as f32 * DT)
                                            .min(30.0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Stage 10 addition: strain breeding rolls (`03` §2 — 10 s cadence,
    /// capped pair scans) + per-strain aura recompute.
    fn step_strains(&mut self) {
        // 1 Hz live strain aura pass (`03` §2 table 2): each live strain
        // tree radiates its signature buff/debuff. Fast-paths out before
        // any allocation when no strain tree exists on the map, so maps
        // without strains pay zero overhead. Runs *before* the 10 s
        // breeding gate so the auras stay live every second.
        if self.tick.is_multiple_of(30)
            && self
                .entities_iter()
                .any(|e| matches!(&e.body, EntityBody::Tree { strain: Some(_), .. }))
        {
            self.step_strain_auras();
        }
        if !self.tick.is_multiple_of(STRAIN_BREED_INTERVAL_TICKS) {
            return;
        }
        // Collect Mature+ base trees (id-ordered scan, bounded by the
        // tree population).
        let trees: Vec<(u64, f32, f32, Option<PlayerId>)> = self
            .entities_iter()
            .filter(|e| e.kind == EntityKind::Tree)
            .filter_map(|e| match &e.body {
                EntityBody::Tree { stage, strain, .. }
                    if matches!(
                        stage,
                        TreeStage::Mature | TreeStage::AncientWorldTree | TreeStage::GoldenEcoShrine
                    ) && strain.is_none() =>
                {
                    Some((e.id, e.x, e.y, e.body.owner()))
                }
                _ => None,
            })
            .collect();
        // Pair up adjacent trees (id-ordered; max 2 parents per region scan).
        let mut i = 0;
        while i + 1 < trees.len() {
            let (a_id, a_x, a_y, a_owner) = trees[i];
            let (b_id, b_x, b_y, b_owner) = trees[i + 1];
            i += 2;
            let d = dist(a_x, a_y, b_x, b_y);
            if d > STRAIN_PAIR_TILES * TILE_SIZE {
                continue;
            }
            // Seeded 6% roll + the recipe table + caps + the dud rule.
            if self.rng.next_f32() >= STRAIN_BREED_CHANCE {
                continue;
            }
            let local_fever = boss_theatre::local_fever_at(
                self.climate.temperature,
                &self.fever_pockets,
                (a_x + b_x) * 0.5,
                (a_y + b_y) * 0.5,
            );
            let mid_x = (a_x + b_x) * 0.5;
            let mid_y = (a_y + b_y) * 0.5;
            let strain = strains::recipe_for(
                local_fever,
                self.climate.is_gaia_bloom(),
                self.climate.is_acid_rain(),
                self.climate.is_catastrophe(),
                self.near_thorn_wall(mid_x, mid_y),
                self.near_solar(mid_x, mid_y),
                false,
                false,
                false,
                false,
                false,
            );
            let Some(strain) = strain else { continue };
            // Caps: 6 per player / 3 per 16×16 region.
            let owner = a_owner.or(b_owner);
            let player_count = owner
                .map(|o| self.count_strains_for(o))
                .unwrap_or(0);
            let region_count = self.count_strains_in_region(mid_x, mid_y);
            if !strains::within_caps(player_count, region_count) {
                continue; // the dud: mutation stacking is impossible
            }
            // Fusion: both parents consumed; the strain sprouts at the
            // midpoint as a Stage-3-equivalent tree with its own HP table.
            let hp = strains::strain_hp(strain);
            let (tx, ty) = grid::tile_of(mid_x, mid_y);
            if !self.tile_buildable(tx, ty) {
                continue;
            }
            self.remove_entity(a_id);
            self.remove_entity(b_id);
            let eid = self.alloc_entity(
                EntityKind::Tree,
                mid_x,
                mid_y,
                hp,
                EntityBody::Tree {
                    owner,
                    stage: TreeStage::Mature,
                    age: TREE_MATURE_AGE_SECS + 5.0,
                    growth_total: 0.0,
                    regrow_in: None,
                    blessed: false,
                    strain: Some(strain),
                },
            );
            let _ = eid;
            self.pending_events.push(GameEventDto::StrainCrossBred {
                x: mid_x,
                y: mid_y,
                strain,
            });
            // Almanac discovery for the cause (humans only).
            if let Some(o) = owner {
                if !self.players.get(&o).map(|p| p.is_bot).unwrap_or(true) {
                    // Mid-match Almanac Blessing unlock (08 §1.2).
                    let entry_id = strain.entry_id().to_string();
                    if let Some(p) = self.players.get_mut(&o) {
                        if let Some(bit) = almanac_buffs::entry_bit(&entry_id) {
                            p.almanac_mask |= 1u64 << bit;
                        }
                    }
                    self.pending_events.push(GameEventDto::AlmanacDiscovery {
                        player_id: o,
                        entry_id,
                    });
                    // combo_07 — the Biomass Fermentation Bomb (`06` §6.1:
                    // breeding a mutated strain resolves the mutant-flora
                    // archetype for its cause).
                    self.emit_combo_discovery(o, 7);
                }
            }
        }
    }

    fn count_strains_for(&self, owner: PlayerId) -> usize {
        self.entities_iter()
            .filter(|e| e.kind == EntityKind::Tree)
            .filter(|e| {
                matches!(&e.body, EntityBody::Tree { owner: Some(o), strain: Some(_), .. } if *o == owner)
            })
            .count()
    }

    fn count_strains_in_region(&self, x: f32, y: f32) -> usize {
        let (tx, ty) = grid::tile_of(x, y);
        let rx = (tx / STRAIN_REGION_TILES) * STRAIN_REGION_TILES;
        let ry = (ty / STRAIN_REGION_TILES) * STRAIN_REGION_TILES;
        self.entities_iter()
            .filter(|e| e.kind == EntityKind::Tree)
            .filter(|e| {
                matches!(&e.body, EntityBody::Tree { strain: Some(_), .. })
                    && {
                        let (etx, ety) = e.tile();
                        (etx / STRAIN_REGION_TILES) == (rx / STRAIN_REGION_TILES)
                            && (ety / STRAIN_REGION_TILES) == (ry / STRAIN_REGION_TILES)
                    }
            })
            .count()
    }

    fn near_thorn_wall(&self, x: f32, y: f32) -> bool {
        self.grid
            .query_radius(x, y, 3.0 * TILE_SIZE)
            .into_iter()
            .any(|id| {
                self.entity(id)
                    .map(|e| matches!(e.kind, EntityKind::VineWall | EntityKind::PoisonThornWall))
                    .unwrap_or(false)
            })
    }

    fn near_solar(&self, x: f32, y: f32) -> bool {
        self.grid
            .query_radius(x, y, 2.0 * TILE_SIZE)
            .into_iter()
            .any(|id| {
                self.entity(id)
                    .map(|e| e.kind == EntityKind::SolarPanel)
                    .unwrap_or(false)
            })
    }

    /// Stage 12: Lumberjack AI + the boss phase machines (`04` §2).
    fn step_lumberjack_theatre(&mut self) {
        // Phase machines first (O(1) per boss): transitions, channels,
        // staggers, barks.
        self.step_boss_theatre();
        self.step_lumberjacks();
    }

    fn step_boss_theatre(&mut self) {
        let boss_ids: Vec<EntityId> = self
            .entities_iter()
            .filter(|e| e.kind.is_boss())
            .map(|e| e.id)
            .collect();
        for id in boss_ids {
            let kind = match self.entity(id).map(|e| e.kind) {
                Some(k) => k,
                None => continue,
            };
            // Ensure the phase machine exists.
            let need_init = self.entity(id).map(|e| e.boss_phase.is_none()).unwrap_or(true);
            if need_init {
                if let Some(e) = self.entity_mut(id) {
                    e.boss_phase = Some(Box::new(boss_theatre::BossPhase::new()));
                }
            }
            let (hp, max_hp, x, y) = match self.entity(id) {
                Some(e) => (e.hp, e.max_hp, e.x, e.y),
                None => continue,
            };
            let transition = {
                let Some(e) = self.entity_mut(id) else { continue };
                let Some(bp) = e.boss_phase.as_deref_mut() else { continue };
                let t = bp.check_transition(kind, hp, max_hp);
                bp.tick();
                t
            };
            if let Some(new_phase) = transition {
                self.pending_events.push(GameEventDto::BossPhaseChange {
                    boss: id,
                    new_phase,
                    x,
                    y,
                });
                // B2 / B5 bark on the phase transition.
                let bark = if kind == EntityKind::CeoPolluterBoss {
                    boss_theatre::BARK_CEO_P2
                } else {
                    boss_theatre::BARK_MEGA_P2
                };
                self.emit_boss_bark(bark);
                // Mega phase 2: the furnace spikes local Fever (+0.8°C/s in
                // a 12-tile footprint — a walking micro-climate, Erratum #3).
                if kind == EntityKind::MegaLumberjack {
                    self.fever_pockets.push(boss_theatre::FeverPocket {
                        x,
                        y,
                        delta_per_sec: BOSS_FURNACE_FEVER_PER_SEC,
                    });
                }
            }
            // Stagger damage amp is consumed in the damage path via
            // `boss_phase.damage_amp()` (combat.rs call sites).
        }
        // Track Mega furnace pockets with the boss each second.
        if self.tick.is_multiple_of(30) {
            let megaliths: Vec<(f32, f32)> = self
                .entities_iter()
                .filter(|e| e.kind == EntityKind::MegaLumberjack)
                .filter(|e| e.boss_phase.as_deref().map(|b| b.phase >= 1).unwrap_or(false))
                .map(|e| (e.x, e.y))
                .collect();
            self.fever_pockets
                .retain(|p| p.delta_per_sec < 0.0); // keep cooling pockets
            for (x, y) in megaliths {
                self.fever_pockets.push(boss_theatre::FeverPocket {
                    x,
                    y,
                    delta_per_sec: BOSS_FURNACE_FEVER_PER_SEC,
                });
            }
        }
    }

    /// Rate-capped boss bark (1 line / 1.5 s, deterministic id).
    fn emit_boss_bark(&mut self, bark: u8) -> bool {
        if self.tick.saturating_sub(self.last_bark_tick) >= BOSS_BARK_MIN_INTERVAL_TICKS {
            self.last_bark_tick = self.tick;
            self.pending_events.push(GameEventDto::BossBark { id: bark });
            true
        } else {
            false
        }
    }

    /// Stage 14: chain ledger roll/decay (GDL-1 prune) + verb/style + Flow +
    /// hybrid trigger evaluation (`02` §5.8 stages 6–7; `03` §4.2).
    fn step_chains_and_style(&mut self) {
        // Ledger prune (bounded state, TTL 20 s).
        self.chain_ledger.prune(self.tick);

        // Hybrid trigger evaluation (after verb/kill resolution, before
        // ability resolution — fixed tick order, 03 §4.2).
        let candidates: Vec<PlayerId> = self
            .players
            .values()
            .filter(|p| !p.is_bot && p.entity_id.is_some())
            .map(|p| p.player_id)
            .collect();
        for pid in candidates {
            if self.refused_hybrid.contains(&pid)
                || self
                    .pending_hybrid_offers
                    .iter()
                    .any(|(p, _)| *p == pid)
            {
                continue;
            }
            let Some(eid) = self.players.get(&pid).and_then(|p| p.entity_id) else {
                continue;
            };
            let (level, class, relic, hybrid, counters, combo) = {
                let Some(e) = self.entity(eid) else { continue };
                let EntityBody::Sprout {
                    relic_frame,
                    hybrid,
                    hybrid_counters,
                    ..
                } = &e.body else {
                    continue;
                };
                let level = match &e.body {
                    EntityBody::Sprout { level, .. } => *level,
                    _ => 1,
                };
                let class = match &e.body {
                    EntityBody::Sprout { sprout_class, .. } => *sprout_class,
                    _ => green_tech_protocol::SproutClass::Sproutling,
                };
                (
                    level,
                    class,
                    relic_frame.relic,
                    *hybrid,
                    *hybrid_counters,
                    self.players.get(&pid).map(|p| p.combo).unwrap_or_default(),
                )
            };
            let trigger = chains::evaluate_hybrid_triggers(
                level,
                class,
                relic,
                hybrid,
                &counters,
                &combo,
                self.tick,
            );
            if let Some(kind) = trigger {
                // Whisper offer: the player answers via Space/E.
                let offer_until = self.tick + HYBRID_OFFER_EXPIRY_TICKS;
                if let Some(e) = self.entity_mut(eid) {
                    if let EntityBody::Sprout {
                        hybrid_offer_until,
                        ..
                    } = &mut e.body
                    {
                        *hybrid_offer_until = Some(offer_until);
                    }
                }
                let offer = GameEventDto::FloatingText {
                    x: 0.0,
                    y: 0.0,
                    text: "The forest kept a seed for you.".into(),
                    color: "#5d2a6b".into(),
                };
                self.pending_hybrid_offers.push((pid, kind));
                self.pending_events.push(offer);
            }
        }

        // Hybrid offer expiry (collect first: the retain closure must not
        // borrow self while iterating a self field).
        let expired_offers: Vec<PlayerId> = self
            .pending_hybrid_offers
            .iter()
            .filter(|(pid, _)| {
                self.players
                    .get(pid)
                    .and_then(|p| p.entity_id)
                    .and_then(|eid| self.entity(eid))
                    .and_then(|e| match &e.body {
                        EntityBody::Sprout { hybrid_offer_until, .. } => *hybrid_offer_until,
                        _ => None,
                    })
                    .map(|until| self.tick >= until)
                    .unwrap_or(true)
            })
            .map(|(pid, _)| *pid)
            .collect();
        self.pending_hybrid_offers
            .retain(|(pid, _)| !expired_offers.contains(pid));
    }

    /// Stage 16: heat accrual/decay, death-drop telemetry, underdog gate
    /// (every 10 s), SSS broadcast bookkeeping.
    fn step_deaths_and_heat(&mut self) {
        // Idle heat decay (−10%/min) once per second.
        if self.tick.is_multiple_of(30) {
            let pids: Vec<PlayerId> = self.players.keys().copied().collect();
            for pid in pids {
                if let Some(p) = self.players.get_mut(&pid) {
                    p.heat.tick_decay();
                }
            }
        }
        // Underdog median gate (every 10 s; suppressed for the first 30 s).
        if self.tick.is_multiple_of(300) && self.tick > 900 {
            let stats: Vec<(PlayerId, u32, f32)> = self
                .players
                .values()
                .filter(|p| p.entity_id.is_some())
                .map(|p| (p.player_id, p.xp, p.credits))
                .collect();
            if stats.len() >= 2 {
                let mut xps: Vec<u32> = stats.iter().map(|s| s.1).collect();
                let mut creds: Vec<f32> = stats.iter().map(|s| s.2).collect();
                xps.sort_unstable();
                creds.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let med_xp = xps[xps.len() / 2];
                let med_cr = creds[creds.len() / 2];
                for (pid, xp, cr) in stats {
                    if let Some(p) = self.players.get_mut(&pid) {
                        p.heat.underdog = xp < med_xp || cr < med_cr;
                        p.heat.underdog_until_tick = self.tick + 300;
                    }
                }
            }
        }
    }

    // =====================================================================
    // Fever micro-objectives (04 §2.3)
    // =====================================================================

    /// Scatters `count` objective nodes on free tiles at contested map
    /// positions (deterministic RNG order).
    fn scatter_objective_nodes(
        &mut self,
        count: u8,
        hp: u16,
        kind: green_tech_protocol::CryptidKind,
        lifetime_secs: f32,
    ) -> Vec<living_world::ObjectiveNode> {
        let mut nodes = Vec::new();
        for _ in 0..count {
            for _ in 0..8 {
                let tx = self.rng.next_range(8, 192) as u16;
                let ty = self.rng.next_range(8, 192) as u16;
                if !self.grid.at(tx, ty).is_empty() {
                    continue;
                }
                let (x, y) = grid::tile_center(tx, ty);
                let eid = self.alloc_entity(
                    EntityKind::Cryptid(kind),
                    x,
                    y,
                    hp,
                    EntityBody::Cryptid { kind },
                );
                nodes.push(living_world::ObjectiveNode {
                    entity_id: eid,
                    x,
                    y,
                    despawn_at: self.tick + (lifetime_secs * 30.0) as u64,
                    claimant: None,
                    channel_ticks: 0,
                    resolved: false,
                });
                break;
            }
        }
        nodes
    }

    /// Removes a resolved/expired objective node entity.
    fn remove_objective_node(&mut self, node: &living_world::ObjectiveNode) {
        self.remove_entity(node.entity_id);
    }

    /// Advances one contested-channel objective set: attunement (stand
    /// adjacent), the channel clock, interruption (moved away / node
    /// resolved), and expiry. Returns the `(node_index, pid)` pairs whose
    /// channel *completed* this tick (the caller resolves rewards).
    fn step_contested_nodes(
        &mut self,
        nodes: &mut Vec<living_world::ObjectiveNode>,
        attune_ticks: u64,
        channel_ticks: u64,
        radius_tiles: f32,
    ) -> Vec<(usize, PlayerId)> {
        let mut completed = Vec::new();
        for (i, node) in nodes.iter_mut().enumerate() {
            if node.resolved {
                continue;
            }
            if self.tick >= node.despawn_at {
                node.resolved = true;
                self.remove_objective_node(node);
                continue;
            }
            // Nearest living sprout within the capture radius.
            let near_pid = self
                .entities_iter()
                .filter(|e| e.kind == EntityKind::Sprout)
                .filter_map(|e| e.body.owner().map(|o| (o, dist(e.x, e.y, node.x, node.y))))
                .filter(|&(_, d)| d <= radius_tiles * TILE_SIZE)
                .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
                .map(|(pid, _)| pid);
            match (near_pid, node.claimant) {
                (Some(pid), None) => {
                    // Arm the channel on this claimant.
                    node.claimant = Some(pid);
                    node.channel_ticks = 0;
                }
                (None, _) => {
                    // Nobody adjacent: the channel resets (interrupted).
                    node.claimant = None;
                    node.channel_ticks = 0;
                }
                (Some(pid), Some(claimer)) => {
                    if pid != claimer {
                        // Contested: the closer player steals the channel.
                        node.claimant = Some(pid);
                        node.channel_ticks = 0;
                    } else {
                        node.channel_ticks += 1;
                        if node.channel_ticks >= attune_ticks + channel_ticks {
                            node.resolved = true;
                            completed.push((i, pid));
                        }
                    }
                }
            }
        }
        // Prune resolved nodes from the entity arena (rewards resolved by
        // the caller BEFORE this point via `completed`).
        nodes.retain(|n| !n.resolved);
        completed
    }

    /// Stage 17: Fever micro-objectives (04 §2.3). Arming is event-gated
    /// (one wave per event epoch); resolution flows through
    /// `relieve_carbon` only (climate formulas untouched).
    fn step_fever_objectives(&mut self) {
        use green_tech_protocol::ClimateEvent;

        let event = self.climate.active_event;
        let event_epoch = self.climate.catastrophe_timer.is_some();

        // ---- Arm a fresh objective wave when the event epoch changes -----
        if self.fever_objectives.armed_event != Some(event) {
            self.fever_objectives.armed_event = Some(event);
            match event {
                ClimateEvent::GaiaBloom => {
                    let nodes = self.scatter_objective_nodes(
                        POLLEN_CLOUD_COUNT,
                        1,
                        green_tech_protocol::CryptidKind::BeetleSwarm,
                        POLLEN_CLOUD_LIFETIME_SECS,
                    );
                    self.fever_objectives.pollen_clouds = nodes;
                }
                ClimateEvent::SmogHaze => {
                    let nodes = self.scatter_objective_nodes(
                        SMOG_TOWER_COUNT,
                        SMOG_TOWER_HP,
                        green_tech_protocol::CryptidKind::BeetleSwarm,
                        240.0,
                    );
                    self.fever_objectives.smog_towers = nodes;
                }
                ClimateEvent::AcidRain => {
                    let nodes = self.scatter_objective_nodes(
                        RAINSHIELD_CRYSTAL_COUNT,
                        RAINSHIELD_CRYSTAL_HP,
                        green_tech_protocol::CryptidKind::Rusalka,
                        180.0,
                    );
                    self.fever_objectives.rainshield_crystals = nodes;
                }
                ClimateEvent::ClimateCatastrophe if event_epoch => {
                    // Cooling Ley-Nodes spawn the moment Catastrophe
                    // triggers (04 §2.3.6); B8 fires.
                    let nodes = self.scatter_objective_nodes(
                        LEY_NODE_COUNT,
                        200,
                        green_tech_protocol::CryptidKind::Vodyanoy,
                        30.0 + 30.0,
                    );
                    self.fever_objectives.ley_nodes = nodes;
                    self.emit_boss_bark(boss_theatre::BARK_CATASTROPHE);
                }
                _ => {}
            }
        }

        // ---- Pollen Clouds: stand inside 2 s to harvest -------------------
        let mut pollen_nodes = std::mem::take(&mut self.fever_objectives.pollen_clouds);
        let pollen_completions = self.step_contested_nodes(
            &mut pollen_nodes,
            (POLLEN_ATTUNE_SECS * 30.0) as u64,
            0,
            POLLEN_CLOUD_RADIUS_TILES,
        );
        self.fever_objectives.pollen_clouds = pollen_nodes;
        for (_, pid) in pollen_completions {
            if let Some(p) = self.players.get_mut(&pid) {
                p.wood = (p.wood.saturating_add(POLLEN_WOOD)).min(WOOD_CAP);
                p.credits += POLLEN_CREDITS;
            }
            let (x, y, buff) = self
                .fever_buffs
                .entry(pid)
                .or_default()
                .pollen_speed_until
                .map(|u| (0.0, 0.0, u))
                .unwrap_or((0.0, 0.0, 0));
            let _ = (x, y, buff);
            self.fever_buffs.entry(pid).or_default().pollen_speed_until =
                Some(self.tick + (POLLEN_SPEED_SECS * 30.0) as u64);
            self.pending_events.push(GameEventDto::FloatingText {
                x: 0.0,
                y: 0.0,
                text: "\u{1f33c} POLLEN! +\u{1fab5}\u{26a1}\u{1f33c}".into(),
                color: "#ffd700".into(),
            });
        }

        // ---- Rainshield Crystals: chop-harvest grants the Rainshield -----
        let mut rs_nodes = std::mem::take(&mut self.fever_objectives.rainshield_crystals);
        let rs_completions = self.step_contested_nodes(
            &mut rs_nodes,
            (POLLEN_ATTUNE_SECS * 30.0) as u64,
            0,
            POLLEN_CLOUD_RADIUS_TILES,
        );
        self.fever_objectives.rainshield_crystals = rs_nodes;
        for (_, pid) in rs_completions {
            self.fever_objectives
                .rainshield_until
                .insert(pid, self.tick + (RAINSHIELD_DURATION_SECS * 30.0) as u64);
            self.pending_events.push(GameEventDto::FloatingText {
                x: 0.0,
                y: 0.0,
                text: "\u{2602}\u{fe0f} RAINSHIELD RAISED!".into(),
                color: "#a8e6ff".into(),
            });
            self.pending_events.push(GameEventDto::SoundCue {
                cue: "upgrade".into(),
                x: None,
                y: None,
            });
        }

        // ---- Cooling Ley-Nodes: attune + 3 s channel, or plant a Spring --
        let mut ley_nodes = std::mem::take(&mut self.fever_objectives.ley_nodes);
        let ley_completions = self.step_contested_nodes(
            &mut ley_nodes,
            (LEY_ATTUNE_SECS * 30.0) as u64,
            (LEY_CHANNEL_SECS * 30.0) as u64,
            1.5,
        );
        self.fever_objectives.ley_nodes = ley_nodes;
        for (idx, pid) in ley_completions {
            let (x, y) = {
                // The node set was pruned; look the resolution up by index
                // before pruning (the completion list carries pre-prune
                // indices, so re-derive from the arena entity).
                let _ = idx;
                (0.0, 0.0)
            };
            let _ = (x, y);
            // The node entity is resolved; reward the capturer.
            self.climate
                .relieve_carbon(LEY_NODE_CARBON_RELIEF);
            self.fever_objectives
                .record_contribution(pid, living_world::ContributionKind::LeyNode);
            // Ley-Node conversion: 10 s Gaia-Bloom-grade personal aura.
            self.fever_buffs.entry(pid).or_default().ley_aura_until =
                Some(self.tick + (LEY_AURA_SECS * 30.0) as u64);
            self.pending_events.push(GameEventDto::LeyNodeCaptured {
                player_id: pid,
                x: 0.0,
                y: 0.0,
            });
            // combo_01 — the Ley-Line Overcharge (`06` §6.1: the first
            // Ley-Node capture resolves the archetype for its owner).
            self.emit_combo_discovery(pid, 1);
            self.pending_events.push(GameEventDto::ComebackHighlight {
                kind: green_tech_protocol::COMEBACK_LAST_SECOND_LEY,
                player_id: pid,
            });
        }

        // ---- Ley-Springs: -3.0/s carbon each for 60 s --------------------
        if self.tick.is_multiple_of(30) {
            let springs: Vec<(PlayerId, f32, f32, u64)> =
                self.fever_objectives.ley_springs.clone();
            for (owner, x, y, despawn_at) in springs {
                if self.tick >= despawn_at {
                    continue;
                }
                self.climate
                    .add_rate(-LEY_SPRING_CARBON_PER_SEC);
                let _ = (owner, x, y);
            }
            self.fever_objectives
                .ley_springs
                .retain(|&(_, _, _, at)| self.tick < at);
        }

        // ---- Smog Towers: +1.5/s carbon each while standing ---------------
        if self.tick.is_multiple_of(30) {
            let tower_count = self.fever_objectives.smog_towers.len() as u32;
            for _ in 0..tower_count {
                self.climate
                    .add_rate(SMOG_TOWER_EMISSION_PER_SEC);
            }
        }

        // ---- Smog Tower destruction by combat: the damage path removes
        // the Cryptid entity; reconcile the director's node rows once per
        // second (a tower row whose entity vanished was destroyed).
        if self.tick.is_multiple_of(30) {
            let dead_towers: Vec<living_world::ObjectiveNode> = self
                .fever_objectives
                .smog_towers
                .iter()
                .filter(|n| self.entity(n.entity_id).is_none())
                .copied()
                .collect();
            for tower in &dead_towers {
                // -60 Carbon instantly + 40 credits to contributors within
                // 6 tiles of the kill site (04 §2.3.3).
                self.climate.relieve_carbon(SMOG_TOWER_CARBON_RELIEF);
                let rewarded: Vec<PlayerId> = self
                    .entities_iter()
                    .filter(|e| e.kind == EntityKind::Sprout)
                    .filter_map(|e| e.body.owner())
                    .filter(|&pid| {
                        let (px, py) = self
                            .players
                            .get(&pid)
                            .and_then(|p| p.entity_id)
                            .and_then(|eid| self.entity(eid))
                            .map(|e| (e.x, e.y))
                            .unwrap_or((f32::MAX, f32::MAX));
                        dist(px, py, tower.x, tower.y)
                            <= SMOG_TOWER_REWARD_RADIUS_TILES * TILE_SIZE
                    })
                    .collect();
                for pid in &rewarded {
                    if let Some(p) = self.players.get_mut(pid) {
                        p.credits += SMOG_TOWER_CREDIT_REWARD;
                    }
                }
                self.pending_events.push(GameEventDto::FloatingText {
                    x: tower.x,
                    y: tower.y,
                    text: "\u{1f3ed} SMOG TOWER TOPPLED! -60 SMOKE".into(),
                    color: "#a8e6ff".into(),
                });
                // combo_02 — the Pyro-Sequester Paradox (`06` §6.1):
                // toppling a Smog Tower resolves the archetype for every
                // credited contributor in radius.
                for pid in rewarded {
                    self.emit_combo_discovery(pid, 2);
                }
            }
            if !dead_towers.is_empty() {
                let live_ids: Vec<u64> = self
                    .fever_objectives
                    .smog_towers
                    .iter()
                    .filter(|n| self.entity(n.entity_id).is_some())
                    .map(|n| n.entity_id)
                    .collect();
                self.fever_objectives
                    .smog_towers
                    .retain(|n| live_ids.contains(&n.entity_id));
            }
        }

        // ---- Catastrophe avert / expiry bookkeeping ----------------------
        if event == ClimateEvent::ClimateCatastrophe {
            // (Window contributions were recorded at the kill/capture/plant
            // call sites; the avert payout resolves below.)
        } else if self.fever_objectives.armed_event == Some(ClimateEvent::ClimateCatastrophe) {
            // We just left the Catastrophe band: averted (escape < 28.0°C)
            // if the timer was cleared, else the Era Reset already fired in
            // `step_climate` (B10 there, B9 here on avert).
            let was_averted = self
                .fever_objectives
                .armed_event
                .is_some()
                && self.climate.temperature < CATASTROPHE_ESCAPE_TEMP_C + 0.5;
            if was_averted {
                self.emit_boss_bark(boss_theatre::BARK_AVERTED);
                self.pending_events.push(GameEventDto::EraAverted {
                    tick: self.tick,
                });
                // Contributor payout: +50 credits each (04 §2.3.6).
                let contributors: Vec<PlayerId> = self
                    .players
                    .keys()
                    .filter(|pid| self.fever_objectives.qualifies_for_era_payout(**pid))
                    .copied()
                    .collect();
                for pid in contributors {
                    if let Some(p) = self.players.get_mut(&pid) {
                        p.credits += 50.0;
                        // Mid-match Almanac Blessing unlock (08 §1.2).
                        if let Some(bit) = almanac_buffs::entry_bit("fever_06") {
                            p.almanac_mask |= 1u64 << bit;
                        }
                    }
                    self.pending_events.push(GameEventDto::AlmanacDiscovery {
                        player_id: pid,
                        entry_id: "fever_06".into(),
                    });
                }
            }
            self.fever_objectives.clear_catastrophe_window();
        }

        // ---- Great Planting: 3× sequestration during the window (handled
        // at the sequestration call site in `step_trees` via
        // `great_planting_mult`). ----------------------------------------
        // ---- Rainshield + pollen speed + ley aura ticking: consumed by
        // the corrosion/regen/speed call sites directly (bounded reads). --
    }

    /// The Great Planting multiplier active for Saplings planted during the
    /// Catastrophe window (3× sequestration, 04 §2.3.6 hook 2).
    fn great_planting_mult(&self) -> f32 {
        if self.climate.is_catastrophe() {
            GREAT_PLANTING_SEQUESTER_MULT
        } else {
            1.0
        }
    }

    fn step_bots(&mut self) {
        if !self.tick.is_multiple_of(BOT_DECISION_INTERVAL_TICKS) {
            return;
        }
        let bot_ids: Vec<PlayerId> = self
            .players
            .values()
            .filter(|p| p.is_bot)
            .map(|p| p.player_id)
            .collect();
        for pid in bot_ids {
            self.bot_decision(pid);
        }
    }

    fn bot_decision(&mut self, pid: PlayerId) {
        let p = match self.players.get(&pid).cloned() {
            Some(p) => p,
            None => return,
        };

        // (Respawn countdowns are ticked for all players inside `step`.)
        let Some(eid) = p.entity_id else {
            return;
        };
        let Some(e) = self.entity(eid) else { return };
        let (px, py) = (e.x, e.y);

        // Advance bot brain cooldowns.
        let decision_dt = BOT_DECISION_INTERVAL_TICKS as f32 * DT;
        let current_tick = self.tick;
        if let Some(EntityBody::Sprout { brain: Some(brain), .. }) =
            self.entity_mut(eid).map(|e| &mut e.body)
        {
            brain.build_cooldown = (brain.build_cooldown - decision_dt).max(0.0);
            brain.plant_cooldown = (brain.plant_cooldown - decision_dt).max(0.0);
            brain.chop_cooldown = (brain.chop_cooldown - decision_dt).max(0.0);
            brain.last_decision_tick = current_tick;
        }

        // Credits trickle.
        if let Some(p) = self.players.get_mut(&pid) {
            p.credits += BOT_CREDIT_TRICKLE_PER_SEC * decision_dt;
        }

        // Auto-evolve at levels 5, 10, 15.
        if let Some(gate) = p.pending_evolution {
            let personality = p.personality.unwrap_or(BotPersonality::Farmer);
            if let Some(target_class) = ai_bots::choose_evolution(personality, gate) {
                self.apply_client_msg(pid, ClientMsg::SelectEvolution { target_class });
            }
        }

        // Buy pips when affordable.
        if p.credits >= 40.0 {
            let prefs = self
                .entity(eid)
                .and_then(|e| match &e.body {
                    EntityBody::Sprout { brain, .. } => brain.as_ref().map(|b| b.pip_preferences),
                    _ => None,
                })
                .unwrap_or([
                    green_tech_protocol::TechBranch::Grove,
                    green_tech_protocol::TechBranch::Law,
                    green_tech_protocol::TechBranch::Tech,
                ]);
            let unlocked = [
                p.unlocked_pips.grove,
                p.unlocked_pips.law,
                p.unlocked_pips.tech,
            ];
            let idx = (self.tick / BOT_REPATH_INTERVAL_TICKS) as usize;
            if let Some(branch) = ai_bots::preferred_branch(&prefs, unlocked, idx) {
                if let Some(p) = self.players.get_mut(&pid) {
                    if economy::buy_pip(p, branch).is_some() {
                        self.metrics.tech_pips_bought += 1;
                    }
                }
            }
        }

        // Build a structure.
        let build_cd = self
            .entity(eid)
            .and_then(|e| match &e.body {
                EntityBody::Sprout { brain, .. } => brain.as_ref().map(|b| b.build_cooldown),
                _ => None,
            })
            .unwrap_or(0.0);
        if build_cd <= 0.0 {
            // 1 Hz owned-structure count cache (`refresh_bot_structure_counts`):
            // the old per-decision full-arena scan does not scale to the
            // 320×320 entity load. The cache is at most 1 s stale, bots
            // build on a 2 s cooldown, and `spawn_structure` re-checks the
            // per-class cap authoritatively — so a stale count can only
            // cause a rejected build attempt, never an over-build.
            let (stations, turrets, solar, walls) = self
                .bot_structure_counts
                .get(&pid)
                .copied()
                .unwrap_or((0, 0, 0, 0));
            let personality = p.personality.unwrap_or(BotPersonality::Farmer);
            let p = self.players.get(&pid).cloned().unwrap();
            if let Some(slot) = ai_bots::choose_structure(
                personality, p.wood, p.biomass, stations, turrets, solar, walls,
            ) {
                let (tx, ty) = grid::tile_of(px, py);
                if let Some((bx, by)) = self.find_free_tile_near(tx, ty, 6) {
                    if self.spawn_structure(pid, slot, bx, by).is_ok() {
                        if let Some(e) = self.entity_mut(eid) {
                            if let EntityBody::Sprout { brain, .. } = &mut e.body {
                                if let Some(brain) = brain.as_mut() {
                                    brain.build_cooldown = 2.0;
                                }
                            }
                        }
                    }
                }
            }
        }

        // Plant a sapling.
        let plant_cd = self
            .entity(eid)
            .and_then(|e| match &e.body {
                EntityBody::Sprout { brain, .. } => brain.as_ref().map(|b| b.plant_cooldown),
                _ => None,
            })
            .unwrap_or(0.0);
        if p.wood >= 2 && plant_cd <= 0.0 {
            let (tx, ty) = grid::tile_of(px, py);
            if let Some((sx, sy)) = self.find_free_tile_near(tx, ty, 2) {
                if self.spawn_sapling(Some(pid), sx, sy).is_some() {
                    if let Some(p) = self.players.get_mut(&pid) {
                        economy::spend(p, 2, 0);
                    }
                    self.metrics.trees_planted += 1;
                    self.grant_xp_to(pid, XP_PLANT);
                    if let Some(e) = self.entity_mut(eid) {
                        if let EntityBody::Sprout { brain, .. } = &mut e.body {
                            if let Some(brain) = brain.as_mut() {
                                brain.plant_cooldown = 0.8;
                            }
                        }
                    }
                }
            }
        }

        // Combat / retreat / harvest steering.
        let (hp, max_hp) = self
            .entity(eid)
            .map(|e| (e.hp, e.max_hp))
            .unwrap_or((100, 100));
        let should_retreat = p
            .personality
            .map(|pers| crate::ai_bots::should_retreat(hp, max_hp, pers))
            .unwrap_or(false);
        let lj_search_range = match p.personality {
            Some(BotPersonality::EcoGuardian) | Some(BotPersonality::Raider) => TILE_SIZE * 80.0,
            _ => TILE_SIZE * 40.0,
        };
        let lj_target = self.nearest_lumberjack(px, py, lj_search_range);
        if should_retreat {
            if let Some((lx, ly)) = lj_target {
                if dist(px, py, lx, ly) <= TILE_SIZE * 14.0 {
                    // Flee directly away from the nearest Lumberjack threat.
                    self.bot_move_toward(pid, eid, px + (px - lx), py + (py - ly));
                    return;
                }
            }
        }
        if let Some((lx, ly)) = lj_target {
            self.bot_move_toward(pid, eid, lx, ly);
            if dist(px, py, lx, ly) <= MELEE_REACH * 1.4 {
                self.perform_primary_action(pid, lx, ly);
            }
        } else {
            // Harvest: nearest Young/Mature tree within ~6 tiles.
            let nearby = self.grid.query_radius(px, py, TILE_SIZE * 6.0);
            let mut tree_target: Option<(f32, f32)> = None;
            let mut best = f32::MAX;
            for &id in &nearby {
                if let Some(e) = self.entity(id) {
                    if e.kind == EntityKind::Tree {
                        if let EntityBody::Tree { stage, .. } = &e.body {
                            if matches!(
                                stage,
                                TreeStage::Young | TreeStage::Mature
                            ) {
                                let d = dist(px, py, e.x, e.y);
                                if d < best && d <= TILE_SIZE * 6.0 {
                                    best = d;
                                    tree_target = Some((e.x, e.y));
                                }
                            }
                        }
                    }
                }
            }
            let wood = self.players.get(&pid).map(|p| p.wood).unwrap_or(0);
            if wood < 60 {
                if let Some((tx, ty)) = tree_target {
                    self.bot_move_toward(pid, eid, tx, ty);
                    if dist(px, py, tx, ty) <= MELEE_REACH * 1.4 {
                        self.perform_primary_action(pid, tx, ty);
                    }
                }
            } else if let Some(g) = self
                .entity(eid)
                .and_then(|e| match &e.body {
                    EntityBody::Sprout { brain, .. } => brain.as_ref().map(|b| b.home_tile),
                    _ => None,
                })
            {
                let (hx, hy) = tile_center(g.0, g.1);
                if dist(px, py, hx, hy) > TILE_SIZE * 3.0 {
                    self.bot_move_toward(pid, eid, hx, hy);
                }
            }
        }

        // Use the ability when enemies are close.
        if lj_target.map(|(lx, ly)| dist(px, py, lx, ly) <= TILE_SIZE * 4.0).unwrap_or(false) {
            let (lx, ly) = lj_target.unwrap();
            self.perform_use_ability(pid, lx, ly);
        }
    }

    /// Writes steering into the bot player's `last_input` (consumed by
    /// `step_sprouts`).
    fn bot_move_toward(&mut self, pid: PlayerId, _eid: EntityId, tx: f32, ty: f32) {
        let Some(e) = self.players.get(&pid).and_then(|p| p.entity_id).and_then(|id| self.entity(id))
        else {
            return;
        };
        let (dx, dy) = normalize(tx - e.x, ty - e.y);
        if let Some(p) = self.players.get_mut(&pid) {
            p.last_input.move_x = dx;
            p.last_input.move_y = dy;
            p.last_input.sprint = false;
        }
    }

    // =====================================================================
    // Sprout movement
    // =====================================================================

    fn step_sprouts(&mut self) {
        let sprout_ids: Vec<EntityId> = self
            .entities_iter()
            .filter(|e| e.kind == EntityKind::Sprout)
            .map(|e| e.id)
            .collect();

        for id in sprout_ids {
            let Some(e) = self.entity(id) else { continue };
            let owner = match e.body.owner() {
                Some(o) => o,
                None => continue,
            };
            let (mut kb_vx, mut kb_vy) = (0.0, 0.0);
            let mut facing = e.facing();
            let (input, gaia) = {
                let inp = self
                    .players
                    .get(&owner)
                    .map(|p| p.last_input)
                    .unwrap_or_else(|| PlayerInputCmd {
                        player_id: owner,
                        seq: 0,
                        move_x: 0.0,
                        move_y: 0.0,
                        sprint: false,
                        aim_angle: 0.0,
                    });
                (inp, self.climate.is_gaia_bloom())
            };

            // Knockback / dash impulse (decays over 6 ticks; dashes 10).
            let tick_now = self.tick;
            if let Some(e_mut) = self.entity_mut(id) {
                if let EntityBody::Sprout { knockback, .. } = &mut e_mut.body {
                    if let Some(kb) = knockback.as_mut() {
                        if kb.ticks_remaining > 0 {
                            // Per-tick displacement share of the impulse.
                            let share = if kb.total_ticks > 0 {
                                1.0 / kb.total_ticks as f32
                            } else {
                                1.0
                            };
                            kb_vx = kb.vx * share;
                            kb_vy = kb.vy * share;
                            kb.ticks_remaining -= 1;
                        } else {
                            *knockback = None;
                        }
                    }
                }
            }
            let Some(e) = self.entity(id) else { continue };

            let rooted = e.statuses.rooted > 0.0 || e.statuses.stunned > 0.0;
            let slowed = e.statuses.slowed > 0.0;
            let _slow_factor = e.statuses.slow_factor;
            let sprout_e = e.clone();
            let e = &sprout_e;
            let sprint = input.sprint;
            // Additive speed bonuses (Firebird Frenzy + Raider lineage)
            // with a hard cap of +50% total (LORE.md §3.2).
            let firebird_active = match &e.body {
                EntityBody::Sprout { firebird_until, .. } => firebird_until
                    .map(|u| self.tick < u)
                    .unwrap_or(false),
                _ => false,
            };
            let mut speed_bonus = 0.0f32;
            if sprint {
                let sprout_class = match &e.body {
                    EntityBody::Sprout { sprout_class, .. } => *sprout_class,
                    _ => SproutClass::Sproutling,
                };
                if sprout_class == SproutClass::Raider
                    || sprout_class == SproutClass::Stalker
                    || sprout_class == SproutClass::ApexStalker
                {
                    speed_bonus += RAIDER_SPEED_BONUS;
                }
            }
            if firebird_active {
                speed_bonus += FIREBIRD_SPEED_BONUS;
            }
            // Overdrive Power Core: +35% movement speed while active.
            let overdrive_active = match &e.body {
                EntityBody::Sprout { overdrive_secs, .. } => *overdrive_secs > 0.0,
                _ => false,
            };
            if overdrive_active {
                speed_bonus += 0.35;
            }
            let has_tech1 = self
                .players
                .get(&owner)
                .map(|p| p.unlocked_pips.tech >= 1)
                .unwrap_or(false);
            if has_tech1 {
                let near_solar = self
                    .grid
                    .query_radius(e.x, e.y, TILE_SIZE * SOLAR_AURA_TILES)
                    .into_iter()
                    .any(|sid| {
                        self.entity(sid)
                            .map(|s| {
                                s.kind == EntityKind::SolarPanel
                                    && s.body.owner() == Some(owner)
                            })
                            .unwrap_or(false)
                    });
                if near_solar {
                    speed_bonus += SOLAR_AURA_SPEED_BONUS;
                }
            }
            speed_bonus = speed_bonus.min(SPEED_BONUS_CAP);
            let mut speed = if sprint { SPRINT_SPEED } else { WALK_SPEED };
            speed *= 1.0 + speed_bonus;
            // Almanac Blessings — the move family (08 §2, cap +8.0% at the
            // single clamp site): hybrid_03 +3% sprint (unconditional in
            // the family), cryptid_06 +4% while no enemy is within 12
            // tiles, fever_06 +6% while the Catastrophe klaxon is live,
            // combo_08 +4% while carrying a Golden Egg. Bots (mask 0) are
            // untouched.
            {
                let ab = self.almanac_bonuses(owner);
                let enemies_near = self
                    .lumberjack_cache
                    .is_empty()
                    || self
                        .sprout_cache
                        .iter()
                        .any(|t| t.owner.map(|o| o != owner).unwrap_or(false) && {
                            // cheap radius gate: any live enemy cached this
                            // tick counts toward the 12-tile check below
                            let (ex, ey) = (e.x, e.y);
                            self.entity(t.id)
                                .map(|te| dist(ex, ey, te.x, te.y) <= 12.0 * TILE_SIZE)
                                .unwrap_or(true)
                        })
                    || self
                        .entities_iter()
                        .filter(|te| te.kind == EntityKind::Sprout)
                        .any(|te| {
                            te.body.owner().map(|o| o != owner).unwrap_or(false)
                                && dist(e.x, e.y, te.x, te.y) <= 12.0 * TILE_SIZE
                        });
                let mut almanac_speed = ab.hybrid03_sprint_speed;
                if !enemies_near {
                    almanac_speed += ab.cryptid06_lone_walk_speed;
                }
                if self.climate.is_catastrophe() {
                    almanac_speed += ab.fever06_catastrophe_speed;
                }
                speed *= 1.0 + almanac_speed.min(almanac_buffs::caps::MOVE);
            }
            // Tidebinder's Toll (Q-1 blessing, `06` §4.3): +12% / +6% Echo
            // in the Coastal Fringe — applied downstream of the constants
            // (Q8: `WALK_SPEED`/`SPRINT_SPEED` untouched), via the 1 Hz
            // biome cache so the hot path stays branch-light.
            speed *= self.tidebinder_speed_mult(owner);
            // Loop 6 (relic_07, `09` Part III): a full bottle of caught
            // cloud is heavy — sprint speed is halved while carried
            // (read from quest state, downstream of the constants: Q8).
            if sprint && self.relic_quests_bottle_sprint_halved(owner) {
                speed *= 0.5;
            }
            if slowed {
                speed *= 1.0 - e.statuses.slow_factor.min(0.9);
            }

            // Momentum channel (02 §1.2): friction → input brake → cap, then
            // compose with input movement through the soft cap. Rooted /
            // stunned sprouts have their channel zeroed (Flow breaks).
            let momentum_speed = {
                let Some(e_mut) = self.entity_mut(id) else { continue };
                let EntityBody::Sprout { momentum, .. } = &mut e_mut.body else {
                    continue;
                };
                if rooted {
                    momentum.zero();
                    0.0
                } else {
                    momentum.tick(input.move_x, input.move_y);
                    let ch = momentum.composed_speed(speed);
                    // Flow State evaluation (02 §1.9) on the composed speed.
                    let flow = momentum.evaluate_flow(ch);
                    let _ = flow;
                    ch
                }
            };
            // Compose: the movement magnitude uses the soft-capped total;
            // direction follows input when present, else the momentum
            // vector alone.
            let (mdx, mdy) = {
                let Some(e) = self.entity(id) else { continue };
                match &e.body {
                    EntityBody::Sprout { momentum, .. } => (momentum.vx, momentum.vy),
                    _ => (0.0, 0.0),
                }
            };
            let _ = momentum_speed;
            let composed = (mdx * mdx + mdy * mdy).sqrt() + speed;
            let composed_capped = momentum::clamp_soft(composed);
            let (move_dx, move_dy) = if rooted {
                (0.0, 0.0)
            } else if input.move_x != 0.0 || input.move_y != 0.0 {
                let (nx, ny) = normalize(input.move_x, input.move_y);
                (nx * composed_capped, ny * composed_capped)
            } else if mdx != 0.0 || mdy != 0.0 {
                let (nx, ny) = normalize(mdx, mdy);
                (nx * composed_capped, ny * composed_capped)
            } else {
                (0.0, 0.0)
            };

            let (dx, dy) = (move_dx * DT, move_dy * DT);
            let (kdx, kdy) = if rooted { (0.0, 0.0) } else { (kb_vx * DT, kb_vy * DT) };

            if dx != 0.0 || dy != 0.0 {
                facing = Direction::from_vector(dx, dy);
            }
            // Grid-registered entities moved: fix up the occupancy index.
            let old_tile = e.tile();
            let blockers: Vec<(f32, f32, f32, EntityId)> = self
                .grid
                .query_radius(e.x, e.y, TILE_SIZE * 1.5)
                .into_iter()
                .filter_map(|bid| self.entity(bid))
                .filter(|b| b.blocks_tiles())
                .map(|b| (b.x, b.y, b.radius(), b.id))
                .collect();
            let (nx, ny) = combat::slide_move(e, dx + kdx, dy + kdy, &blockers);
            let Some(e) = self.entity_mut(id) else { continue };
            e.x = nx;
            e.y = ny;
            e.angle = input.aim_angle;
            e.statuses.tick(DT);
            if let EntityBody::Sprout {
                facing: f,
                melee_cooldown,
                ability_cooldown,
                hotbar_cooldowns,
                firebird_until,
                secondary_cooldown,
                overdrive_secs,
                spawn_grace_ticks,
                ..
            } = &mut e.body
            {
                *f = facing;
                // Spawn Grace (`07` §5.5): ticks down to 0 (5 s window).
                *spawn_grace_ticks = spawn_grace_ticks.saturating_sub(1);
                *melee_cooldown = (*melee_cooldown - DT).max(0.0);
                *secondary_cooldown = (*secondary_cooldown - DT).max(0.0);
                *overdrive_secs = (*overdrive_secs - DT).max(0.0);
                *ability_cooldown = (*ability_cooldown - DT).max(0.0);
                for cd in hotbar_cooldowns.iter_mut() {
                    *cd = (*cd - DT).max(0.0);
                }
                // Firebird Frenzy expires naturally at its deadline tick
                // (deterministic, no timers — LORE.md §3.2).
                if firebird_until.is_some_and(|u| u <= tick_now) {
                    *firebird_until = None;
                }
            }
            let new_tile = e.tile();
            if old_tile != new_tile {
                self.grid.remove(old_tile.0, old_tile.1, id);
                self.grid.insert(new_tile.0, new_tile.1, id);
            }

            // Poison damage: integer tick-modulo dosing. `(dps * DT).ceil()` inflated
            // sub-1/s rates to a full 1 damage every tick (15x for 8 dps), so dose
            // 1 HP once every `30 / dps` ticks instead.
            let poison_dose_tick = self
                .entity(id)
                .map(|e| {
                    if e.statuses.poisoned > 0.0 {
                        let dps = e.statuses.poison_dps.max(1) as u64;
                        let interval = (30 / dps).max(1);
                        self.tick.is_multiple_of(interval)
                    } else {
                        false
                    }
                })
                .unwrap_or(false);
            if let Some(e) = self.entity_mut(id) {
                if e.statuses.poisoned > 0.0 {
                    if poison_dose_tick {
                        let killed = e.take_damage(1);
                        if killed {
                            self.kill_sprout(id, None, "poison");
                            continue;
                        }
                    }
                } else {
                    // Poison lapsed: clear the stale dps so the next poison
                    // application starts from a known state.
                    e.statuses.poison_dps = 0;
                }
            }

            // Energy regen / sprint drain + Gaia regen.
            let entity_id = id;
            let (hp, max_hp) = self.entity(entity_id).map(|e| (e.hp, e.max_hp)).unwrap_or((0, 0));
            // Solar aura energy bonus: served from a 1 Hz cache so the
            // per-sprout regen path avoids a full entity-arena scan every
            // tick (see `refresh_solar_bonus_cache`).
            let solar_boost = if self.tick.is_multiple_of(30) {
                self.solar_energy_bonus(owner)
            } else {
                self.cached_solar_bonus.get(&owner).copied().unwrap_or(0.0)
            };
            // Storm-Touched (Q-4 blessing, `06` §4.3): energy regen
            // ×1.10 full / ×1.05 Echo, applied at the regen site.
            let storm_mult = self.storm_touched_regen_mult(owner);
            // Almanac Blessings — energy regen family (08 §2, cap +10.0%):
            // fever_02 +6% during Temperate (<20.5°C), hybrid_01 +4%
            // inside your own Ley-Line arcs (fever-buff ley aura proxy),
            // combo_10 +8% while standing still ≥1.5 s (45 ticks).
            let ab_energy = self.almanac_bonuses(owner);
            let mut almanac_energy = 0.0f32;
            if self.climate.temperature < 20.5 {
                almanac_energy += ab_energy.fever02_temperate_energy_mult;
            }
            if self
                .fever_buffs
                .get(&owner)
                .and_then(|f| f.ley_aura_until)
                .map(|u| self.tick < u)
                .unwrap_or(false)
            {
                almanac_energy += ab_energy.hybrid01_ley_energy_mult;
            }
            if self
                .players
                .get(&owner)
                .map(|p| p.last_input.move_x == 0.0 && p.last_input.move_y == 0.0)
                .unwrap_or(false)
                && self.players.get(&owner).map(|p| p.idle_secs >= 1.5).unwrap_or(false)
            {
                almanac_energy += ab_energy.combo10_stillness_energy_mult;
            }
            let almanac_energy_mult =
                1.0 + almanac_energy.min(almanac_buffs::caps::ENERGY_REGEN);
            // Pilgrim's Tithe boon (`07` §1.3): +6.0 energy/s for 60 s.
            let tithe_boost = if self.pilgrim_boon_active(owner) {
                crate::world_npcs::TITHE_BOON_ENERGY_PER_SEC
            } else {
                0.0
            };
            // Loop 8 (`09` Part III relic_14): standing inside your
            // Domovoi cluster at stage 2 halves energy regen (the
            // hearth-debt invoice).
            let hearth_mult =
                if self.relic_quests_hearth_energy_halved(owner) { 0.5 } else { 1.0 };
            if let Some(p) = self.players.get_mut(&owner) {
                p.energy = (p.energy
                    + (ENERGY_REGEN_PER_SEC + solar_boost + tithe_boost)
                        * storm_mult
                        * almanac_energy_mult
                        * hearth_mult
                        * DT)
                    .min(100.0);
                if gaia {
                    p.credits += GAIA_CREDITS_PER_SEC * DT;
                }
            }
            if gaia {
                let _ = (hp, max_hp);
                // GAIA_REGEN_PER_SEC (3.0) never survives `as u16`
                // truncation (`3.0 * DT` < 1 every tick), so heal +1 HP on
                // every 10th tick (3 HP/s at 30 TPS).
                let gaia_heal_tick = self.tick.is_multiple_of(10);
                if let Some(e) = self.entity_mut(entity_id) {
                    if gaia_heal_tick {
                        e.hp = e.hp.saturating_add(1).min(e.max_hp);
                    }
                }
            }
            // Grove Resonance (`07` §4): +8% max HP (reconciled each tick —
            // gaining a 2nd blessing raises current HP by the same delta,
            // a heal rather than a cap raise) and +2 HP/s regen (heal +1 HP
            // on every 15th tick).
            let resonance_regal_tick = self.tick.is_multiple_of(15);
            if self.grove_resonance_active(owner) {
                let base_max = self
                    .players
                    .get(&owner)
                    .map(|p| {
                        // Class base + per-level bonus, without resonance.
                        let (hp, _) = p.sprout_class.base_stats();
                        hp.saturating_add((p.level.saturating_sub(1) as u16) * LEVEL_UP_MAX_HP)
                    })
                    .unwrap_or(100);
                let target_max = ((base_max as f32) * 1.08).round() as u16;
                if let Some(e) = self.entity_mut(entity_id) {
                    if e.max_hp != target_max {
                        let delta = target_max.saturating_sub(e.max_hp);
                        e.max_hp = target_max;
                        e.hp = e.hp.saturating_add(delta).min(target_max);
                    }
                    if resonance_regal_tick {
                        e.hp = e.hp.saturating_add(1).min(e.max_hp);
                    }
                }
            }
        }
    }

    /// Solar aura energy bonus for a player (max +5/s at 2 panels).
    fn solar_energy_bonus(&self, owner: PlayerId) -> f32 {
        let panels = self
            .entities_iter()
            .filter(|e| e.kind == EntityKind::SolarPanel)
            .filter(|e| matches!(&e.body, EntityBody::Structure { owner: o, .. } if *o == owner))
            .count() as f32;
        (panels * SOLAR_ENERGY_PER_PANEL).min(5.0)
    }

    // -- Almanac discovery helper (`06` §6.1) ---------------------------

    /// Emits the once-per-player-per-match named-combo discovery
    /// `combo_0N` for chain archetype `n` (1..=8, `06` §6.1), guarded by
    /// the `combo_seen` bitmask. Humans only.
    fn emit_combo_discovery(&mut self, pid: PlayerId, n: u8) {
        if !(1..=8).contains(&n) {
            return;
        }
        let entry_id = format!("combo_{n:02}");
        if self.players.get(&pid).map(|p| p.is_bot).unwrap_or(true) {
            return;
        }
        let bit = 1u16 << ((n - 1) as u16);
        if let Some(p) = self.players.get_mut(&pid) {
            if p.combo_seen & bit != 0 {
                return;
            }
            p.combo_seen |= bit;
            // Mid-match Almanac Blessing unlock (08 §1.2): the bit ORs on
            // the same tick as the event, guarded by the same seen bit.
            if let Some(bit) = almanac_buffs::entry_bit(&entry_id) {
                p.almanac_mask |= 1u64 << bit;
            }
        }
        self.pending_events.push(GameEventDto::AlmanacDiscovery {
            player_id: pid,
            entry_id,
        });
    }

    // -- Quest blessing readers (`06` §2.1 / §4.3) ----------------------

    /// The player's Almanac Blessing totals (08 §1.5), computed from the
    /// 60-bit `almanac_mask`. Bots always carry mask 0 so this is a
    /// no-cost lookup for them (a few bit tests). Mask 0 yields all
    /// defaults, keeping golden determinism / the headless bot arena
    /// byte-identical (08 §0 A4).
    fn almanac_bonuses(&self, pid: PlayerId) -> almanac_buffs::AlmanacBonuses {
        almanac_buffs::compute_almanac_bonuses(
            self.players.get(&pid).map(|p| p.almanac_mask).unwrap_or(0),
        )
    }

    /// Grove Resonance (`07` §4): active while the player holds 2+ full
    /// Quest Blessings (low 5 bits; Echo bits 5..9 do not count).
    fn grove_resonance_active(&self, pid: PlayerId) -> bool {
        self.players
            .get(&pid)
            .map(|p| (p.blessings & 0x1F).count_ones() >= 2)
            .unwrap_or(false)
    }

    /// Pilgrim's Tithe boon (`07` §1.3): +6.0 energy/s while live.
    fn pilgrim_boon_active(&self, pid: PlayerId) -> bool {
        self.players
            .get(&pid)
            .and_then(|p| p.pilgrim_boon_until)
            .map(|u| self.tick < u)
            .unwrap_or(false)
    }

    /// Font's Purity (Q-5) biomass multiplier: ×1.20 full / ×1.10 Echo.
    fn font_purity_biomass_mult(&self, pid: PlayerId) -> f32 {
        let b = self
            .players
            .get(&pid)
            .map(|p| p.blessings)
            .unwrap_or(0);
        let bit = QuestShrineKind::WeepingFont.blessing_bit();
        if b & bit != 0 {
            1.20
        } else if b & (bit << 5) != 0 {
            1.10
        } else {
            1.0
        }
    }

    /// Kiln-Forged Bark (Q-3) melee damage bonus vs Lumberjack faction:
    /// +12% full / +6% Echo.
    fn kiln_forged_melee_bonus(&self, pid: PlayerId) -> f32 {
        let b = self
            .players
            .get(&pid)
            .map(|p| p.blessings)
            .unwrap_or(0);
        let bit = QuestShrineKind::AshKiln.blessing_bit();
        if b & bit != 0 {
            0.12
        } else if b & (bit << 5) != 0 {
            0.06
        } else {
            0.0
        }
    }

    /// Storm-Touched (Q-4) parry-window extension in ticks: +2 full / +1
    /// Echo over the 7-tick base.
    fn storm_touched_parry_bonus(&self, pid: PlayerId) -> u32 {
        let b = self
            .players
            .get(&pid)
            .map(|p| p.blessings)
            .unwrap_or(0);
        let bit = QuestShrineKind::StormStone.blessing_bit();
        if b & bit != 0 {
            2
        } else if b & (bit << 5) != 0 {
            1
        } else {
            0
        }
    }

    /// Storm-Touched (Q-4) energy-regen multiplier: ×1.10 full / ×1.05 Echo.
    fn storm_touched_regen_mult(&self, pid: PlayerId) -> f32 {
        let b = self
            .players
            .get(&pid)
            .map(|p| p.blessings)
            .unwrap_or(0);
        let bit = QuestShrineKind::StormStone.blessing_bit();
        if b & bit != 0 {
            1.10
        } else if b & (bit << 5) != 0 {
            1.05
        } else {
            1.0
        }
    }

    /// Tidebinder's Toll (Q-1) movement multiplier: ×1.12 full / ×1.06 Echo
    /// while inside the Coastal Fringe (biome read from the 1 Hz cache).
    fn tidebinder_speed_mult(&self, pid: PlayerId) -> f32 {
        let p = match self.players.get(&pid) {
            Some(p) => p,
            None => return 1.0,
        };
        if p.current_biome != cryptids::Biome::CoastalFringe as u8 {
            return 1.0;
        }
        let bit = QuestShrineKind::DrownedBell.blessing_bit();
        if p.blessings & bit != 0 {
            1.12
        } else if p.blessings & (bit << 5) != 0 {
            1.06
        } else {
            1.0
        }
    }

    /// Refreshes the per-player solar aura bonus cache once per second so
    /// [`World::step_sprouts`] does not re-scan the whole entity list for
    /// every sprout on every tick.
    fn refresh_solar_bonus_cache(&mut self) {
        self.cached_solar_bonus.clear();
        for &owner in self.players.keys() {
            let bonus = self.solar_energy_bonus(owner);
            if bonus > 0.0 {
                self.cached_solar_bonus.insert(owner, bonus);
            }
        }
    }

    /// One arena pass per second collecting each player's owned-structure
    /// counts by category (station / turret / solar / wall). The bot build
    /// planner reads this cache instead of scanning the whole arena per bot
    /// per decision; bots build on a 2 s cooldown and `spawn_structure`
    /// re-checks the per-class cap, so the ≤1 s staleness is inert.
    fn refresh_bot_structure_counts(&mut self) {
        let mut counts: std::collections::BTreeMap<PlayerId, (u8, u8, u8, u8)> =
            std::collections::BTreeMap::new();
        for e in self.entities_iter() {
            if !e.kind.is_structure() {
                continue;
            }
            let Some(owner) = e.body.owner() else { continue };
            let entry = counts.entry(owner).or_insert((0, 0, 0, 0));
            match e.kind {
                EntityKind::PoliceStation
                | EntityKind::SwatBarracks
                | EntityKind::EcoRangerOutpost => entry.0 = entry.0.saturating_add(1),
                EntityKind::EcoTurret | EntityKind::SeedMortar => entry.1 = entry.1.saturating_add(1),
                EntityKind::SolarPanel => entry.2 = entry.2.saturating_add(1),
                EntityKind::VineWall | EntityKind::PoisonThornWall => entry.3 = entry.3.saturating_add(1),
                _ => {}
            }
        }
        self.bot_structure_counts = counts;
    }

    // =====================================================================
    // Trees & structures
    // =====================================================================

    /// Tree growth, regrowth, sequestration, and shrine auras advance at a
    /// 1 Hz cadence with per-second semantics (age `+= 1.0`, per-second
    /// sequestration/credit rates). Per-tick stepping does not scale to the
    /// 320×320 world's ~1,900 trees; second-granularity growth is
    /// imperceptible (the client snapshot shows whole-second sapling
    /// countdowns) and both deterministic worlds run the identical cadence.
    fn step_trees(&mut self) {
        if !self.tick.is_multiple_of(30) {
            return;
        }
        let tree_ids: Vec<EntityId> = self
            .entities_iter()
            .filter(|e| e.kind == EntityKind::Tree)
            .map(|e| e.id)
            .collect();
        let gaia = self.climate.is_gaia_bloom();
        // One second of accumulated per-tick DT (30 × 1/30 s).
        const SEC: f32 = 1.0;

        for id in tree_ids {
            let tree_owner = self.entity(id).and_then(|e| e.body.owner());
            let grove = tree_owner
                .and_then(|o| self.players.get(&o))
                .map(|p| p.unlocked_pips.grove)
                .unwrap_or(0);

            let (owner, stage_before, offset, x, y) = {
                let Some(e) = self.entity_mut(id) else { continue };
                let (ex, ey) = (e.x, e.y);
                let EntityBody::Tree {
                    owner,
                    stage,
                    age,
                    growth_total,
                    regrow_in,
                    blessed,
                    strain: _,
                } = &mut e.body
                else {
                    continue;
                };
                let blessed = *blessed;

                // Ancient World Tree regrowth countdown.
                if let Some(t) = regrow_in.as_mut() {
                    *t -= SEC;
                    if *t <= 0.0 {
                        *stage = TreeStage::AncientWorldTree;
                        *age = TREE_MATURE_AGE_SECS;
                        e.max_hp = TreeStage::AncientWorldTree.hp();
                        e.hp = e.max_hp;
                        *regrow_in = None;
                    }
                    continue;
                }

                let owner_val = *owner;
                let stage_before = *stage;
                *age += SEC;

                // Growth transitions. Blessed Golden Saplings (LORE.md §3.4)
                // grow through each stage in half the time.
                if *stage == TreeStage::Sapling {
                    let total = *growth_total;
                    let total = if total > 0.0 {
                        total
                    } else {
                        sapling_growth_secs(grove, gaia)
                    };
                    if *age >= total {
                        *stage = TreeStage::Young;
                        e.max_hp = TreeStage::Young.hp();
                        e.hp = e.max_hp;
                    }
                } else if *stage == TreeStage::Young
                    && *age >= if blessed {
                        TREE_MATURE_AGE_SECS * 0.5
                    } else {
                        TREE_MATURE_AGE_SECS
                    }
                {
                    *stage = TreeStage::Mature;
                    e.max_hp = TreeStage::Mature.hp();
                    e.hp = e.max_hp;
                }
                // Sequestration: blessed trees offset double the carbon.
                let offset = (*stage).carbon_offset() * if blessed { 2.0 } else { 1.0 };
                (owner_val, stage_before, offset, ex, ey)
            };

            // Sequestration feeds climate and pays the owner (skip for Shrine,
            // which pays its fixed SHRINE_CREDITS_PER_SEC instead of double-dipping).
            // Full sequestration applies only to OWNED trees; wild trees
            // contribute a negligible natural equilibrium rate instead —
            // otherwise 750 wild trees sequester ~600 carbon/s and pin the
            // global meter at 0, freezing the whole climate event ladder.
            if offset < 0.0 {
                let rate = if owner.is_some() {
                    offset
                } else {
                    WILD_TREE_SEQUESTRATION_PER_SEC
                };
                // The Great Planting (04 §2.3.6 hook 2): Saplings planted
                // during the Catastrophe window sequester at 3×. Owned
                // Saplings only (planted trees carry their planter's intent).
                let planting_mult = if stage_before == TreeStage::Sapling
                    && owner.is_some()
                {
                    self.great_planting_mult()
                } else {
                    1.0
                };
                self.climate.add_rate(rate * planting_mult);
                if stage_before != TreeStage::GoldenEcoShrine {
                    if let Some(owner) = owner {
                        // Almanac economy family (08 §2, cap +6.0%) on
                        // sequestration credit payouts.
                        let econ = 1.0
                            + self
                                .almanac_bonuses(owner)
                                .economy_mult
                                .min(almanac_buffs::caps::ECONOMY);
                        if let Some(p) = self.players.get_mut(&owner) {
                            p.credits += -offset
                                * planting_mult
                                * CREDITS_PER_SEQUESTRATION_PER_SEC
                                * econ
                                * SEC;
                        }
                    }
                }
            }

            // Golden Eco-Shrine aura: heal friendly sprouts + pay credits.
            // Blessed shrines pay double (LORE.md §3.4: x2 Credits/s).
            if stage_before == TreeStage::GoldenEcoShrine {
                if let Some(owner) = owner {
                    let blessed_shrine = self.entity(id)
                        .and_then(|e| match &e.body {
                            EntityBody::Tree { blessed, .. } => Some(*blessed),
                            _ => None,
                        })
                        .unwrap_or(false);
                    // strain_03 (Golden Ginkgo, 08 §2.2): shrine credit
                    // rate +2% (rides the economy family, cap +6.0%).
                    let econ = 1.0
                        + self
                            .almanac_bonuses(owner)
                            .economy_mult
                            .min(almanac_buffs::caps::ECONOMY);
                    if let Some(p) = self.players.get_mut(&owner) {
                        let credits = SHRINE_CREDITS_PER_SEC
                            * if blessed_shrine { 2.0 } else { 1.0 }
                            * econ;
                        p.credits += credits * SEC;
                    }
                    let near = self.grid.query_radius(x, y, TILE_SIZE * SHRINE_AURA_TILES);
                    // Heal SHRINE_HEAL_PER_SEC once per second (the legacy
                    // cadence healed +1 HP every 4th tick = 7.5 HP/s).
                    let heal_step = SHRINE_HEAL_PER_SEC.round() as u16;
                    for tid in near {
                        if let Some(t) = self.entity_mut(tid) {
                            if t.kind == EntityKind::Sprout
                                && t.body.owner() == Some(owner)
                            {
                                t.hp = t.hp.saturating_add(heal_step).min(t.max_hp);
                            }
                        }
                    }
                }
            }
        }
    }

    fn step_structures(&mut self) {
        let structure_ids: Vec<EntityId> = self
            .entities_iter()
            .filter(|e| e.kind.is_structure())
            .map(|e| e.id)
            .collect();

        // Decay structure statuses (EMP overcharge window) so it expires.
        for &sid in &structure_ids {
            if let Some(e) = self.entity_mut(sid) {
                if e.statuses.overcharged > 0.0 {
                    e.statuses.tick(DT);
                }
                // Arc Bolt overclock window (fire-rate boost) also decays.
                if let EntityBody::Structure { overclock_secs, .. } = &mut e.body {
                    *overclock_secs = (*overclock_secs - DT).max(0.0);
                }
            }
        }

        for sid in structure_ids {
            let Some(e) = self.entity(sid) else { continue };
            let (owner, slot) = match &e.body {
                EntityBody::Structure {
                    owner, slot, ..
                } => (*owner, *slot),
                _ => continue,
            };
            let (sx, sy) = (e.x, e.y);
            let action_timer = self
                .entity(sid)
                .and_then(|e| match &e.body {
                    EntityBody::Structure { action_timer, .. } => Some(*action_timer),
                    _ => None,
                })
                .unwrap_or(0.0);
            let _ = action_timer;
            let spawned_officers = self
                .entity(sid)
                .and_then(|e| match &e.body {
                    EntityBody::Structure { spawned_officers, .. } => Some(*spawned_officers),
                    _ => None,
                })
                .unwrap_or(0);

            match slot {
                HotbarSlot::Slot2PoliceStation => {
                    let pips = self
                        .players
                        .get(&owner)
                        .map(|p| p.unlocked_pips.law)
                        .unwrap_or(0);
                    let cap = if pips >= 1 {
                        POLICE_SPAWN_CAP_LAW1
                    } else {
                        POLICE_SPAWN_CAP_BASE
                    };
                    // Arc Bolt overclock: Police Stations also spawn
                    // officers 1.5x faster while overclocked.
                    let spawn_interval = self
                        .entity(sid)
                        .and_then(|e| match &e.body {
                            EntityBody::Structure { overclock_secs, .. } => {
                                Some(*overclock_secs > 0.0)
                            }
                            _ => None,
                        })
                        .map(|oc| {
                            if oc {
                                POLICE_SPAWN_INTERVAL_SECS / ARC_BOLT_OVERCLOCK_RATE
                            } else {
                                POLICE_SPAWN_INTERVAL_SECS
                            }
                        })
                        .unwrap_or(POLICE_SPAWN_INTERVAL_SECS);
                    let timer = self.bump_structure_timer(sid, spawn_interval);
                    if timer && spawned_officers < cap {
                        let (tx, ty) = grid::tile_of(sx, sy);
                        if let Some((ox, oy)) = self.find_free_tile_near(tx, ty, 2) {
                            let (x, y) = tile_center(ox, oy);
                            let hp = if pips >= 1 { POLICE_HP_LAW1 } else { POLICE_HP_BASE };
                            let shield = if pips >= 3 { POLICE_SHIELD_LAW3 } else { 0 };
                            let oid = self.alloc_entity(
                                EntityKind::PoliceOfficer,
                                x,
                                y,
                                hp,
                                EntityBody::PoliceOfficer {
                                    owner,
                                    station_id: sid,
                                    fire_cooldown: 0.0,
                                    facing: Direction::Front,
                                },
                            );
                            if let Some(e) = self.entity_mut(oid) {
                                e.shield = shield;
                            }
                            if let Some(e) = self.entity_mut(sid) {
                                if let EntityBody::Structure {
                                    spawned_officers, ..
                                } = &mut e.body
                                {
                                    *spawned_officers += 1;
                                }
                            }
                        }
                    }
                }
                HotbarSlot::Slot3SolarPanel => {
                    let pips = self
                        .players
                        .get(&owner)
                        .map(|p| p.unlocked_pips.tech)
                        .unwrap_or(0);
                    let rate = solar_energy_per_sec(pips, self.climate.is_smog());
                    if let Some(p) = self.players.get_mut(&owner) {
                        p.energy = (p.energy + rate * DT).min(100.0);
                        p.credits += SOLAR_CREDITS_PER_SEC * DT;
                    }
                }
                HotbarSlot::Slot5Turret => {
                    let pips = self
                        .players
                        .get(&owner)
                        .map(|p| p.unlocked_pips.tech)
                        .unwrap_or(0);
                    let is_mortar = pips >= 3;
                    let mut interval = if is_mortar {
                        ECO_TURRET_INTERVAL_SECS * 2.0
                    } else {
                        ECO_TURRET_INTERVAL_SECS
                    };
                    // EMP overcharge (Bio-Engineer line `Space` ability):
                    // +50% fire rate while the window is active.
                    let overcharged = self
                        .entity(sid)
                        .map(|e| e.statuses.overcharged > 0.0)
                        .unwrap_or(false);
                    if overcharged {
                        interval /= 1.0 + EMP_OVERCHARGE_FACTOR;
                    }
                    // Arc Bolt overclock (Bio-line secondary power): 1.5x
                    // turret fire rate while the window is active.
                    let overclocked = self
                        .entity(sid)
                        .and_then(|e| match &e.body {
                            EntityBody::Structure { overclock_secs, .. } => {
                                Some(*overclock_secs > 0.0)
                            }
                            _ => None,
                        })
                        .unwrap_or(false);
                    if overclocked {
                        interval /= ARC_BOLT_OVERCLOCK_RATE;
                    }
                    let range = if is_mortar {
                        TILE_SIZE * SEED_MORTAR_RANGE_TILES
                    } else {
                        TILE_SIZE * ECO_TURRET_RANGE_TILES
                    };
                    // Turrets target the nearest Lumberjack, the nearest
                    // enemy Sprout (base-defense PvP), or the nearest enemy
                    // building (siege), whichever is closest.
                    let target = self
                        .nearest_lumberjack(sx, sy, range)
                        .map(|(tx, ty)| (tx, ty, dist(sx, sy, tx, ty)))
                        .into_iter()
                        .chain(
                            self.nearest_enemy_sprout(sx, sy, range, owner)
                                .map(|(tx, ty)| (tx, ty, dist(sx, sy, tx, ty))),
                        )
                        .chain(
                            self.nearest_enemy_structure(sx, sy, range, owner)
                                .map(|(tx, ty)| (tx, ty, dist(sx, sy, tx, ty))),
                        )
                        .chain(
                            self.nearest_enemy_officer(sx, sy, range, owner)
                                .map(|(tx, ty)| (tx, ty, dist(sx, sy, tx, ty))),
                        )
                        .min_by(|a, b| {
                            a.2.partial_cmp(&b.2)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .map(|(tx, ty, _)| (tx, ty));
                    if let Some(target) = target {
                        if self.bump_structure_timer(sid, interval) {
                            let (tx, ty) = target;
                            let (dx, dy) = normalize(tx - sx, ty - sy);
                            if let Some(e) = self.entity_mut(sid) {
                                // Full-circle aim: standard atan2(dy, dx), no
                                // 0.0 clamp (which froze half the arc).
                                e.angle = dy.atan2(dx);
                            }
                            if is_mortar {
                                self.fire_projectile(
                                    owner,
                                    ProjectileKind::MortarShell,
                                    sx,
                                    sy,
                                    dx,
                                    dy,
                                    TURRET_PROJECTILE_SPEED,
                                    SEED_MORTAR_DAMAGE,
                                    range / TURRET_PROJECTILE_SPEED + 0.5,
                                    false,
                                    None,
                                    Some(TILE_SIZE * MORTAR_AOE_TILES),
                                    true,
                                );
                            } else {
                                self.fire_projectile(
                                    owner,
                                    ProjectileKind::SeedShot,
                                    sx,
                                    sy,
                                    dx,
                                    dy,
                                    TURRET_PROJECTILE_SPEED,
                                    ECO_TURRET_DAMAGE,
                                    range / TURRET_PROJECTILE_SPEED + 0.1,
                                    false,
                                    None,
                                    None,
                                    false,
                                );
                            }
                            self.pending_events.push(GameEventDto::SoundCue {
                                cue: "turret".into(),
                                x: Some(sx),
                                y: Some(sy),
                            });
                        }
                    }
                }
                _ => {}
            }
        }

        self.step_class_auras();
        self.step_police_officers();
    }

    /// Per-tick class evolution perks tied to placed structures or auras
    /// (DESIGN.md §4): Eco-Mogul passive credits and the Eco-Ranger Outpost
    /// repair aura. (The Grove Warden / Gaia Titan armor is applied per-hit
    /// via [`World::grove_warden_armored_damage`].)
    fn step_class_auras(&mut self) {
        // Almanac Blessing structure regen (08 §2, cap +1.0 HP/s):
        // relic_14 (Domovoi's Hearth-Debt) +0.2 HP/s on all owned
        // structures. Dosed as integer HP per 30-tick (1 s) window:
        // accumulate `regen * 30.0`, floor to whole HP (0.2 → 6 HP per 30 s).
        // Bots (mask 0) skip the scan entirely.
        if self.tick.is_multiple_of(30) {
            let owners_with_regen: Vec<(PlayerId, f32)> = self
                .players
                .iter()
                .filter(|(pid, p)| {
                    !p.is_bot
                        && almanac_buffs::compute_almanac_bonuses(p.almanac_mask)
                            .relic14_struct_regen_per_sec
                            > 0.0
                        && self.entities_iter().any(|e| {
                            e.kind.is_structure()
                                && e.body.owner() == Some(**pid)
                        })
                })
                .map(|(pid, p)| {
                    (
                        *pid,
                        almanac_buffs::compute_almanac_bonuses(p.almanac_mask)
                            .relic14_struct_regen_per_sec,
                    )
                })
                .collect();
            for (pid, regen_per_sec) in owners_with_regen {
                let dose = (regen_per_sec * 30.0).round() as u16; // HP per 1 s window
                if dose == 0 {
                    continue;
                }
                let sids: Vec<EntityId> = self
                    .entities_iter()
                    .filter(|e| e.kind.is_structure() && e.body.owner() == Some(pid))
                    .map(|e| e.id)
                    .collect();
                for sid in sids {
                    if let Some(e) = self.entity_mut(sid) {
                        if e.hp < e.max_hp {
                            e.hp = e.hp.saturating_add(dose).min(e.max_hp);
                        }
                    }
                }
            }
        }

        // Eco-Mogul: +1 credit every 2 seconds per owned structure
        // (ECO_MOGUL_CREDITS_PER_STRUCTURE = 0.5 credits/s per structure).
        if self.tick.is_multiple_of(60) {
            let counts: Vec<(PlayerId, u32)> = self
                .entities_iter()
                .filter_map(|e| match &e.body {
                    EntityBody::Structure { owner, .. } => Some(*owner),
                    _ => None,
                })
                .filter(|owner| {
                    self.players
                        .get(owner)
                        .map(|p| p.sprout_class == SproutClass::EcoMogul)
                        .unwrap_or(false)
                })
                .fold(Vec::new(), |mut acc: Vec<(PlayerId, u32)>, owner| {
                    if let Some(last) = acc.last_mut() {
                        if last.0 == owner {
                            last.1 += 1;
                            return acc;
                        }
                    }
                    acc.push((owner, 1));
                    acc
                });
            for (pid, count) in counts {
                if let Some(p) = self.players.get_mut(&pid) {
                    // Two seconds elapsed: 0.5 credits/s/structure x 2s = 1 per
                    // structure, exactly the DESIGN.md x2 Eco-Mogul rate.
                    p.credits += ECO_MOGUL_CREDITS_PER_STRUCTURE * (count as f32 * 2.0);
                }
            }
        }

        // Eco-Ranger Outpost repair aura: OUTPOST_REPAIR_PER_SEC HP/s on
        // friendly structures within 5 tiles, dosed as +1 HP every 6th tick.
        if self.tick.is_multiple_of(6) {
            let outposts: Vec<(f32, f32, PlayerId)> = self
                .entities_iter()
                .filter(|e| e.kind == EntityKind::EcoRangerOutpost)
                .filter_map(|e| match &e.body {
                    EntityBody::Structure { owner, .. } => Some((e.x, e.y, *owner)),
                    _ => None,
                })
                .collect();
            let aura_r = 5.0 * TILE_SIZE;
            for (ox, oy, owner) in outposts {
                let near = self.grid.query_radius(ox, oy, aura_r);
                for tid in near {
                    if let Some(t) = self.entity_mut(tid) {
                        let friendly_structure = t.kind.is_structure()
                            && t.body.owner() == Some(owner);
                        if friendly_structure && t.hp < t.max_hp {
                            t.hp = t.hp.saturating_add(1).min(t.max_hp);
                        }
                    }
                }
            }
        }
    }

    /// Applies `raw` damage to `id` after the Grove Warden / Gaia Titan
    /// structure-armor aura: friendly structures and Sprouts (same owner)
    /// within GROVE_WARDEN_ARMOR_TILES of a guardian take
    /// GROVE_WARDEN_ARMOR_FACTOR (25%) reduced damage. Returns whether the
    /// entity died.
    fn grove_warden_armored_damage(&mut self, id: EntityId, raw: u16) -> bool {
        let reduced = match self.entity(id) {
            Some(t) if t.kind.is_structure() || t.kind == EntityKind::Sprout => {
                let target_owner = t.body.owner();
                let shielded = self.entities_iter().any(|g| {
                    if g.kind != EntityKind::Sprout || g.id == t.id {
                        return false;
                    }
                    match &g.body {
                        EntityBody::Sprout {
                            sprout_class, owner, ..
                        } => {
                            matches!(
                                sprout_class,
                                SproutClass::GroveWarden | SproutClass::GaiaTitan
                            ) && Some(*owner) == target_owner
                                && dist(g.x, g.y, t.x, t.y)
                                    <= TILE_SIZE * GROVE_WARDEN_ARMOR_TILES
                        }
                        _ => false,
                    }
                });
                if shielded {
                    (((raw as f32) * (1.0 - GROVE_WARDEN_ARMOR_FACTOR)).round() as u16).max(1)
                } else {
                    raw
                }
            }
            _ => raw,
        };
        match self.entity_mut(id) {
            Some(e) => e.take_damage(reduced),
            None => false,
        }
    }

    /// Advances a structure action timer; returns `true` once per `interval`.
    fn bump_structure_timer(&mut self, sid: EntityId, interval: f32) -> bool {
        let mut fired = false;
        if let Some(e) = self.entity_mut(sid) {
            if let EntityBody::Structure { action_timer, .. } = &mut e.body {
                *action_timer += DT;
                if *action_timer >= interval {
                    *action_timer = 0.0;
                    fired = true;
                }
            }
        }
        fired
    }

    fn nearest_lumberjack(&self, x: f32, y: f32, range: f32) -> Option<(f32, f32)> {
        self.lumberjack_cache
            .iter()
            .map(|&(lx, ly)| (lx, ly, dist(x, y, lx, ly)))
            .filter(|&(_, _, d)| d <= range)
            .min_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(lx, ly, _)| (lx, ly))
    }

    /// Nearest enemy (not `owner`-owned) Sprout position within `range`.
    fn nearest_enemy_sprout(
        &self,
        x: f32,
        y: f32,
        range: f32,
        owner: PlayerId,
    ) -> Option<(f32, f32)> {
        self.nearest_enemy_from_cache(x, y, range, owner, &self.sprout_cache)
    }

    /// Nearest live enemy (not `owner`-owned) building position within
    /// `range`, for turret base-versus-base siege targeting.
    fn nearest_enemy_structure(
        &self,
        x: f32,
        y: f32,
        range: f32,
        owner: PlayerId,
    ) -> Option<(f32, f32)> {
        self.nearest_enemy_from_cache(x, y, range, owner, &self.structure_cache)
    }

    /// Nearest live enemy (not `owner`-owned) Police Officer position
    /// within `range`, so friendly turrets defend the base against rival
    /// stations' officers in base-versus-base PvP combat.
    fn nearest_enemy_officer(
        &self,
        x: f32,
        y: f32,
        range: f32,
        owner: PlayerId,
    ) -> Option<(f32, f32)> {
        self.nearest_enemy_from_cache(x, y, range, owner, &self.officer_cache)
    }

    /// Shared nearest-enemy search over a per-tick category cache: skips
    /// `owner`-owned and dead entries, keeps the ascending-id,
    /// nearest-wins tie-break of the old grid-query implementations.
    fn nearest_enemy_from_cache(
        &self,
        x: f32,
        y: f32,
        range: f32,
        owner: PlayerId,
        cache: &[TargetEntry],
    ) -> Option<(f32, f32)> {
        let mut best: Option<(f32, f32, f32)> = None;
        for t in cache {
            if t.owner.is_none() || t.owner == Some(owner) {
                continue;
            }
            // Resolve the live entity: entries killed earlier this tick are
            // gone from the arena (the old grid-query path skipped them via
            // its `entity(id)` lookup), and live x/y keeps positions exact.
            let Some(e) = self.entity(t.id) else { continue };
            if e.hp <= 0 {
                continue;
            }
            let d = dist(x, y, e.x, e.y);
            if d <= range {
                match best {
                    Some((_, _, bd)) if d >= bd => {}
                    _ => best = Some((e.x, e.y, d)),
                }
            }
        }
        best.map(|(sx, sy, _)| (sx, sy))
    }

    fn step_police_officers(&mut self) {
        let officer_ids: Vec<EntityId> = self
            .entities_iter()
            .filter(|e| e.kind == EntityKind::PoliceOfficer)
            .map(|e| e.id)
            .collect();

        for oid in officer_ids {
            let Some(e) = self.entity(oid) else { continue };
            let (owner, station_id, mut fire_cd) = match &e.body {
                EntityBody::PoliceOfficer {
                    owner,
                    station_id,
                    fire_cooldown,
                    ..
                } => (*owner, *station_id, *fire_cooldown),
                _ => continue,
            };
            let (ox, oy) = (e.x, e.y);
            let (station_x, station_y) = self
                .entity(station_id)
                .map(|s| (s.x, s.y))
                .unwrap_or((ox, oy));
            let pips = self
                .players
                .get(&owner)
                .map(|p| p.unlocked_pips.law)
                .unwrap_or(0);

            // Retarget each decision: nearest Lumberjack within patrol leash,
            // or the nearest enemy Sprout (PvP enforcement) as a fallback.
            let leash = TILE_SIZE * POLICE_PATROL_TILES;
            let target = self
                .nearest_lumberjack(
                    station_x,
                    station_y,
                    leash + TILE_SIZE * POLICE_RANGE_TILES,
                )
                .or_else(|| self.nearest_lumberjack(ox, oy, TILE_SIZE * 14.0))
                .or_else(|| {
                    self.nearest_enemy_sprout(
                        ox,
                        oy,
                        TILE_SIZE * POLICE_RANGE_TILES,
                        owner,
                    )
                });

            fire_cd = (fire_cd - DT).max(0.0);
            let mut new_facing = self.entity(oid).map(|e| e.facing()).unwrap_or(Direction::Front);

            if let Some((tx, ty)) = target {
                let (dx, dy) = normalize(tx - ox, ty - oy);
                new_facing = Direction::from_vector(dx, dy);
                let dist_to_target = dist(ox, oy, tx, ty);
                let range = TILE_SIZE * POLICE_RANGE_TILES;
                if dist_to_target > range * 0.8 {
                    // Move toward the target (officers are non-blocking, so
                    // simple direct movement avoids path overhead).
                    let speed = LUMBERJACK_SPEED
                        * (1.0 + if pips >= 1 { POLICE_SPEED_LAW1_BONUS } else { 0.0 });
                    if let Some(e) = self.entity_mut(oid) {
                        let (nx, ny) = grid::clamp_to_world(
                            e.x + dx * speed * DT,
                            e.y + dy * speed * DT,
                            POLICE_RADIUS,
                        );
                        let old_tile = e.tile();
                        e.x = nx;
                        e.y = ny;
                        let new_tile = e.tile();
                        if old_tile != new_tile {
                            self.grid.remove(old_tile.0, old_tile.1, oid);
                            self.grid.insert(new_tile.0, new_tile.1, oid);
                        }
                    }
                } else if fire_cd <= 0.0 {
                    // Fire the tier-appropriate round.
                    let (kind, damage) = if pips >= 3 {
                        (ProjectileKind::TwinLaser, RANGER_TWIN_LASER_DAMAGE)
                    } else if pips >= 2 {
                        (ProjectileKind::CryoRound, SWAT_CRYO_DAMAGE)
                    } else {
                        (ProjectileKind::PoliceLaser, POLICE_LASER_DAMAGE)
                    };
                    let slow = if (2..3).contains(&pips) {
                        Some((CRYO_SLOW_FRACTION, CRYO_SLOW_SECS))
                    } else {
                        None
                    };
                    let (ox, oy) = self
                        .entity(oid)
                        .map(|e| (e.x, e.y))
                        .unwrap_or((ox, oy));
                    self.fire_projectile(
                        owner,
                        kind,
                        ox,
                        oy,
                        dx,
                        dy,
                        POLICE_BULLET_SPEED,
                        damage,
                        TILE_SIZE * POLICE_RANGE_TILES / POLICE_BULLET_SPEED + 0.1,
                        false,
                        slow,
                        None,
                        false,
                    );
                    fire_cd = POLICE_FIRE_INTERVAL_SECS;
                    self.pending_events.push(GameEventDto::SoundCue {
                        cue: "laser".into(),
                        x: Some(ox),
                        y: Some(oy),
                    });
                }
            } else {
                // Return to the station.
                let (dx, dy) = normalize(station_x - ox, station_y - oy);
                if dist(ox, oy, station_x, station_y) > TILE_SIZE * 2.0 {
                    if let Some(e) = self.entity_mut(oid) {
                        let (nx, ny) = grid::clamp_to_world(
                            e.x + dx * LUMBERJACK_SPEED * DT,
                            e.y + dy * LUMBERJACK_SPEED * DT,
                            POLICE_RADIUS,
                        );
                        let old_tile = e.tile();
                        e.x = nx;
                        e.y = ny;
                        let new_tile = e.tile();
                        if old_tile != new_tile {
                            self.grid.remove(old_tile.0, old_tile.1, oid);
                            self.grid.insert(new_tile.0, new_tile.1, oid);
                        }
                    }
                }
            }

            if let Some(e) = self.entity_mut(oid) {
                e.statuses.tick(DT);
                if let EntityBody::PoliceOfficer {
                    fire_cooldown,
                    facing,
                    ..
                } = &mut e.body
                {
                    *fire_cooldown = fire_cd;
                    *facing = new_facing;
                }
            }
        }
    }

    // =====================================================================
    // Lumberjack faction
    // =====================================================================
    const LUMBERJACK_TARGET_RANGE: f32 = TILE_SIZE * 40.0;

    fn step_lumberjacks(&mut self) {
        // Reset the per-tick A* budget.
        let mut budget = MAX_PATHFINDS_PER_TICK;
        let lj_ids: Vec<EntityId> = self
            .entities_iter()
            .filter(|e| e.kind.is_lumberjack_faction())
            .map(|e| e.id)
            .collect();

        for id in lj_ids {
            let Some(e) = self.entity(id) else { continue };
            let kind = e.kind;
            let (x, y) = (e.x, e.y);
            // EMP stun (Bio-Engineer line `Space` ability) or ThornLance
            // root: a frozen Lumberjack cannot move or attack until the
            // status expires. Statuses still tick below so it ends.
            let stunned = e.statuses.stunned > 0.0 || e.statuses.rooted > 0.0;
            if stunned {
                if let Some(e) = self.entity_mut(id) {
                    e.statuses.tick(DT);
                }
                continue;
            }
            let (mut speed, attack_dmg, attack_secs) = (
                lumberjack_speed(kind),
                lumberjack_attack(kind).0,
                lumberjack_attack(kind).1,
            );
            if kind == EntityKind::MegaLumberjack && e.hp * 2 <= e.max_hp {
                speed *= 1.20;
            }
            if kind == EntityKind::BulldozerMech {
                if let EntityBody::Lumberjack { charge_target: Some(_), .. } = &e.body {
                    speed *= 1.80;
                }
            }

            // Target: nearest Tree > Structure > Sprout > Police Officer.
            let target = self
                .nearest_of_kinds(x, y, &[EntityKind::Tree], Self::LUMBERJACK_TARGET_RANGE)
                .or_else(|| {
                    self.nearest_structure(x, y, Self::LUMBERJACK_TARGET_RANGE)
                })
                .or_else(|| {
                    self.nearest_of_kinds(x, y, &[EntityKind::Sprout], Self::LUMBERJACK_TARGET_RANGE)
                })
                .or_else(|| {
                    self.nearest_of_kinds(
                        x,
                        y,
                        &[EntityKind::PoliceOfficer],
                        Self::LUMBERJACK_TARGET_RANGE,
                    )
                });

            let mut new_attack_cd = self
                .entity(id)
                .and_then(|e| match &e.body {
                    EntityBody::Lumberjack { attack_cooldown, .. } => Some(*attack_cooldown),
                    _ => None,
                })
                .unwrap_or(0.0);

            if let Some((tid, tx, ty)) = target {
                let d = dist(x, y, tx, ty);
                let target_kind = self.entity(tid).map(|e| e.kind);

                // Pyro-Sawyer stand-off kiting: hold position inside the
                // 280..340px firing band (never closes to melee).
                let pyro_holds = kind == EntityKind::PyroSawyer
                    && d >= PYRO_SAWYER_MIN_RANGE
                    && d <= PYRO_SAWYER_RANGE;

                if d > TILE_SIZE * 1.4 && !pyro_holds {
                    // Movement: throttled A* replan (at most ~1Hz per entity,
                    // SPEC.md §4.3) whose result is CACHED on the entity and
                    // followed across ticks — never recomputed per tick.
                    let start = grid::tile_of(x, y);
                    let goal = grid::tile_of(tx, ty);
                    let replan = budget > 0
                        && self.tick % BOT_REPATH_INTERVAL_TICKS == (id % BOT_REPATH_INTERVAL_TICKS)
                        && (tx - x).abs() + (ty - y).abs() > TILE_SIZE * 3.0;
                    let replan_tick = self.tick;
                    if replan {
                        budget -= 1;
                        if let Some(new_path) = pathfind::astar(self, start, goal, Some(tid)) {
                            if let Some(e) = self.entity_mut(id) {
                                if let EntityBody::Lumberjack {
                                    path: lpath,
                                    path_index,
                                    last_repath_tick,
                                    ..
                                } = &mut e.body
                                {
                                    *lpath = new_path;
                                    *path_index = 1;
                                    *last_repath_tick = replan_tick;
                                }
                            }
                        }
                    }
                    // Follow the cached path waypoint by waypoint.
                    let steer: Option<(f32, f32)> = {
                        let cached = self.entity(id).and_then(|e| match &e.body {
                            EntityBody::Lumberjack {
                                path: lpath,
                                path_index,
                                ..
                            } => Some((lpath.clone(), *path_index)),
                            _ => None,
                        });
                        match cached {
                            Some((lpath, path_index)) if !lpath.is_empty() => {
                                let mut idx = path_index;
                                if idx < lpath.len() {
                                    let (nx, ny) = tile_center(lpath[idx].0, lpath[idx].1);
                                    if dist(x, y, nx, ny) < TILE_SIZE * 0.35 {
                                        idx += 1;
                                    }
                                }
                                let steer = if idx < lpath.len() {
                                    let (nx, ny) = tile_center(lpath[idx].0, lpath[idx].1);
                                    Some((nx - x, ny - y))
                                } else {
                                    None // path exhausted: steer straight at target.
                                };
                                // Persist waypoint advance.
                                if let Some(e) = self.entity_mut(id) {
                                    if let EntityBody::Lumberjack {
                                        path: lpath,
                                        path_index,
                                        ..
                                    } = &mut e.body
                                    {
                                        let _ = lpath;
                                        *path_index = idx;
                                    }
                                }
                                steer
                            }
                            _ => None,
                        }
                    };
                    let (mx, my) = match steer {
                        Some((dx, dy)) if dx * dx + dy * dy > 1e-10 => normalize(dx, dy),
                        _ => normalize(tx - x, ty - y),
                    };
                    let is_smog = self.climate.is_smog();
                    if let Some(e) = self.entity_mut(id) {
                        let speed_eff = if is_smog {
                            speed * SMOG_LUMBERJACK_SPEED_FACTOR
                        } else {
                            speed
                        };
                        let slowed = e.statuses.slowed > 0.0;
                        let sp = if slowed {
                            speed_eff * (1.0 - e.statuses.slow_factor.min(0.9))
                        } else {
                            speed_eff
                        };
                        let (nx, ny) = grid::clamp_to_world(
                            e.x + mx * sp * DT,
                            e.y + my * sp * DT,
                            LUMBERJACK_RADIUS,
                        );
                        let old_tile = e.tile();
                        e.x = nx;
                        e.y = ny;
                        e.angle = mx.atan2(my);
                        let new_tile = e.tile();
                        if old_tile != new_tile {
                            self.grid.remove(old_tile.0, old_tile.1, id);
                            self.grid.insert(new_tile.0, new_tile.1, id);
                        }
                    }
                } else if new_attack_cd <= 0.0 && target_kind.is_some() {
                    // Attack the target.
                    new_attack_cd = attack_secs;
                    match target_kind {
                        Some(EntityKind::Tree) => {
                            let dmg = combat::tree_damage(kind, attack_dmg);
                            let killed = self
                                .entity_mut(tid)
                                .map(|e| e.take_damage(dmg))
                                .unwrap_or(false);
                            if killed {
                                self.metrics.trees_chopped_by_lumberjacks += 1;
                                self.climate.tree_died();
                                self.remove_entity(tid);
                            }
                        }
                        Some(EntityKind::Sprout) => {
                            // Spawn Grace (`07` §5.5): Lumberjack melee is
                            // blocked while the fresh Sprout is graced (only
                            // skip the hit itself, not the rest of the tick).
                            if !self.sprout_in_spawn_grace(tid) {
                                let killed = self.grove_warden_armored_damage(tid, attack_dmg);
                                if let Some(e) = self.entity_mut(tid) {
                                    combat::apply_knockback(e, x, y);
                                }
                                if killed {
                                    self.kill_sprout(tid, None, "lumberjack");
                                }
                            }
                        }
                        Some(EntityKind::PoliceOfficer) => {
                            // Lumberjacks fight back against Police Officers
                            // hunting them; a killed officer frees its station
                            // spawn slot via `remove_police_officer`.
                            let killed = self
                                .entity_mut(tid)
                                .map(|e| e.take_damage(attack_dmg))
                                .unwrap_or(false);
                            if killed {
                                self.remove_police_officer(tid);
                            }
                        }
                        _ => {
                            // Structures: thorn reflection from walls.
                            let is_thorn_wall = matches!(
                                target_kind,
                                Some(EntityKind::VineWall)
                                    | Some(EntityKind::PoisonThornWall)
                            );
                            let killed = self.grove_warden_armored_damage(tid, attack_dmg);
                            if killed {
                                self.remove_entity(tid);
                            }
                            if is_thorn_wall {
                                if let Some(e) = self.entity_mut(id) {
                                    e.statuses.slowed = WALL_THORN_SLOW_SECS;
                                    e.statuses.slow_factor = 0.35;
                                    let killed = e.take_damage(WALL_THORN_DAMAGE);
                                    if killed {
                                        self.kill_lumberjack(id, None);
                                        continue;
                                    }
                                }
                                if matches!(target_kind, Some(EntityKind::PoisonThornWall)) {
                                    if let Some(e) = self.entity_mut(id) {
                                        e.statuses.poisoned = WALL_POISON_SECS;
                                        e.statuses.poison_dps = WALL_POISON_DAMAGE_PER_SEC;
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                // No target: wander slowly toward the map center.
                let (mx, my) = normalize(WORLD_SIZE * 0.5 - x, WORLD_SIZE * 0.5 - y);
                if let Some(e) = self.entity_mut(id) {
                    let (nx, ny) = grid::clamp_to_world(
                        e.x + mx * speed * 0.3 * DT,
                        e.y + my * speed * 0.3 * DT,
                        LUMBERJACK_RADIUS,
                    );
                    let old_tile = e.tile();
                    e.x = nx;
                    e.y = ny;
                    let new_tile = e.tile();
                    if old_tile != new_tile {
                        self.grid.remove(old_tile.0, old_tile.1, id);
                        self.grid.insert(new_tile.0, new_tile.1, id);
                    }
                }
            }

            let mut ceo_summon_pos: Option<(f32, f32)> = None;
            let mut ranged_shot: Option<(ProjectileKind, f32, f32, u16, f32)> = None;
            // Boss radial saw-barrage trigger + telegraph.
            let mut boss_barrage: Option<(f32, f32)> = None;
            // Shield Harvester slam execution (windup elapsed).
            let mut harvester_slam: Option<(f32, f32)> = None;
            // Telegraph to paint this tick when a Shield Harvester begins
            // its slam windup.
            let mut slam_telegraph: Option<(f32, f32)> = None;
            // Pre-computed (immutable) inputs for the Shield Harvester's
            // slam decision, so the mutable entity borrow stays exclusive.
            // The slam-radius target count scan is gated on the ranged
            // cooldown being ready and no windup already charging — it is
            // only read in that branch, so skipping the scan otherwise is
            // behavior-identical and avoids a per-tick grid query per
            // Harvester.
            let (harvester_shield, harvester_targets_in_slam, harvester_pos) = {
                let (mut shield_val, mut slam_count, mut hpos) = (0u16, 0usize, (x, y));
                if let Some(e) = self.entity(id) {
                    if matches!(e.body, EntityBody::Lumberjack { .. })
                        && e.kind == EntityKind::ShieldHarvester
                    {
                        shield_val = e.shield;
                        hpos = (e.x, e.y);
                        let slam_ready = match &e.body {
                            EntityBody::Lumberjack {
                                ranged_cooldown,
                                slam_windup,
                                ..
                            } => *ranged_cooldown <= 0.0 && *slam_windup <= 0.0,
                            _ => false,
                        };
                        if slam_ready {
                            slam_count = self
                                .grid
                                .query_radius(e.x, e.y, SHIELD_HARVESTER_SLAM_RADIUS)
                                .into_iter()
                                .filter(|&tid| {
                                    self.entity(tid).is_some_and(|te| {
                                        te.kind == EntityKind::Sprout
                                            || te.kind == EntityKind::PoliceOfficer
                                            || te.kind.is_structure()
                                    })
                                })
                                .count();
                        }
                    }
                }
                (shield_val, slam_count, hpos)
            };
            let harvester_shield_regen = harvester_shield < SHIELD_HARVESTER_SHIELD
                && self
                    .entity(id)
                    .map(|e| e.hp == e.max_hp)
                    .unwrap_or(false);
            if let Some(e) = self.entity_mut(id) {
                e.statuses.tick(DT);
                let (ex, ey, ehp, emax) = (e.x, e.y, e.hp, e.max_hp);
                if let EntityBody::Lumberjack {
                    attack_cooldown,
                    ranged_cooldown,
                    boss_summoned,
                    charge_target,
                    slam_windup,
                    saw_barrage_cd,
                    kind: body_kind,
                    ..
                } = &mut e.body
                {
                    *attack_cooldown = (new_attack_cd - DT).max(0.0);
                    // The cached A* path (`lpath`/`path_index`) persists
                    // across ticks — it is only refreshed by the throttled
                    // replan above. Never clear it here.
                    *ranged_cooldown = (*ranged_cooldown - DT).max(0.0);
                    // CEO summons brutes at half HP (one-shot).
                    if *body_kind == EntityKind::CeoPolluterBoss
                        && !*boss_summoned
                        && ehp <= emax / 2
                    {
                        *boss_summoned = true;
                        ceo_summon_pos = Some((ex, ey));
                    }
                    if *body_kind == EntityKind::CeoPolluterBoss && *ranged_cooldown <= 0.0 {
                        if let Some((_, tx, ty)) = target {
                            if dist(ex, ey, tx, ty) <= TILE_SIZE * 10.0 {
                                *ranged_cooldown = 2.5;
                                ranged_shot = Some((ProjectileKind::SmogGlob, tx, ty, CEO_RANGED_DAMAGE, 380.0));
                            }
                        }
                    } else if *body_kind == EntityKind::MegaLumberjack && *ranged_cooldown <= 0.0 {
                        if let Some((_, tx, ty)) = target {
                            if dist(ex, ey, tx, ty) <= TILE_SIZE * 10.0 {
                                *ranged_cooldown = 1.8;
                                ranged_shot = Some((ProjectileKind::FlameWave, tx, ty, 30, 340.0));
                            }
                        }
                    } else if *body_kind == EntityKind::BulldozerMech {
                        if let Some((cx, cy)) = *charge_target {
                            if dist(ex, ey, cx, cy) <= TILE_SIZE || *ranged_cooldown < 3.5 {
                                *charge_target = None;
                            }
                        } else if *ranged_cooldown <= 0.0 {
                            if let Some((_, tx, ty)) = target {
                                if dist(ex, ey, tx, ty) <= TILE_SIZE * 8.0 {
                                    *charge_target = Some((tx, ty));
                                    *ranged_cooldown = 5.0;
                                }
                            }
                        }
                    } else if *body_kind == EntityKind::PyroSawyer {
                        // Pyro-Sawyer: stand-off incendiary. Fires ScorchBolt
                        // at targets in the 280..340px band (1.5x damage vs
                        // trees/structures is applied on impact).
                        if *ranged_cooldown <= 0.0 {
                            if let Some((_, tx, ty)) = target {
                                let d = dist(ex, ey, tx, ty);
                                if d >= PYRO_SAWYER_MIN_RANGE
                                    && d <= PYRO_SAWYER_RANGE
                                {
                                    *ranged_cooldown = 2.2;
                                    ranged_shot = Some((
                                        ProjectileKind::ScorchBolt,
                                        tx,
                                        ty,
                                        SCORCH_BOLT_DAMAGE,
                                        SCORCH_BOLT_SPEED,
                                    ));
                                }
                            }
                        }
                    } else if *body_kind == EntityKind::ShieldHarvester {
                        // Shockwave Slam: telegraph a 0.9 s windup when 2+
                        // targets stand inside the slam radius, then execute.
                        if *slam_windup > 0.0 {
                            *slam_windup -= DT;
                            if *slam_windup <= 0.0 {
                                *slam_windup = 0.0;
                                harvester_slam = Some((ex, ey));
                            }
                        } else if *ranged_cooldown <= 0.0
                            && harvester_targets_in_slam >= SHIELD_HARVESTER_SLAM_TARGETS
                        {
                            *ranged_cooldown = 6.0;
                            *slam_windup = SHIELD_HARVESTER_SLAM_WINDUP_SECS;
                            slam_telegraph = Some(harvester_pos);
                        }
                    }
                    // Boss radial saw-barrage (Mega + CEO): periodic radial
                    // spray of BossSawblades with a painted telegraph.
                    if (*body_kind == EntityKind::MegaLumberjack
                        || *body_kind == EntityKind::CeoPolluterBoss)
                        && ehp * 2 <= emax
                    {
                        *saw_barrage_cd -= DT;
                        if *saw_barrage_cd <= 0.0 {
                            *saw_barrage_cd = BOSS_SAW_BARRAGE_SECS;
                            boss_barrage = Some((ex, ey));
                        }
                    } else {
                        *saw_barrage_cd = (*saw_barrage_cd - DT).max(0.0);
                    }
                }
            }
            if let Some((tx, ty)) = slam_telegraph {
                self.pending_events.push(GameEventDto::TelegraphPainted {
                    kind: green_tech_protocol::TELEGRAPH_RING,
                    x: tx,
                    y: ty,
                    radius: SHIELD_HARVESTER_SLAM_RADIUS,
                    fill_secs: SHIELD_HARVESTER_SLAM_WINDUP_SECS,
                });
            }
            if harvester_shield_regen {
                if let Some(e) = self.entity_mut(id) {
                    if e.shield < SHIELD_HARVESTER_SHIELD {
                        let step = (SHIELD_REGEN_PER_SEC as f32 * DT).round() as u16;
                        e.shield = (e.shield + step.max(1)).min(SHIELD_HARVESTER_SHIELD);
                    }
                }
            }
            if let Some((sx, sy)) = harvester_slam {
                // AoE Shockwave Slam: damage + knockback every friendly
                // entity inside the slam radius.
                self.pending_events.push(GameEventDto::SoundCue {
                    cue: "slam".into(),
                    x: Some(sx),
                    y: Some(sy),
                });
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: sx,
                    y: sy,
                    particle: "stomp".into(),
                    count: 18,
                    color: "#8b4513".into(),
                });
                let victims: Vec<EntityId> = self
                    .grid
                    .query_radius(sx, sy, SHIELD_HARVESTER_SLAM_RADIUS)
                    .into_iter()
                    .filter(|&tid| {
                        self.entity(tid).is_some_and(|te| {
                            te.kind == EntityKind::Sprout
                                || te.kind == EntityKind::PoliceOfficer
                                || te.kind.is_structure()
                        })
                    })
                    .collect();
                for vid in victims {
                    let mut killed = false;
                    if let Some(e) = self.entity_mut(vid) {
                        e.last_hit_by = Some(id);
                        killed = e.take_damage(SHIELD_HARVESTER_SLAM_DAMAGE);
                    }
                    if let Some(e) = self.entity_mut(vid) {
                        combat::apply_knockback(e, sx, sy);
                    }
                    if killed {
                        if self
                            .entity(vid)
                            .map(|e| e.kind == EntityKind::Sprout)
                            .unwrap_or(false)
                        {
                            self.kill_sprout(vid, None, "harvester_slam");
                        } else if self
                            .entity(vid)
                            .map(|e| e.kind == EntityKind::PoliceOfficer)
                            .unwrap_or(false)
                        {
                            self.remove_police_officer(vid);
                        } else {
                            self.remove_entity(vid);
                        }
                    }
                }
            }
            if let Some((bx, by)) = boss_barrage {
                // Radial spray: blades fan out evenly in all directions.
                self.pending_events.push(GameEventDto::TelegraphPainted {
                    kind: green_tech_protocol::TELEGRAPH_RING,
                    x: bx,
                    y: by,
                    radius: TILE_SIZE * 6.0,
                    fill_secs: 0.4,
                });
                let blades = BOSS_SAW_BARRAGE_BLADES;
                for i in 0..blades {
                    let ang = (i as f32 / blades as f32) * std::f32::consts::TAU;
                    self.fire_projectile(
                        id,
                        ProjectileKind::BossSawblade,
                        bx,
                        by,
                        ang.cos(),
                        ang.sin(),
                        BOSS_SAWBLADE_SPEED,
                        BOSS_SAWBLADE_DAMAGE,
                        3.0,
                        true,
                        None,
                        None,
                        false,
                    );
                }
            }
            if let Some((pkind, tx, ty, dmg, spd)) = ranged_shot {
                let ang = (ty - y).atan2(tx - x);
                if pkind == ProjectileKind::ScorchBolt {
                    self.pending_events.push(GameEventDto::SoundCue {
                        cue: "scorch".into(),
                        x: Some(x),
                        y: Some(y),
                    });
                }
                self.fire_projectile(
                    id,
                    pkind,
                    x,
                    y,
                    ang.cos(),
                    ang.sin(),
                    spd,
                    dmg,
                    1.8,
                    true,
                    None,
                    None,
                    false,
                );
            }
            if let Some((ex, ey)) = ceo_summon_pos {
                for _ in 0..CEO_SUMMON_BRUTES {
                    let angle = self.rng.next_f32() * std::f32::consts::TAU;
                    let (dx, dy) = angle.sin_cos();
                    self.spawn_lumberjack(
                        EntityKind::ChainsawBrute,
                        ex + dx * TILE_SIZE * 2.0,
                        ey + dy * TILE_SIZE * 2.0,
                    );
                }
            }

            // Poisoned lumberjacks take DoT (integer tick-modulo dosing; the
            // old `(dps * DT).ceil()` inflated 8 dps to 15x).
            let poison_dose_tick = self
                .entity(id)
                .map(|e| {
                    if e.statuses.poisoned > 0.0 {
                        let dps = e.statuses.poison_dps.max(1) as u64;
                        let interval = (30 / dps).max(1);
                        self.tick.is_multiple_of(interval)
                    } else {
                        false
                    }
                })
                .unwrap_or(false);
            if let Some(e) = self.entity_mut(id) {
                if e.statuses.poisoned > 0.0 {
                    if poison_dose_tick {
                        let killed = e.take_damage(1);
                        if killed {
                            self.kill_lumberjack(id, None);
                            continue;
                        }
                    }
                } else {
                    e.statuses.poison_dps = 0;
                }
            }
        }
    }

    /// Nearest candidate `(id, x, y)` from a per-tick category cache (see
    /// `World::tree_cache` and friends) within `range`. Iterating the cache
    /// preserves the ascending-id order of the old full-arena scan, so the
    /// nearest-wins / lowest-id tie-break is bit-identical.
    fn nearest_from_cache(
        &self,
        x: f32,
        y: f32,
        range: f32,
        cache: &[TargetEntry],
    ) -> Option<(EntityId, f32, f32)> {
        let mut best: Option<(EntityId, f32, f32, f32)> = None;
        for t in cache {
            // Resolve the live entity: entries killed earlier this tick are
            // gone from the arena (the old full-arena scan saw only live
            // entities), and live x/y keeps positions exact after any
            // same-tick movement.
            let Some(e) = self.entity(t.id) else { continue };
            let d = dist(x, y, e.x, e.y);
            if d <= range {
                match best {
                    // Strict `<` keeps the first (lowest-id) entry on ties,
                    // exactly like `min_by` over the id-ordered arena scan.
                    Some((_, _, _, bd)) if d >= bd => {}
                    _ => best = Some((t.id, e.x, e.y, d)),
                }
            }
        }
        best.map(|(id, tx, ty, _)| (id, tx, ty))
    }

    /// Nearest Tree/Structure/Sprout/PoliceOfficer for Lumberjack targeting
    /// (scans the per-tick category caches instead of the whole arena).
    fn nearest_of_kinds(
        &self,
        x: f32,
        y: f32,
        kinds: &[EntityKind],
        range: f32,
    ) -> Option<(EntityId, f32, f32)> {
        // Single-kind call sites only; keep the old signature for the
        // target-priority chain in `step_lumberjacks`.
        let cache = match kinds.first() {
            Some(EntityKind::Tree) => &self.tree_cache,
            Some(EntityKind::Sprout) => &self.sprout_cache,
            Some(EntityKind::PoliceOfficer) => &self.officer_cache,
            _ => &self.structure_cache,
        };
        self.nearest_from_cache(x, y, range, cache)
    }

    fn nearest_structure(&self, x: f32, y: f32, range: f32) -> Option<(EntityId, f32, f32)> {
        self.nearest_from_cache(x, y, range, &self.structure_cache)
    }

    // =====================================================================
    // Climate & wave director
    // =====================================================================

    fn step_climate(&mut self) {
        use green_tech_protocol::ClimateEvent;
        // Register standing emissions each tick (scaled to per-second).
        let lj: Vec<EntityKind> = self
            .entities_iter()
            .filter(|e| e.kind.is_lumberjack_faction())
            .map(|e| e.kind)
            .collect();
        for kind in lj {
            self.climate
                .add_rate(lumberjack_emission_per_sec(kind) * DT);
        }

        self.climate.update_temperature(DT);
        if let Some(event) = self.climate.update_event() {
            // Loop 8 (`09` Part III relic_14/relic_16): Smog onset
            // spawns the Domovoi for clustered builders; the
            // crossroads breathe on their named transitions
            // (NW: AcidRain→GaiaBloom, SE: SmogHaze→Cool).
            if event == ClimateEvent::SmogHaze {
                self.relic_quests_on_smog_onset();
            }
            self.relic_quests_on_climate_transition(self.climate.prev_event, event);
            self.pending_events.push(GameEventDto::ClimateBanner {
                event,
                message: format!("{} {}", "Climate event:", event.name()),
            });
            // Fever-event discoveries (`06` §6.1): on each event transition,
            // every human whose `fever_seen` bit for the event is clear
            // gets the `fever_0N` entry. Mapping: GaiaBloom→1, Cool→2,
            // SmogHaze→3, AcidRain→4, MegaLumberjackBoss→5,
            // ClimateCatastrophe→6.
            let fever_bit = match event {
                ClimateEvent::GaiaBloom => 0u8,
                ClimateEvent::Cool => 1,
                ClimateEvent::SmogHaze => 2,
                ClimateEvent::AcidRain => 3,
                ClimateEvent::MegaLumberjackBoss => 4,
                ClimateEvent::ClimateCatastrophe => 5,
            };
            let entry_id = match event {
                ClimateEvent::GaiaBloom => "fever_01",
                ClimateEvent::Cool => "fever_02",
                ClimateEvent::SmogHaze => "fever_03",
                ClimateEvent::AcidRain => "fever_04",
                ClimateEvent::MegaLumberjackBoss => "fever_05",
                ClimateEvent::ClimateCatastrophe => "fever_06",
            };
            let humans: Vec<PlayerId> = self
                .players
                .values()
                .filter(|p| !p.is_bot)
                .map(|p| p.player_id)
                .collect();
            for pid in humans {
                if let Some(p) = self.players.get_mut(&pid) {
                    if p.fever_seen & (1 << fever_bit) == 0 {
                        p.fever_seen |= 1 << fever_bit;
                        // Mid-match Almanac Blessing unlock (08 §1.2):
                        // the bit ORs on the same tick as the event,
                        // guarded by the same seen bit.
                        if let Some(bit) = almanac_buffs::entry_bit(entry_id) {
                            p.almanac_mask |= 1u64 << bit;
                        }
                        self.pending_events.push(GameEventDto::AlmanacDiscovery {
                            player_id: pid,
                            entry_id: entry_id.into(),
                        });
                    }
                }
            }
        }
        if self.climate.tick_catastrophe(DT) {
            // Era Reset: heavy structure damage + carbon relief.
            self.metrics.era_resets += 1;
            // Anti-Polluter Catastrophe Justice (Erratum #3 / 04 §2.3.6):
            // the firestorm prioritizes the highest-carbon-emitting bases.
            // Build the justice rows from the per-player structure emission
            // shares (Mortars + Bonsai-class trees registered in the ledger
            // via `justice_shares`), then apply the multiplier per owner.
            let rows: Vec<boss_theatre::JusticeRow> = self
                .justice_shares
                .iter()
                .map(|(&player, &share)| boss_theatre::JusticeRow {
                    player,
                    emission_share: share,
                })
                .collect();
            let justice = boss_theatre::justice_multipliers(&rows);
            let structure_ids: Vec<EntityId> = self
                .entities_iter()
                .filter(|e| e.kind.is_structure())
                .map(|e| e.id)
                .collect();
            for sid in structure_ids {
                let mult = self
                    .entity(sid)
                    .and_then(|e| e.body.owner())
                    .and_then(|owner| {
                        justice
                            .iter()
                            .find(|(p, _)| *p == owner)
                            .map(|&(_, m)| m)
                    })
                    .unwrap_or(1.0);
                if let Some(e) = self.entity_mut(sid) {
                    let dmg =
                        (CATASTROPHE_FIRESTORM_DPS as f32 * CATASTROPHE_TIMER_SECS * mult) as u16;
                    if e.take_damage(dmg) {
                        self.remove_entity(sid);
                    }
                }
            }
            self.climate.relieve_carbon(300.0);
            // B10: the fire came.
            self.emit_boss_bark(boss_theatre::BARK_ERA_RESET);
        }

        // Acid rain corrodes unprotected structures: integer tick-modulo
        // dosing (1 HP once per `30 / dps` ticks) instead of the inflated
        // `(dps * DT).ceil()` per-tick ceil.
        if self.climate.is_acid_rain() {
            // Rainshield umbrella (04 §2.3.4): structures within 4 tiles of
            // a Rainshield-carrier are protected from corrosion.
            let shielded: Vec<(f32, f32)> = self
                .fever_objectives
                .rainshield_until
                .iter()
                .filter(|&(_, &until)| self.tick < until)
                .filter_map(|(&pid, _)| {
                    self.players
                        .get(&pid)
                        .and_then(|p| p.entity_id)
                        .and_then(|eid| self.entity(eid))
                        .map(|e| (e.x, e.y))
                })
                .collect();
            let structure_ids: Vec<EntityId> = self
                .entities_iter()
                .filter(|e| e.kind.is_structure())
                .map(|e| e.id)
                .collect();
            let dps = ACID_RAIN_DPS as u64;
            let interval = (30 / dps).max(1);
            let dmg = if self.tick.is_multiple_of(interval) { 1 } else { 0 };
            if dmg > 0 {
                for sid in structure_ids {
                    let protected = shielded.iter().any(|&(sx, sy)| {
                        self.entity(sid)
                            .map(|e| dist(e.x, e.y, sx, sy) <= RAINSHIELD_UMBRELLA_TILES * TILE_SIZE)
                            .unwrap_or(false)
                    });
                    if protected {
                        continue;
                    }
                    if let Some(e) = self.entity_mut(sid) {
                        if e.take_damage(dmg) {
                            self.remove_entity(sid);
                        }
                    }
                }
            }
            // Acid Rain is a Wet zone (03 §1: water-film priming): every
            // Sprout and Lumberjack-faction unit standing in the rain
            // carries a 2.0 s water-film, refreshed at 1 Hz — feeds
            // relic_11 (wet damage) / relic_12 (wet projectile armor).
            if self.tick.is_multiple_of(30) {
                let wet_ids: Vec<EntityId> = self
                    .entities_iter()
                    .filter(|e| e.kind == EntityKind::Sprout || e.kind.is_lumberjack_faction())
                    .map(|e| e.id)
                    .collect();
                for wid in wet_ids {
                    if let Some(e) = self.entity_mut(wid) {
                        e.statuses.wet = e.statuses.wet.max(2.0);
                    }
                }
            }
        }

        // Once per second: climate integration + wave director.
        self.climate_second_accum += DT;
        if self.climate_second_accum >= 1.0 {
            self.climate_second_accum -= 1.0;
            self.climate.integrate_second();
            self.director.tick_second(self.climate.temperature);
            let spawns = self
                .director
                .desired_spawns(self.climate.carbon, self.climate.temperature, &mut self.rng);
            for kind in spawns {
                let (x, y) = ai_lumberjacks::spawn_position(&mut self.rng);
                self.spawn_lumberjack(kind, x, y);
            }
            // Loop 2 (`09` §1.3): per-town `TownMood` evaluation at 1 Hz — a
            // pure function of the active climate event + world memory.
            self.towns
                .evaluate_moods(self.climate.active_event, &self.world_memory);
            // Loop 4 (`09` Part II): 1 Hz thread upkeep — idle resonance
            // decays 1 bit / 2 min (`QuestEcho`).
            threads::step_threads_1hz(self);
            // Catastrophe justice ledger (Erratum #3): accumulate each
            // player's standing structure emission share (Mortars count
            // double; walls/stations count their base share).
            let shares: std::collections::BTreeMap<PlayerId, f32> = self
                .entities_iter()
                .filter(|e| e.kind.is_structure())
                .filter_map(|e| {
                    e.body.owner().map(|o| {
                        let w = if e.kind == EntityKind::SeedMortar { 2.0 } else { 1.0 };
                        (o, w)
                    })
                })
                .fold(
                    std::collections::BTreeMap::<PlayerId, f32>::new(),
                    |mut acc: std::collections::BTreeMap<PlayerId, f32>, (o, w)| {
                        *acc.entry(o).or_insert(0.0) += w;
                        acc
                    },
                );
            let shares: Vec<(PlayerId, f32)> = shares.into_iter().collect();
            for (o, w) in shares {
                *self.justice_shares.entry(o).or_insert(0.0) += w;
            }
            // (Raid pacing is owned exclusively by the WaveDirector above —
            // no ad-hoc per-human spawn loops.)
        }
    }

    // =====================================================================
    // Snapshot & DTO builders (server broadcast surface)
    // =====================================================================

    /// Builds the viewport-culled 30 TPS snapshot for `player_id`.
    pub fn build_snapshot_for_player(
        &self,
        player_id: PlayerId,
        viewport_w: f32,
        viewport_h: f32,
        events: &[GameEventDto],
    ) -> Option<ServerMsg> {
        let p = self.players.get(&player_id)?;
        let (vw, vh) = (
            viewport_w.max(1600.0) * 0.75,
            viewport_h.max(1000.0) * 0.75,
        );
        // Dead players (entity_id == None) still get a full snapshot with hp 0,
        // centered on the spot where they died (so the camera never jumps to
        // the map center on death); the map middle is only a fresh-join
        // fallback when no death position is known.
        let (eid, sx, sy, hp, max_hp, hud_cds) = match p
            .entity_id
            .and_then(|eid| self.entity(eid))
        {
            Some(self_entity) => {
                let (sx, sy) = (self_entity.x, self_entity.y);
                let hud_cds = match &self_entity.body {
                    EntityBody::Sprout {
                        ability_cooldown,
                        secondary_cooldown,
                        sprout_class,
                        hotbar_cooldowns,
                        ..
                    } => (
                        *ability_cooldown,
                        sprout_class.ability_cooldown_secs(),
                        *hotbar_cooldowns,
                        *secondary_cooldown,
                    ),
                    _ => (0.0, 1.0, [0.0; 5], 0.0),
                };
                (
                    p.entity_id.unwrap_or(0),
                    sx,
                    sy,
                    self_entity.hp,
                    self_entity.max_hp,
                    hud_cds,
                )
            }
            None => {
                let (dx, dy) = self
                    .last_death_pos
                    .get(&player_id)
                    .copied()
                    .unwrap_or((WORLD_SIZE * 0.5, WORLD_SIZE * 0.5));
                (0, dx, dy, 0, 100, (0.0, 1.0, [0.0; 5], 0.0))
            }
        };

        let mut entities: Vec<EntitySnapshotDto> = Vec::new();
        for &id in &self
            .grid
            .query_aabb(sx - vw, sy - vh, sx + vw, sy + vh)
        {
            let Some(e) = self.entity(id) else { continue };
            let is_self = id == eid;
            let (label, sprout_class, tree_stage, level, firebird_active, blessed, strain) =
                match &e.body {
                    EntityBody::Sprout {
                        owner, sprout_class, level, firebird_until, ..
                    } => {
                        let name = if is_self {
                            Some(p.display_name.clone())
                        } else {
                            self.players
                                .get(owner)
                                .map(|op| op.display_name.clone())
                        };
                        (
                            name,
                            Some(*sprout_class),
                            None,
                            Some(*level),
                            firebird_until.map(|u| self.tick < u).unwrap_or(false),
                            false,
                            None,
                        )
                    }
                    EntityBody::Tree { stage, blessed, strain, .. } => {
                        (None, None, Some(*stage), None, false, *blessed, *strain)
                    }
                    EntityBody::Structure { .. } => (None, None, None, None, false, false, None),
                    EntityBody::Lumberjack { kind, .. } => {
                        let l = if e.kind.is_boss() {
                            "MEGA-LUMBERJACK".to_string()
                        } else {
                            lumberjack_display_name(*kind).to_string()
                        };
                        (Some(l), None, None, None, false, false, None)
                    }
                    EntityBody::Cryptid { kind } => (
                        Some(cryptids::cryptid_label(*kind)),
                        None,
                        None,
                        None,
                        false,
                        false,
                        None,
                    ),
                    // Quest shrine label (`06` §3 item 8): the shrine rides
                    // the existing `label` + `kind` fields.
                    EntityBody::QuestShrine { kind } => {
                        (Some(kind.name().to_string()), None, None, None, false, false, None)
                    }
                    // World NPC label (`07` §1.1 item 3): the NPC name rides
                    // the same `label` + `kind` fields.
                    EntityBody::WorldNpc { kind } => {
                        (Some(kind.name().to_string()), None, None, None, false, false, None)
                    }
                    // Ambient town entities (`09` §1.3, Loop 3): the NPC /
                    // bowl / signpost display names ride the same `label` +
                    // `kind` fields.
                    EntityBody::AmbientNpc { kind } => {
                        (Some(kind.name().to_string()), None, None, None, false, false, None)
                    }
                    EntityBody::OfferingBowl { town } => (
                        Some(format!("{} Offering Bowl", town.name())),
                        None,
                        None,
                        None,
                        false,
                        false,
                        None,
                    ),
                    EntityBody::WhisperingSignpost { town } => (
                        Some(format!("{} Signpost", town.name())),
                        None,
                        None,
                        None,
                        false,
                        false,
                        None,
                    ),
                    EntityBody::PowerCore { kind, .. } => {
                        let l = match kind {
                            green_tech_protocol::PowerCoreKind::Overdrive => {
                                "\u{26a1} OVERDRIVE".to_string()
                            }
                            green_tech_protocol::PowerCoreKind::ShieldCell => {
                                "\u{1f6e1}\u{fe0f} POWER CORE".to_string()
                            }
                            green_tech_protocol::PowerCoreKind::TeslaCharge => {
                                "\u{26a1} TESLA CORE".to_string()
                            }
                        };
                        (Some(l), None, None, None, false, false, None)
                    }
                    _ => (None, None, None, None, false, false, None),
                };
            let (cosmetic_skin, is_bot) = match &e.body {
                EntityBody::Sprout {
                    owner, is_bot, ..
                } => {
                    let skin = if *is_bot {
                        None
                    } else {
                        self.players.get(owner).map(|op| op.cosmetics.skin.clone())
                    };
                    (skin, *is_bot)
                }
                _ => (None, false),
            };
            let sapling_countdown = match &e.body {
                EntityBody::Tree {
                    stage: TreeStage::Sapling,
                    age,
                    growth_total,
                    ..
                } => Some((growth_total - age).max(0.0).ceil() as u8),
                _ => None,
            };
            // Living-world snapshot fields (05 §1.4 — all `#[serde(default)]`).
            let (sprout_relic, sprout_charm, sprout_hybrid, sprout_combo, sprout_window, sprout_momentum) =
                match &e.body {
                    EntityBody::Sprout { owner, relic_frame, hybrid, momentum, .. } => {
                        let combo = self.players.get(owner).map(|pp| pp.combo);
                        let (rank, window) = match combo {
                            Some(c) => (
                                c.rank(self.tick),
                                c.window_until
                                    .map(|u| ((u as i64 - self.tick as i64).max(0) as f32) * DT)
                                    .unwrap_or(0.0),
                            ),
                            None => (None, 0.0),
                        };
                        let charm = relic_frame
                            .charm
                            .filter(|&(_, exp)| self.tick < exp)
                            .map(|(c, _)| c);
                        (
                            relic_frame.relic,
                            charm,
                            *hybrid,
                            rank,
                            window.clamp(0.0, 6.0),
                            momentum.projection(),
                        )
                    }
                    _ => (None, None, None, None, 0.0, Default::default()),
                };
            let cryptid_phase = self
                .cryptid_director
                .live
                .get(&id)
                .map(|c| c.phase);
            entities.push(EntitySnapshotDto {
                id,
                kind: e.kind,
                owner_id: e.body.owner(),
                x: e.x,
                y: e.y,
                vx: 0.0,
                vy: 0.0,
                hp: e.hp,
                max_hp: e.max_hp,
                facing: e.facing(),
                angle: e.angle,
                label,
                sprout_class,
                tree_stage,
                sapling_countdown,
                cosmetic_skin,
                level,
                is_bot,
                stunned: e.statuses.stunned > 0.0,
                poisoned: e.statuses.poisoned > 0.0,
                slowed: e.statuses.slowed > 0.0,
                shield_hp: e.shield,
                blessed,
                firebird_active,
                dashing: e.statuses.dashing > 0.0,
                invisible: e.statuses.invisible > 0.0,
                rooted: e.statuses.rooted > 0.0,
                relic: sprout_relic,
                charm: sprout_charm,
                hybrid: sprout_hybrid,
                strain,
                combo_rank: sprout_combo,
                combo_window_secs: sprout_window,
                momentum: sprout_momentum,
                cryptid_phase,
            });
        }

        let projectiles: Vec<ProjectileDto> = self
            .projectiles
            .iter()
            .filter(|pr| {
                pr.x > sx - vw
                    && pr.x < sx + vw
                    && pr.y > sy - vh
                    && pr.y < sy + vh
            })
            .map(|pr| ProjectileDto {
                id: pr.id,
                owner_id: pr.owner,
                kind: pr.kind,
                x: pr.x,
                y: pr.y,
                vx: pr.vx,
                vy: pr.vy,
                color: pr.color.to_string(),
                radius: pr.radius,
            })
            .collect();

        let active_bounty = self
            .bounties
            .iter()
            .find(|&(placer, target, _)| *target == player_id || *placer == player_id)
            .map(|&(placer, target, amount)| {
                let target_name = self
                    .players
                    .get(&target)
                    .map(|tp| tp.display_name.clone())
                    .unwrap_or_default();
                green_tech_protocol::BountyDto {
                    target_player_id: target,
                    target_name,
                    placer_player_id: placer,
                    amount,
                }
            });

        let next_level_xp = green_tech_protocol::xp_to_next_level(p.level)
            .map(|x| p.xp + x)
            .unwrap_or(p.xp);

        // Firebird Frenzy HUD countdown (LORE.md §3.2), from the live entity.
        let firebird_secs_remaining = p
            .entity_id
            .and_then(|eid| self.entity(eid))
            .and_then(|e| match &e.body {
                EntityBody::Sprout { firebird_until, .. } => *firebird_until,
                _ => None,
            })
            .map(|u| ((u as i64 - self.tick as i64).max(0) as f32) * DT)
            .unwrap_or(0.0);

        // Overdrive buff HUD countdown, from the live entity body.
        let overdrive_secs_remaining = p
            .entity_id
            .and_then(|eid| self.entity(eid))
            .and_then(|e| match &e.body {
                EntityBody::Sprout { overdrive_secs, .. } => Some(*overdrive_secs),
                _ => None,
            })
            .unwrap_or(0.0);

        // Root / slow status flags from the live entity (HUD tinting).
        let (slowed, rooted) = p
            .entity_id
            .and_then(|eid| self.entity(eid))
            .map(|e| {
                (
                    e.statuses.slowed > 0.0,
                    // Stunned players must also stop client-side prediction.
                    e.statuses.rooted > 0.0 || e.statuses.stunned > 0.0,
                )
            })
            .unwrap_or((false, false));

        // Living-world HUD fields (05 §1.4): local combo rank + window, the
        // pending hybrid offer, and the Lightning-Jar charge pips.
        let (self_combo_rank, self_combo_mult, self_combo_window) = {
            let c = &p.combo;
            (
                c.rank(self.tick),
                c.multiplier(self.tick),
                c.window_until
                    .map(|u| ((u as i64 - self.tick as i64).max(0) as f32) * DT)
                    .unwrap_or(0.0)
                    .clamp(0.0, 6.0),
            )
        };
        let self_hybrid_offer = self
            .pending_hybrid_offers
            .iter()
            .find(|(pid, _)| *pid == player_id)
            .map(|(_, k)| *k)
            .filter(|_| {
                p.entity_id
                    .and_then(|eid| self.entity(eid))
                    .and_then(|e| match &e.body {
                        EntityBody::Sprout { hybrid_offer_until, .. } => *hybrid_offer_until,
                        _ => None,
                    })
                    .map(|until| self.tick < until)
                    .unwrap_or(false)
            });
        let self_relic_charges = p
            .entity_id
            .and_then(|eid| self.entity(eid))
            .and_then(|e| match &e.body {
                EntityBody::Sprout { relic_frame, .. } => Some(relic_frame.charges),
                _ => None,
            })
            .unwrap_or(0);
        // Quest HUD glyphs (`06` §2.1/§2.3): active full-strength blessing
        // bits and the shrines that still offer a free Echo attunement
        // (earned talisman, not yet used, not superseded by a full
        // blessing).
        let self_echo_ready = p.echo_ready
            & !(p.blessings & 0x1F)
            & !(self
                .quests
                .echoes_used
                .get(&player_id)
                .copied()
                .unwrap_or(0) as u16);

        let mut climate = self.climate.to_dto();
        // Loop 2 (`09` §1.3): live per-town moods from the TownDirector
        // (evaluated at 1 Hz in `step`).
        climate.town_moods = self.towns.moods_array();
        // Loop 4 (`09` Part II): live per-thread resonance from
        // `QuestEcho` (the six interlocking threads' meters).
        climate.thread_resonance = self.quest_echo.resonance;

        Some(ServerMsg::Snapshot {
            tick: self.tick,
            last_input_seq: p.input_seq,
            self_state: green_tech_protocol::SelfHudState {
                player_id,
                entity_id: eid,
                display_name: p.display_name.clone(),
                hp,
                max_hp,
                energy: p.energy.round().clamp(0.0, 100.0) as u8,
                max_energy: 100,
                wood: p.wood,
                biomass: p.biomass,
                carbon_credits: p.credits.floor() as u32,
                xp: p.xp,
                level: p.level,
                next_level_xp,
                sprout_class: p.sprout_class,
                unlocked_pips: p.unlocked_pips.clone(),
                ability_cooldown_remaining: hud_cds.0,
                ability_max_cooldown: hud_cds.1,
                hotbar_cooldowns: hud_cds.2,
                secondary_cooldown_remaining: hud_cds.3,
                secondary_max_cooldown: SECONDARY_POWER_COOLDOWN_SECS,
                overdrive_secs_remaining,
                equipped_cosmetics: p.cosmetics.clone(),
                active_bounty,
                supporter_badge: p.supporter_badge,
                firebird_secs_remaining,
                rooted,
                slowed,
                combo_rank: self_combo_rank,
                combo_multiplier: self_combo_mult,
                combo_window_secs: self_combo_window,
                hybrid_offer: self_hybrid_offer,
                relic_charges: self_relic_charges,
                blessings: p.blessings & 0x1F,
                echo_ready: self_echo_ready,
                discovered_shrines: p.discovered_shrines,
                grove_resonance: self.grove_resonance_active(player_id),
            },
            climate,
            entities,
            projectiles,
            events: events.to_vec(),
        })
    }

    /// Builds the low-frequency broadcast: top-10 leaderboard, minimap points,
    /// and active bounties.
    pub fn build_radar_and_leaderboard(&self) -> ServerMsg {
        let mut entries: Vec<(PlayerId, &Player)> =
            self.players.iter().map(|(k, v)| (*k, v)).collect();
        entries.sort_by(|a, b| {
            economy::eco_score(b.1)
                .cmp(&economy::eco_score(a.1))
                .then_with(|| a.0.cmp(&b.0))
        });
        let leaderboard: Vec<LeaderboardEntryDto> = entries
            .iter()
            .take(10)
            .enumerate()
            .map(|(i, (_, p))| LeaderboardEntryDto {
                rank: (i + 1) as u8,
                player_id: p.player_id,
                display_name: p.display_name.clone(),
                eco_score: economy::eco_score(p),
                level: p.level,
                sprout_class: p.sprout_class,
                is_bot: p.is_bot,
                supporter_badge: p.supporter_badge,
            })
            .collect();

        let minimap_points: Vec<MinimapPointDto> = self
            .entities_iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EntityKind::Sprout
                        | EntityKind::Tree
                        | EntityKind::Rock
                        | EntityKind::RegularLumberjack
                        | EntityKind::ChainsawBrute
                        | EntityKind::BulldozerMech
                        | EntityKind::CeoPolluterBoss
                        | EntityKind::MegaLumberjack
                        | EntityKind::PoliceStation
                        | EntityKind::SwatBarracks
                        | EntityKind::EcoRangerOutpost
                        | EntityKind::EcoTurret
                        | EntityKind::SeedMortar
                        | EntityKind::SolarPanel
                )
            })
            .map(|e| {
                let (tile_x, tile_y) = e.tile();
                let team = if e.kind.is_lumberjack_faction() {
                    2
                } else if e.kind == EntityKind::Sprout
                    || e.kind.is_structure()
                    || e.kind == EntityKind::Tree
                {
                    1
                } else {
                    0
                };
                MinimapPointDto {
                    tile_x,
                    tile_y,
                    kind: e.kind,
                    team: team as u8,
                }
            })
            .collect();

        let active_bounties: Vec<green_tech_protocol::BountyDto> = self
            .bounties
            .iter()
            .map(|&(placer, target, amount)| {
                let target_name = self
                    .players
                    .get(&target)
                    .map(|tp| tp.display_name.clone())
                    .unwrap_or_default();
                green_tech_protocol::BountyDto {
                    target_player_id: target,
                    target_name,
                    placer_player_id: placer,
                    amount,
                }
            })
            .collect();

        ServerMsg::RadarAndLeaderboard {
            leaderboard,
            minimap_points,
            active_bounties,
        }
    }

    /// Returns the evolution prompt for `player_id` when a gate is open.
    pub fn check_evolution_prompt(&self, player_id: PlayerId) -> Option<ServerMsg> {
        let p = self.players.get(&player_id)?;
        let level = p.pending_evolution?;
        Some(ServerMsg::EvolutionAvailable {
            level,
            options: SproutClass::evolution_options(level).to_vec(),
        })
    }

    /// Test-only fixtures for the quest/almanac wiring (`06` §8 tests
    /// 3–5): direct access to the private stage machinery the scripted
    /// tests need (no runtime footprint outside `cargo test`).
    #[cfg(test)]
    pub(crate) fn test_spawn_power_core(
        &mut self,
        kind: green_tech_protocol::PowerCoreKind,
        x: f32,
        y: f32,
    ) -> EntityId {
        self.spawn_power_core(kind, x, y)
    }

    #[cfg(test)]
    pub(crate) fn test_harvest_overgrowth(
        &mut self,
        patch_id: EntityId,
        player: &Player,
    ) {
        self.harvest_overgrowth(patch_id, player);
    }

    #[cfg(test)]
    pub(crate) fn test_chop_tree(&mut self, tree_id: EntityId, player: &Player) {
        self.chop_tree(tree_id, player);
    }

    #[cfg(test)]
    pub(crate) fn test_alloc_patch(&mut self, tx: u16, ty: u16) -> EntityId {
        let (x, y) = tile_center(tx, ty);
        self.alloc_entity(
            EntityKind::OvergrowthPatch,
            x,
            y,
            30,
            EntityBody::OvergrowthPatch {},
        )
    }

    #[cfg(test)]
    pub(crate) fn test_arm_respawn(&mut self, pid: PlayerId, delay: f32) {
        self.respawn_timers.insert(pid, delay);
    }

    #[cfg(test)]
    pub(crate) fn test_spawn_cryptid(
        &mut self,
        kind: green_tech_protocol::CryptidKind,
        tx: u16,
        ty: u16,
    ) -> EntityId {
        let (x, y) = tile_center(tx, ty);
        self.alloc_entity(EntityKind::Cryptid(kind), x, y, 200, EntityBody::Cryptid { kind })
    }

    #[cfg(test)]
    pub(crate) fn test_force_hybrid_offer(
        &mut self,
        pid: PlayerId,
        kind: green_tech_protocol::HybridKind,
    ) {
        let until = self.tick + 300;
        let eid = self.players.get(&pid).and_then(|p| p.entity_id).unwrap();
        if let Some(e) = self.entity_mut(eid) {
            if let EntityBody::Sprout { hybrid_offer_until, .. } = &mut e.body {
                *hybrid_offer_until = Some(until);
            }
        }
        self.pending_hybrid_offers.push((pid, kind));
    }

    /// Places an enemy-owned structure at a tile (the Raider
    /// structure-breaking test; a direct entity allocation so placement
    /// costs/caps never interfere).
    #[cfg(test)]
    pub(crate) fn test_alloc_enemy_structure(
        &mut self,
        owner: PlayerId,
        tx: u16,
        ty: u16,
    ) -> EntityId {
        use crate::config::VINE_WALL_HP;
        let (x, y) = tile_center(tx, ty);
        self.alloc_entity(
            EntityKind::VineWall,
            x,
            y,
            VINE_WALL_HP,
            EntityBody::Structure {
                owner,
                slot: HotbarSlot::Slot4Wall,
                action_timer: 0.0,
                spawned_officers: 0,
                overclock_secs: 0.0,
            },
        )
    }

    /// Spawns a hostile projectile aimed at the given world position (a
    /// parry-test fixture: the sprout's whiff-swing deflects it).
    #[cfg(test)]
    pub(crate) fn test_spawn_hostile_projectile(
        &mut self,
        x: f32,
        y: f32,
    ) {
        // Spawn it already inside the parry reach, incoming from "above"
        // (moving down toward the target) so a whiff-swing facing up
        // deflects it in the same action tick.
        self.fire_projectile(
            u64::MAX, // no owner: hostile by construction
            ProjectileKind::ScorchBolt,
            x,
            y - 60.0,
            0.0,
            1.0,
            300.0,
            10,
            3.0,
            true,
            None,
            None,
            false,
        );
    }
}

/// Whether the kind is a Sprout (Spawn Grace check helper, `07` §5.5).
#[inline]
fn kind_is_sprout(kind: EntityKind) -> bool {
    kind == EntityKind::Sprout
}

#[inline]
fn rotate(x: f32, y: f32, angle: f32) -> (f32, f32) {
    let (s, c) = angle.sin_cos();
    (x * c - y * s, x * s + y * c)
}
