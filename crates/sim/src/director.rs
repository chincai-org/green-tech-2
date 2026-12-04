//! The scripted Director command surface — a deterministic world-steering
//! API for QA, playtest scripting, and cinematic staging.
//!
//! Every command is applied through the existing authoritative writers
//! (entity arena, `CryptidDirector::on_spawn`, `RelicDrops::drop`,
//! `QuestDirector` stage map, `grant_xp_to`, climate state) so the world
//! stays consistent with an equivalent natural play sequence: events land
//! in `pending_events` (flushed by the next `step`), hashes stay
//! reproducible, and no command bypasses invariants that matter (cryptid
//! concurrency cap, world-bounds clamping, monotonic quest stages).

use serde::{Deserialize, Serialize};

use green_tech_protocol::{
    ClimateEvent, ComboRank, CryptidKind, EntityId, EntityKind, GameEventDto, HybridKind, PlayerId,
    QuestShrineKind, RelicId, TownId, TreeStage, TreeStrain, WorldNpcKind, MAX_LEVEL, TILE_SIZE,
};

use crate::config::{
    CARBON_CLAMP, HYBRID_OFFER_EXPIRY_TICKS, LEVEL_UP_MAX_HP, STYLE_WINDOW_TICKS,
    TEMP_CARBON_SCALE_C, TEMP_MAX_C, TEMP_MIN_C, TEMP_OFFSET_C, TREE_MATURE_AGE_SECS,
};
use crate::entities::EntityBody;
use crate::grid;
use crate::World;

/// Default `radius_tiles` for the `*_near` spawn commands.
fn default_radius() -> f32 {
    12.0
}

/// One scripted director command. Wire shape: JSON with an internal
/// `"type"` tag in `snake_case` (matching the `GameEventDto` convention).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DirectorCommand {
    /// Teleports the player's Sprout to a world position (clamped to the
    /// play bounds).
    Teleport { player_id: PlayerId, x: f32, y: f32 },
    /// Teleports the player's Sprout onto one of the 5 quest shrines.
    TeleportToShrine {
        player_id: PlayerId,
        shrine: QuestShrineKind,
    },
    /// Teleports the player's Sprout 1.2 tiles west of a live World NPC
    /// (the Pilgrim or the Watchman; clamped to the play bounds).
    TeleportToNpc {
        player_id: PlayerId,
        kind: WorldNpcKind,
    },
    /// Teleports the player's Sprout into a town's plaza (1 tile east of
    /// the placed center, on the center row — within commune range of the
    /// ambient NPCs, bowl and signpost; `09` §1.3, Loop 3).
    TeleportToTown {
        player_id: PlayerId,
        town: TownId,
    },
    /// Spawns a cryptid a set number of tiles east of the player (the
    /// Cryptid Director concurrency cap still applies).
    SpawnCryptidNear {
        player_id: PlayerId,
        kind: CryptidKind,
        #[serde(default = "default_radius")]
        radius_tiles: f32,
    },
    /// Drops a ground relic a set number of tiles east of the player.
    DropRelicNear {
        player_id: PlayerId,
        relic: RelicId,
        #[serde(default = "default_radius")]
        radius_tiles: f32,
    },
    /// Seeds a strain tree on a buildable tile near the player (owned by
    /// them, Mature-stage, strain HP table).
    SeedStrainNear {
        player_id: PlayerId,
        strain: TreeStrain,
        #[serde(default = "default_radius")]
        radius_tiles: f32,
    },
    /// Overrides the player's level (XP is synced to the level's floor so
    /// later natural XP grants stay monotonic).
    SetLevel { player_id: PlayerId, level: u8 },
    /// Overrides individual resource fields (`None` = untouched).
    SetResources {
        player_id: PlayerId,
        wood: Option<u16>,
        biomass: Option<u16>,
        credits: Option<f32>,
    },
    /// Grants the player's Sprout 50,000 effective HP (god mode) so
    /// Raider bots cannot kill the audit's test player. A dead player is
    /// force-respawned first (respawn timer retired).
    SetGodMode { player_id: PlayerId },
    /// Forces the player's live combo chain to a target rank (the badge
    /// and `self_state` reflect it until the style window expires).
    SetCombo {
        player_id: PlayerId,
        rank: ComboRank,
    },
    /// Overrides global carbon and temperature (clamped to valid bounds).
    SetClimate { carbon: f32, temperature: f32 },
    /// Steers the climate toward a specific event: sets a band-center
    /// temperature plus a matching carbon level, so the natural
    /// `update_event` transition (banner, catastrophe arming) resolves
    /// exactly this event on the next tick.
    ForceClimateEvent { event: ClimateEvent },
    /// Arms a pending secret hybrid offer for the player (they answer via
    /// the normal `ClientMsg::AcceptHybridEvo` path).
    TriggerHybridOffer {
        player_id: PlayerId,
        kind: HybridKind,
    },
    /// Advances the player's quest stage for one shrine by 1 (the final
    /// advance performs the full stage-3 completion).
    AdvanceQuest {
        player_id: PlayerId,
        shrine: QuestShrineKind,
    },
    /// Fully completes the player's quest for one shrine: stage 3, +600
    /// XP, +80 credits, the blessing bit, and the quest event fanfare.
    CompleteQuest {
        player_id: PlayerId,
        shrine: QuestShrineKind,
    },
    /// Sets a thread's match-wide resonance directly (clamped to the
    /// 0..=6 capstone band) for scripted audits of the six interlocking
    /// threads (`09` Part II, Loop 4).
    RaiseThread { thread: u8, level: u8 },
    /// Advances a player's Loop-5..8 relic quest (`09` Part III,
    /// relic_01..16) to a target stage (the final advance performs the
    /// full awakening: relic equip + `AlmanacDiscovery` + `RelicProc`).
    AdvanceRelicQuest {
        player_id: PlayerId,
        relic: RelicId,
        stage: u8,
    },
}

/// Result of applying one [`DirectorCommand`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectorOutcome {
    /// Human-readable description of what was applied.
    pub summary: String,
    /// World x the command acted on (teleports/spawns), if any.
    pub x: Option<f32>,
    /// World y the command acted on (teleports/spawns), if any.
    pub y: Option<f32>,
}

/// The roster index of a shrine kind (mirrors `QuestDirector::index`).
fn quest_shrine_index(kind: QuestShrineKind) -> usize {
    QuestShrineKind::ALL
        .iter()
        .position(|k| *k == kind)
        .unwrap_or(0)
}

impl World {
    /// Applies one scripted director command. All effects flow through the
    /// normal authoritative machinery and the produced events are flushed
    /// by the next `step`.
    pub fn apply_director(&mut self, cmd: DirectorCommand) -> Result<DirectorOutcome, String> {
        match cmd {
            DirectorCommand::Teleport { player_id, x, y } => {
                let (eid, _, _) = self.director_sprout(player_id)?;
                let (x, y) = grid::clamp_to_world(x, y, TILE_SIZE * 0.5);
                self.director_move(eid, x, y);
                Ok(DirectorOutcome {
                    summary: format!("teleported player {player_id} to ({x:.1}, {y:.1})"),
                    x: Some(x),
                    y: Some(y),
                })
            }
            DirectorCommand::TeleportToShrine { player_id, shrine } => {
                let s = self
                    .quests
                    .shrines
                    .iter()
                    .find(|s| s.kind == shrine)
                    .copied()
                    .ok_or_else(|| "no_shrine".to_string())?;
                let (eid, _, _) = self.director_sprout(player_id)?;
                self.director_move(eid, s.x, s.y);
                Ok(DirectorOutcome {
                    summary: format!("teleported player {player_id} to {}", shrine.name()),
                    x: Some(s.x),
                    y: Some(s.y),
                })
            }
            DirectorCommand::TeleportToNpc { player_id, kind } => {
                // Locate the live `WorldNpc(kind)` entity: prefer the
                // director roster's entity id, then fall back to a direct
                // entity-arena scan (the Watchman re-allocates its entity
                // on respawn).
                let (nx, ny) = self
                    .world_npcs
                    .npcs
                    .iter()
                    .find(|n| n.kind == kind)
                    .and_then(|n| self.entity(n.entity_id).map(|e| (e.x, e.y)))
                    .or_else(|| {
                        self.entities_iter()
                            .find(|e| e.kind == EntityKind::WorldNpc(kind))
                            .map(|e| (e.x, e.y))
                    })
                    .ok_or_else(|| "no_npc".to_string())?;
                let (eid, _, _) = self.director_sprout(player_id)?;
                let (x, y) = grid::clamp_to_world(
                    nx - 1.2 * TILE_SIZE,
                    ny,
                    TILE_SIZE * 0.5,
                );
                self.director_move(eid, x, y);
                Ok(DirectorOutcome {
                    summary: format!(
                        "teleported player {player_id} near {}",
                        kind.name()
                    ),
                    x: Some(x),
                    y: Some(y),
                })
            }
            DirectorCommand::TeleportToTown { player_id, town } => {
                let t = self
                    .towns
                    .towns
                    .iter()
                    .find(|t| t.id == town)
                    .copied()
                    .ok_or_else(|| "no_town".to_string())?;
                let (eid, _, _) = self.director_sprout(player_id)?;
                // 1 tile east of the center, on the center row — inside the
                // plaza next to the ambient NPCs, bowl and signpost.
                let (x, y) = (
                    (t.center_tx as f32 + 1.0) * TILE_SIZE,
                    t.center_ty as f32 * TILE_SIZE,
                );
                let (x, y) = grid::clamp_to_world(x, y, TILE_SIZE * 0.5);
                self.director_move(eid, x, y);
                Ok(DirectorOutcome {
                    summary: format!(
                        "teleported player {player_id} to {}",
                        town.name()
                    ),
                    x: Some(x),
                    y: Some(y),
                })
            }
            DirectorCommand::SpawnCryptidNear {
                player_id,
                kind,
                radius_tiles,
            } => {
                let (_, px, py) = self.director_sprout(player_id)?;
                // The Director's explicit spawn always succeeds: at the
                // 3-cryptid concurrency cap, evict the oldest live cryptid
                // first (despawn resolution + entity removal).
                if self.cryptid_director.live.len() >= 3 {
                    if let Some(&old_eid) = self.cryptid_director.live.keys().next() {
                        self.cryptid_director.on_despawn(old_eid, self.tick);
                        self.remove_entity(old_eid);
                    }
                }
                let (x, y) = Self::director_near(px, py, radius_tiles);
                let eid = self.alloc_entity(
                    EntityKind::Cryptid(kind),
                    x,
                    y,
                    200,
                    EntityBody::Cryptid { kind },
                );
                if !self.cryptid_director.on_spawn(
                    eid,
                    kind,
                    crate::cryptids::dwell_secs(kind),
                    self.tick,
                ) {
                    // Invariant 1 (03 §3): at most 3 concurrent cryptids.
                    self.remove_entity(eid);
                    return Err("cryptid_cap_reached".to_string());
                }
                self.pending_events.push(GameEventDto::CryptidEvent {
                    kind,
                    phase: 0,
                    x,
                    y,
                    player: None,
                });
                Ok(DirectorOutcome {
                    summary: format!("spawned {kind:?} near player {player_id}"),
                    x: Some(x),
                    y: Some(y),
                })
            }
            DirectorCommand::DropRelicNear {
                player_id,
                relic,
                radius_tiles,
            } => {
                let (_, px, py) = self.director_sprout(player_id)?;
                let (x, y) = Self::director_near(px, py, radius_tiles);
                self.relic_drops.drop(relic, x, y, self.tick);
                self.pending_events.push(GameEventDto::RelicDropped {
                    player_id,
                    relic,
                    x,
                    y,
                });
                Ok(DirectorOutcome {
                    summary: format!("dropped {relic:?} near player {player_id}"),
                    x: Some(x),
                    y: Some(y),
                })
            }
            DirectorCommand::SeedStrainNear {
                player_id,
                strain,
                radius_tiles,
            } => {
                let (_, px, py) = self.director_sprout(player_id)?;
                let (x, y) = Self::director_near(px, py, radius_tiles);
                let (tx, ty) = grid::tile_of(x, y);
                let (tx, ty) = self
                    .find_buildable_tile_near(tx, ty, 3)
                    .ok_or_else(|| "no_buildable_tile".to_string())?;
                let (x, y) = grid::tile_center(tx, ty);
                self.alloc_entity(
                    EntityKind::Tree,
                    x,
                    y,
                    crate::strains::strain_hp(strain),
                    EntityBody::Tree {
                        owner: Some(player_id),
                        stage: TreeStage::Mature,
                        age: TREE_MATURE_AGE_SECS + 5.0,
                        growth_total: 0.0,
                        regrow_in: None,
                        blessed: false,
                        strain: Some(strain),
                    },
                );
                self.pending_events
                    .push(GameEventDto::StrainCrossBred { x, y, strain });
                Ok(DirectorOutcome {
                    summary: format!("seeded {strain:?} near player {player_id}"),
                    x: Some(x),
                    y: Some(y),
                })
            }
            DirectorCommand::SetLevel { player_id, level } => {
                let (class, old_level) = self
                    .player(player_id)
                    .map(|p| (p.sprout_class, p.level))
                    .ok_or_else(|| "no_player".to_string())?;
                let level = level.clamp(1, MAX_LEVEL);
                if let Some(p) = self.player_mut(player_id) {
                    p.level = level;
                    // Keep XP monotonic with the level so later natural
                    // grants behave exactly like organic progression.
                    p.xp = green_tech_protocol::xp_for_level(level).unwrap_or(u32::MAX);
                }
                if let Some(eid) = self.player(player_id).and_then(|p| p.entity_id) {
                    if let Some(e) = self.entity_mut(eid) {
                        if let EntityBody::Sprout {
                            level: body_level, ..
                        } = &mut e.body
                        {
                            *body_level = level;
                        }
                        // Class base HP plus the per-level bonus (+8 max HP
                        // per level above 1), fully healed (same package as
                        // `evolve_player`).
                        let (base_hp, _) = class.base_stats();
                        let bonus = (level.saturating_sub(1) as u16) * LEVEL_UP_MAX_HP;
                        e.max_hp = base_hp.saturating_add(bonus);
                        e.hp = e.max_hp;
                    }
                }
                Ok(DirectorOutcome {
                    summary: format!("set player {player_id} level {old_level} -> {level}"),
                    x: None,
                    y: None,
                })
            }
            DirectorCommand::SetResources {
                player_id,
                wood,
                biomass,
                credits,
            } => {
                let p = self
                    .player_mut(player_id)
                    .ok_or_else(|| "no_player".to_string())?;
                if let Some(w) = wood {
                    p.wood = w;
                }
                if let Some(b) = biomass {
                    p.biomass = b;
                }
                if let Some(c) = credits {
                    p.credits = c.max(0.0);
                }
                Ok(DirectorOutcome {
                    summary: format!(
                        "set player {player_id} resources (wood={wood:?}, biomass={biomass:?}, credits={credits:?})"
                    ),
                    x: None,
                    y: None,
                })
            }
            DirectorCommand::SetGodMode { player_id } => {
                let eid = match self
                    .player(player_id)
                    .ok_or_else(|| "no_player".to_string())?
                    .entity_id
                {
                    Some(eid) => eid,
                    // Dead player: force an immediate respawn (bypassing the
                    // respawn timer) so the audit player is always alive.
                    None => {
                        let eid = self
                            .spawn_sprout(player_id)
                            .ok_or_else(|| "no_spawn_tile".to_string())?;
                        self.respawn_timers.remove(&player_id);
                        eid
                    }
                };
                let e = self
                    .entity_mut(eid)
                    .ok_or_else(|| "no_sprout".to_string())?;
                e.max_hp = 50_000;
                e.hp = 50_000;
                Ok(DirectorOutcome {
                    summary: format!("granted player {player_id} god mode (50000 hp)"),
                    x: None,
                    y: None,
                })
            }
            DirectorCommand::SetCombo { player_id, rank } => {
                let tick = self.tick;
                {
                    let p = self
                        .player_mut(player_id)
                        .ok_or_else(|| "no_player".to_string())?;
                    // Exactly `chain_count` distinct verbs + a live style
                    // window: `rank(tick)` resolves the target rank.
                    let n = rank.chain_count() as u32;
                    p.combo.verbs = if n >= 16 {
                        u16::MAX
                    } else {
                        ((1u32 << n) - 1) as u16
                    };
                    p.combo.rhythm = 0.0;
                    p.combo.window_until = Some(tick + STYLE_WINDOW_TICKS);
                }
                // Announce visible ranks (B+; D/C never render, `02` §4.1.2).
                if rank.chain_count() >= ComboRank::B.chain_count() {
                    self.pending_events
                        .push(GameEventDto::ComboRankUp { player_id, rank });
                }
                Ok(DirectorOutcome {
                    summary: format!("set player {player_id} combo rank to {rank:?}"),
                    x: None,
                    y: None,
                })
            }
            DirectorCommand::SetClimate {
                carbon,
                temperature,
            } => {
                self.climate.carbon = carbon.clamp(CARBON_CLAMP.0, CARBON_CLAMP.1);
                self.climate.temperature = temperature.clamp(TEMP_MIN_C, TEMP_MAX_C);
                Ok(DirectorOutcome {
                    summary: format!(
                        "set climate carbon={:.1}, temperature={:.1}C",
                        self.climate.carbon, self.climate.temperature
                    ),
                    x: None,
                    y: None,
                })
            }
            DirectorCommand::ForceClimateEvent { event } => {
                // Band-center temperature per event, plus the carbon level
                // whose `temp_target` matches it, so the natural
                // `update_event`/catastrophe machinery resolves exactly
                // this event (with its banner) on the next tick.
                let t = match event {
                    ClimateEvent::GaiaBloom => 14.5,
                    ClimateEvent::Cool => 18.5,
                    ClimateEvent::SmogHaze => 22.0,
                    ClimateEvent::AcidRain => 24.5,
                    ClimateEvent::MegaLumberjackBoss => 27.2,
                    ClimateEvent::ClimateCatastrophe => 29.5,
                };
                self.climate.temperature = t;
                self.climate.carbon = ((t - TEMP_OFFSET_C) / TEMP_CARBON_SCALE_C * 1000.0)
                    .clamp(CARBON_CLAMP.0, CARBON_CLAMP.1);
                Ok(DirectorOutcome {
                    summary: format!("forced climate toward {}", event.name()),
                    x: None,
                    y: None,
                })
            }
            DirectorCommand::TriggerHybridOffer { player_id, kind } => {
                let (eid, _, _) = self.director_sprout(player_id)?;
                let until = self.tick + HYBRID_OFFER_EXPIRY_TICKS;
                if let Some(e) = self.entity_mut(eid) {
                    if let EntityBody::Sprout {
                        hybrid_offer_until, ..
                    } = &mut e.body
                    {
                        *hybrid_offer_until = Some(until);
                    }
                }
                // Replace any stale offer for this player (one live offer).
                self.pending_hybrid_offers
                    .retain(|(pid, _)| *pid != player_id);
                self.pending_hybrid_offers.push((player_id, kind));
                self.pending_events.push(GameEventDto::FloatingText {
                    x: 0.0,
                    y: 0.0,
                    text: "The forest kept a seed for you.".into(),
                    color: "#5d2a6b".into(),
                });
                Ok(DirectorOutcome {
                    summary: format!("armed hybrid offer {kind:?} for player {player_id}"),
                    x: None,
                    y: None,
                })
            }
            DirectorCommand::AdvanceQuest { player_id, shrine } => {
                let stage = self.quests.stage_of(player_id, shrine);
                if stage >= 3 {
                    return Err("quest_already_completed".to_string());
                }
                let new_stage = stage + 1;
                let idx = quest_shrine_index(shrine);
                self.quests.stage.entry(player_id).or_insert([0; 5])[idx] = new_stage;
                self.pending_events.push(GameEventDto::QuestStageCleared {
                    player_id,
                    quest: shrine,
                    stage: new_stage,
                });
                if new_stage == 3 {
                    self.director_complete_quest(player_id, shrine)
                } else {
                    self.pending_events.push(GameEventDto::QuestDialogue {
                        player_id,
                        quest: shrine,
                        stage: new_stage,
                    });
                    Ok(DirectorOutcome {
                        summary: format!(
                            "advanced player {player_id} {} to stage {new_stage}",
                            shrine.name()
                        ),
                        x: None,
                        y: None,
                    })
                }
            }
            DirectorCommand::CompleteQuest { player_id, shrine } => {
                let stage = self.quests.stage_of(player_id, shrine);
                if stage >= 3 {
                    return Err("quest_already_completed".to_string());
                }
                self.director_complete_quest(player_id, shrine)
            }
            DirectorCommand::RaiseThread { thread, level } => {
                let idx = thread as usize;
                if idx >= 6 {
                    return Err("no_thread".to_string());
                }
                let level = level.min(6);
                self.quest_echo.resonance[idx] = level;
                Ok(DirectorOutcome {
                    summary: format!("set thread {idx} resonance to {level}"),
                    x: None,
                    y: None,
                })
            }
            DirectorCommand::AdvanceRelicQuest {
                player_id,
                relic,
                stage,
            } => {
                let (eid, x, y) = self.director_sprout(player_id)?;
                let _ = eid;
                let entry_id = relic.entry_id().to_string();
                // The awakening terminal (per-relic; 4 for the Loop-5
                // quests, the Loop-6 machines carry their own): equip +
                // events. Stage 4+ always means "awakened" on the wire
                // (the loop-5 contract); the terminal write uses the
                // per-relic terminal byte.
                let terminal = crate::relic_quests::PlayerRelicQuestState::terminal_stage(relic);
                if stage >= 4 || terminal.is_some_and(|t| stage >= t && t < 4) {
                    // Awaken through the canonical helper (1-slot swap,
                    // Almanac bit, discovery + proc events).
                    let text = format!("{} awakens.", relic.name());
                    self.awaken_relic(player_id, relic, &entry_id, &text);
                    let st = self
                        .relic_quests
                        .per_player
                        .entry(player_id)
                        .or_default();
                    st.set_stage(relic, terminal.unwrap_or(4));
                    return Ok(DirectorOutcome {
                        summary: format!("awakened {entry_id} for player {player_id}"),
                        x: Some(x),
                        y: Some(y),
                    });
                }
                let st = self
                    .relic_quests
                    .per_player
                    .entry(player_id)
                    .or_default();
                st.set_stage(relic, stage);
                Ok(DirectorOutcome {
                    summary: format!("advanced player {player_id} {entry_id} to stage {stage}"),
                    x: None,
                    y: None,
                })
            }
        }
    }

    /// The player's live Sprout: `(entity_id, x, y)`.
    fn director_sprout(&self, player_id: PlayerId) -> Result<(EntityId, f32, f32), String> {
        let p = self
            .player(player_id)
            .ok_or_else(|| "no_player".to_string())?;
        let eid = p.entity_id.ok_or_else(|| "no_sprout".to_string())?;
        let (x, y) = self
            .entity(eid)
            .map(|e| (e.x, e.y))
            .ok_or_else(|| "no_sprout".to_string())?;
        Ok((eid, x, y))
    }

    /// Moves an entity, keeping the tile occupancy grid in lockstep (the
    /// grid is fully rebuilt each tick anyway; this keeps same-tick
    /// queries honest).
    fn director_move(&mut self, eid: EntityId, x: f32, y: f32) {
        let old = self.entity(eid).map(|e| (e.x, e.y));
        if let Some(e) = self.entity_mut(eid) {
            e.x = x;
            e.y = y;
        }
        if let Some((ox, oy)) = old {
            let (otx, oty) = grid::tile_of(ox, oy);
            let (ntx, nty) = grid::tile_of(x, y);
            if (otx, oty) != (ntx, nty) {
                self.grid.remove(otx, oty, eid);
                self.grid.insert(ntx, nty, eid);
            }
        }
    }

    /// Deterministic "near" offset: `radius_tiles` tiles east of the
    /// player, clamped to the play bounds.
    fn director_near(px: f32, py: f32, radius_tiles: f32) -> (f32, f32) {
        let r = radius_tiles.max(0.0) * TILE_SIZE;
        grid::clamp_to_world(px + r, py, TILE_SIZE * 0.5)
    }

    /// Stage-III quest resolution (mirrors `QuestDirector::complete`):
    /// stage 3, +600 XP, +80 credits, the blessing bit, and the completion
    /// event fanfare at the shrine.
    fn director_complete_quest(
        &mut self,
        player_id: PlayerId,
        shrine: QuestShrineKind,
    ) -> Result<DirectorOutcome, String> {
        let s = self
            .quests
            .shrines
            .iter()
            .find(|s| s.kind == shrine)
            .copied()
            .ok_or_else(|| "no_shrine".to_string())?;
        let idx = quest_shrine_index(shrine);
        self.quests.stage.entry(player_id).or_insert([0; 5])[idx] = 3;
        self.pending_events.push(GameEventDto::QuestStageCleared {
            player_id,
            quest: shrine,
            stage: 3,
        });
        // +600 XP (~1 level mid-curve), +80 Carbon Credits.
        self.grant_xp_to(player_id, 600);
        let bit = shrine.blessing_bit();
        if let Some(p) = self.player_mut(player_id) {
            p.credits += 80.0;
            p.blessings |= bit;
        }
        let accent = shrine.accent();
        self.pending_events.push(GameEventDto::ParticleBurst {
            x: s.x,
            y: s.y,
            particle: "pollen".into(),
            count: 20,
            color: accent.into(),
        });
        self.pending_events.push(GameEventDto::SoundCue {
            cue: "upgrade".into(),
            x: Some(s.x),
            y: Some(s.y),
        });
        self.pending_events.push(GameEventDto::FloatingText {
            x: s.x,
            y: s.y - 24.0,
            text: format!("\u{2726} {} — BLESSED!", shrine.name()),
            color: accent.into(),
        });
        self.pending_events.push(GameEventDto::QuestCompleted {
            player_id,
            quest: shrine,
        });
        self.pending_events.push(GameEventDto::QuestDialogue {
            player_id,
            quest: shrine,
            stage: 3,
        });
        Ok(DirectorOutcome {
            summary: format!("completed quest {} for player {player_id}", shrine.name()),
            x: Some(s.x),
            y: Some(s.y),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fresh world + one human player (initial credits 100, XP 0).
    fn world_with_human() -> (World, PlayerId) {
        let mut w = World::new(0xD1_5EED);
        let (pid, _) = w.add_human_player(
            "Director".into(),
            100,
            Default::default(),
            Default::default(),
            false,
        );
        (w, pid)
    }

    fn sprout_pos(w: &World, pid: PlayerId) -> (f32, f32) {
        let eid = w.player(pid).and_then(|p| p.entity_id).unwrap();
        let e = w.entity(eid).unwrap();
        (e.x, e.y)
    }

    #[test]
    fn director_teleport_to_shrine() {
        let (mut w, pid) = world_with_human();
        let shrine = w
            .quests
            .shrines
            .iter()
            .find(|s| s.kind == QuestShrineKind::DrownedBell)
            .copied()
            .unwrap();
        let out = w
            .apply_director(DirectorCommand::TeleportToShrine {
                player_id: pid,
                shrine: QuestShrineKind::DrownedBell,
            })
            .unwrap();
        assert_eq!((out.x, out.y), (Some(shrine.x), Some(shrine.y)));
        assert_eq!(sprout_pos(&w, pid), (shrine.x, shrine.y));

        // Raw teleport clamps to the play bounds.
        let out = w
            .apply_director(DirectorCommand::Teleport {
                player_id: pid,
                x: -9999.0,
                y: 99999.0,
            })
            .unwrap();
        let (x, y) = (out.x.unwrap(), out.y.unwrap());
        assert!((0.0..=crate::config::WORLD_SIZE).contains(&x));
        assert!((0.0..=crate::config::WORLD_SIZE).contains(&y));
        assert_eq!(sprout_pos(&w, pid), (x, y));

        // Unknown player is rejected.
        assert!(w
            .apply_director(DirectorCommand::Teleport {
                player_id: 9999,
                x: 0.0,
                y: 0.0
            })
            .is_err());
    }

    #[test]
    fn director_teleport_to_npc() {
        let (mut w, pid) = world_with_human();
        for kind in [WorldNpcKind::MossboundPilgrim, WorldNpcKind::HollowedWatchman] {
            let (nx, ny) = w
                .entities_iter()
                .find(|e| e.kind == EntityKind::WorldNpc(kind))
                .map(|e| (e.x, e.y))
                .unwrap();
            let out = w
                .apply_director(DirectorCommand::TeleportToNpc {
                    player_id: pid,
                    kind,
                })
                .unwrap();
            let (px, py) = sprout_pos(&w, pid);
            assert_eq!((px, py), (out.x.unwrap(), out.y.unwrap()));
            let d = (px - nx).hypot(py - ny);
            assert!(
                d <= crate::quest_shrines::COMMUNE_RANGE,
                "{kind:?}: player at {d:.1} units from the npc (nx={nx}, px={px})"
            );
            assert!(
                (0.0..=crate::config::WORLD_SIZE).contains(&px)
                    && (0.0..=crate::config::WORLD_SIZE).contains(&py)
            );
        }

        // Unknown player is rejected.
        assert!(w
            .apply_director(DirectorCommand::TeleportToNpc {
                player_id: 9999,
                kind: WorldNpcKind::MossboundPilgrim,
            })
            .is_err());
    }

    #[test]
    fn director_spawn_cryptid_near() {
        let (mut w, pid) = world_with_human();
        let (px, py) = sprout_pos(&w, pid);
        let out = w
            .apply_director(DirectorCommand::SpawnCryptidNear {
                player_id: pid,
                kind: CryptidKind::AlbinoStag,
                radius_tiles: 12.0,
            })
            .unwrap();
        assert_eq!(w.cryptid_director.live_count(), 1);
        let (cx, cy) = (out.x.unwrap(), out.y.unwrap());
        assert!(
            (cx - (px + 12.0 * TILE_SIZE)).abs() < 0.01,
            "cx={cx} px={px}"
        );
        assert!((cy - py).abs() < 0.01);
        assert!(w.pending_events.iter().any(|e| matches!(
            e,
            GameEventDto::CryptidEvent { kind, .. } if *kind == CryptidKind::AlbinoStag
        )));

        // Eviction: at the 3-cryptid cap, the Director's 4th explicit spawn
        // succeeds by evicting the oldest live cryptid (invariant 1 holds).
        for k in [CryptidKind::KoscheiDuck, CryptidKind::BeetleSwarm] {
            assert!(w
                .apply_director(DirectorCommand::SpawnCryptidNear {
                    player_id: pid,
                    kind: k,
                    radius_tiles: 8.0,
                })
                .is_ok());
        }
        assert_eq!(w.cryptid_director.live_count(), 3);
        assert!(w
            .apply_director(DirectorCommand::SpawnCryptidNear {
                player_id: pid,
                kind: CryptidKind::LeshyShadow,
                radius_tiles: 8.0,
            })
            .is_ok());
        assert_eq!(w.cryptid_director.live_count(), 3);
        // The oldest (AlbinoStag) was evicted; the new one is live.
        assert!(w
            .cryptid_director
            .live
            .values()
            .any(|s| s.kind == CryptidKind::LeshyShadow));
        assert!(!w
            .cryptid_director
            .live
            .values()
            .any(|s| s.kind == CryptidKind::AlbinoStag));
    }

    #[test]
    fn director_drop_relic_near() {
        let (mut w, pid) = world_with_human();
        let out = w
            .apply_director(DirectorCommand::DropRelicNear {
                player_id: pid,
                relic: RelicId::HollowNeedle,
                radius_tiles: 5.0,
            })
            .unwrap();
        assert_eq!(w.relic_drops.ground.len(), 1);
        let g = w.relic_drops.ground.values().next().copied().unwrap();
        assert_eq!(g.relic, RelicId::HollowNeedle);
        assert!((g.x - out.x.unwrap()).abs() < 0.01);
        assert!((g.y - out.y.unwrap()).abs() < 0.01);
        assert!(w.pending_events.iter().any(|e| matches!(
            e,
            GameEventDto::RelicDropped { relic, .. } if *relic == RelicId::HollowNeedle
        )));
    }

    #[test]
    fn director_seed_strain_near() {
        let (mut w, pid) = world_with_human();
        let (px, py) = sprout_pos(&w, pid);
        w.apply_director(DirectorCommand::SeedStrainNear {
            player_id: pid,
            strain: TreeStrain::IronbarkOak,
            radius_tiles: 6.0,
        })
        .unwrap();
        let tree = w
            .entities_iter()
            .find(|e| matches!(&e.body, EntityBody::Tree { strain: Some(s), .. } if *s == TreeStrain::IronbarkOak))
            .unwrap();
        assert_eq!(
            tree.max_hp,
            crate::strains::strain_hp(TreeStrain::IronbarkOak)
        );
        match &tree.body {
            EntityBody::Tree { owner, stage, .. } => {
                assert_eq!(*owner, Some(pid));
                assert_eq!(*stage, TreeStage::Mature);
            }
            _ => panic!("expected a tree body"),
        }
        let d = ((tree.x - px).powi(2) + (tree.y - py).powi(2)).sqrt();
        assert!(d > 0.0 && d <= 10.0 * TILE_SIZE, "strain at {d:.0} units");
    }

    #[test]
    fn director_set_level() {
        let (mut w, pid) = world_with_human();
        w.apply_director(DirectorCommand::SetLevel {
            player_id: pid,
            level: 10,
        })
        .unwrap();
        let p = w.player(pid).unwrap();
        assert_eq!(p.level, 10);
        assert_eq!(p.xp, green_tech_protocol::xp_for_level(10).unwrap());
        let eid = p.entity_id.unwrap();
        let e = w.entity(eid).unwrap();
        match &e.body {
            EntityBody::Sprout { level, .. } => assert_eq!(*level, 10),
            _ => panic!("expected a sprout body"),
        }
        let (base_hp, _) = p.sprout_class.base_stats();
        assert_eq!(e.max_hp, base_hp + 9 * LEVEL_UP_MAX_HP);
        assert_eq!(e.hp, e.max_hp);

        // Levels clamp to the 1..=30 cap.
        w.apply_director(DirectorCommand::SetLevel {
            player_id: pid,
            level: 99,
        })
        .unwrap();
        assert_eq!(w.player(pid).unwrap().level, MAX_LEVEL);
    }

    #[test]
    fn director_set_resources() {
        let (mut w, pid) = world_with_human();
        w.apply_director(DirectorCommand::SetResources {
            player_id: pid,
            wood: Some(500),
            biomass: None,
            credits: Some(250.0),
        })
        .unwrap();
        let p = w.player(pid).unwrap();
        assert_eq!(p.wood, 500);
        assert_eq!(p.biomass, crate::config::HUMAN_START_BIOMASS);
        assert!((p.credits - 250.0).abs() < 1e-6);
        // Unknown player is rejected.
        assert!(w
            .apply_director(DirectorCommand::SetResources {
                player_id: 9999,
                wood: None,
                biomass: None,
                credits: None,
            })
            .is_err());
    }

    #[test]
    fn director_set_god_mode() {
        let (mut w, pid) = world_with_human();
        w.apply_director(DirectorCommand::SetGodMode { player_id: pid })
            .unwrap();
        let eid = w.player(pid).and_then(|p| p.entity_id).unwrap();
        let e = w.entity(eid).unwrap();
        assert_eq!(e.max_hp, 50_000);
        assert_eq!(e.hp, 50_000);

        // Dead player: god mode force-respawns immediately (no timer wait).
        w.kill_sprout(eid, None, "test");
        assert!(w.player(pid).unwrap().entity_id.is_none());
        assert!(w.respawn_timers.contains_key(&pid));
        w.apply_director(DirectorCommand::SetGodMode { player_id: pid })
            .unwrap();
        let eid = w.player(pid).and_then(|p| p.entity_id).unwrap();
        let e = w.entity(eid).unwrap();
        assert_eq!((e.max_hp, e.hp), (50_000, 50_000));
        assert!(!w.respawn_timers.contains_key(&pid));

        // Unknown player is rejected.
        assert!(w
            .apply_director(DirectorCommand::SetGodMode { player_id: 9999 })
            .is_err());
    }

    #[test]
    fn director_set_combo() {
        let (mut w, pid) = world_with_human();
        w.apply_director(DirectorCommand::SetCombo {
            player_id: pid,
            rank: ComboRank::S,
        })
        .unwrap();
        assert_eq!(
            w.player(pid).unwrap().combo.rank(w.tick),
            Some(ComboRank::S)
        );
        assert!(w.pending_events.iter().any(|e| matches!(
            e,
            GameEventDto::ComboRankUp { rank, .. } if *rank == ComboRank::S
        )));

        // D/C stays invisible (casual invisibility, `02` §4.1.2): no badge,
        // no rank-up event.
        w.pending_events.clear();
        w.apply_director(DirectorCommand::SetCombo {
            player_id: pid,
            rank: ComboRank::D,
        })
        .unwrap();
        assert_eq!(w.player(pid).unwrap().combo.rank(w.tick), None);
        assert!(!w
            .pending_events
            .iter()
            .any(|e| matches!(e, GameEventDto::ComboRankUp { .. })));
    }

    #[test]
    fn director_set_and_force_climate() {
        let (mut w, _pid) = world_with_human();
        w.apply_director(DirectorCommand::SetClimate {
            carbon: 250.0,
            temperature: 18.0,
        })
        .unwrap();
        assert!((w.climate.carbon - 250.0).abs() < 1e-6);
        assert!((w.climate.temperature - 18.0).abs() < 1e-6);

        // ForceClimateEvent: band-center temperature; the natural
        // `update_event` resolves the event on the next tick.
        w.apply_director(DirectorCommand::ForceClimateEvent {
            event: ClimateEvent::AcidRain,
        })
        .unwrap();
        assert!((23.5..26.0).contains(&w.climate.temperature));
        w.step(&[]);
        assert_eq!(w.climate.active_event, ClimateEvent::AcidRain);
    }

    #[test]
    fn director_trigger_hybrid_offer() {
        let (mut w, pid) = world_with_human();
        w.apply_director(DirectorCommand::TriggerHybridOffer {
            player_id: pid,
            kind: HybridKind::StormWarden,
        })
        .unwrap();
        assert!(w
            .pending_hybrid_offers
            .contains(&(pid, HybridKind::StormWarden)));
        let eid = w.player(pid).and_then(|p| p.entity_id).unwrap();
        match &w.entity(eid).unwrap().body {
            EntityBody::Sprout {
                hybrid_offer_until, ..
            } => assert!(hybrid_offer_until.map(|u| u > w.tick).unwrap_or(false)),
            _ => panic!("expected a sprout body"),
        }
        // The offer is live: accepting via the normal path transforms.
        assert!(w.accept_hybrid_evo(pid, true));
        match &w.entity(eid).unwrap().body {
            EntityBody::Sprout { hybrid, .. } => {
                assert_eq!(*hybrid, Some(HybridKind::StormWarden))
            }
            _ => panic!("expected a sprout body"),
        }
        assert!(!w.pending_hybrid_offers.iter().any(|(p, _)| *p == pid));
    }

    #[test]
    fn director_advance_quest() {
        let (mut w, pid) = world_with_human();
        for stage in 1..=2 {
            w.apply_director(DirectorCommand::AdvanceQuest {
                player_id: pid,
                shrine: QuestShrineKind::AshKiln,
            })
            .unwrap();
            assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AshKiln), stage);
        }
        // The final advance performs the full stage-3 completion.
        w.apply_director(DirectorCommand::AdvanceQuest {
            player_id: pid,
            shrine: QuestShrineKind::AshKiln,
        })
        .unwrap();
        assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AshKiln), 3);
        assert!(w.player(pid).unwrap().blessings & QuestShrineKind::AshKiln.blessing_bit() != 0);
    }

    #[test]
    fn director_complete_quest() {
        let (mut w, pid) = world_with_human();
        w.apply_director(DirectorCommand::CompleteQuest {
            player_id: pid,
            shrine: QuestShrineKind::DrownedBell,
        })
        .unwrap();
        assert_eq!(w.quests.stage_of(pid, QuestShrineKind::DrownedBell), 3);
        let p = w.player(pid).unwrap();
        assert_eq!(p.xp, 600);
        assert!((p.credits - 180.0).abs() < 1e-6); // 100 start + 80 reward
        assert!(p.blessings & QuestShrineKind::DrownedBell.blessing_bit() != 0);
        assert!(w.pending_events.iter().any(|e| matches!(
            e,
            GameEventDto::QuestCompleted { quest, .. } if *quest == QuestShrineKind::DrownedBell
        )));
        // Double completion is rejected (rewards are granted once).
        assert!(w
            .apply_director(DirectorCommand::CompleteQuest {
                player_id: pid,
                shrine: QuestShrineKind::DrownedBell,
            })
            .is_err());
    }
    #[test]
    fn director_raise_thread() {
        let (mut w, _pid) = world_with_human();
        w.apply_director(DirectorCommand::RaiseThread {
            thread: 2,
            level: 9,
        })
        .unwrap();
        assert_eq!(
            w.quest_echo.resonance[2], 6,
            "levels clamp to the capstone band"
        );
        w.apply_director(DirectorCommand::RaiseThread {
            thread: 0,
            level: 3,
        })
        .unwrap();
        assert_eq!(w.quest_echo.resonance[0], 3);
        // Out-of-range thread index is rejected.
        assert!(w
            .apply_director(DirectorCommand::RaiseThread {
                thread: 6,
                level: 3,
            })
            .is_err());
    }

    /// Loop 5 (`09` Part III): `AdvanceRelicQuest` stages a relic quest,
    /// and stage 4 awakens through the canonical helper (relic equip +
    /// `AlmanacDiscovery` + `RelicProc`).
    #[test]
    fn director_advance_relic_quest() {
        let (mut w, pid) = world_with_human();
        // Stage advance: written to the per-player stage machine.
        w.apply_director(DirectorCommand::AdvanceRelicQuest {
            player_id: pid,
            relic: RelicId::LeshyCompass,
            stage: 2,
        })
        .unwrap();
        assert_eq!(w.relic_quests.per_player[&pid].compass_stage(), 2);
        // The terminal stage awakens: relic equipped + events emitted.
        w.apply_director(DirectorCommand::AdvanceRelicQuest {
            player_id: pid,
            relic: RelicId::LeshyCompass,
            stage: 4,
        })
        .unwrap();
        assert!(w.relic_quests.per_player[&pid].awakened(RelicId::LeshyCompass));
        let eid = w.player(pid).unwrap().entity_id.unwrap();
        let has = w
            .entity(eid)
            .and_then(|e| match &e.body {
                EntityBody::Sprout { relic_frame, .. } => Some(relic_frame.relic),
                _ => None,
            })
            .flatten()
            == Some(RelicId::LeshyCompass);
        assert!(has, "awakening equips the relic");
        let events = w.step(&[]).events;
        assert!(events.iter().any(|e| matches!(e,
            GameEventDto::AlmanacDiscovery { entry_id, .. } if entry_id == "relic_03")));
        assert!(events.iter().any(|e| matches!(e,
            GameEventDto::RelicProc { relic, .. } if *relic == RelicId::LeshyCompass)));
        // An unknown player is rejected.
        assert!(w
            .apply_director(DirectorCommand::AdvanceRelicQuest {
                player_id: 9999,
                relic: RelicId::LeshyCompass,
                stage: 1,
            })
            .is_err());
    }

    /// Loop 7 (`09` Part III): `AdvanceRelicQuest` stages and awakens the
    /// Loop-7 relics (relic_09..12) through the same path.
    #[test]
    fn director_advance_relic_quest_loop7() {
        let (mut w, pid) = world_with_human();
        // Stage advance: the per-player stage machine (stage 1 writes
        // without awakening).
        for relic in [
            RelicId::SingingBirchBark,
            RelicId::UpsideDownAcorn,
            RelicId::LightningJar,
            RelicId::VodyanoyMirror,
        ] {
            w.apply_director(DirectorCommand::AdvanceRelicQuest {
                player_id: pid,
                relic,
                stage: 1,
            })
            .unwrap();
            assert!(!w.relic_quests.per_player[&pid].awakened(relic));
        }
        // The terminal awakenings: relic equip + events.
        for relic in [
            RelicId::SingingBirchBark,
            RelicId::UpsideDownAcorn,
            RelicId::LightningJar,
            RelicId::VodyanoyMirror,
        ] {
            w.apply_director(DirectorCommand::AdvanceRelicQuest {
                player_id: pid,
                relic,
                stage: 255,
            })
            .unwrap();
            assert!(w.relic_quests.per_player[&pid].awakened(relic));
        }
        let events = w.step(&[]).events;
        for entry in ["relic_09", "relic_10", "relic_11", "relic_12"] {
            assert!(events.iter().any(|e| matches!(e,
                GameEventDto::AlmanacDiscovery { entry_id, .. } if entry_id == entry)));
        }
        // Awakening swaps the 1-slot: the last awakened relic is held.
        let eid = w.player(pid).unwrap().entity_id.unwrap();
        let held = w
            .entity(eid)
            .and_then(|e| match &e.body {
                EntityBody::Sprout { relic_frame, .. } => relic_frame.relic,
                _ => None,
            });
        assert!(held.is_some());
    }

    /// Loop 8 (`09` Part III): `AdvanceRelicQuest` stages and awakens the
    /// Loop-8 relics (relic_13..16) through the same path.
    #[test]
    fn director_advance_relic_quest_loop8() {
        let (mut w, pid) = world_with_human();
        for relic in [
            RelicId::YagaStupa,
            RelicId::HearthDebt,
            RelicId::SilkRibbon,
            RelicId::MidnightFern,
        ] {
            w.apply_director(DirectorCommand::AdvanceRelicQuest {
                player_id: pid,
                relic,
                stage: 1,
            })
            .unwrap();
            assert!(!w.relic_quests.per_player[&pid].awakened(relic));
        }
        for relic in [
            RelicId::YagaStupa,
            RelicId::HearthDebt,
            RelicId::SilkRibbon,
            RelicId::MidnightFern,
        ] {
            w.apply_director(DirectorCommand::AdvanceRelicQuest {
                player_id: pid,
                relic,
                stage: 255,
            })
            .unwrap();
            assert!(w.relic_quests.per_player[&pid].awakened(relic));
        }
        let events = w.step(&[]).events;
        for entry in ["relic_13", "relic_14", "relic_15", "relic_16"] {
            assert!(events.iter().any(|e| matches!(e,
                GameEventDto::AlmanacDiscovery { entry_id, .. } if entry_id == entry)));
        }
    }
}
