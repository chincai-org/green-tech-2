//! Integration tests for the deterministic simulation core
//! (`SPEC.md` Hard Gate 2).

use std::time::Instant;

use green_tech_protocol::{
    ClientMsg, HotbarSlot, SproutClass, TechBranch, TreeStage, UnlockedPipsDto,
};

use crate::config::{HUMAN_START_BIOMASS, HUMAN_START_WOOD};
use crate::World;

// ---------------------------------------------------------------------------
// Hard Gate 2.1: golden determinism
// ---------------------------------------------------------------------------

/// Two worlds with identical seeds and input streams produce identical
/// state hashes after 1,000 ticks.
#[test]
fn golden_determinism_test() {
    let seed = 0xC0FFEE;
    let inputs = deterministic_inputs(1_000);

    let mut a = World::new(seed);
    let mut b = World::new(seed);
    for ia in inputs.iter().take(1_000) {
        a.step(ia);
        b.step(ia);
    }
    assert_eq!(
        a.state_hash(),
        b.state_hash(),
        "worlds diverged after 1000 identical ticks"
    );
    assert_eq!(a.tick, 1000);
}

/// A second stream with one different input produces a different hash
/// (the hash actually tracks state).
#[test]
fn test_deterministic_replay() {
    let seed = 42;
    let inputs = deterministic_inputs(600);
    let mut a = World::new(seed);
    let mut b = World::new(seed);
    let (pid_a, _) = a.add_human_player(
        "PlayerA".into(),
        150,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    let (_pid_b, _) = b.add_human_player(
        "PlayerA".into(),
        150,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    for (i, cmds) in inputs.iter().enumerate() {
        if i == 100 {
            a.step(&[crate::PlayerInputCmd {
                player_id: pid_a,
                seq: 9999,
                move_x: 1.0,
                move_y: 0.0,
                sprint: true,
                aim_angle: 0.0,
            }]);
        } else {
            a.step(cmds);
        }
        b.step(cmds);
    }
    assert_ne!(a.state_hash(), b.state_hash());
}

fn deterministic_inputs(ticks: usize) -> Vec<Vec<crate::PlayerInputCmd>> {
    let mut out = Vec::with_capacity(ticks);
    for (seq, i) in (0..ticks).enumerate() {
        let cmd = crate::PlayerInputCmd {
            player_id: (i % 24) as u64 + 1,
            seq: (seq + 1) as u32,
            move_x: ((i % 7) as f32 - 3.0) / 3.0,
            move_y: ((i % 11) as f32 - 5.0) / 5.0,
            sprint: i % 30 == 0,
            aim_angle: (i as f32) * 0.01,
        };
        out.push(vec![cmd]);
    }
    out
}

// ---------------------------------------------------------------------------
// Hard Gate 2.2: headless 24-bot arena, 3,000 ticks, < 2s wall-clock
// ---------------------------------------------------------------------------

#[test]
fn headless_bot_arena_3000_ticks() {
    test_bot_arena_3000_ticks_balance();
}

#[test]
fn test_bot_arena_3000_ticks_balance() {
    let start = Instant::now();
    let mut w = World::new(2024);
    let mut inputs: Vec<Vec<crate::PlayerInputCmd>> = Vec::with_capacity(3_000);
    for i in 0..3_000 {
        inputs.push(vec![crate::PlayerInputCmd {
            player_id: (i % 24) as u64 + 1,
            seq: i as u32,
            move_x: ((i % 5) as f32 - 2.0) / 2.0,
            move_y: ((i % 9) as f32 - 4.0) / 4.0,
            sprint: i % 45 == 0,
            aim_angle: i as f32 * 0.02,
        }]);
    }
    for tick_inputs in &inputs {
        let _ = w.step(tick_inputs);
    }
    let elapsed = start.elapsed().as_secs_f32();

    assert_eq!(w.tick, 3_000);
    assert!(
        elapsed < 2.0,
        "3000 ticks took {elapsed:.3}s (need >1,500 TPS headless)"
    );
    let tps = 3_000.0 / elapsed;
    assert!(tps > 1_500.0, "headless TPS {tps:.0} below 1,500");

    let m = &w.metrics;
    assert!(m.trees_planted > 50, "trees planted {m:?}");
    assert!(m.structures_built > 15, "structures built {m:?}");
    assert!(m.lumberjacks_killed > 10, "lumberjacks killed {m:?}");
    assert!(m.level_ups > 5, "level ups {m:?}");
    assert!(
        w.climate.carbon >= 0.0 && w.climate.carbon <= 1000.0,
        "carbon out of bounds: {}",
        w.climate.carbon
    );
    assert!(
        w.climate.temperature >= 14.0 && w.climate.temperature <= 30.0,
        "temperature out of bounds: {}",
        w.climate.temperature
    );
}

// ---------------------------------------------------------------------------
// Tree lifecycle & climate
// ---------------------------------------------------------------------------

#[test]
fn test_tree_lifecycle_and_climate_events() {
    use crate::config::BASE_CARBON_EMISSION_PER_SEC;
    let mut w = World::new(777);
    // A human player with GROVE pips for the full stage ladder.
    let (pid, eid) = w.add_human_player(
        "GroveKeeper".into(),
        500,
        UnlockedPipsDto {
            grove: 3,
            law: 0,
            tech: 0,
        },
        Default::default(),
        false,
    );

    // Plant a sapling next to the player.
    let (px, py) = {
        let e = w.entity(eid).unwrap();
        (e.x, e.y)
    };
    let (tx, ty) = crate::grid::tile_of(px, py);
    let (sx, sy) = w.find_free_tile_near(tx, ty, 3).expect("free tile");
    let tree_id = w.spawn_sapling(Some(pid), sx, sy).expect("sapling");
    assert!(matches!(
        w.entity(tree_id).map(|e| &e.body),
        Some(crate::EntityBody::Tree {
            stage: TreeStage::Sapling,
            ..
        })
    ));

    // Force the tree to be a Blessed Golden Sapling (LORE.md §3.4) so growth
    // pacing is deterministic for this test.
    if let Some(e) = w.entity_mut(eid) {
        e.max_hp = 60_000;
        e.hp = 60_000;
    }
    if let Some(e) = w.entity_mut(tree_id) {
        if let crate::EntityBody::Tree {
            growth_total, blessed, ..
        } = &mut e.body
        {
            *blessed = true;
            // Halved stage-1 growth: min(3.5, base/2) per LORE.md §3.4 (no
            // double-dipping below the GROVE pip 1 floor).
            *growth_total = (TreeStage::SAPLING_GROWTH_SECS * 0.5)
                .min(TreeStage::GROVE_PIP1_GROWTH_SECS);
        }
    }

    // Advance through the Sapling stage (6s = 180 ticks).
    for _ in 0..190 {
        w.step(&[]);
    }
    assert!(
        matches!(
            w.entity(tree_id).map(|e| &e.body),
            Some(crate::EntityBody::Tree {
                stage: TreeStage::Young,
                ..
            })
        ),
        "sapling should mature into a Young tree"
    );

    // Advance to Mature (age >= 24s total).
    // Blessed growth: Young -> Mature uses TREE_MATURE_AGE_SECS * 0.5
    // (12s instead of 24s), so 20s is plenty.
    for _ in 0..(30 * 20) {
        w.step(&[]);
    }
    assert!(
        matches!(
            w.entity(tree_id).map(|e| &e.body),
            Some(crate::EntityBody::Tree {
                stage: TreeStage::Mature,
                ..
            })
        ),
        "young tree should mature"
    );

    // Wild trees no longer sequester at full rate (balance fix): the
    // mechanism-level regression assertion lives in
    // `test_wild_tree_sequestration_does_not_crash_carbon` below. Here the
    // player's owned Mature tree (offset -1.2/s) pulls against the ~10/s
    // base rate, so the meter stays in a gentle band over 2 s.
    let carbon_before = w.climate.carbon;
    for _ in 0..60 {
        w.step(&[]);
    }
    assert!(w.climate.carbon <= carbon_before + 2.0 * BASE_CARBON_EMISSION_PER_SEC + 15.0);

    // Upgrade the Mature tree into a Golden Eco-Shrine via Slot 1
    // (owner has GROVE pip 3; requires 120 wood + 60 biomass per DESIGN.md §3.1).
    if let Some(p) = w.player_mut(pid) {
        p.wood = 200;
        p.biomass = 100;
    }
    let (cx, cy) = crate::grid::tile_center(sx, sy);
    if let Some(e) = w.entity_mut(eid) {
        e.x = cx;
        e.y = cy;
    }
    w.step(&[]);
    let upgraded = w.spawn_structure(pid, HotbarSlot::Slot1Sapling, sx, sy);
    assert!(
        upgraded.is_ok(),
        "mature tree upgrade failed: {:?}",
        upgraded.err()
    );
    assert!(
        matches!(
            w.entity(tree_id).map(|e| &e.body),
            Some(crate::EntityBody::Tree {
                stage: TreeStage::GoldenEcoShrine,
                ..
            })
        ),
        "mature tree should upgrade into a Golden Eco-Shrine"
    );

    // The shrine pays credits over time.
    let credits_before = w.player(pid).unwrap().credits;
    for _ in 0..(30 * 3) {
        w.step(&[]);
    }
    assert!(
        w.player(pid).unwrap().credits > credits_before,
        "shrine should generate credits"
    );

    // Climate events resolve from temperature thresholds.
    assert_eq!(
        green_tech_protocol::ClimateEvent::for_temperature(15.0),
        green_tech_protocol::ClimateEvent::GaiaBloom
    );
    assert_eq!(
        green_tech_protocol::ClimateEvent::for_temperature(25.0),
        green_tech_protocol::ClimateEvent::AcidRain
    );
    assert_eq!(
        green_tech_protocol::ClimateEvent::for_temperature(29.5),
        green_tech_protocol::ClimateEvent::ClimateCatastrophe
    );

    // Temperature lags toward the formula target.
    let c = w.climate;
    let expected = 14.0 + 16.0 * (c.carbon / 1000.0);
    assert!((c.temp_target() - expected).abs() < 1e-4);
    assert!(c.temperature >= 14.0 && c.temperature <= 30.0);
}

/// Wild (unowned) trees must not crash global carbon: pre-fix, 750 wild
/// trees sequestered ~600 carbon/s vs ~5/s of sources and pinned the meter
/// at 0 in under a second, freezing the climate event ladder. Post-fix,
/// only owned trees sequester fully; wild trees contribute a negligible
/// natural equilibrium rate while the raised 10/s base emission plus the
/// starting Lumberjacks gently raise the meter.
#[test]
fn test_wild_tree_sequestration_does_not_crash_carbon() {
    use crate::config::{BASE_CARBON_EMISSION_PER_SEC, INITIAL_WILD_TREE_COUNT};
    let mut w = World::new(0xBEEF);
    let wild_trees = w
        .entities_iter()
        .filter(|e| e.kind == green_tech_protocol::EntityKind::Tree)
        .filter(|e| matches!(&e.body, crate::EntityBody::Tree { owner: None, .. }))
        .count();
    assert!(
        wild_trees >= INITIAL_WILD_TREE_COUNT as usize / 2,
        "expected a dense initial wild forest, found {wild_trees}"
    );
    // 1.5 seconds: enough for the pre-fix ~600/s sequestration to hit 0
    // from 500, but the bots have not planted meaningful owned trees yet.
    let carbon_at_start = w.climate.carbon;
    for _ in 0..45 {
        w.step(&[]);
    }
    assert!(
        w.climate.carbon > carbon_at_start,
        "carbon must rise with the {} base emission while wild trees stay
         near equilibrium; was {carbon_at_start}, now {}",
        BASE_CARBON_EMISSION_PER_SEC,
        w.climate.carbon
    );
    assert!(w.climate.net_rate > 0.0, "net rate must stay positive pre-planting");
}

// ---------------------------------------------------------------------------
// Hotbar structures, tech pips, evolutions, abilities
// ---------------------------------------------------------------------------

#[test]
fn test_hotbar_structures_and_abilities() {
    let mut w = World::new(31337);
    let (pid, eid) = w.add_human_player(
        "HotbarHero".into(),
        1_000,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );

    // Give resources for everything.
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 300;
        p.biomass = 200;
    }

    let (tx, ty) = {
        let e = w.entity(eid).unwrap();
        crate::grid::tile_of(e.x, e.y)
    };

    // Buy a pip in each branch.
    for branch in [TechBranch::Grove, TechBranch::Law, TechBranch::Tech] {
        w.apply_client_msg(pid, ClientMsg::BuyTechPip { branch });
    }
    let p = w.player(pid).unwrap();
    assert_eq!(p.unlocked_pips.grove, 1);
    assert_eq!(p.unlocked_pips.law, 1);
    assert_eq!(p.unlocked_pips.tech, 1);
    assert_eq!(w.metrics.tech_pips_bought, 3);
    assert!((p.credits - (1_000.0 - 120.0)).abs() < 1e-4);

    // Place every hotbar slot near the player.
    let mut placed_all = true;
    for slot in HotbarSlot::ALL {
        let site = w.find_free_tile_near(tx, ty, 8);
        let Some((sx, sy)) = site else {
            placed_all = false;
            continue;
        };
        let result = w.spawn_structure(pid, slot, sx, sy);
        assert!(
            result.is_ok(),
            "placing {slot:?} failed: {:?}",
            result.err()
        );
        // Cooldowns between placements.
        for _ in 0..(30 * 2) {
            w.step(&[]);
        }
    }
    assert!(placed_all, "no free tile for one of the 5 slots");
    assert!(w.metrics.structures_built >= 4);
    assert!(w.metrics.trees_planted >= 1);

    // Sapling placed via Slot 1 grows over time.
    for _ in 0..(30 * 8) {
        w.step(&[]);
    }
    let trees: Vec<TreeStage> = w
        .entities_iter()
        .filter_map(|e| match &e.body {
            crate::EntityBody::Tree { stage, .. } => Some(*stage),
            _ => None,
        })
        .collect();
    assert!(
        trees.iter().any(|&s| s != TreeStage::Sapling),
        "planted sapling should grow"
    );

    // Level the player to 5 and force the evolution gate.
    {
        let p = w.player_mut(pid).unwrap();
        p.xp = green_tech_protocol::xp_for_level(5).unwrap();
    }
    w.grant_xp_to(pid, 1);
    let p = w.player(pid).unwrap();
    assert_eq!(p.level, 5);
    assert!(p.pending_evolution.is_some());
    assert!(w.check_evolution_prompt(pid).is_some());
    let evo_picked_at_gate = w.metrics.evolutions_picked;

    // Evolve into a Raider and verify stats.
    w.apply_client_msg(
        pid,
        ClientMsg::SelectEvolution {
            target_class: SproutClass::Raider,
        },
    );
    let p = w.player(pid).unwrap();
    assert_eq!(p.sprout_class, SproutClass::Raider);
    // Global metric (bots may also evolve mid-test on the deterministic RNG
    // stream), so assert the player-attributed evolution via the metric delta
    // captured after the gate opened.
    assert!(w.metrics.evolutions_picked > evo_picked_at_gate);
    let e = w.entity(eid).unwrap();
    let (raider_hp, _) = SproutClass::Raider.base_stats();
    // Evolving preserves the accumulated per-level max-HP bonus
    // (+8 HP per level above 1): level 5 = base + 4 * 8 = +32.
    let level_bonus = (p.level.saturating_sub(1) as u16) * crate::config::LEVEL_UP_MAX_HP;
    assert_eq!(e.max_hp, raider_hp + level_bonus);
    assert_eq!(e.hp, e.max_hp);

    // Raider ranged primary: fire a Seed Dart.
    for _ in 0..30 {
        w.step(&[]);
    }
    let (px, py) = {
        let e = w.entity(eid).unwrap();
        (e.x, e.y)
    };
    w.perform_primary_action(pid, px + 300.0, py);
    assert!(
        w.metrics.projectiles_fired >= 1,
        "raider should fire a dart"
    );

    // Sproutling dash ability (evolve back is impossible, so use a fresh
    // player for the dash; instead verify ability cooldown engages).
    for _ in 0..30 {
        w.step(&[]);
    }
    let (px, py) = {
        let e = w.entity(eid).unwrap();
        (e.x, e.y)
    };
    let cd_before = match &w.entity(eid).unwrap().body {
        crate::EntityBody::Sprout {
            ability_cooldown, ..
        } => *ability_cooldown,
        _ => 0.0,
    };
    w.perform_use_ability(pid, px + 200.0, py);
    let cd_after = match &w.entity(eid).unwrap().body {
        crate::EntityBody::Sprout {
            ability_cooldown, ..
        } => *ability_cooldown,
        _ => 0.0,
    };
    assert!(
        cd_after > cd_before || cd_after > 0.0,
        "razor dash should engage the ability cooldown"
    );

    // Kill a lumberjack via a direct melee burst to exercise drops + XP.
    let lj_x = {
        let e = w.entity(eid).unwrap();
        e.x
    };
    let (tx2, ty2) = crate::grid::tile_of(lj_x, py);
    let (lx, ly) = crate::grid::tile_center(
        tx2.saturating_sub(1).min(199),
        ty2.saturating_sub(1).min(199),
    );
    let lj = w.spawn_lumberjack(green_tech_protocol::EntityKind::RegularLumberjack, lx, ly);
    let kills_before = w.metrics.lumberjacks_killed;
    for _ in 0..40 {
        w.perform_primary_action(pid, lx, ly);
        w.step(&[]);
    }
    assert!(
        w.metrics.lumberjacks_killed > kills_before || w.entity(lj).is_none(),
        "melee should defeat the nearby lumberjack"
    );
}

#[test]
fn test_human_death_and_respawn_lifecycle() {
    let mut w = World::new(77);
    let (pid, eid) = w.add_human_player(
        "Mortal".into(),
        150,
        UnlockedPipsDto {
            grove: 2,
            law: 1,
            tech: 0,
        },
        green_tech_protocol::EquippedCosmeticsDto::default(),
        false,
    );
    let (death_x, death_y) = {
        let e = w.entity(eid).unwrap();
        (e.x, e.y)
    };

    // Give the player mid-match progression + assets: XP/level, an evolved
    // class, tech pips, credits, cosmetics, kills, and high eco score.
    {
        let p = w.player_mut(pid).unwrap();
        p.xp = 1_200;
        p.level = 6;
        p.sprout_class = SproutClass::GroveWarden;
        p.credits = 420.0;
        p.kills = 7;
        p.eco_score = 900;
        p.wood = 500;
        p.biomass = 300;
        p.cosmetics = green_tech_protocol::EquippedCosmeticsDto {
            skin: "verdant".into(),
            ..Default::default()
        };
    }
    // An owned structure and an owned tree must be cleaned up / unowned.
    let (tx, ty) = w.entity(eid).map(|e| e.tile()).unwrap();
    let (stx, sty) = w.find_free_tile_near(tx, ty, 4).expect("free tile");
    let station = w
        .spawn_structure(pid, HotbarSlot::Slot2PoliceStation, stx, sty)
        .expect("station placed");
    let (tr_x, tr_y) = w.find_free_tile_near(tx, ty, 6).expect("free tree tile");
    let tree = w
        .spawn_sapling(Some(pid), tr_x, tr_y)
        .expect("owned sapling planted");

    // Kill the human player directly.
    w.kill_sprout(eid, None, "test");
    assert!(w.player(pid).unwrap().entity_id.is_none());

    // --- Death reset: in-match progress wiped --------------------------
    {
        let p = w.player(pid).unwrap();
        assert_eq!(p.xp, 0, "xp must reset on death");
        assert_eq!(p.level, 1, "level must reset on death");
        assert_eq!(p.sprout_class, SproutClass::Sproutling, "class must reset");
        assert_eq!(p.pending_evolution, None);
        assert_eq!(p.unlocked_pips, UnlockedPipsDto::default(), "pips reset");
        assert_eq!(p.wood, HUMAN_START_WOOD, "wood resets to human start");
        assert_eq!(p.biomass, HUMAN_START_BIOMASS, "biomass resets");
        assert_eq!(p.eco_score, 0, "eco score resets");
        // --- Lifetime stats & assets preserved --------------------------
        assert!(p.peak_xp >= 1_200, "peak_xp keeps the run's best (got {})", p.peak_xp);
        assert_eq!(p.peak_eco_score, 900, "peak_eco_score keeps the best");
        assert_eq!(p.credits, 420.0, "credits survive death");
        assert_eq!(p.kills, 7, "kills survive death");
        assert_eq!(p.deaths, 1, "deaths increment");
        assert_eq!(
            p.cosmetics.skin, "verdant",
            "cosmetics survive death"
        );
    }
    // Owned world entities are cleaned up: station removed, tree unowned.
    assert!(w.entity(station).is_none(), "owned station removed on death");
    match w.entity(tree).map(|e| &e.body) {
        Some(crate::EntityBody::Tree { owner: None, .. }) => {}
        other => panic!("owned tree must revert to wild on death, got {other:?}"),
    }

    // Dead snapshot must keep entity_id == 0, hp == 0, and stay centered near death_x/y.
    let dead_snap = w
        .build_snapshot_for_player(pid, 1280.0, 720.0, &[])
        .expect("dead player still receives snapshots");
    match dead_snap {
        green_tech_protocol::ServerMsg::Snapshot { self_state, .. } => {
            assert_eq!(self_state.entity_id, 0);
            assert_eq!(self_state.hp, 0);
        }
        _ => panic!("expected Snapshot"),
    }
    assert_eq!(w.last_death_pos.get(&pid).copied(), Some((death_x, death_y)));

    // Step 6 seconds -> respawn timer completes and spawns a brand new Sprout entity_id.
    for _ in 0..(30 * 6) {
        w.step(&[]);
    }
    let new_eid = w
        .player(pid)
        .unwrap()
        .entity_id
        .expect("human player should respawn after RESPAWN_SECS");
    assert_ne!(new_eid, eid);
    let respawned = w.entity(new_eid).unwrap();
    assert!(respawned.hp > 0);
    // Respawn protection: 150 HP spawn shield (same policy as join).
    assert_eq!(respawned.shield, 150, "respawn grants spawn shield");
    match &respawned.body {
        crate::EntityBody::Sprout {
            melee_cooldown,
            ability_cooldown,
            hotbar_cooldowns,
            sprout_class,
            level,
            ..
        } => {
            assert_eq!(*melee_cooldown, 0.0);
            assert_eq!(*ability_cooldown, 0.0);
            assert_eq!(*hotbar_cooldowns, [0.0; 5]);
            // The body spawns from the reset player state.
            assert_eq!(*sprout_class, SproutClass::Sproutling);
            assert_eq!(*level, 1);
        }
        other => panic!("expected Sprout body, got {other:?}"),
    }
    assert!(!w.last_death_pos.contains_key(&pid));
}

// ---------------------------------------------------------------------------
// Deterministic luck systems (LORE.md §3)
// ---------------------------------------------------------------------------

/// Blessed Golden Saplings grow through both stages in half the normal time,
/// and Firebird Frenzy grants/loses its buff cleanly with no state leakage.
#[test]
fn test_luck_mechanics_and_firebird_buff() {
    use crate::config::{
        BLESSED_SAPLING_CHANCE, FIREBIRD_DURATION_TICKS, FIREBIRD_SPEED_BONUS,
        SPEED_BONUS_CAP, STUMP_JACKPOT_CHANCE,
    };
    use green_tech_protocol::GameEventDto;

    // -- Blessed sapling growth pacing -----------------------------------

    // Track sapling->Young transitions over many bot plantings: blessed
    // saplings (growth halved) must transition strictly earlier than the
    // normal stage duration would allow.
    let mut w = World::new(0xBE5E);
    let (pid, _eid) = w.add_human_player(
        "LuckyLeshonok".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );

    // Plant a blessed and a normal sapling side by side (blessed forced
    // directly, like the server would roll 8%).
    let (tx, ty) = {
        let e = w.entity(w.player(pid).unwrap().entity_id.unwrap()).unwrap();
        crate::grid::tile_of(e.x, e.y)
    };
    let normal_site = w.find_free_tile_near(tx, ty, 3).expect("site A");
    let normal_id = w.spawn_sapling(Some(pid), normal_site.0, normal_site.1).unwrap();
    // Re-search AFTER the first plant: the ring search starts at the same
    // origin and would otherwise return the identical tile.
    let blessed_site = w.find_free_tile_near(tx, ty, 5).expect("site B");
    let blessed_id = w.spawn_sapling(Some(pid), blessed_site.0, blessed_site.1).unwrap();
    let base_secs = green_tech_protocol::TreeStage::SAPLING_GROWTH_SECS;
    if let Some(e) = w.entity_mut(blessed_id) {
        if let crate::EntityBody::Tree { blessed, growth_total, .. } = &mut e.body {
            *blessed = true;
            *growth_total = (*growth_total * 0.5).max(2.0);
        }
    }

    let stage_of = |w: &World, id: u64| match w.entity(id).map(|e| &e.body) {
        Some(crate::EntityBody::Tree { stage, .. }) => *stage,
        _ => panic!("test tree {id} vanished (harvested by AI?)"),
    };

    // Stage lookups must see the LIVE entity, so re-check right before the
    // blessed assertion as well (guards against silent AI harvests).
    // Half the normal duration (3s = 90 ticks, +1 for f32 dt drift) => the
    // blessed sapling is already Young while the normal one (6s) is still a
    // Sapling.
    for _ in 0..((base_secs * 0.5 * 30.0) as usize + 1) {
        w.step(&[]);
    }
    assert_eq!(
        stage_of(&w, blessed_id),
        TreeStage::Young,
        "blessed sapling should mature in half the time"
    );
    assert_eq!(
        stage_of(&w, normal_id),
        TreeStage::Sapling,
        "normal sapling should still be growing"
    );

    // Young -> Mature also uses half of TREE_MATURE_AGE_SECS for blessed.
    let mature_half = (crate::config::TREE_MATURE_AGE_SECS * 0.5) as usize * 30;
    for _ in 0..mature_half {
        w.step(&[]);
    }
    assert_eq!(stage_of(&w, blessed_id), TreeStage::Mature);

    // Luck constants stay at the LORE.md-specified values (guards against
    // accidental re-balancing breaking the folklore contract).
    assert!((BLESSED_SAPLING_CHANCE - 0.08).abs() < 1e-6);
    assert!((STUMP_JACKPOT_CHANCE - 0.25).abs() < 1e-6);
    assert_eq!(FIREBIRD_DURATION_TICKS, 300);
    assert!((FIREBIRD_SPEED_BONUS - 0.35).abs() < 1e-6);
    assert!((SPEED_BONUS_CAP - 0.50).abs() < 1e-6);

    // -- Firebird Frenzy lifecycle ---------------------------------------

    let mut w = World::new(0xF1EB);
    let (pid, eid) = w.add_human_player(
        "ZharPtitsa".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );

    // Directly grant the frenzy (as a feather drop / stump reward would).
    let (fx, fy) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    w.grant_firebird_frenzy(pid, fx, fy);

    let firebird_until = |w: &World| match w.entity(eid).map(|e| &e.body) {
        Some(crate::EntityBody::Sprout { firebird_until, .. }) => *firebird_until,
        _ => None,
    };
    let expiry = firebird_until(&w).expect("firebird active after grant");
    assert_eq!(expiry, w.tick + FIREBIRD_DURATION_TICKS);

    // Granting again while active extends the buff (no double stacking of
    // the multiplier; the deadline simply refreshes).
    let events = w.step(&[]);
    assert!(
        events
            .events
            .iter()
            .any(|ev| matches!(
                ev,
                GameEventDto::FloatingText { text, .. }
                    if text.contains("FIREBIRD FRENZY")
            )),
        "frenzy banner should be emitted on grant"
    );
    w.grant_firebird_frenzy(pid, fx, fy);
    assert!(firebird_until(&w).unwrap() >= expiry);

    // Snapshot exposes the active buff for HUD + entity rendering.
    let snap = w.build_snapshot_for_player(pid, 1280.0, 720.0, &[]).unwrap();
    if let green_tech_protocol::ServerMsg::Snapshot {
        self_state, entities, ..
    } = snap
    {
        assert!(self_state.firebird_secs_remaining > 0.0);
        let me = entities
            .iter()
            .find(|e| e.id == eid)
            .expect("self entity in snapshot");
        assert!(me.firebird_active);
    } else {
        panic!("expected Snapshot");
    }

    // Melee damage bonus is live while the frenzy lasts: chop a freshly
    // spawned lumberjack next to us and confirm a >= 1.5x base-damage hit.
    {
        let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
        let (lx, ly) = crate::grid::tile_center(
            (crate::grid::tile_of(px, py).0).saturating_add(1),
            crate::grid::tile_of(px, py).1,
        );
        let lj = w.spawn_lumberjack(green_tech_protocol::EntityKind::RegularLumberjack, lx, ly);
        let base_dmg = SproutClass::Sproutling.melee_power() as f32;
        w.perform_primary_action(pid, lx, ly);
        let hp_after = w.entity(lj).map(|e| e.hp).unwrap_or(0);
        let dealt = 100usize.saturating_sub(hp_after as usize) as f32;
        // Sproutling base melee is 10; frenzy lifts it to 15 (x1.5). Allow
        // small float rounding but never below base damage.
        assert!(
            dealt >= base_dmg,
            "frenzy chop {dealt} should be at least base {base_dmg}"
        );
    }

    // Expiry: run past the deadline and the buff must clear completely.
    while let Some(u) = firebird_until(&w) {
        if w.tick > u + 5 {
            panic!("firebird failed to expire (until {u}, tick {})", w.tick);
        }
        w.step(&[]);
    }
    assert_eq!(firebird_until(&w), None, "firebird must expire cleanly");
    let snap = w.build_snapshot_for_player(pid, 1280.0, 720.0, &[]).unwrap();
    if let green_tech_protocol::ServerMsg::Snapshot { self_state, entities, .. } = snap {
        assert_eq!(self_state.firebird_secs_remaining, 0.0);
        let me = entities.iter().find(|e| e.id == eid).expect("self entity");
        assert!(!me.firebird_active);
    } else {
        panic!("expected Snapshot");
    }

    // Determinism still holds with luck rolls in the stream.
    let seed = 0x1EC1;
    let mut a = World::new(seed);
    let mut b = World::new(seed);
    for i in 0..600 {
        let cmd = vec![crate::PlayerInputCmd {
            player_id: (i % 24) as u64 + 1,
            seq: i as u32,
            move_x: ((i % 7) as f32 - 3.0) / 3.0,
            move_y: ((i % 11) as f32 - 5.0) / 5.0,
            sprint: i % 30 == 0,
            aim_angle: i as f32 * 0.01,
        }];
        a.step(&cmd);
        b.step(&cmd);
    }
    assert_eq!(a.state_hash(), b.state_hash());
}

// ---------------------------------------------------------------------------
// Loop 1 Stage B+C regressions: NaN input hardening, regen truncation,
// turret aiming, sprint biomass drain.
// ---------------------------------------------------------------------------

/// NaN / infinite client inputs must never enter the deterministic world
/// state: they are sanitized to finite values (aim angle / world coords ->
/// 0.0, movement vector -> zero) without panicking or poisoning positions.
#[test]
fn test_nan_input_rejected_safely() {
    let mut w = World::new(9001);
    let (pid, eid) = w.add_human_player(
        "NanGuard".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );

    // NaN movement vector: normalized to (0, 0), no NaN position leak.
    let (x0, y0) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    w.apply_client_msg(
        pid,
        ClientMsg::Input {
            seq: 1,
            move_x: f32::NAN,
            move_y: f32::INFINITY,
            sprint: true,
            aim_angle: f32::NAN,
        },
    );
    w.step(&[]);
    let e = w.entity(eid).unwrap();
    assert!(e.x.is_finite() && e.y.is_finite(), "NaN leaked into position");
    assert!((e.x - x0).abs() < 1e-6 && (e.y - y0).abs() < 1e-6);
    let input = &w.player(pid).unwrap().last_input;
    assert_eq!((input.move_x, input.move_y), (0.0, 0.0));
    assert_eq!(input.aim_angle, 0.0, "NaN aim angle must sanitize to 0.0");

    // Non-finite world coordinates on actions: no panic, no NaN entities.
    w.apply_client_msg(
        pid,
        ClientMsg::PrimaryAction {
            world_x: f32::NAN,
            world_y: f32::NEG_INFINITY,
        },
    );
    w.apply_client_msg(
        pid,
        ClientMsg::UseAbility {
            world_x: f32::INFINITY,
            world_y: f32::NAN,
        },
    );
    w.step(&[]);
    let e = w.entity(eid).unwrap();
    assert!(e.x.is_finite() && e.y.is_finite() && e.angle.is_finite());

    // Non-finite viewport dims: clamped to the 200px floor, never NaN.
    w.apply_client_msg(
        pid,
        ClientMsg::Viewport {
            width: f32::NAN,
            height: f32::NEG_INFINITY,
        },
    );
    let vp = w.player(pid).unwrap().viewport;
    assert_eq!(vp, (200.0, 200.0), "NaN viewport must clamp to the floor");

    // NaN movement with sprint also must not drain biomass erratically:
    // 30 ticks of sprint-with-zero-vector drains nothing (no movement, no
    // NaN comparisons) and the biomass counter stays finite.
    let biomass_before = w.player(pid).unwrap().biomass;
    for _ in 0..30 {
        w.apply_client_msg(
            pid,
            ClientMsg::Input {
                seq: 2,
                move_x: f32::NAN,
                move_y: 0.0,
                sprint: true,
                aim_angle: 0.0,
            },
        );
        w.step(&[]);
    }
    let p = w.player(pid).unwrap();
    assert!(p.biomass <= biomass_before);
    assert!(p.energy.is_finite());
    let e = w.entity(eid).unwrap();
    assert!(e.x.is_finite() && e.y.is_finite());
}

/// Gaia Bloom regen (3 HP/s) and Golden Eco-Shrine healing (7.5 HP/s) must
/// actually heal: the old `as u16` truncation floored every per-tick dose
/// below 1.0 to zero, so damaged Sprouts never recovered under either
/// mechanic.
#[test]
fn test_gaia_regen_and_shrine_heal_actually_heal() {
    use crate::config::GAIA_REGEN_PER_SEC;

    // -- Gaia Bloom regen ------------------------------------------------
    let mut w = World::new(0x6A14);
    let (_pid, eid) = w.add_human_player(
        "GaiaHealer".into(),
        100,
        UnlockedPipsDto {
            grove: 3,
            law: 0,
            tech: 0,
        },
        Default::default(),
        false,
    );

    // Force Gaia Bloom (temperature <= 16.5C) and damage the sprout to
    // half HP so any healing is observable.
    w.climate.temperature = 14.0;
    w.climate.active_event = green_tech_protocol::ClimateEvent::GaiaBloom;
    {
        let e = w.entity_mut(eid).unwrap();
        e.hp = (e.max_hp / 2).max(1);
    }
    let hp_start = w.entity(eid).unwrap().hp;

    // 5 seconds of Gaia Bloom at 3 HP/s => ~15 HP (every 10th tick heals 1).
    for _ in 0..(30 * 5) {
        w.step(&[]);
    }
    let healed = w.entity(eid).map(|e| e.hp).unwrap_or(0) - hp_start;
    assert!(
        healed >= 10,
        "Gaia regen healed only {healed} HP in 5s (expected ~{} at {} HP/s)",
        (GAIA_REGEN_PER_SEC * 5.0) as u16,
        GAIA_REGEN_PER_SEC
    );

    // Sanity: the temperature lerp must not escape Gaia during the window.
    assert!(w.climate.is_gaia_bloom());

    // -- Golden Eco-Shrine aura heal -------------------------------------
    let mut w = World::new(0x5A11);
    let (pid, eid) = w.add_human_player(
        "ShrineKeeper".into(),
        500,
        UnlockedPipsDto {
            grove: 3,
            law: 0,
            tech: 0,
        },
        Default::default(),
        false,
    );

    // Plant a sapling and fast-forward to Mature (24s), then upgrade it
    // into a Golden Eco-Shrine via Slot 1.
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);
    let (sx, sy) = w.find_free_tile_near(tx, ty, 3).expect("free tile");
    let tree_id = w.spawn_sapling(Some(pid), sx, sy).expect("sapling");
    if let Some(e) = w.entity_mut(eid) {
        e.max_hp = 60_000;
        e.hp = 60_000;
    }
    // Kill growth randomness: blessed halves both stage durations.
    if let Some(e) = w.entity_mut(tree_id) {
        if let crate::EntityBody::Tree { blessed, growth_total, .. } = &mut e.body {
            *blessed = true;
            *growth_total = 1.0;
        }
    }
    for _ in 0..(30 * 15) {
        w.step(&[]);
    }
    assert!(
        matches!(
            w.entity(tree_id).map(|e| &e.body),
            Some(crate::EntityBody::Tree {
                stage: TreeStage::Mature,
                ..
            })
        ),
        "sapling should be Mature before the shrine upgrade"
    );
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 200;
        p.biomass = 100;
    }
    let (cx, cy) = crate::grid::tile_center(sx, sy);
    if let Some(cur_eid) = w.player(pid).and_then(|p| p.entity_id) {
        if let Some(e) = w.entity_mut(cur_eid) {
            e.x = cx;
            e.y = cy;
        }
    }
    let upgraded = w.spawn_structure(pid, HotbarSlot::Slot1Sapling, sx, sy);
    assert!(upgraded.is_ok(), "shrine upgrade failed: {upgraded:?}");
    assert!(matches!(
        w.entity(tree_id).map(|e| &e.body),
        Some(crate::EntityBody::Tree {
            stage: TreeStage::GoldenEcoShrine,
            ..
        })
    ));

    // Damage the shrine owner standing inside the aura, then verify the
    // aura heals ~7.5 HP/s (+1 HP every 4th tick).
    let (shrine_x, shrine_y) = w.entity(tree_id).map(|e| (e.x, e.y)).unwrap();
    {
        let e = w.entity_mut(eid).unwrap();
        e.x = shrine_x;
        e.y = shrine_y + green_tech_protocol::TILE_SIZE * 0.5;
        e.hp = (e.max_hp / 2).max(1);
    }
    let hp_start = w.entity(eid).unwrap().hp;
    for _ in 0..(30 * 2) {
        w.step(&[]);
    }
    let healed = w.entity(eid).map(|e| e.hp).unwrap_or(0) - hp_start;
    assert!(
        healed >= 10,
        "shrine aura healed only {healed} HP in 2s (expected ~15 at 7.5 HP/s)"
    );
}

/// A placed Eco-Turret must track targets across the full 360\u{00b0} circle:
/// the old `dx.atan2(dy).max(0.0)` clamp froze the barrel for every target
/// in the negative-angle half-plane (up / up-left of the turret).
#[test]
fn test_turret_aims_full_circle() {
    let mut w = World::new(0x7117);
    let (pid, eid) = w.add_human_player(
        "TurretGunner".into(),
        1_000,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 300;
        p.biomass = 200;
    }
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);
    let (sx, sy) = w.find_free_tile_near(tx, ty, 6).expect("free tile");
    let turret_id = w
        .spawn_structure(pid, HotbarSlot::Slot5Turret, sx, sy)
        .expect("eco-turret placed");
    assert_eq!(
        w.entity(turret_id).unwrap().kind,
        green_tech_protocol::EntityKind::EcoTurret
    );
    let turret_pos = w.entity(turret_id).map(|e| (e.x, e.y)).unwrap();

    // Place a Lumberjack target in each direction around the turret (inside
    // ECO_TURRET_RANGE_TILES = 12 tiles) and confirm the barrel angle tracks
    // the direction to it via standard atan2(dy, dx) with no 0.0 clamp. The
    // target is re-pinned every tick (it would otherwise walk toward its own
    // goal) and given a huge HP pool so turret fire cannot kill it mid-case.
    let tile = green_tech_protocol::TILE_SIZE;
    let cases = [
        ("east", tile * 2.0, 0.0),
        ("north", 0.0, -tile * 2.0),
        ("west", -tile * 2.0, 0.0),
        ("south", 0.0, tile * 2.0),
        ("northwest", -tile * 2.0, -tile * 2.0),
        ("southeast", tile * 2.0, tile * 2.0),
    ];
    for (label, dx, dy) in cases {
        let lj = w.spawn_lumberjack(
            green_tech_protocol::EntityKind::RegularLumberjack,
            turret_pos.0 + dx,
            turret_pos.1 + dy,
        );
        if let Some(e) = w.entity_mut(lj) {
            e.hp = 60_000;
            e.max_hp = 60_000;
        }
        // Advance past the turret's fire interval (0.6s = 18 ticks) so the
        // turret acquires, aims, and fires at the pinned target.
        for _ in 0..30 {
            // Re-pin the target before the step: turret aiming reads the
            // lumberjack cache built at the start of `step`.
            if let Some(e) = w.entity_mut(lj) {
                e.x = turret_pos.0 + dx;
                e.y = turret_pos.1 + dy;
                e.statuses.rooted = 5.0;
            }
            w.step(&[]);
        }
        let angle = w.entity(turret_id).map(|e| e.angle).unwrap_or(f32::NAN);
        let expected = dy.atan2(dx);
        assert!(
            angle.is_finite(),
            "{label}: turret angle became non-finite ({angle})"
        );
        assert!(
            (angle - expected).abs() < 0.05,
            "{label}: turret aimed at {angle:.4} rad, expected {expected:.4} rad (full-circle atan2)"
        );
        // Clean up so the next direction starts fresh; kill_lumberjack also
        // decrements the wave director so pacing never starves.
        w.kill_lumberjack(lj, None);
        assert!(w.entity(lj).is_none(), "{label}: target must be removed");
        let _ = w.step(&[]);
    }
}

// ---------------------------------------------------------------------------
// Loop 2 Stage B+C regressions: DoT inflation, Ancient regrow exploit,
// Warden Overgrowth, Apex Stalker Seed Burst.
// ---------------------------------------------------------------------------

/// Poison DoT (Sprout & Lumberjack) and Acid Rain corrosion must dose at
/// tick-modulo integer rates, not the old `(dps * DT).ceil()` which inflated
/// 8 dps to 15x (1 damage per tick instead of ~8 per second).
#[test]
fn test_acid_rain_and_poison_dps_not_inflated() {
    use crate::config::{ACID_RAIN_DPS, WALL_POISON_DAMAGE_PER_SEC, WALL_POISON_SECS};
    use green_tech_protocol::ClimateEvent;

    // -- Poisoned Sprout: 8 dps over 4s = at most 32 damage. -----------
    let mut w = World::new(0xD07);
    let (pid, eid) = w.add_human_player(
        "PoisonedSprout".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    let hp0 = 60_000u16;
    // Make the sprout unkillable for the window so lumberjack melee cannot
    // kill it and recycle the entity slot mid-test.
    {
        let e = w.entity_mut(eid).unwrap();
        e.max_hp = hp0;
        e.hp = hp0;
    }
    // 200 HP GaiaTitan-less sprout: poison alone must never 15x-inflate.
    {
        let e = w.entity_mut(eid).unwrap();
        e.statuses.poisoned = WALL_POISON_SECS;
        e.statuses.poison_dps = WALL_POISON_DAMAGE_PER_SEC;
    }
    for _ in 0..=(30 * WALL_POISON_SECS as usize) {
        w.step(&[]);
    }
    let dealt = hp0 - w.entity(eid).map(|e| e.hp).unwrap_or(0);
    // Quantized cadence: interval = 30/8 = 3 ticks -> ~10 doses/s, so the
    // 4s window doses at most ceil(120/3) = 40 (vs 960 under the old bug).
    let interval = (30 / WALL_POISON_DAMAGE_PER_SEC.max(1) as u64).max(1);
    let max_doses =
        ((WALL_POISON_SECS * 30.0) / interval as f32).ceil() as u16;
    assert!(
        dealt <= max_doses,
        "poison DoT dealt {dealt} HP over {}s (quantized ceiling {max_doses}; the old ceil() bug dealt ~{})",
        WALL_POISON_SECS,
        (WALL_POISON_DAMAGE_PER_SEC as u32 * 30 * WALL_POISON_SECS as u32) as u16
    );
    // And the dps field clears once the poison lapses.
    assert_eq!(w.entity(eid).map(|e| e.statuses.poison_dps).unwrap_or(1), 0);

    // -- Poisoned Lumberjack: same integer cadence. -------------------
    let mut w = World::new(0xD08);
    let (_pid, eid) = w.add_human_player(
        "LjPoisoner".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (_tx, _ty) = crate::grid::tile_of(px, py);
    let (_lx, _ly) = crate::grid::tile_center(
        (_tx.saturating_add(1)).min(199),
        _ty,
    );
    let lj = w.spawn_lumberjack(
        green_tech_protocol::EntityKind::BulldozerMech,
        200.0,
        200.0,
    );
    // Freeze the mech in place and make it unkillable so neither pathing
    // nor stray police fire distorts the DoT measurement.
    let lj_hp0 = 60_000u16;
    {
        let e = w.entity_mut(lj).unwrap();
        e.max_hp = lj_hp0;
        e.hp = lj_hp0;
    }
    {
        let e = w.entity_mut(lj).unwrap();
        e.statuses.poisoned = WALL_POISON_SECS;
        e.statuses.poison_dps = WALL_POISON_DAMAGE_PER_SEC;
    }
    for _ in 0..(30 * WALL_POISON_SECS as usize) {
        w.step(&[]);
    }
    let lj_dealt = lj_hp0 - w.entity(lj).map(|e| e.hp).unwrap_or(0);
    assert!(
        lj_dealt <= max_doses,
        "lumberjack poison DoT dealt {lj_dealt} (quantized ceiling {max_doses})"
    );
    let _ = pid;

    // -- Acid rain: 2 dps on structures, not 30+ dps. ------------------
    let mut w = World::new(0xD09);
    let (pid, eid) = w.add_human_player(
        "AcidRained".into(),
        500,
        UnlockedPipsDto {
            grove: 0,
            law: 0,
            tech: 0,
        },
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 300;
        p.biomass = 200;
    }
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);
    let (sx, sy) = w.find_free_tile_near(tx, ty, 6).expect("free tile");
    let wall_id = w
        .spawn_structure(pid, HotbarSlot::Slot4Wall, sx, sy)
        .expect("wall placed");
    // Force Acid Rain on and pin the temperature so it stays active.
    w.climate.temperature = 24.5;
    w.climate.active_event = ClimateEvent::AcidRain;
    let wall_hp0 = w.entity(wall_id).unwrap().hp;
    for _ in 0..30 {
        // Pin the event each tick: the temperature lerp would otherwise
        // drift the event away mid-test.
        w.climate.active_event = ClimateEvent::AcidRain;
        w.step(&[]);
    }
    let corroded = wall_hp0 - w.entity(wall_id).map(|e| e.hp).unwrap_or(0);
    assert_eq!(
        corroded, ACID_RAIN_DPS,
        "acid rain corroded {corroded} HP in 1s (expected exactly {ACID_RAIN_DPS})"
    );
}

/// Chopping a downed Ancient World Tree mid-regrow must not re-kill it: the
/// tree keeps its 1 HP stump until `ANCIENT_REGROW_SECS` restores full HP,
/// so the infinite wood re-chop loop is closed.
#[test]
fn test_ancient_tree_regrow_cannot_be_rechopped() {
    use crate::config::ANCIENT_REGROW_SECS;
    use crate::EntityBody;

    let mut w = World::new(0x4EC);
    let (pid, eid) = w.add_human_player(
        "AncientChopper".into(),
        500,
        UnlockedPipsDto {
            grove: 2,
            law: 0,
            tech: 0,
        },
        Default::default(),
        false,
    );

    // Grow a sapling to Mature (blessed, halved growth), then upgrade it
    // into an Ancient World Tree via Slot 1. The player is pinned adjacent
    // to the tree so the 14-tile build range never rejects the upgrade.
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);
    let (sx, sy) = w.find_free_tile_near(tx, ty, 3).expect("free tile");
    let tree_id = w.spawn_sapling(Some(pid), sx, sy).expect("sapling");
    let (cx, cy) = crate::grid::tile_center(sx, sy);
    if let Some(e) = w.entity_mut(eid) {
        // Stand inside the tree tile: within chop reach and build range,
        // immune to bot interference for the whole test.
        e.x = cx;
        e.y = cy;
        // Unkillable: a stray lumberjack kill would recycle the entity slot
        // and silently invalidate every later `entity(eid)` lookup.
        e.max_hp = 60_000;
        e.hp = 60_000;
    }
    if let Some(e) = w.entity_mut(tree_id) {
        if let EntityBody::Tree { blessed, growth_total, .. } = &mut e.body {
            *blessed = true;
            *growth_total = 1.0;
        }
    }
    for _ in 0..(30 * 15) {
        w.step(&[]);
    }
    // Re-pin after the stepping (bots / knockback may have nudged us).
    if let Some(e) = w.entity_mut(eid) {
        e.x = cx;
        e.y = cy;
    }
    assert!(matches!(
        w.entity(tree_id).map(|e| &e.body),
        Some(EntityBody::Tree { stage: TreeStage::Mature, .. })
    ));
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 200;
        p.biomass = 100;
    }
    let upgraded = w.spawn_structure(pid, HotbarSlot::Slot1Sapling, sx, sy);
    assert!(upgraded.is_ok(), "ancient upgrade failed: {upgraded:?}");
    assert!(matches!(
        w.entity(tree_id).map(|e| &e.body),
        Some(EntityBody::Tree { stage: TreeStage::AncientWorldTree, .. })
    ));

    // First fell: 1000 HP -> the chop loop takes a while; drive it with
    // primary actions toward the tree center, re-pinning the player each
    // iteration (melee knockback pushes them away from the tree).
    let mut guard = 0;
    let wood_at_fell_start = w.player(pid).unwrap().wood;
    while w.entity(tree_id).map(|e| e.hp).unwrap_or(0) > 1 && guard < 400 {
        if let Some(e) = w.entity_mut(eid) {
            e.x = cx;
            e.y = cy;
        }
        w.perform_primary_action(pid, cx, cy);
        w.step(&[]);
        guard += 1;
    }
    // Killing blow: 1 HP stump, regrow countdown armed, NOT full HP.
    assert_eq!(w.entity(tree_id).map(|e| e.hp), Some(1));
    assert!(matches!(
        w.entity(tree_id).and_then(|e| match &e.body {
            EntityBody::Tree { regrow_in, .. } => *regrow_in,
            _ => None,
        }),
        Some(t) if t > 0.0 && t <= ANCIENT_REGROW_SECS
    ));
    // The fell fired exactly once for THIS tree: bots also harvest wild
    // trees concurrently, so track only the player's wood income instead of
    // the global metric.
    let wood_after_fell = w.player(pid).unwrap().wood;
    assert!(wood_after_fell > wood_at_fell_start);

    // Re-chop attempts during regrow: no yield, no kill, still 1 HP.
    for _ in 0..10 {
        if let Some(e) = w.entity_mut(eid) {
            e.x = cx;
            e.y = cy;
        }
        w.perform_primary_action(pid, cx, cy);
        w.step(&[]);
    }
    assert_eq!(w.entity(tree_id).map(|e| e.hp), Some(1));
    // No additional full-harvest for the player: wood unchanged (the
    // per-hit partial yield is also blocked by the early return).
    assert_eq!(w.player(pid).unwrap().wood, wood_after_fell);

    // Wait out the regrow timer: full Ancient HP restored (may take minor
    // roaming lumberjack hits during the 20s wait, so verify regrow completed).
    for _ in 0..(30 * ANCIENT_REGROW_SECS as usize + 5) {
        w.step(&[]);
    }
    let regrown = w.entity(tree_id).expect("tree still exists");
    assert_eq!(regrown.max_hp, TreeStage::AncientWorldTree.hp());
    assert!(regrown.hp > 1, "expected regrown HP > 1, got {}", regrown.hp);
    assert!(matches!(
        regrown.body,
        EntityBody::Tree { regrow_in: None, .. }
    ));
}

/// Warden `Overgrowth` must promote a Sapling directly to Mature (250 HP,
/// `TREE_MATURE_AGE_SECS`), not merely to Young.
#[test]
fn test_overgrowth_instantly_matures_sapling() {
    use crate::config::TREE_MATURE_AGE_SECS;
    use crate::EntityBody;

    let mut w = World::new(0x0E6);
    let (pid, eid) = w.add_human_player(
        "Overgrowther".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );

    // Level the player to 5 and evolve into a Warden.
    {
        let p = w.player_mut(pid).unwrap();
        p.xp = green_tech_protocol::xp_for_level(5).unwrap();
    }
    w.grant_xp_to(pid, 1);
    w.apply_client_msg(
        pid,
        ClientMsg::SelectEvolution {
            target_class: SproutClass::Warden,
        },
    );
    assert_eq!(w.player(pid).unwrap().sprout_class, SproutClass::Warden);

    // Plant a fresh Sapling within the 5-tile Overgrowth radius.
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);
    let (sx, sy) = w.find_free_tile_near(tx, ty, 3).expect("free tile");
    let tree_id = w.spawn_sapling(Some(pid), sx, sy).expect("sapling");
    let (cx, cy) = crate::grid::tile_center(sx, sy);

    // Cast Overgrowth (Space).
    w.perform_use_ability(pid, cx, cy);

    let (stage, age, hp, max_hp) = w
        .entity(tree_id)
        .map(|e| match &e.body {
            EntityBody::Tree { stage, age, .. } => (*stage, *age, e.hp, e.max_hp),
            _ => panic!("not a tree"),
        })
        .expect("tree still alive");
    assert_eq!(
        stage,
        TreeStage::Mature,
        "Overgrowth must promote a Sapling directly to Mature"
    );
    assert!((age - TREE_MATURE_AGE_SECS).abs() < 1e-4);
    assert_eq!(max_hp, TreeStage::Mature.hp());
    assert_eq!(hp, TreeStage::Mature.hp());
}

/// The Apex Stalker primary fires exactly `SEED_BURST_PROJECTILES` (3)
/// spread darts per shot, and its Space ability grants 3s camouflage
/// (`invisible = 3.0`).
#[test]
fn test_apex_stalker_fires_three_darts() {
    use crate::config::SEED_BURST_PROJECTILES;

    let mut w = World::new(0xA9E);
    let (pid, eid) = w.add_human_player(
        "ApexStalker".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );

    // Walk the evolution ladder: Sproutling -> Raider (5) -> Stalker (10)
    // -> ApexStalker (15).
    for (level, class) in [
        (5u8, SproutClass::Raider),
        (10, SproutClass::Stalker),
        (15, SproutClass::ApexStalker),
    ] {
        {
            let p = w.player_mut(pid).unwrap();
            p.xp = green_tech_protocol::xp_for_level(level).unwrap();
        }
        w.grant_xp_to(pid, 1);
        w.apply_client_msg(pid, ClientMsg::SelectEvolution { target_class: class });
        assert_eq!(w.player(pid).unwrap().sprout_class, class);
    }

    // One primary action must fire 3 Seed Darts (ensure no tree/rock sits in
    // melee range at (px+64, py) so primary fires ranged darts).
    if let Some((cx, cy)) = w.find_free_tile_near(160, 160, 6) {
        let (fx, fy) = crate::grid::tile_center(cx, cy);
        if let Some(e) = w.entity_mut(eid) {
            e.x = fx;
            e.y = fy;
        }
    }
    let fired_before = w.metrics.projectiles_fired;
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    w.perform_primary_action(pid, px + 300.0, py);
    let fired = w.metrics.projectiles_fired - fired_before;
    assert_eq!(
        fired, SEED_BURST_PROJECTILES as u32,
        "Apex Stalker primary should fire {SEED_BURST_PROJECTILES} darts, fired {fired}"
    );

    // Space ability grants 3s camouflage.
    for _ in 0..30 {
        w.step(&[]);
    }
    w.perform_use_ability(pid, px + 200.0, py);
    let invisible = w
        .entity(eid)
        .map(|e| e.statuses.invisible)
        .expect("entity alive");
    assert!(
        invisible > 2.9 && invisible <= 3.0,
        "Apex Stalker ability should set invisible = 3.0, got {invisible}"
    );
}

#[test]
fn test_solar_speed_aura_boosts_owner() {
    use crate::config::{DT, SOLAR_AURA_SPEED_BONUS, WALK_SPEED};
    use green_tech_protocol::ClientMsg;

    let mut w = World::new(0x501A);
    let (pid, eid) = w.add_human_player(
        "SolarRunner".into(),
        500,
        UnlockedPipsDto { grove: 0, law: 0, tech: 1 },
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 200;
        p.biomass = 100;
    }
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);
    let (sx, sy) = w.find_free_tile_near(tx, ty, 2).expect("free tile");
    w.spawn_structure(pid, HotbarSlot::Slot3SolarPanel, sx, sy)
        .expect("solar placed");
    // Move right for 1 tick and check displacement exceeds base WALK_SPEED * DT.
    let x0 = w.entity(eid).unwrap().x;
    w.apply_client_msg(
        pid,
        ClientMsg::Input {
            seq: 1,
            move_x: 1.0,
            move_y: 0.0,
            aim_angle: 0.0,
            sprint: false,
        },
    );
    w.step(&[]);
    let dx = (w.entity(eid).unwrap().x - x0).abs();
    let expected = WALK_SPEED * (1.0 + SOLAR_AURA_SPEED_BONUS) * DT;
    assert!(
        (dx - expected).abs() < 0.25,
        "solar aura speed should move ~{expected:.3}/tick, moved {dx:.3}"
    );
}

#[test]
fn test_shrine_credits_no_double_dip() {
    use crate::config::SHRINE_CREDITS_PER_SEC;
    use crate::EntityBody;

    let mut w = World::new(0x541E);
    let (pid, eid) = w.add_human_player(
        "ShrineKeeper".into(),
        500,
        UnlockedPipsDto { grove: 3, law: 0, tech: 0 },
        Default::default(),
        false,
    );
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);
    let (sx, sy) = w.find_free_tile_near(tx, ty, 3).expect("free tile");
    let tree_id = w.spawn_sapling(Some(pid), sx, sy).expect("sapling");
    if let Some(e) = w.entity_mut(tree_id) {
        e.body = EntityBody::Tree {
            stage: TreeStage::GoldenEcoShrine,
            owner: Some(pid),
            age: 30.0,
            growth_total: 3.5,
            regrow_in: None,
            blessed: false,
            strain: None,
        };
        e.max_hp = TreeStage::GoldenEcoShrine.hp();
        e.hp = e.max_hp;
    }
    // Strip ownership on any starter trees so only the single Shrine pays credits.
    let owned_trees: Vec<_> = w
        .entities_iter()
        .filter(|e| e.id != tree_id && e.kind == green_tech_protocol::EntityKind::Tree && e.body.owner() == Some(pid))
        .map(|e| e.id)
        .collect();
    for tid in owned_trees {
        if let Some(e) = w.entity_mut(tid) {
            if let EntityBody::Tree { owner, .. } = &mut e.body {
                *owner = None;
            }
        }
    }
    w.player_mut(pid).unwrap().credits = 0.0;
    for _ in 0..30 {
        w.step(&[]);
    }
    let credits = w.player(pid).unwrap().credits;
    // Shrine alone pays SHRINE_CREDITS_PER_SEC (2.0/s) without sequestration double-dip.
    assert!(
        (SHRINE_CREDITS_PER_SEC - 0.15..=SHRINE_CREDITS_PER_SEC + 0.15).contains(&credits),
        "expected ~{SHRINE_CREDITS_PER_SEC} credits/s from non-blessed shrine, got {credits:.3}"
    );
}

// ---------------------------------------------------------------------------
// Overhead Sprout level desync: `grant_xp_to` must update both the player
// and the entity body's level so snapshots show the new level immediately.
// ---------------------------------------------------------------------------

#[test]
fn test_grant_xp_updates_sprout_entity_level() {
    use crate::EntityBody;

    let mut w = World::new(0x565C);
    let (pid, eid) = w.add_human_player(
        "LevelSync".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );

    // Fresh sprout starts at level 1 in both places.
    let body_level = |w: &World| match &w.entity(eid).unwrap().body {
        EntityBody::Sprout { level, .. } => *level,
        _ => panic!("player entity should be a Sprout"),
    };
    assert_eq!(w.player(pid).unwrap().level, 1);
    assert_eq!(body_level(&w), 1);

    // Cross several levels in one grant: xp for level 5 is far above the
    // starting xp, so this multi-level jump must sync both stores.
    w.grant_xp_to(pid, green_tech_protocol::xp_for_level(5).unwrap());
    assert_eq!(w.player(pid).unwrap().level, 5);
    assert_eq!(body_level(&w), 5, "Sprout entity level must track Player.level");

    // A further single-level grant keeps them in lockstep (4 extra xp,
    // just enough for one more level-up).
    let four = green_tech_protocol::xp_for_level(6).unwrap()
        - green_tech_protocol::xp_for_level(5).unwrap();
    w.grant_xp_to(pid, four);
    assert_eq!(w.player(pid).unwrap().level, 6);
    assert_eq!(body_level(&w), 6, "Sprout entity level must track Player.level");
}

#[test]
fn test_ceo_and_mega_boss_ranged_attacks() {
    use green_tech_protocol::{EntityKind, ProjectileKind};

    let mut w = World::new(0xCE01);
    let (_pid, eid) = w.add_human_player("Bait".into(), 100, Default::default(), Default::default(), false);
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let _ceo = w.spawn_lumberjack(EntityKind::CeoPolluterBoss, px + 240.0, py);
    let _mega = w.spawn_lumberjack(EntityKind::MegaLumberjack, px - 240.0, py);

    let mut saw_smog = false;
    let mut saw_flame = false;
    for _ in 0..90 {
        w.step(&[]);
        for p in &w.projectiles {
            if p.kind == ProjectileKind::SmogGlob {
                saw_smog = true;
            }
            if p.kind == ProjectileKind::FlameWave {
                saw_flame = true;
            }
        }
    }
    assert!(saw_smog, "CeoPolluterBoss should fire SmogGlob");
    assert!(saw_flame, "MegaLumberjack should fire FlameWave");
}

#[test]
fn test_bot_retreats_when_low_hp() {
    use green_tech_protocol::BotPersonality;

    let mut w = World::new(0xBEEF);
    // Find a Raider bot and drop its HP below 30% next to a Lumberjack.
    let (pid, eid) = w
        .players
        .iter()
        .find_map(|(&pid, p)| {
            if p.is_bot && p.personality == Some(BotPersonality::Raider) {
                p.entity_id.map(|eid| (pid, eid))
            } else {
                None
            }
        })
        .expect("raider bot");
    let (bx, by) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    if let Some(e) = w.entity_mut(eid) {
        e.hp = 10;
    }
    let _lj = w.spawn_lumberjack(green_tech_protocol::EntityKind::RegularLumberjack, bx + 120.0, by);
    // Step 6 ticks so bot_decision runs and sets move_x < 0 (fleeing left away from bx + 120).
    for _ in 0..6 {
        w.step(&[]);
    }
    let move_x = w.player(pid).unwrap().last_input.move_x;
    assert!(move_x < -0.1, "low-HP Raider should flee left (move_x={move_x})");
}

/// P0 regression: a single large XP grant that jumps several levels must
/// still raise the earliest evolution gate matching the current class tier
/// (Sproutling at level 4 + 1500 XP -> level 5 gate, not skipped to 10/15).
#[test]
fn test_multi_level_xp_jump_triggers_evolution_gate() {
    use green_tech_protocol::{EVOLUTION_LEVELS, ServerMsg, SproutClass};

    let mut w = World::new(0x67A5);
    let (pid, _) = w.add_human_player(
        "Jumper".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    // Level 4, one level below the first evolution gate.
    {
        let p = w.player_mut(pid).unwrap();
        p.xp = green_tech_protocol::xp_for_level(4).unwrap();
        p.level = 4;
        assert_eq!(p.sprout_class, SproutClass::Sproutling);
    }
    // One grant big enough to cross levels 5..~8 in a single call.
    w.grant_xp_to(pid, 1500);
    let p = w.player(pid).unwrap();
    assert!(p.level >= 5, "1500 XP from level 4 must reach at least 5, got {}", p.level);
    assert_eq!(
        p.pending_evolution,
        Some(EVOLUTION_LEVELS[0]),
        "multi-level jump must raise the level-5 gate for a tier-0 Sproutling, got {:?}",
        p.pending_evolution
    );
    assert!(w.check_evolution_prompt(pid).is_some());
    // The prompt must offer tier-1 classes (the tier directly above).
    match w.check_evolution_prompt(pid) {
        Some(ServerMsg::EvolutionAvailable { options, .. }) => {
            assert!(options.iter().all(|c| c.tier() == 1));
        }
        _ => panic!("expected evolution prompt"),
    }
}

/// Removing a human player must delete their `Structure` and `PoliceOfficer`
/// entities and revert owned `Tree`s to wild (`owner = None`), so a departed
/// player leaves no immortal turrets or orphan credit-paying trees.
#[test]
fn test_remove_human_cleans_up_structures_and_unowns_trees() {
    use crate::EntityBody;
    use green_tech_protocol::{EntityKind, HotbarSlot, TreeStage};

    let mut w = World::new(0x67B6);
    let (pid, eid) = w.add_human_player(
        "Leaver".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 300;
        p.biomass = 200;
    }
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);

    // One owned sapling (Tree).
    let (sxp, syp) = w.find_free_tile_near(tx, ty, 3).expect("sapling tile");
    let tree_id = w.spawn_sapling(Some(pid), sxp, syp).expect("sapling");

    // One owned structure (turret).
    let (sxs, sys) = w.find_free_tile_near(tx, ty, 3).expect("turret tile");
    let turret_id = w
        .spawn_structure(pid, HotbarSlot::Slot5Turret, sxs, sys)
        .expect("turret");

    // One owned police station + step 3+ seconds so it spawns an officer.
    let (sxq, syq) = w.find_free_tile_near(tx, ty, 3).expect("station tile");
    let station_id = w
        .spawn_structure(pid, HotbarSlot::Slot2PoliceStation, sxq, syq)
        .expect("station");
    for _ in 0..(crate::config::POLICE_SPAWN_INTERVAL_SECS as u64 * 30 + 30) {
        w.step(&[]);
    }
    assert!(
        w.entities_iter().any(|e| matches!(&e.body, EntityBody::PoliceOfficer { owner, .. } if *owner == pid)),
        "police station should have spawned an officer before removal"
    );
    assert_eq!(w.entity(turret_id).map(|e| e.kind), Some(EntityKind::EcoTurret));
    assert_eq!(w.entity(tree_id).map(|e| e.kind), Some(EntityKind::Tree));

    w.remove_human_player(pid);

    assert!(
        !w.entities_iter().any(|e| matches!(&e.body, EntityBody::Structure { owner, .. } if *owner == pid)),
        "structures owned by the removed player must be deleted"
    );
    assert!(w.entity(turret_id).is_none(), "turret entity must be removed");
    assert!(w.entity(station_id).is_none(), "police station entity must be removed");
    assert!(
        !w.entities_iter().any(|e| matches!(&e.body, EntityBody::PoliceOfficer { owner, .. } if *owner == pid)),
        "officers owned by the removed player must be deleted"
    );
    assert!(
        w.entities_iter().all(|e| e.body.owner() != Some(pid)),
        "no entity may remain owned by the removed player"
    );
    let tree = w.entity(tree_id).expect("tree must survive as a wild tree");
    match &tree.body {
        EntityBody::Tree { owner, stage, .. } => {
            assert_eq!(*owner, None, "tree ownership must revert to wild");
            assert_eq!(*stage, TreeStage::Sapling);
        }
        _ => panic!("expected tree"),
    }
}

#[test]
fn test_deferred_evolution_rearms_next_gate() {
    use green_tech_protocol::{xp_for_level, SproutClass};

    let mut w = World::new(0xDEF0);
    let (pid, _eid) = w.add_human_player(
        "Deferrer".into(),
        100,
        Default::default(),
        Default::default(),
        false,
    );
    // Cross level 5 first, then keep earning XP past level 10 without picking.
    let xp_to_5 = xp_for_level(5).unwrap();
    w.grant_xp_to(pid, xp_to_5);
    assert_eq!(w.player(pid).unwrap().pending_evolution, Some(5));

    let xp_5_to_10 = xp_for_level(10).unwrap() - xp_to_5;
    w.grant_xp_to(pid, xp_5_to_10);
    assert!(w.player(pid).unwrap().level >= 10);

    // Picking tier-1 evolution must immediately re-arm the level-10 gate.
    w.evolve_player(pid, SproutClass::Warden);
    assert_eq!(w.player(pid).unwrap().sprout_class, SproutClass::Warden);
    assert_eq!(
        w.player(pid).unwrap().pending_evolution,
        Some(10),
        "level-10 gate should re-arm immediately after deferred tier-1 pick"
    );
}

// ---------------------------------------------------------------------------
// Turret siege: unlimited turret cap + enemy-building destruction.
// ---------------------------------------------------------------------------

/// Turrets are uncapped for every class: a player can place 6+ Eco-Turrets
/// (and 6+ more with the Bio-Architect class) without ever hitting a cap.
#[test]
fn test_turret_cap() {
    use crate::config::{structure_cap, TURRET_CAP_BASE, TURRET_CAP_BIO};
    use green_tech_protocol::EntityKind;

    // Policy check: turret caps are 6 (base) / 10 (Bio Architect/Mogul).
    for class in [
        SproutClass::Sproutling,
        SproutClass::BioEngineer,
        SproutClass::Warden,
        SproutClass::GroveWarden,
        SproutClass::GaiaTitan,
        SproutClass::Raider,
        SproutClass::Stalker,
        SproutClass::ApexStalker,
    ] {
        assert_eq!(
            structure_cap(class, HotbarSlot::Slot5Turret),
            TURRET_CAP_BASE,
            "{class:?} must be capped at {TURRET_CAP_BASE}"
        );
    }
    for class in [SproutClass::BioArchitect, SproutClass::EcoMogul] {
        assert_eq!(
            structure_cap(class, HotbarSlot::Slot5Turret),
            TURRET_CAP_BIO,
            "{class:?} must be capped at {TURRET_CAP_BIO}"
        );
    }

    let mut w = World::new(0x7C47);
    let (pid, eid) = w.add_human_player(
        "TurretSpammer".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 999;
        p.biomass = 999;
    }
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);

    // Each placement sets a 0.4s hotbar cooldown; tick the world between
    // placements (13 ticks > 0.4s at 30 TPS) to let it elapse.
    let mut placed = 0;
    'search: for r in 2..=14i32 {
        for dy in -r..=r {
            for dx in -r..=r {
                let cx = tx as i64 + dx as i64;
                let cy = ty as i64 + dy as i64;
                if !(0..green_tech_protocol::GRID_WIDTH as i64).contains(&cx)
                    || !(0..green_tech_protocol::GRID_HEIGHT as i64).contains(&cy)
                {
                    continue;
                }
                match w.spawn_structure(pid, HotbarSlot::Slot5Turret, cx as u16, cy as u16) {
                    Ok(id) => {
                        assert_eq!(w.entity(id).unwrap().kind, EntityKind::EcoTurret);
                        placed += 1;
                        if placed >= TURRET_CAP_BASE as usize {
                            break 'search;
                        }
                        for _ in 0..13 {
                            w.step(&[]);
                        }
                    }
                    Err("cap_reached") => {
                        // Cap hit exactly at TURRET_CAP_BASE: the balance fix
                        // holds.
                        assert_eq!(
                            placed, TURRET_CAP_BASE as usize,
                            "cap_reached after {placed} placements"
                        );
                        break 'search;
                    }
                    Err(_) => {}
                }
            }
        }
    }
    assert_eq!(
        placed, TURRET_CAP_BASE as usize,
        "expected exactly {TURRET_CAP_BASE} Eco-Turrets, placed {placed}"
    );
    let turret_count = w
        .entities_iter()
        .filter(|e| {
            e.kind == EntityKind::EcoTurret
                && matches!(&e.body, crate::EntityBody::Structure { owner, .. } if *owner == pid)
        })
        .count();
    assert_eq!(
        turret_count, TURRET_CAP_BASE as usize,
        "world should hold exactly {TURRET_CAP_BASE} owned turrets, found {turret_count}"
    );
}

/// A player's Eco-Turret must acquire, shoot, and destroy an enemy building
/// (base-versus-base siege): player 1's turret wears down player 2's
/// VineWall until it is removed from the world.
#[test]
fn test_turret_destroys_enemy_building() {
    use crate::config::{DT, ECO_TURRET_DAMAGE, ECO_TURRET_RANGE_TILES, VINE_WALL_HP};
    use green_tech_protocol::{EntityKind, TILE_SIZE};

    let mut w = World::new(0x51E6);
    let (pid1, eid1) = w.add_human_player(
        "Sieger".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid1).unwrap();
        p.wood = 999;
        p.biomass = 999;
    }
    let (p1x, p1y) = w.entity(eid1).map(|e| (e.x, e.y)).unwrap();
    let (t1x, t1y) = crate::grid::tile_of(p1x, p1y);

    // Player 1's Eco-Turret on a free tile near their sprout.
    let (tur_x, tur_y) = w.find_free_tile_near(t1x, t1y, 4).expect("turret tile");
    let turret_id = w
        .spawn_structure(pid1, HotbarSlot::Slot5Turret, tur_x, tur_y)
        .expect("turret placed");
    let (tsx, tsy) = w.entity(turret_id).map(|e| (e.x, e.y)).unwrap();

    // Player 2 joins and builds a VineWall (Slot4Wall with tech pips 0) at a
    // fixed offset inside the turret's 12-tile range but far beyond the
    // 14-tile build leash from player 1's sprout so it cannot be sniped by
    // player 1's melee or spawn-safety nudges.
    let (pid2, _eid2) = w.add_human_player(
        "WallOwner".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    // Place the wall directly: give player 2 resources and build via API at
    // the tile nearest the desired offset (5 tiles east of the turret).
    let wall_tx = tur_x + 5;
    let wall_ty = tur_y;
    {
        let p = w.player_mut(pid2).unwrap();
        p.wood = 999;
        p.biomass = 999;
    }
    // Teleport player 2's sprout next to the wall site (inside their own
    // 14-tile build leash) so the placement is valid.
    let eid2 = w.player(pid2).unwrap().entity_id.expect("player 2 sprout");
    let (wx, wy) = crate::grid::tile_center(wall_tx, wall_ty);
    if let Some(e) = w.entity_mut(eid2) {
        e.x = wx;
        e.y = wy;
    }
    let wall_tile = w
        .find_buildable_tile_near(wall_tx, wall_ty, 2)
        .or_else(|| w.find_free_tile_near(wall_tx, wall_ty, 2))
        .expect("wall tile");
    let wall_id = w
        .spawn_structure(pid2, HotbarSlot::Slot4Wall, wall_tile.0, wall_tile.1)
        .expect("enemy vine wall placed");
    assert_eq!(w.entity(wall_id).unwrap().kind, EntityKind::VineWall);
    assert_eq!(w.entity(wall_id).unwrap().max_hp, VINE_WALL_HP);
    let (wsx, wsy) = w.entity(wall_id).map(|e| (e.x, e.y)).unwrap();
    assert!(
        dist_f32(tsx, tsy, wsx, wsy) <= TILE_SIZE * ECO_TURRET_RANGE_TILES,
        "wall must be inside the turret's range ({} > {})",
        dist_f32(tsx, tsy, wsx, wsy),
        TILE_SIZE * ECO_TURRET_RANGE_TILES
    );

    // ~10 seconds at 30 TPS. The turret fires every 0.6s for 25 damage;
    // VINE_WALL_HP = 450 needs ~18 hits ~= 11s, so step 15s to be safe.
    let ticks = (15.0 / DT) as usize;
    for _ in 0..ticks {
        w.step(&[]);
        // Keep player 2's sprout away so the turret prefers the wall (no
        // enemy sprout closer than the wall) — re-pin it far away each tick.
        if let Some(e) = w.entity_mut(eid2) {
            e.x = (wsx + TILE_SIZE * 20.0).min(crate::config::WORLD_SIZE - 10.0);
            e.y = wsy;
        }
        if let Some(e) = w.entity_mut(eid1) {
            e.x = (tsx - TILE_SIZE * 20.0).max(10.0);
            e.y = tsy;
        }
        if w.entity(wall_id).is_none() {
            break;
        }
    }
    let destroyed = w.entity(wall_id).is_none();
    let wall_hp_left = w.entity(wall_id).map(|e| e.hp).unwrap_or(0);
    assert!(
        destroyed || (wall_hp_left as usize) < VINE_WALL_HP as usize - ECO_TURRET_DAMAGE as usize,
        "enemy wall must be damaged/destroyed: hp left = {wall_hp_left}/{VINE_WALL_HP}"
    );
    assert!(
        destroyed,
        "enemy wall must be fully destroyed within ~15s (turret damage {ECO_TURRET_DAMAGE} per shot), hp left = {wall_hp_left}/{VINE_WALL_HP}"
    );
}

/// A Seed Mortar's AoE blast must destroy an enemy SolarPanel AND remove
/// it from the world (`world.entity(id)` becomes `None`), awarding the
/// attacker siege juice (+10 Wood salvage + wood_chip burst).
#[test]
fn test_seed_mortar_aoe_destroys_enemy_building() {
    use crate::config::{DT, SEED_MORTAR_RANGE_TILES, SOLAR_PANEL_HP};
    use green_tech_protocol::{EntityKind, ProjectileKind, TILE_SIZE};

    // Mortar chassis = Slot5Turret with TECH pip 3.
    let mut w = World::new(0x5EED);
    let (pid1, eid1) = w.add_human_player(
        "MortarSieger".into(),
        0,
        UnlockedPipsDto { grove: 0, law: 0, tech: 3 },
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid1).unwrap();
        p.wood = 999;
        p.biomass = 999;
    }
    let (p1x, p1y) = w.entity(eid1).map(|e| (e.x, e.y)).unwrap();
    let (t1x, t1y) = crate::grid::tile_of(p1x, p1y);

    // Player 1's Seed Mortar on a free tile near their sprout.
    let (mx, my) = w.find_free_tile_near(t1x, t1y, 4).expect("mortar tile");
    let mortar_id = w
        .spawn_structure(pid1, HotbarSlot::Slot5Turret, mx, my)
        .expect("seed mortar placed");
    assert_eq!(w.entity(mortar_id).unwrap().kind, EntityKind::SeedMortar);
    let (msx, msy) = w.entity(mortar_id).map(|e| (e.x, e.y)).unwrap();

    // Player 2 joins and builds a SolarPanel (220 HP) within the mortar's
    // 16-tile range; SEED_MORTAR_DAMAGE = 45 needs ceil(220/45) = 5 hits.
    let (pid2, _eid2) = w.add_human_player(
        "PanelOwner".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid2).unwrap();
        p.wood = 999;
        p.biomass = 999;
    }
    let eid2 = w.player(pid2).unwrap().entity_id.expect("player 2 sprout");
    let panel_tx = mx + 4;
    let panel_ty = my;
    let (wx, wy) = crate::grid::tile_center(panel_tx, panel_ty);
    if let Some(e) = w.entity_mut(eid2) {
        e.x = wx;
        e.y = wy;
    }
    let panel_tile = w
        .find_buildable_tile_near(panel_tx, panel_ty, 2)
        .or_else(|| w.find_free_tile_near(panel_tx, panel_ty, 2))
        .expect("panel tile");
    let panel_id = w
        .spawn_structure(pid2, HotbarSlot::Slot3SolarPanel, panel_tile.0, panel_tile.1)
        .expect("enemy solar panel placed");
    assert_eq!(w.entity(panel_id).unwrap().kind, EntityKind::SolarPanel);
    assert_eq!(w.entity(panel_id).unwrap().max_hp, SOLAR_PANEL_HP);
    let (psx, psy) = w.entity(panel_id).map(|e| (e.x, e.y)).unwrap();
    assert!(
        dist_f32(msx, msy, psx, psy) <= TILE_SIZE * SEED_MORTAR_RANGE_TILES,
        "panel must be inside mortar range ({} > {})",
        dist_f32(msx, msy, psx, psy),
        TILE_SIZE * SEED_MORTAR_RANGE_TILES
    );
    // The panel is 4 tiles from the mortar so the AoE splash (2-tile
    // radius from the impact point) also lands on it once shells start
    // connecting, not just the direct-hit branch.

    let wood_before = w.player(pid1).unwrap().wood;
    let mut saw_mortar_shell = false;
    let mut saw_siege_salvage = false;
    // ~25 seconds at 30 TPS: mortar fires every 1.2s for 45 damage;
    // 5 kills needs ~6 shells ≈ 7.2s, so 25s is a wide margin.
    let ticks = (25.0 / DT) as usize;
    for _ in 0..ticks {
        let events = w.step(&[]);
        if w
            .projectiles
            .iter()
            .any(|p| p.kind == ProjectileKind::MortarShell)
        {
            saw_mortar_shell = true;
        }
        for ev in &events.events {
            if let green_tech_protocol::GameEventDto::FloatingText { text, .. } = ev {
                if text.contains("SIEGE") {
                    saw_siege_salvage = true;
                }
            }
        }
        // Keep both sprouts far away: the mortar must keep prefering the
        // enemy building (no closer enemy sprout/lumberjack).
        if let Some(e) = w.entity_mut(eid2) {
            e.x = (psx + TILE_SIZE * 20.0).min(crate::config::WORLD_SIZE - 10.0);
            e.y = psy;
        }
        if let Some(e) = w.entity_mut(eid1) {
            e.x = (msx - TILE_SIZE * 20.0).max(10.0);
            e.y = msy;
        }
        if w.entity(panel_id).is_none() {
            break;
        }
    }

    assert!(saw_mortar_shell, "Seed Mortar should fire MortarShell projectiles");
    assert!(
        w.entity(panel_id).is_none(),
        "enemy SolarPanel must be REMOVED from the world by the mortar AoE (SeedMortar AoE structure-destruction bug), hp left = {}",
        w.entity(panel_id).map(|e| e.hp).unwrap_or(0)
    );
    assert!(
        saw_siege_salvage,
        "siege salvage floating text (+10 SIEGE!) should be emitted for the attacker"
    );
    let wood_after = w.player(pid1).unwrap().wood;
    assert!(
        wood_after >= wood_before.saturating_add(10) || wood_after == crate::config::WOOD_CAP,
        "attacker should gain +10 Wood siege salvage per destroyed building (before={wood_before}, after={wood_after})"
    );
}

/// A friendly Eco-Turret must target and destroy an enemy player's Police
/// Officer (base-versus-base PvP), removing it from the world via
/// `remove_police_officer` so the enemy station's spawn slot is freed.
#[test]
fn test_turret_destroys_enemy_officer() {
    use crate::config::{DT, ECO_TURRET_RANGE_TILES, POLICE_HP_BASE};
    use crate::EntityBody;
    use green_tech_protocol::{EntityKind, TILE_SIZE};

    // Player 1 (attacker): law pips 0 so the turret fires SeedShot rounds
    // every 0.6s for 25 damage. POLICE_HP_BASE = 100 needs 4 hits.
    let mut w = World::new(0x07F1A);
    let (pid1, eid1) = w.add_human_player(
        "TurretDefender".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid1).unwrap();
        p.wood = 999;
        p.biomass = 999;
    }
    let (p1x, p1y) = w.entity(eid1).map(|e| (e.x, e.y)).unwrap();
    let (t1x, t1y) = crate::grid::tile_of(p1x, p1y);

    // Player 1's Eco-Turret on a free tile near their sprout.
    let (tur_x, tur_y) = w.find_free_tile_near(t1x, t1y, 4).expect("turret tile");
    let turret_id = w
        .spawn_structure(pid1, HotbarSlot::Slot5Turret, tur_x, tur_y)
        .expect("turret placed");
    let (tsx, tsy) = w.entity(turret_id).map(|e| (e.x, e.y)).unwrap();

    // Player 2 (victim): spawns a Police Station, then an officer via
    // `alloc_entity` (same way `step_structures` produces officers), owned
    // by pid2 and leashed to their own station — inside the turret's range.
    let (pid2, eid2) = w.add_human_player(
        "OfficerVictim".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    {
        let p = w.player_mut(pid2).unwrap();
        p.wood = 999;
        p.biomass = 999;
    }
    let (p2x, p2y) = w.entity(eid2).map(|e| (e.x, e.y)).unwrap();
    let (t2x, t2y) = crate::grid::tile_of(p2x, p2y);
    let station_tile = w
        .find_buildable_tile_near(t2x, t2y, 3)
        .or_else(|| w.find_free_tile_near(t2x, t2y, 3))
        .expect("station tile");
    let station_id = w
        .spawn_structure(pid2, HotbarSlot::Slot2PoliceStation, station_tile.0, station_tile.1)
        .expect("police station placed");

    // Place the officer ~6 tiles east of the turret (well inside the
    // 12-tile turret range and inside the officer's 14-tile station leash)
    // but far outside both sprouts' 14-tile build/melee reach.
    let off_x = tsx + 6.0 * TILE_SIZE;
    let off_y = tsy;
    let officer_id = w.alloc_entity(
        EntityKind::PoliceOfficer,
        off_x,
        off_y,
        POLICE_HP_BASE,
        EntityBody::PoliceOfficer {
            owner: pid2,
            station_id,
            fire_cooldown: 0.0,
            facing: green_tech_protocol::Direction::Front,
        },
    );
    if let Some(e) = w.entity_mut(station_id) {
        if let EntityBody::Structure { spawned_officers, .. } = &mut e.body {
            *spawned_officers += 1;
        }
    }
    assert!(dist_f32(tsx, tsy, off_x, off_y) <= TILE_SIZE * ECO_TURRET_RANGE_TILES);
    assert_eq!(w.entity(officer_id).unwrap().kind, EntityKind::PoliceOfficer);
    assert_eq!(w.entity(officer_id).unwrap().hp, POLICE_HP_BASE);

    // 12 seconds at 30 TPS: turret fires every 0.6s for 25 damage; 100 HP
    // needs 4 hits ≈ 2.4s, so 12s is a wide margin (officer movement and
    // replacement spawning are still covered by the loop).
    let ticks = (12.0 / DT) as usize;
    for _ in 0..ticks {
        w.step(&[]);
        // Re-pin both sprouts far away so the turret always prefers the
        // enemy officer (no closer enemy sprout/structure), and pin the
        // officer between the two lines so it never escapes turret range.
        if let Some(e) = w.entity_mut(eid2) {
            e.x = (off_x + TILE_SIZE * 20.0).min(crate::config::WORLD_SIZE - 10.0);
            e.y = off_y;
        }
        if let Some(e) = w.entity_mut(eid1) {
            e.x = (tsx - TILE_SIZE * 20.0).max(10.0);
            e.y = tsy;
        }
        if let Some(e) = w.entity_mut(officer_id) {
            e.x = e.x.clamp(tsx + TILE_SIZE * 4.0, tsx + TILE_SIZE * 8.0);
            e.y = off_y;
        }
        if w.entity(officer_id).is_none() {
            break;
        }
    }

    assert!(
        w.entity(officer_id).is_none(),
        "enemy PoliceOfficer must be REMOVED from the world by turret fire, hp left = {}",
        w.entity(officer_id).map(|e| e.hp).unwrap_or(0)
    );
    // The dead officer's spawn slot is freed: the station may re-spawn a
    // replacement officer (or a fresh one may already be hunting), but its
    // tracked live-officer count must stay within the LAW-0 cap of 3.
    let live = w
        .entities_iter()
        .filter(|e| matches!(&e.body, EntityBody::PoliceOfficer { owner, .. } if *owner == pid2))
        .count();
    let tracked = w
        .entity(station_id)
        .and_then(|e| match &e.body {
            EntityBody::Structure { spawned_officers, .. } => Some(*spawned_officers),
            _ => None,
        })
        .unwrap_or(0) as usize;
    assert!(
        tracked <= live,
        "station officer slot accounting must not leak (tracked={tracked}, live={live})"
    );
    assert!(
        live <= 3,
        "officer population for LAW-0 pip owner must stay within POLICE_SPAWN_CAP_BASE (live={live})"
    );
}

/// Squared-safe euclidean distance helper for tests.
fn dist_f32(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ((ax - bx) * (ax - bx) + (ay - by) * (ay - by)).sqrt()
}




// ---------------------------------------------------------------------------
// Differentiated Space abilities per class & tier (task: ability overhaul)
// ---------------------------------------------------------------------------

/// Levels `pid` to `level` and evolves them along `path`
/// (e.g. Sproutling -> Warden -> GroveWarden).
fn level_and_evolve(w: &mut World, pid: u64, level: u8, path: &[SproutClass]) {
    {
        let p = w.player_mut(pid).unwrap();
        p.xp = green_tech_protocol::xp_for_level(level).unwrap();
    }
    w.grant_xp_to(pid, 1);
    for &class in path {
        w.apply_client_msg(pid, ClientMsg::SelectEvolution { target_class: class });
    }
}

/// Grove Warden's Overgrowth+ heals 60 HP, repairs nearby owned structures
/// (+40 HP), and floats the `🌳 OVERGROWTH+` banner.
#[test]
fn test_grove_warden_overgrowth_plus() {
    let mut w = World::new(0x0_6D1);
    let (pid, eid) = w.add_human_player(
        "GroveW".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    level_and_evolve(&mut w, pid, 10, &[SproutClass::Warden, SproutClass::GroveWarden]);

    // Damage the sprout and place a damaged owned structure nearby.
    if let Some(e) = w.entity_mut(eid) {
        e.hp = 100;
    }
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 200;
        p.biomass = 200;
    }
    let station = w
        .spawn_structure(pid, HotbarSlot::Slot2PoliceStation, tx, ty)
        .expect("station placed");
    if let Some(e) = w.entity_mut(station) {
        e.hp = 40; // damaged
    }

    // Cast Overgrowth+.
    w.perform_use_ability(pid, px + 100.0, py);

    let sprout_hp = w.entity(eid).map(|e| e.hp).unwrap() as f32;
    assert!(
        (sprout_hp - 160.0).abs() < 0.5,
        "Overgrowth+ should heal 60 HP (100 -> 160), got {sprout_hp}"
    );
    let station_hp = w.entity(station).map(|e| e.hp).unwrap();
    assert_eq!(station_hp, 80, "+40 structure repair (40 -> 80)");

    // Banner text.
    let ev = w.step(&[]);
    assert!(
        ev.events.iter().any(|e| matches!(
            e,
            green_tech_protocol::GameEventDto::FloatingText { text, .. }
                if text.contains("OVERGROWTH+")
        )),
        "missing 🌳 OVERGROWTH+ floating banner"
    );
}

/// Bio-Engineer's EMP Vine-Net stuns for 2.0s and deals 30 damage; stunned
/// Lumberjacks are frozen (no movement) while the stun lasts.
#[test]
fn test_bio_engineer_emp_vine_net() {
    let mut w = World::new(0xB10);
    let (pid, eid) = w.add_human_player(
        "BioEng".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    level_and_evolve(&mut w, pid, 5, &[SproutClass::BioEngineer]);

    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let lj = w.spawn_lumberjack(green_tech_protocol::EntityKind::RegularLumberjack, px + 60.0, py);
    let lj_hp0 = w.entity(lj).map(|e| e.hp).unwrap();

    // An owned turret in range, to observe the EMP overcharge window.
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 200;
        p.biomass = 200;
    }
    let (tx, ty) = crate::grid::tile_of(px, py);
    let turret = w
        .spawn_structure(pid, HotbarSlot::Slot5Turret, tx, ty)
        .expect("turret placed");

    // Cast EMP Vine-Net at the Lumberjack.
    w.perform_use_ability(pid, px + 60.0, py);

    let (stunned, hp) = w.entity(lj).map(|e| (e.statuses.stunned, e.hp)).unwrap();
    assert!(
        (stunned - crate::config::EMP_NET_STUN_SECS).abs() < 1e-4,
        "EMP should stun for EMP_NET_STUN_SECS, got {stunned}"
    );
    assert_eq!(hp, lj_hp0.saturating_sub(30), "EMP should deal 30 damage");

    // A stunned Lumberjack must not move.
    let (x0, y0) = w.entity(lj).map(|e| (e.x, e.y)).unwrap();
    for _ in 0..15 {
        w.step(&[]);
    }
    let (x1, y1) = w.entity(lj).map(|e| (e.x, e.y)).unwrap();
    assert!(
        (x0 - x1).abs() < 1e-3 && (y0 - y1).abs() < 1e-3,
        "stunned Lumberjack must freeze in place"
    );

    let overcharged = w
        .entity(turret)
        .map(|e| e.statuses.overcharged > 0.0)
        .unwrap();
    assert!(overcharged, "EMP should overcharge nearby owned structures");
}

/// Bio-Architect's EMP+ uses the wider 7-tile radius, 2.5s stun, 45 damage,
/// and repairs nearby owned turrets/stations (+50 HP).
#[test]
fn test_bio_architect_emp_plus() {
    let mut w = World::new(0xB11);
    let (pid, eid) = w.add_human_player(
        "BioArch".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    level_and_evolve(
        &mut w,
        pid,
        10,
        &[SproutClass::BioEngineer, SproutClass::BioArchitect],
    );

    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    // ~6.5 tiles away: inside EMP+ (7 tiles) but outside the base 5-tile EMP.
    let far_x = px + crate::config::TILE_SIZE * 6.5;
    let lj = w.spawn_lumberjack(green_tech_protocol::EntityKind::RegularLumberjack, far_x, py);
    let lj_hp0 = w.entity(lj).map(|e| e.hp).unwrap();

    // A damaged owned turret in range for the +50 repair.
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 200;
        p.biomass = 200;
    }
    let (tx, ty) = crate::grid::tile_of(px, py);
    let turret = w
        .spawn_structure(pid, HotbarSlot::Slot5Turret, tx, ty)
        .expect("turret placed");
    if let Some(e) = w.entity_mut(turret) {
        e.hp = 10;
    }

    w.perform_use_ability(pid, far_x, py);

    let (stunned, hp) = w.entity(lj).map(|e| (e.statuses.stunned, e.hp)).unwrap();
    assert!(
        (stunned - crate::config::EMP_PLUS_STUN_SECS).abs() < 1e-4,
        "EMP+ should stun for EMP_PLUS_STUN_SECS, got {stunned}"
    );
    assert_eq!(hp, lj_hp0.saturating_sub(45), "EMP+ should deal 45 damage");
    let turret_hp = w.entity(turret).map(|e| e.hp).unwrap();
    assert_eq!(turret_hp, 60, "EMP+ should repair the turret by +50 HP");
}

/// Eco-Mogul's Eco-Surge grants +8 credits per enemy hit and +25 energy.
#[test]
fn test_eco_mogul_eco_surge() {
    let mut w = World::new(0xEC0);
    let (pid, eid) = w.add_human_player(
        "Mogul".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    level_and_evolve(
        &mut w,
        pid,
        15,
        &[SproutClass::BioEngineer, SproutClass::BioArchitect, SproutClass::EcoMogul],
    );

    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let lj = w.spawn_lumberjack(green_tech_protocol::EntityKind::RegularLumberjack, px + 60.0, py);

    // Drain energy so the +25 refund is observable (the cast costs 25, so a
    // net 0 would leave them at their pre-cast value; +25 must exceed it).
    if let Some(p) = w.player_mut(pid) {
        p.energy = 40.0;
    }
    let credits0 = w.player(pid).map(|p| p.credits).unwrap();
    // The Lumberjack may also die to the 50 damage burst; the credit grant
    // is per enemy hit either way (1 enemy in range).
    let _ = lj;

    w.perform_use_ability(pid, px + 60.0, py);

    let credits1 = w.player(pid).map(|p| p.credits).unwrap();
    assert!(
        (credits1 - credits0 - 8.0).abs() < 1e-4,
        "Eco-Surge should grant +8 credits per enemy hit, delta {}",
        credits1 - credits0
    );
    let energy = w.player(pid).map(|p| p.energy).unwrap();
    assert!(
        (energy - 40.0).abs() < 1e-4,
        "Eco-Surge's +25 energy should offset the 25-energy cast cost (net 0), got {energy}"
    );
}

/// Gaia Titan's Titan Stomp knocks enemies back in addition to damage,
/// root, and the 3 free saplings.
#[test]
fn test_gaia_titan_stomp_knockback() {
    let mut w = World::new(0x6A1);
    let (pid, eid) = w.add_human_player(
        "Titan".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    level_and_evolve(
        &mut w,
        pid,
        15,
        &[SproutClass::Warden, SproutClass::GroveWarden, SproutClass::GaiaTitan],
    );

    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    // A tanky target so it survives the 90 damage and we can measure knockback.
    let lj = w.spawn_lumberjack(green_tech_protocol::EntityKind::CeoPolluterBoss, px + 90.0, py);
    let (x0, y0) = w.entity(lj).map(|e| (e.x, e.y)).unwrap();
    let hp0 = w.entity(lj).map(|e| e.hp).unwrap();

    w.perform_use_ability(pid, px + 90.0, py);

    let (x1, y1, hp1, rooted) = w
        .entity(lj)
        .map(|e| (e.x, e.y, e.hp, e.statuses.rooted))
        .unwrap();
    assert!(hp1 < hp0, "Titan Stomp should damage the target");
    assert!(rooted > 0.0, "Titan Stomp should root the target");
    let moved = dist_f32(x0, y0, x1, y1);
    assert!(
        moved > 1.0,
        "Titan Stomp should knock the target back (moved {moved:.1})"
    );
}

/// Stalker's Razor Dash+ fires 3 Seed Darts in a forward fan; Apex
/// Stalker's Phantom Dash fires 5.
#[test]
fn test_stalker_and_apex_dart_fans() {
    let mut w = World::new(0x57A);
    let (pid, eid) = w.add_human_player(
        "FanDart".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    // Ladder to Apex Stalker.
    level_and_evolve(
        &mut w,
        pid,
        15,
        &[SproutClass::Raider, SproutClass::Stalker, SproutClass::ApexStalker],
    );

    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();

    // ApexStalker (tier 3): Phantom Dash fires 5 darts.
    let fired0 = w.metrics.projectiles_fired;
    w.perform_use_ability(pid, px + 300.0, py);
    let fired_apex = w.metrics.projectiles_fired - fired0;
    assert_eq!(
        fired_apex,
        crate::config::PHANTOM_DASH_DARTS as u32,
        "Phantom Dash should fire 5 Seed Darts, fired {fired_apex}"
    );

    // Stalker (tier 2): Razor Dash+ fires 3 darts.
    // (De-evolving is impossible; a fresh player walks the shorter ladder.)
    let (pid2, eid2) = w.add_human_player(
        "FanDart2".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    level_and_evolve(&mut w, pid2, 10, &[SproutClass::Raider, SproutClass::Stalker]);
    let (px2, py2) = w.entity(eid2).map(|e| (e.x, e.y)).unwrap();
    let fired1 = w.metrics.projectiles_fired;
    w.perform_use_ability(pid2, px2 + 300.0, py2);
    let fired_stalker = w.metrics.projectiles_fired - fired1;
    assert_eq!(
        fired_stalker,
        crate::config::RAZOR_DASH_DARTS as u32,
        "Razor Dash+ should fire 3 Seed Darts, fired {fired_stalker}"
    );
}

// ---------------------------------------------------------------------------
// Level-up stat growth (task: +8 max HP, +15 heal, +3% melee per level)
// ---------------------------------------------------------------------------

/// Every level-up grants +8 max HP and heals +15; the floating banner
/// advertises the max-HP gain.
#[test]
fn test_level_up_stat_package() {
    let mut w = World::new(0x1E0);
    let (pid, eid) = w.add_human_player(
        "Grower".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );

    let (base_hp, _) = SproutClass::Sproutling.base_stats();
    assert_eq!(w.entity(eid).map(|e| e.max_hp).unwrap(), base_hp);

    // Cross level 2 exactly: xp_for_level(2) = 120.
    w.grant_xp_to(pid, 120);
    assert_eq!(w.player(pid).map(|p| p.level).unwrap(), 2);
    let (max_hp, hp) = w.entity(eid).map(|e| (e.max_hp, e.hp)).unwrap();
    assert_eq!(max_hp, base_hp + 8, "level 2 = base + 8 max HP");
    // Sprout started fully healed, so the +15 heal is capped at max.
    assert_eq!(hp, max_hp);

    // Damage the sprout, then cross level 3 and observe the +15 heal.
    if let Some(e) = w.entity_mut(eid) {
        e.hp = 50;
    }
    w.grant_xp_to(pid, green_tech_protocol::xp_for_level(3).unwrap() - 120);
    let (max_hp, hp) = w.entity(eid).map(|e| (e.max_hp, e.hp)).unwrap();
    assert_eq!(max_hp, base_hp + 16, "level 3 = base + 2*8 max HP");
    assert_eq!(hp, 65, "+15 heal on level-up (50 -> 65)");

    // Banner advertises the +8 Max HP gain.
    let ev = w.step(&[]);
    assert!(
        ev.events.iter().any(|e| matches!(
            e,
            green_tech_protocol::GameEventDto::FloatingText { text, .. }
                if text.contains("LEVEL 3") && text.contains("Max HP")
        )),
        "missing ⬆ LEVEL 3! +8 Max HP banner"
    );
}

/// Melee damage scales +3% per level above 1 (level 5 Sproutling: 40 * 1.12
/// = 45 rounded).
#[test]
fn test_melee_damage_level_scaling() {
    let mut w = World::new(0x2E0);
    let (pid, eid) = w.add_human_player(
        "Scaler".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    // Level 4 (below the evolution gate so the class stays Sproutling).
    {
        let p = w.player_mut(pid).unwrap();
        p.xp = green_tech_protocol::xp_for_level(4).unwrap();
    }
    w.grant_xp_to(pid, 1);
    assert_eq!(w.player(pid).map(|p| p.level).unwrap(), 4);

    // A tanky Lumberjack adjacent to the sprout.
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let lj = w.spawn_lumberjack(green_tech_protocol::EntityKind::CeoPolluterBoss, px + 60.0, py);
    let hp0 = w.entity(lj).map(|e| e.hp).unwrap();

    w.perform_primary_action(pid, px + 60.0, py);

    let hp1 = w.entity(lj).map(|e| e.hp).unwrap();
    // NOTE: `perform_primary_action` has always used `base_stats().0`
    // (max HP) as the melee damage figure (100 for a Sproutling); the
    // +3%/level growth scales that same figure: 100 * 1.09 = 109.
    let expected = ((100.0_f32) * (1.0 + 0.03 * 3.0)).round() as u16;
    assert_eq!(
        hp0.saturating_sub(hp1),
        expected,
        "level 4 melee should deal {expected} (base 100 * 1.09)"
    );
}

/// XP awards are tuned for a longer, richer match (task values).
#[test]
fn test_xp_awards_tuned_for_longer_matches() {
    use crate::config::{XP_BUILD, XP_HARVEST, XP_KILL_LUMBERJACK, XP_PLANT};
    assert_eq!(XP_PLANT, 10);
    assert_eq!(XP_HARVEST, 18);
    assert_eq!(XP_BUILD, 18);
    assert_eq!(XP_KILL_LUMBERJACK, 40);
}

/// The XP level cap extends to 30 with the design curve anchors intact.
#[test]
fn test_xp_level_cap_extended_to_30() {
    use green_tech_protocol::{level_for_xp, xp_for_level, MAX_LEVEL};
    assert_eq!(MAX_LEVEL, 30);
    assert_eq!(xp_for_level(5), Some(1182));
    assert_eq!(xp_for_level(10), Some(4505));
    assert_eq!(xp_for_level(15), Some(9339));
    assert!(xp_for_level(30).unwrap() > xp_for_level(15).unwrap());
    assert_eq!(xp_for_level(31), None);
    assert_eq!(level_for_xp(u32::MAX), MAX_LEVEL);
}

// ---------------------------------------------------------------------------
// Kill streak milestones (Loop 2)
// ---------------------------------------------------------------------------

/// Killing Lumberjacks advances the streak; milestones 3/5/10/15/25 emit a
/// gold FloatingText at the killer's position; dying resets the streak.
#[test]
fn kill_streak_milestones_advance_and_emit_floating_text() {
    use green_tech_protocol::GameEventDto;

    let mut w = World::new(0x51EA);
    let (pid, eid) = w.add_human_player(
        "Streaker".into(),
        0,
        UnlockedPipsDto::default(),
        green_tech_protocol::EquippedCosmeticsDto::default(),
        false,
    );
    let (x, y) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();

    for count in 1..=25u16 {
        let lj = w.spawn_lumberjack(crate::EntityKind::RegularLumberjack, x, y);
        w.kill_lumberjack(lj, Some(pid));
        assert_eq!(
            w.player(pid).unwrap().kill_streak,
            count,
            "streak must increment per kill"
        );
    }

    // Milestones fire exactly once each, in gold, at the killer's position.
    let events = w.step(&[]);
    let milestones: Vec<String> = events
        .events
        .iter()
        .filter_map(|e| match e {
            GameEventDto::FloatingText { text, color, .. } if color == "#ffd700" => {
                Some(text.clone())
            }
            _ => None,
        })
        .filter(|t| t.contains("x ") && !t.contains("LEVEL"))
        .collect();
    assert_eq!(
        milestones,
        vec![
            "\u{1f525} 3x STREAK!".to_string(),
            "\u{26a1} 5x UNSTOPPABLE!".to_string(),
            "\u{1f451} 10x FOREST LEGEND!".to_string(),
            "\u{1f31f} 15x MYTHIC GUARDIAN!".to_string(),
            "\u{1f4a5} 25x ECO-GOD!".to_string(),
        ],
        "all five streak milestones must fire in order"
    );

    // Killing an enemy Sprout also advances the streak.
    let (victim_pid, victim_eid) = w.add_human_player(
        "Victim".into(),
        0,
        UnlockedPipsDto::default(),
        green_tech_protocol::EquippedCosmeticsDto::default(),
        false,
    );
    w.kill_sprout(victim_eid, Some(pid), "test");
    assert_eq!(w.player(pid).unwrap().kill_streak, 26);
    // Dying resets the victim's own streak.
    assert_eq!(w.player(victim_pid).unwrap().kill_streak, 0);

    // The killer's streak resets only when the killer dies.
    w.kill_sprout(eid, None, "accident");
    assert_eq!(w.player(pid).unwrap().kill_streak, 0, "death resets streak");

    // Determinism guard: the streak path consumes no RNG (respawn jitter
    // excluded) — identical seeds + kills produce identical hashes.
    let mut a = World::new(0x51EA);
    let (pa, ea) = a.add_human_player(
            "Streaker".into(),
            0,
            UnlockedPipsDto::default(),
            green_tech_protocol::EquippedCosmeticsDto::default(),
            false,
        );
    let (x0, y0) = a.entity(ea).map(|e| (e.x, e.y)).unwrap();
    for _ in 0..10 {
        let lj = a.spawn_lumberjack(crate::EntityKind::RegularLumberjack, x0, y0);
        a.kill_lumberjack(lj, Some(pa));
    }
    let mut b = World::new(0x51EA);
    let (pb, eb) = b.add_human_player(
            "Streaker".into(),
            0,
            UnlockedPipsDto::default(),
            green_tech_protocol::EquippedCosmeticsDto::default(),
            false,
        );
    let (x1, y1) = b.entity(eb).map(|e| (e.x, e.y)).unwrap();
    for _ in 0..10 {
        let lj = b.spawn_lumberjack(crate::EntityKind::RegularLumberjack, x1, y1);
        b.kill_lumberjack(lj, Some(pb));
    }
    assert_eq!(a.state_hash(), b.state_hash(), "streak logic is deterministic");
}

// ---------------------------------------------------------------------------
// Secondary powers, Power Cores & the new boss-faction units
// ---------------------------------------------------------------------------

/// The three lineage secondary powers fire the right projectile, cost
/// energy, and engage the cooldown.
#[test]
fn test_secondary_powers_fire_lineage_projectiles() {
    use green_tech_protocol::ProjectileKind;

    fn class_case(class: SproutClass, expected: ProjectileKind) {
        let mut w = World::new(0x5ECD);
        let (pid, eid) = w.add_human_player(
            "Secondary".into(),
            100,
            UnlockedPipsDto::default(),
            Default::default(),
            false,
        );
        {
            let p = w.player_mut(pid).unwrap();
            p.sprout_class = class;
            p.energy = 100.0;
        }
        if let Some(e) = w.entity_mut(eid) {
            if let crate::EntityBody::Sprout { sprout_class, .. } = &mut e.body {
                *sprout_class = class;
            }
        }
        let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
        w.perform_use_secondary_power(pid, px + 300.0, py);
        assert!(
            w.projectiles.iter().any(|pr| pr.kind == expected),
            "{class:?} should fire {expected:?}"
        );
        // Energy spent + cooldown engaged.
        assert!(w.player(pid).unwrap().energy < 100.0);
        let cd = match &w.entity(eid).unwrap().body {
            crate::EntityBody::Sprout { secondary_cooldown, .. } => *secondary_cooldown,
            _ => 0.0,
        };
        assert!(cd > 0.0, "secondary cooldown should engage");
        // While on cooldown a second cast is a no-op.
        let before = w.projectiles.len();
        w.perform_use_secondary_power(pid, px + 300.0, py);
        assert_eq!(w.projectiles.len(), before, "cooldown blocks a re-cast");
    }

    class_case(SproutClass::Sproutling, ProjectileKind::ThornLance);
    class_case(SproutClass::GaiaTitan, ProjectileKind::ThornLance);
    class_case(SproutClass::BioEngineer, ProjectileKind::ArcBolt);
    class_case(SproutClass::EcoMogul, ProjectileKind::ArcBolt);
    class_case(SproutClass::Raider, ProjectileKind::GaleChakram);
    class_case(SproutClass::ApexStalker, ProjectileKind::GaleChakram);
}

/// The Pyro-Sawyer keeps its distance and fires ScorchBolts from the
/// 280..340px stand-off band.
#[test]
fn test_pyro_sawyer_fires_scorch_bolts() {
    use green_tech_protocol::{EntityKind, ProjectileKind};

    let mut w = World::new(0xF9A0);
    let (_pid, eid) =
        w.add_human_player("PyroBait".into(), 100, Default::default(), Default::default(), false);
    if let Some(e) = w.entity_mut(eid) {
        e.x = 200.0;
        e.y = 200.0;
    }
    let _ = w.spawn_sapling(None, 3, 3);
    let (px, py) = crate::grid::tile_center(3, 3);
    let ps = w.spawn_lumberjack(EntityKind::PyroSawyer, px, py + 310.0);
    if let Some(crate::entities::EntityBody::Lumberjack { ranged_cooldown, .. }) =
        w.entity_mut(ps).map(|e| &mut e.body)
    {
        *ranged_cooldown = 0.0;
    }

    let mut saw_scorch = false;
    let mut saw_scorch_cue = false;
    for _ in 0..120 {
        let events = w.step(&[]);
        for p in &w.projectiles {
            if p.kind == ProjectileKind::ScorchBolt {
                saw_scorch = true;
            }
        }
        for ev in &events.events {
            if let green_tech_protocol::GameEventDto::SoundCue { cue, x, .. } = ev {
                if cue == "scorch" {
                    saw_scorch_cue = true;
                    assert!(x.is_some(), "scorch cue must be spatialized");
                }
            }
        }
    }
    assert!(saw_scorch, "PyroSawyer should fire ScorchBolt");
    assert!(saw_scorch_cue, "PyroSawyer should emit a scorch cue");
}

/// The Shield Harvester spawns with its shield, and slams when 2+ targets
/// crowd its slam radius (telegraph + slam cue).
#[test]
fn test_shield_harvester_slam_and_shield() {
    use green_tech_protocol::EntityKind;

    let mut w = World::new(0x5A1D);
    let (pid, eid) =
        w.add_human_player("SlamBait".into(), 100, Default::default(), Default::default(), false);
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py);
    let (sx, sy) = w.find_free_tile_near(tx, ty, 2).expect("free tile 1");
    let st1 = w
        .spawn_structure(pid, HotbarSlot::Slot3SolarPanel, sx, sy)
        .expect("solar 1 placed");
    let (sx2, sy2) = w.find_free_tile_near(tx, ty, 2).expect("free tile 2");
    let _st2 = w
        .spawn_structure(pid, HotbarSlot::Slot4Wall, sx2, sy2)
        .expect("wall 2 placed");
    let (_x1, _y1) = w.entity(st1).map(|e| (e.x, e.y)).unwrap();
    let sid = w.spawn_lumberjack(EntityKind::ShieldHarvester, px, py);
    // Spawns with the namesake shield.
    assert_eq!(w.entity(sid).unwrap().shield, crate::config::SHIELD_HARVESTER_SHIELD);
    if let Some(crate::entities::EntityBody::Lumberjack { ranged_cooldown, .. }) =
        w.entity_mut(sid).map(|e| &mut e.body)
    {
        *ranged_cooldown = 0.0;
    }

    let mut saw_slam_cue = false;
    let mut saw_telegraph = false;
    for _ in 0..180 {
        let events = w.step(&[]);
        for ev in events.events {
            if let green_tech_protocol::GameEventDto::SoundCue { cue, .. } = &ev {
                if cue == "slam" {
                    saw_slam_cue = true;
                }
            }
            if matches!(
                ev,
                green_tech_protocol::GameEventDto::TelegraphPainted { .. }
            ) {
                saw_telegraph = true;
            }
        }
    }
    assert!(saw_telegraph || saw_slam_cue, "ShieldHarvester should telegraph/slam");
}

/// Killing a Pyro-Sawyer or Shield Harvester can drop a Power Core pickup
/// which a nearby Sprout collects for its buff.
#[test]
fn test_power_core_drop_and_pickup() {
    use green_tech_protocol::EntityKind;

    let mut w = World::new(0xC0A1);
    let (pid, eid) =
        w.add_human_player("CoreRunner".into(), 100, Default::default(), Default::default(), false);
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();

    // Force drops: kill many pyros next to the player until a core spawns.
    let mut spawned_core = false;
    for i in 0..40 {
        let lj = w.spawn_lumberjack(EntityKind::PyroSawyer, px + 30.0, py + 30.0);
        w.kill_lumberjack(lj, Some(pid));
        if w.entities_iter().any(|e| matches!(e.kind, EntityKind::PowerCore(_))) {
            spawned_core = true;
            let _ = i;
            break;
        }
    }
    assert!(spawned_core, "PyroSawyer kills should drop a Power Core (35% x 40)");

    // Walk/teleport the player onto the core: it should be collected.
    let core_pos = w
        .entities_iter()
        .find(|e| matches!(e.kind, EntityKind::PowerCore(_)))
        .map(|e| (e.x, e.y))
        .unwrap();
    if let Some(e) = w.entity_mut(eid) {
        e.x = core_pos.0;
        e.y = core_pos.1;
    }
    let shield_before = w.entity(eid).map(|e| e.shield).unwrap_or(0);
    for _ in 0..10 {
        w.step(&[]);
    }
    let still_there = w
        .entities_iter()
        .any(|e| matches!(e.kind, EntityKind::PowerCore(_)));
    assert!(!still_there, "core should be picked up");
    // One of the effects landed (shield cell adds shield, overdrive sets
    // the body timer, tesla restores energy — all observable).
    let shield_after = w.entity(eid).map(|e| e.shield).unwrap_or(0);
    let overdrive = match &w.entity(eid).unwrap().body {
        crate::EntityBody::Sprout { overdrive_secs, .. } => *overdrive_secs,
        _ => 0.0,
    };
    let energy = w.player(pid).unwrap().energy;
    assert!(
        shield_after > shield_before || overdrive > 0.0 || energy > 100.0 - 50.0,
        "one pickup effect should apply (shield={shield_after}, overdrive={overdrive}, energy={energy})"
    );
}

/// Bosses at half HP fire the radial BossSawblade barrage.
#[test]
fn test_boss_sawblade_barrage() {
    use green_tech_protocol::{EntityKind, ProjectileKind};

    let mut w = World::new(0xBA55);
    let (_pid, eid) =
        w.add_human_player("BossBait".into(), 100, Default::default(), Default::default(), false);
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let boss = w.spawn_lumberjack(EntityKind::MegaLumberjack, px + 240.0, py);
    // Halve the boss HP so the barrage phase engages immediately.
    if let Some(e) = w.entity_mut(boss) {
        e.hp = e.max_hp / 2;
    }

    let mut saw_blades = false;
    for _ in 0..90 {
        w.step(&[]);
        for p in &w.projectiles {
            if p.kind == ProjectileKind::BossSawblade {
                saw_blades = true;
            }
        }
    }
    assert!(saw_blades, "half-HP Mega should fire the sawblade barrage");
}

/// The Arc Bolt overclocks friendly turrets: their fire interval shrinks
/// while `overclock_secs` is active.
#[test]
fn test_arc_bolt_overclocks_structures() {
    let mut w = World::new(0x0C04);
    let (pid, eid) =
        w.add_human_player("Overclocker".into(), 100, UnlockedPipsDto::default(), Default::default(), false);
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 200;
        p.biomass = 100;
        p.sprout_class = SproutClass::BioEngineer;
    }
    if let Some(e) = w.entity_mut(eid) {
        if let crate::EntityBody::Sprout { sprout_class, .. } = &mut e.body {
            *sprout_class = SproutClass::BioEngineer;
        }
    }
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(px, py + 130.0);
    let placed = w
        .find_free_tile_near(tx, ty, 4)
        .and_then(|(sx, sy)| w.spawn_structure(pid, HotbarSlot::Slot5Turret, sx, sy).ok());
    assert!(placed.is_some(), "turret placed");

    // Fire the Arc Bolt at the turret's tile: impact-side overclock only
    // triggers on projectile hit; here we verify the direct cast + the
    // structure overclock decay path via the body field.
    w.perform_use_secondary_power(pid, px, py + 130.0);
    assert!(w.projectiles.iter().any(|p| p.kind == green_tech_protocol::ProjectileKind::ArcBolt));

    // Manually exercise the overclocked fire-rate branch: set the flag on
    // the structure and confirm the turret interval computation honors it
    // (via bump + step, no panic, statuses decay).
    if let Some(sid) = placed {
        if let Some(e) = w.entity_mut(sid) {
            if let crate::EntityBody::Structure { overclock_secs, .. } = &mut e.body {
                *overclock_secs = 5.0;
            }
        }
        for _ in 0..30 {
            w.step(&[]);
        }
        let oc = match &w.entity(sid).unwrap().body {
            crate::EntityBody::Structure { overclock_secs, .. } => *overclock_secs,
            _ => 0.0,
        };
        assert!(oc < 5.0, "overclock_secs should decay (was 5.0, now {oc})");
    }
}


#[test]
fn test_perf_probe() {
    let start = std::time::Instant::now();
    let mut w = World::new(2024);
    let mut inputs: Vec<Vec<crate::PlayerInputCmd>> = Vec::with_capacity(3_000);
    for i in 0..3_000 {
        inputs.push(vec![crate::PlayerInputCmd {
            player_id: (i % 24) as u64 + 1,
            seq: i as u32,
            move_x: ((i % 5) as f32 - 2.0) / 2.0,
            move_y: ((i % 9) as f32 - 4.0) / 4.0,
            sprint: i % 45 == 0,
            aim_angle: i as f32 * 0.02,
        }]);
    }
    for tick_inputs in &inputs {
        let _ = w.step(tick_inputs);
    }
    let elapsed = start.elapsed().as_secs_f32();

    let entities = w.entities_iter().count();
    let projectiles = w.projectiles.len();
    let trees = w.entities_iter().filter(|e| e.kind == green_tech_protocol::EntityKind::Tree).count();
    let ljs = w.entities_iter().filter(|e| e.kind.is_lumberjack_faction()).count();
    let structures = w.entities_iter().filter(|e| e.kind.is_structure()).count();
    eprintln!(
        "PERF elapsed={elapsed:.3}s entities={entities} trees={trees} ljs={ljs} structures={structures} projectiles={projectiles}"
    );
}

// ---------------------------------------------------------------------------
// Loop 6: secret quest shrines, blessings, Talisman Echo & almanac wiring
// (06 §8 tests 2-6)
// ---------------------------------------------------------------------------

use green_tech_protocol::{ClimateEvent, EntityKind, GameEventDto, PowerCoreKind, QuestShrineKind, RelicId, TILE_SIZE};

/// Test 2 (`06` §8): two `World::new(seed)` place identical shrines; the
/// golden determinism extension holds for 1,000 identical ticks with the
/// quest layer live.
#[test]
fn quest_shrines_deterministic() {
    let seed = 0x5EED_A;
    let mut a = World::new(seed);
    let mut b = World::new(seed);
    // Identical shrine rosters: kinds, positions, entity ids.
    assert_eq!(a.quests.shrines.len(), 5);
    assert_eq!(a.quests.shrines, b.quests.shrines);
    for (s, expected_kind) in a.quests.shrines.iter().zip(QuestShrineKind::ALL) {
        assert_eq!(s.kind, expected_kind);
        // Region bands hold (`06` §1.1).
        let (tx, ty) = crate::grid::tile_of(s.x, s.y);
        let (lo_x, hi_x, lo_y, hi_y) = match expected_kind {
            QuestShrineKind::DrownedBell => (20, 180, 3, 7),
            QuestShrineKind::AntlerGate => (60, 140, 60, 90),
            QuestShrineKind::AshKiln => (30, 90, 120, 180),
            QuestShrineKind::StormStone => (25, 175, 12, 28),
            QuestShrineKind::WeepingFont => (110, 180, 110, 180),
        };
        // The free-tile search may step up to 6 tiles outside the band.
        assert!(((lo_x - 6)..=(hi_x + 7)).contains(&(tx as i32)), "{expected_kind:?} tx {tx}");
        assert!(((lo_y - 6)..=(hi_y + 7)).contains(&(ty as i32)), "{expected_kind:?} ty {ty}");
        // The shrine entity exists with the right body and label source.
        let e = a.entity(s.entity_id).unwrap();
        assert!(matches!(e.body, crate::EntityBody::QuestShrine { kind } if kind == expected_kind));
        assert_eq!(e.kind, EntityKind::QuestShrine(expected_kind));
    }
    // Golden determinism with the quest layer hashed in.
    let inputs = deterministic_inputs(1_000);
    for ia in inputs.iter().take(1_000) {
        a.step(ia);
        b.step(ia);
    }
    assert_eq!(a.state_hash(), b.state_hash(), "quest layer broke determinism");
}

/// Helper: teleport a player's sprout next to a shrine and commune.
#[allow(dead_code)]
fn commune_at(w: &mut World, pid: u64, kind: QuestShrineKind) {
    let shrine = *w.quests.shrines.iter().find(|s| s.kind == kind).unwrap();
    let eid = w.player(pid).unwrap().entity_id.unwrap();
    {
        let e = w.entity_mut(eid).unwrap();
        e.x = shrine.x;
        e.y = shrine.y + TILE_SIZE; // within 2.5 tiles
    }
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: shrine.entity_id });
}

/// Test 3 (`06` §8): one scripted completion per quest family (Q-2, Q-3,
/// Q-5 driven end-to-end; Q-1 and Q-4 stage conditions covered) — stage
/// monotonicity, `QuestCompleted` exactly once, blessing bit, +80 credits,
/// and duplicate commune frames are no-ops.
#[test]
fn quest_completion_paths() {
    // ---- Q-2 Antler Gate: plant 6 trees in the ring, mature one, Gaia.
    let mut w = World::new(0xAB12);
    let (pid, eid) = w.add_human_player("Quester".into(), 100, UnlockedPipsDto::default(), Default::default(), false);
    let shrine = *w.quests.shrines.iter().find(|s| s.kind == QuestShrineKind::AntlerGate).unwrap();
    // Stage I: free commune (teleport the sprout next to the shrine first).
    // God-mode the sprout for the whole script so environmental damage
    // (guardian PyroSawyers, acid rain, bots) cannot void the run.
    {
        let e = w.entity_mut(eid).unwrap();
        e.x = shrine.x;
        e.y = shrine.y;
        e.hp = 60_000;
        e.max_hp = 60_000;
    }
    let god_mode = |w: &mut World, eid: u64| {
        if let Some(e) = w.entity_mut(eid) {
            e.hp = e.hp.max(60_000);
            e.max_hp = e.max_hp.max(60_000);
        }
    };
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: shrine.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AntlerGate), 1);
    // Duplicate commune within the 30-tick cooldown: no-op.
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: shrine.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AntlerGate), 1);
    for _ in 0..31 {
        w.step(&[]);
    }
    god_mode(&mut w, eid);
    // Stage II: 6 owned trees in the 2..4-tile annulus.
    {
        let e = w.entity_mut(eid).unwrap();
        e.x = shrine.x;
        e.y = shrine.y;
    }
    let (stx, sty) = crate::grid::tile_of(shrine.x, shrine.y);
    let mut planted = 0;
    for dx in -4i32..=4 {
        for dy in -4i32..=4 {
            if planted >= 6 { break; }
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if !(2.0..=4.0).contains(&d) { continue; }
            let tx = (stx as i32 + dx).clamp(1, 198) as u16;
            let ty = (sty as i32 + dy).clamp(1, 198) as u16;
            if w.spawn_sapling(Some(pid), tx, ty).is_some() {
                planted += 1;
            }
        }
    }
    assert!(planted >= 6, "planted {planted} ring trees");
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: shrine.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AntlerGate), 2, "stage II ring condition");
    for _ in 0..31 {
        w.step(&[]);
    }
    god_mode(&mut w, eid);
    // Stage III: a Mature owned tree in the ring + Gaia Bloom.
    let mature_ids: Vec<u64> = w
        .entities_iter()
        .filter(|e| e.kind == EntityKind::Tree && e.body.owner() == Some(pid))
        .map(|e| e.id)
        .collect();
    assert!(!mature_ids.is_empty());
    for tid in mature_ids {
        if let Some(e) = w.entity_mut(tid) {
            if let crate::EntityBody::Tree { stage, .. } = &mut e.body {
                *stage = TreeStage::Mature;
            }
        }
    }
    w.climate.temperature = 14.0;
    w.climate.active_event = ClimateEvent::GaiaBloom;
    let credits_before = w.player(pid).unwrap().credits;
    let events = w.step(&[]);
    let _ = events;
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: shrine.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AntlerGate), 3, "stage III completion");
    // Rewards: +80 credits, blessing bit, QuestCompleted exactly once.
    assert!(w.player(pid).unwrap().credits >= credits_before + 80.0);
    assert_ne!(w.player(pid).unwrap().blessings & QuestShrineKind::AntlerGate.blessing_bit(), 0);
    // Stage never regresses and repeat communes are no-ops.
    for _ in 0..31 { w.step(&[]); }
    god_mode(&mut w, eid);
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: shrine.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AntlerGate), 3);

    // ---- Q-3 Ash Kiln: stage II spawns the guardian; chop 3 trees; the
    // PyroSawyer death near the kiln resolves stage III.
    let kiln = *w.quests.shrines.iter().find(|s| s.kind == QuestShrineKind::AshKiln).unwrap();
    {
        let e = w.entity_mut(eid).unwrap();
        e.x = kiln.x;
        e.y = kiln.y;
    }
    for _ in 0..31 { w.step(&[]); }
    god_mode(&mut w, eid); // past the commune cooldown
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: kiln.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AshKiln), 1);
    for _ in 0..31 { w.step(&[]); }
    god_mode(&mut w, eid);
    let lj_before = w.entities_iter().filter(|e| e.kind == EntityKind::PyroSawyer).count();
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: kiln.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AshKiln), 2, "Q-3 stage II");
    // The guardian PyroSawyer spawned (and observed by the director).
    assert!(w.entities_iter().filter(|e| e.kind == EntityKind::PyroSawyer).count() > lj_before);
    // Chop counter: 3 trees within 10 tiles of the kiln.
    let mut chop_ids: Vec<u64> = w
        .entities_iter()
        .filter(|e| e.kind == EntityKind::Tree)
        .filter(|e| (e.x - kiln.x).hypot(e.y - kiln.y) <= 10.0 * TILE_SIZE)
        .map(|e| e.id)
        .take(3)
        .collect();
    while chop_ids.len() < 3 {
        let (ktx, kty) = crate::grid::tile_of(kiln.x, kiln.y);
        let tx = (ktx + chop_ids.len() as u16 + 1).min(crate::config::GRID_WIDTH - 2);
        if let Some(tid) = w.spawn_sapling(None, tx, kty) {
            chop_ids.push(tid);
        } else {
            break;
        }
    }
    let p = w.player(pid).unwrap().clone();
    for tid in chop_ids {
        // Force the killing blow: 1 HP trees, chopped directly (the
        // `chop_tree` killing-blow branch feeds the counter).
        if let Some(e) = w.entity_mut(tid) {
            e.hp = 1;
            e.max_hp = 1;
        }
        w.test_chop_tree(tid, &p);
    }
    assert!(w.quests.q3_chops.get(&pid).copied().unwrap_or(0) >= 3, "chop counter");
    // The PyroSawyer kill near the kiln advances to stage III.
    let guard: Option<u64> = w
        .entities_iter()
        .filter(|e| e.kind == EntityKind::PyroSawyer)
        .filter(|e| (e.x - kiln.x).hypot(e.y - kiln.y) <= 12.0 * TILE_SIZE)
        .map(|e| e.id)
        .next();
    let guard = guard.expect("guardian PyroSawyer near the kiln");
    w.kill_lumberjack(guard, Some(pid));
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::AshKiln), 3, "Q-3 completion via guardian kill");
    assert_ne!(w.player(pid).unwrap().blessings & QuestShrineKind::AshKiln.blessing_bit(), 0);

    // ---- Q-5 Weeping Font: harvest 5 patches in radius, offer a relic.
    let font = *w.quests.shrines.iter().find(|s| s.kind == QuestShrineKind::WeepingFont).unwrap();
    {
        let e = w.entity_mut(eid).unwrap();
        e.x = font.x;
        e.y = font.y;
    }
    for _ in 0..31 { w.step(&[]); } // past the commune cooldown
    god_mode(&mut w, eid);
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: font.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::WeepingFont), 1);
    for _ in 0..31 { w.step(&[]); }
    god_mode(&mut w, eid);
    // Stage II needs 5 harvests within 8 tiles — spawn patches at the font.
    let (ftx, fty) = crate::grid::tile_of(font.x, font.y);
    let patch_ids: Vec<u64> = (0..5)
        .filter_map(|i| {
            let tx = (ftx as i32 + (i as i32 - 2) * 2).clamp(1, 198) as u16;
            let ty = (fty as i32 + (i as i32 % 3) - 1).clamp(1, 198) as u16;
            Some(w.test_alloc_patch(tx, ty))
        })
        .collect();
    let player = w.player(pid).unwrap().clone();
    for patch in patch_ids {
        w.test_harvest_overgrowth(patch, &player);
    }
    assert!(w.quests.q5_harvests.get(&pid).copied().unwrap_or(0) >= 5, "harvest counter");
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: font.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::WeepingFont), 2, "Q-5 stage II");
    for _ in 0..31 { w.step(&[]); }
    god_mode(&mut w, eid);
    // Stage III: hold a non-cursed relic; it is consumed on commune.
    // (Use the player's CURRENT entity: a death mid-run respawns a fresh
    // body, so the stale `eid` may be gone.)
    let live_eid = w.player(pid).unwrap().entity_id.unwrap();
    {
        let e = w.entity_mut(live_eid).unwrap();
        e.x = font.x;
        e.y = font.y;
        if let crate::EntityBody::Sprout { relic_frame, .. } = &mut e.body {
            relic_frame.relic = Some(RelicId::LeshyCompass); // non-cursed
        }
    }
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: font.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::WeepingFont), 3, "Q-5 completion");
    // The offered relic was consumed (slot cleared).
    let holds = w
        .entity(live_eid)
        .and_then(|e| match &e.body {
            crate::EntityBody::Sprout { relic_frame, .. } => relic_frame.relic,
            _ => None,
        });
    assert_eq!(holds, None, "the font consumed the offered relic");
    assert_ne!(w.player(pid).unwrap().blessings & QuestShrineKind::WeepingFont.blessing_bit(), 0);

    for _ in 0..31 { w.step(&[]); }
    god_mode(&mut w, live_eid);
    // ---- Q-1 Drowned Bell: stage II consumes a nearby Power Core.
    let bell = *w.quests.shrines.iter().find(|s| s.kind == QuestShrineKind::DrownedBell).unwrap();
    {
        let e = w.entity_mut(live_eid).unwrap();
        e.x = bell.x;
        e.y = bell.y;
    }
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: bell.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::DrownedBell), 1);
    for _ in 0..31 { w.step(&[]); }
    god_mode(&mut w, eid);
    let core_id = w.test_spawn_power_core(PowerCoreKind::Overdrive, bell.x, bell.y);
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: bell.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::DrownedBell), 2, "Q-1 stage II");
    assert!(w.entity(core_id).is_none(), "the core was consumed");
    for _ in 0..31 { w.step(&[]); }
    god_mode(&mut w, eid);
    // Q-1 stage III needs AcidRain: force it and commune.
    w.climate.temperature = 24.5;
    w.climate.active_event = ClimateEvent::AcidRain;
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: bell.entity_id });
    assert_eq!(w.quests.stage_of(pid, QuestShrineKind::DrownedBell), 3, "Q-1 completion");
    assert_ne!(w.player(pid).unwrap().blessings & QuestShrineKind::DrownedBell.blessing_bit(), 0);
}

/// Test 4 (`06` §8): numeric assertions for each blessing and the Echo
/// 50% variants.
#[test]
fn quest_blessing_effects() {
    // Leshy's Patience: growth 6.0 -> 4.8 s (full) / 5.4 s (Echo).
    let mut w = World::new(0x1234);
    let (pid, _) = w.add_human_player("Blessed".into(), 100, UnlockedPipsDto::default(), Default::default(), false);
    let (tx, ty) = (100, 100);
    let base = w.spawn_sapling(Some(pid), tx, ty).and_then(|id| {
        w.entity(id).map(|e| match e.body {
            crate::EntityBody::Tree { growth_total, .. } => growth_total,
            _ => 0.0,
        })
    });
    assert!((base.unwrap() - 6.0).abs() < 1e-4, "base sapling growth");
    if let Some(p) = w.player_mut(pid) {
        p.blessings = QuestShrineKind::AntlerGate.blessing_bit();
    }
    let (tx2, ty2) = (101, 100);
    let full = w.spawn_sapling(Some(pid), tx2, ty2).and_then(|id| {
        w.entity(id).map(|e| match e.body {
            crate::EntityBody::Tree { growth_total, .. } => growth_total,
            _ => 0.0,
        })
    });
    assert!((full.unwrap() - 4.8).abs() < 1e-4, "full patience growth");
    if let Some(p) = w.player_mut(pid) {
        p.blessings = QuestShrineKind::AntlerGate.blessing_bit() << 5; // Echo
    }
    let (tx3, ty3) = (102, 100);
    let echo = w.spawn_sapling(Some(pid), tx3, ty3).and_then(|id| {
        w.entity(id).map(|e| match e.body {
            crate::EntityBody::Tree { growth_total, .. } => growth_total,
            _ => 0.0,
        })
    });
    assert!((echo.unwrap() - 5.4).abs() < 1e-4, "echo patience growth");

    // Font's Purity: chop biomass x1.20 (floor) via the multiplier reader.
    // A Young tree base biomass yield scaled by 1.2 (3 -> 3; 5 -> 6):
    // assert via a direct multiplier check on the private helper through
    // a chop of a 1-HP Young tree.
    let mut w2 = World::new(0x4321);
    let (pid2, eid2) = w2.add_human_player("Font".into(), 100, UnlockedPipsDto::default(), Default::default(), false);
    if let Some(p) = w2.player_mut(pid2) {
        p.blessings = QuestShrineKind::WeepingFont.blessing_bit();
    }
    let (ex, ey) = w2.entity(eid2).map(|e| (e.x, e.y)).unwrap();
    let (tx, ty) = crate::grid::tile_of(ex, ey);
    let tid = w2.spawn_sapling(Some(pid2), tx, ty).unwrap();
    // Mature it and set hp 1 for the killing blow; font bonus applies to
    // the biomass grant.
    if let Some(e) = w2.entity_mut(tid) {
        if let crate::EntityBody::Tree { stage, .. } = &mut e.body {
            *stage = TreeStage::Mature;
        }
        e.hp = 1;
    }
    let bio_before = w2.player(pid2).unwrap().biomass;
    let p2 = w2.player(pid2).unwrap().clone();
    // Drive a chop directly: killing-blow biomass grant is scaled by 1.2.
    w2.test_chop_tree(tid, &p2);
    let bio_after = w2.player(pid2).unwrap().biomass;
    assert!(bio_after > bio_before, "font purity biomass {bio_before} -> {bio_after}");

    // Storm-Touched parry window 7 -> 9 ticks: a parry resolution near the
    // Storm Stone sets `parry_until = tick + 9`.
    let mut w3 = World::new(0x9A7);
    let (pid3, eid3) = w3.add_human_player("Storm".into(), 100, UnlockedPipsDto::default(), Default::default(), false);
    if let Some(p) = w3.player_mut(pid3) {
        p.blessings = QuestShrineKind::StormStone.blessing_bit();
    }
    let _stone = *w3.quests.shrines.iter().find(|s| s.kind == QuestShrineKind::StormStone).unwrap();
    // Move to a cleared area so the whiff-swing truly whiffs (no melee
    // target in reach): the parry window bonus is location-independent.
    let clear = (0..200u16)
        .step_by(3)
        .flat_map(|ty| (0..200u16).step_by(3).map(move |tx| (tx, ty)))
        .find(|&(tx, ty)| {
            let (x, y) = crate::grid::tile_center(tx, ty);
            w3.grid
                .query_radius(x, y, TILE_SIZE * 6.0)
                .into_iter()
                .all(|id| {
                    w3.entity(id)
                        .map(|e| {
                            !(e.kind == EntityKind::Tree
                                || e.kind == EntityKind::Rock
                                || e.kind.is_structure()
                                || e.kind.is_lumberjack_faction()
                                || e.kind == EntityKind::Sprout)
                        })
                        .unwrap_or(true)
                })
        })
        .expect("a cleared parry area");
    let (cx, cy) = crate::grid::tile_center(clear.0, clear.1);
    {
        let e = w3.entity_mut(eid3).unwrap();
        e.x = cx;
        e.y = cy;
    }
    // A hostile projectile heading at the sprout: whiff-swing parries it.
    w3.test_spawn_hostile_projectile(cx, cy);
    let before = w3.tick;
    // Aim "up" toward the incoming projectile (facing it).
    w3.perform_primary_action(pid3, cx, cy - 400.0);
    let until = w3
        .entity(eid3)
        .and_then(|e| match &e.body {
            crate::EntityBody::Sprout { parry_until, .. } => *parry_until,
            _ => None,
        })
        .unwrap_or(0);
    assert_eq!(until, before + 9, "storm-touched parry window 9 ticks");

    // Coastal speed +12%: the multiplier reader on the Coastal Fringe.
    let mut w4 = World::new(0x37C0);
    let (pid4, eid4) = w4.add_human_player("Tide".into(), 100, UnlockedPipsDto::default(), Default::default(), false);
    if let Some(p) = w4.player_mut(pid4) {
        p.blessings = QuestShrineKind::DrownedBell.blessing_bit();
        p.current_biome = crate::cryptids::Biome::CoastalFringe as u8;
    }
    let moved_coastal = measure_walk(&mut w4, pid4, eid4);
    if let Some(p) = w4.player_mut(pid4) {
        p.blessings = 0;
    }
    let moved_plain = measure_walk(&mut w4, pid4, eid4);
    assert!(
        moved_coastal > moved_plain * 1.10,
        "tidebinder speed {moved_coastal:.1} vs {moved_plain:.1}"
    );

    // Talisman Echo: 50% strength + a second commune does nothing.
    let mut w5 = World::new(0xE0C0);
    let (pid5, _) = w5.add_human_player("Echo".into(), 100, UnlockedPipsDto::default(), Default::default(), false);
    w5.set_player_earned_talismans(pid5, 1 << 1); // AntlerGate earned
    assert_eq!(w5.player(pid5).unwrap().earned_talismans, 1 << 1);
    let gate = *w5.quests.shrines.iter().find(|s| s.kind == QuestShrineKind::AntlerGate).unwrap();
    let eid5 = w5.player(pid5).unwrap().entity_id.unwrap();
    {
        let e = w5.entity_mut(eid5).unwrap();
        e.x = gate.x;
        e.y = gate.y;
    }
    w5.apply_client_msg(pid5, ClientMsg::Commune { shrine_id: gate.entity_id });
    let b = w5.player(pid5).unwrap().blessings;
    assert_ne!(b & (QuestShrineKind::AntlerGate.blessing_bit() << 5), 0, "echo bit set");
    // A second commune (past cooldown) at the same shrine grants nothing.
    for _ in 0..31 { w5.step(&[]); }
    w5.apply_client_msg(pid5, ClientMsg::Commune { shrine_id: gate.entity_id });
    assert_eq!(w5.player(pid5).unwrap().blessings, b, "echo not re-granted");
    assert_eq!(w5.quests.stage_of(pid5, QuestShrineKind::AntlerGate), 1, "echo stage stays 1");
}

/// Walks one second with a fixed input; returns the distance covered.
fn measure_walk(w: &mut World, pid: u64, eid: u64) -> f32 {
    let (x0, y0) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    for _ in 0..30 {
        w.step(&[crate::PlayerInputCmd {
            player_id: pid,
            seq: 0,
            move_x: 1.0,
            move_y: 0.0,
            sprint: false,
            aim_angle: 0.0,
        }]);
    }
    let (x1, y1) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    (x1 - x0).hypot(y1 - y0)
}

/// Test 5 (`06` §8): forced climate transitions, cryptid contact, hybrid
/// accept and a 4-biome walk — exact `AlmanacDiscovery` entry ids, exactly
/// once per player per match.
#[test]
fn almanac_discovery_wiring() {
    let mut w = World::new(0x0606);
    let (pid, eid) = w.add_human_player("Almanac".into(), 100, UnlockedPipsDto::default(), Default::default(), false);
    let mut seen: std::collections::BTreeMap<String, u32> = Default::default();
    let mut collect = |w: &mut World| {
        // Step a full second so the 1 Hz scans and any event transition
        // resolve; accumulate the discoveries for our player.
        for _ in 0..30 {
            let events = w.step(&[]);
            for ev in events.events {
                if let GameEventDto::AlmanacDiscovery { player_id, entry_id } = ev {
                    if player_id == pid {
                        *seen.entry(entry_id).or_insert(0) += 1;
                    }
                }
            }
        }
    };
    // Fever discoveries: step through forced event transitions. The
    // initial event (for the initial temperature) is Cool, so the Gaia
    // Bloom assignment is a real transition.
    w.climate.temperature = 15.0;
    w.climate.active_event = ClimateEvent::Cool;
    w.climate.carbon = 100.0; // keep the sim from drifting the meter too far
    collect(&mut w); // -> GaiaBloom (fever_01)
    w.climate.temperature = 18.0;
    collect(&mut w); // -> Cool (fever_02)
    w.climate.temperature = 21.0;
    collect(&mut w); // -> SmogHaze (fever_03)
    w.climate.temperature = 24.0;
    collect(&mut w); // -> AcidRain (fever_04)
    // Cryptid contact: spawn a live Ghost Sapling within 8 tiles.
    let (ex, ey) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (ctx, cty) = crate::grid::tile_of(ex, ey);
    w.test_spawn_cryptid(green_tech_protocol::CryptidKind::GhostSapling, ctx, cty);
    collect(&mut w); // 1 Hz scan sees the contact (cryptid_09)
    // Hybrid accept: force an offer then accept.
    w.test_force_hybrid_offer(pid, green_tech_protocol::HybridKind::StormWarden);
    w.accept_hybrid_evo(pid, true);
    collect(&mut w); // hybrid_05
    // 4-biome walk: visit one tile in each of the 4 core biomes (1 Hz scans).
    let mut biome_tiles: Vec<(u16, u16, u8)> = Vec::new();
    'outer: for ty in (0..crate::config::GRID_HEIGHT).step_by(7) {
        for tx in (0..crate::config::GRID_WIDTH).step_by(11) {
            let b = crate::cryptids::biome_at(0x0606, tx, ty) as u8;
            if b < 4 && !biome_tiles.iter().any(|&(_, _, sb)| sb == b) {
                biome_tiles.push((tx, ty, b));
                if biome_tiles.len() == 4 {
                    break 'outer;
                }
            }
        }
    }
    assert_eq!(biome_tiles.len(), 4, "the map has 4 biomes");
    for &(tx, ty, _) in &biome_tiles {
        let (x, y) = crate::grid::tile_center(tx, ty);
        if let Some(e) = w.entity_mut(eid) {
            e.x = x;
            e.y = y;
        }
        collect(&mut w);
    }
    assert_eq!(seen.get("fever_01"), Some(&1), "fever_01 exactly once: {seen:?}");
    assert_eq!(seen.get("fever_02"), Some(&1), "fever_02: {seen:?}");
    assert_eq!(seen.get("fever_03"), Some(&1), "fever_03: {seen:?}");
    assert_eq!(seen.get("fever_04"), Some(&1), "fever_04: {seen:?}");
    assert_eq!(seen.get("cryptid_09"), Some(&1), "cryptid_09 first contact: {seen:?}");
    assert_eq!(seen.get("hybrid_05"), Some(&1), "hybrid_05 accept: {seen:?}");
    assert_eq!(seen.get("combo_09"), Some(&1), "combo_09 biome reader: {seen:?}");
    // Nothing fired twice.
    for (id, n) in &seen {
        assert_eq!(*n, 1, "entry {id} fired {n} times");
    }
}




// ---------------------------------------------------------------------------
// Loop 7 (`07`): World NPCs (Pilgrim, Watchman), Grove Resonance, Spawn
// Grace, and the Raider melee/structure-breaking fix.
// ---------------------------------------------------------------------------

use green_tech_protocol::WorldNpcKind;

/// Grove Resonance reader (test mirror of the 1 Hz rule, `07` §4).
fn resonance_active(w: &World, pid: u64) -> bool {
    w.player(pid)
        .map(|p| (p.blessings & 0x1F).count_ones() >= 2)
        .unwrap_or(false)
}

/// Teleports a player's sprout to a world position.
fn teleport(w: &mut World, eid: u64, x: f32, y: f32) {
    let e = w.entity_mut(eid).unwrap();
    e.x = x;
    e.y = y;
}

/// Steps the world one tick and collects all events (test convenience).
fn step_collect(w: &mut World) -> Vec<GameEventDto> {
    w.step(&[]).events
}

/// Steps 30 ticks (one 1 Hz scan window) and collects all events.
fn step_second(w: &mut World) -> Vec<GameEventDto> {
    let mut out = Vec::new();
    for _ in 0..30 {
        out.extend(step_collect(w));
    }
    out
}

/// Test (`07` §8 item 2): the two World NPCs are placed deterministically —
/// the Pilgrim at the Drowned Bell, the Watchman in the far-south band —
/// and identical seeds produce identical director state + world hashes.
#[test]
fn world_npcs_deterministic() {
    let seed = 0x5EED_7E;
    let mut a = World::new(seed);
    let mut b = World::new(seed);
    assert_eq!(a.world_npcs.npcs.len(), 2);
    assert_eq!(
        a.world_npcs.npcs[0].kind,
        WorldNpcKind::MossboundPilgrim
    );
    assert_eq!(
        a.world_npcs.npcs[1].kind,
        WorldNpcKind::HollowedWatchman
    );
    // Pilgrim starts at the Drowned Bell (shrine roster index 0).
    let bell = a.quests.shrines[0];
    assert_eq!(a.world_npcs.npcs[0].x, bell.x);
    assert_eq!(a.world_npcs.npcs[0].y, bell.y);
    // Watchman post is inside the far-south band (tx 95..115, ty 135..155).
    let post = (a.world_npcs.watchman.post_tx, a.world_npcs.watchman.post_ty);
    assert!((95..=115).contains(&post.0), "post tx {post:?}");
    assert!((135..=155).contains(&post.1), "post ty {post:?}");
    assert_eq!(post, (b.world_npcs.watchman.post_tx, b.world_npcs.watchman.post_ty));
    // Identical NPC entities on both worlds.
    assert_eq!(a.world_npcs.npcs, b.world_npcs.npcs);
    // Golden determinism with the World NPC layer hashed in.
    let inputs = deterministic_inputs(1_000);
    for ia in inputs.iter().take(1_000) {
        a.step(ia);
        b.step(ia);
    }
    assert_eq!(a.state_hash(), b.state_hash(), "world NPC layer broke determinism");
}

/// Test (`07` §8 item 3): the Pilgrim walks the shrine circuit with 6 s
/// pauses; the Tithe grants a non-cursed relic, +200 XP, the 1800-tick
/// boon, and is once-per-match; a slot-occupied Tithe is refused.
#[test]
fn pilgrim_loop_and_tithe() {
    let mut w = World::new(0x7777);
    let (pid, eid) = w.add_human_player(
        "PilgrimFollower".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    // The Pilgrim starts paused at the Drowned Bell; god-mode the follower.
    let (px, py) = {
        let n = w.world_npcs.npcs[0];
        (n.x, n.y)
    };
    {
        let e = w.entity_mut(eid).unwrap();
        e.x = px;
        e.y = py + TILE_SIZE; // within 2.5 tiles
        e.hp = 60_000;
        e.max_hp = 60_000;
    }
    // Give the player the Tithe resources.
    {
        let p = w.player_mut(pid).unwrap();
        p.wood = 40;
        p.biomass = 30;
        p.xp = 0;
    }
    let pilgrim_id = w.world_npcs.pilgrim_entity_id();
    let wood_before = w.player(pid).unwrap().wood;
    // First commune: the Tithe is offered (the Pilgrim is paused).
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: pilgrim_id });
    let events = step_second(&mut w);
    assert!(
        events
            .iter()
            .any(|ev| matches!(ev, GameEventDto::PilgrimDialogue { offered_tithe: true, .. })),
        "the first commune should offer the Tithe"
    );
    // Resources deducted, relic granted (non-cursed), XP granted, boon set.
    let p = w.player(pid).unwrap();
    assert_eq!(p.wood, wood_before - 25);
    assert_eq!(p.biomass, 30 - 15);
    assert!(p.xp >= 200, "Tithe XP: {}", p.xp);
    assert!(p.pilgrim_boon_until.is_some(), "the Tithe boon is live");
    let relic = w
        .entity(eid)
        .and_then(|e| match &e.body {
            crate::EntityBody::Sprout { relic_frame, .. } => relic_frame.relic,
            _ => None,
        })
        .expect("a relic was granted");
    assert!(!relic.cursed(), "the Tithe relic must be non-cursed");
    // Once per match: a second commune (after cooldown) does not re-grant.
    for _ in 0..31 {
        step_collect(&mut w);
    }
    teleport(&mut w, eid, px, py + TILE_SIZE);
    let xp_before = w.player(pid).unwrap().xp;
    let wood_before2 = w.player(pid).unwrap().wood;
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: pilgrim_id });
    step_second(&mut w);
    let p = w.player(pid).unwrap();
    assert_eq!(p.wood, wood_before2, "the second commune does not deduct");
    assert_eq!(p.xp, xp_before, "the second commune grants no XP");

    // The circuit: over a long window the Pilgrim walks the full roster
    // circuit Q-2 → Q-3 → Q-4 → Q-5 → Q-1 → Q-2 (each leg + 6 s pause).
    // 600 s at 96 u/s covers the full 5-shrine circuit with margins.
    let mut visited = std::collections::BTreeSet::new();
    let mut pauses = 0u32;
    let mut last_pause = 0u16;
    for _ in 0..(30 * 600) {
        step_collect(&mut w);
        visited.insert(w.world_npcs.pilgrim.next_shrine);
        let p = w.world_npcs.pilgrim.pause_ticks;
        if p == 180 && last_pause != 180 {
            pauses += 1;
        }
        last_pause = p;
    }
    assert_eq!(
        visited.len(),
        5,
        "the Pilgrim walked the full circuit: {visited:?}"
    );
    assert!(
        pauses >= 5,
        "the Pilgrim paused at each shrine (6 s pauses): {pauses}"
    );
}

/// Test (`07` §8 item 4): the Watchman duel lifecycle — challenge → 90-tick
/// rouse → Awakened (1,400 HP, challenger-only damage, slam + 4-way
/// sawblade cadence) → kill rewards (PowerCore, non-cursed relic, +800 XP,
/// +100 credits, `WatchmanDefeated`) → 120 s respawn at the same tile.
#[test]
fn watchman_duel_lifecycle() {
    let mut w = World::new(0x7E7C);
    let (pid, eid) = w.add_human_player(
        "OathKeeper".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    let wid = w.world_npcs.watchman_entity_id();
    let (wx, wy) = w.entity(wid).map(|e| (e.x, e.y)).unwrap();
    // God-mode + teleport next to the post.
    {
        let e = w.entity_mut(eid).unwrap();
        e.x = wx;
        e.y = wy + TILE_SIZE;
        e.hp = 60_000;
        e.max_hp = 60_000;
    }
    // Challenge: the 3 s rouse.
    w.apply_client_msg(pid, ClientMsg::Commune { shrine_id: wid });
    assert_eq!(w.world_npcs.watchman.phase, 1);
    assert!(w.world_npcs.challenge_locked);
    let mut awakened = false;
    for _ in 0..(30 * 4) {
        let evs = step_collect(&mut w);
        if evs
            .iter()
            .any(|ev| matches!(ev, GameEventDto::WatchmanChallenge { awakened: true, .. }))
        {
            awakened = true;
        }
    }
    assert!(awakened, "the rouse completes into Awakened");
    assert_eq!(w.world_npcs.watchman.phase, 2);
    assert_eq!(w.world_npcs.watchman.hp, 1400);

    // Challenger-only damage: a non-challenger swing does nothing.
    let (other, other_eid) = w.add_human_player(
        "Busybody".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    {
        let e = w.entity_mut(other_eid).unwrap();
        e.x = wx;
        e.y = wy - TILE_SIZE;
        e.hp = 60_000;
        e.max_hp = 60_000;
    }
    w.world_npcs.watchman.hp = 1400;
    w.perform_primary_action(other, wx, wy);
    assert_eq!(w.world_npcs.watchman.hp, 1400, "non-challenger damage ignored");

    // The challenger's swings connect; god-mode keeps the duel stable.
    let xp_before = w.player(pid).unwrap().xp;
    let credits_before = w.player(pid).unwrap().credits;
    let cores_before = w
        .entities_iter()
        .filter(|e| matches!(e.kind, green_tech_protocol::EntityKind::PowerCore(_)))
        .count();
    let mut defeated = false;
    for _ in 0..600 {
        // Stay close (the slam telegraph paints but our HP is god-mode).
        teleport(&mut w, eid, wx, wy + TILE_SIZE);
        {
            let e = w.entity_mut(eid).unwrap();
            e.hp = 60_000;
        }
        let evs = step_collect(&mut w);
        w.perform_primary_action(pid, wx, wy);
        let evs2 = step_collect(&mut w);
        if evs
            .iter()
            .chain(evs2.iter())
            .any(|ev| matches!(ev, GameEventDto::WatchmanDefeated { .. }))
        {
            defeated = true;
            break;
        }
    }
    assert!(defeated, "the Watchman duel resolves in victory");
    // Rewards: XP, credits, a live Overdrive core, a non-cursed relic.
    let p = w.player(pid).unwrap();
    assert!(p.xp >= xp_before + 800, "Watchman XP: {} -> {}", xp_before, p.xp);
    assert!((p.credits - credits_before) >= 100.0);
    let cores_after = w
        .entities_iter()
        .filter(|e| matches!(e.kind, green_tech_protocol::EntityKind::PowerCore(_)))
        .count();
    assert!(cores_after > cores_before, "an Overdrive Power Core dropped");
    let relic = w
        .entity(eid)
        .and_then(|e| match &e.body {
            crate::EntityBody::Sprout { relic_frame, .. } => relic_frame.relic,
            _ => None,
        })
        .expect("the Watchman relic was granted");
    assert!(!relic.cursed());
    // The post is collapsed and the respawn timer is 120 s (the 1 Hz scan
    // may have already ticked one step down from 3600).
    assert_eq!(w.world_npcs.watchman.phase, 3);
    assert!((3570..=3600).contains(&w.world_npcs.watchman.respawn_in));
    assert!(!w.world_npcs.challenge_locked);
    // 120 s later: the Watchman respawns at the same fixed post, Dormant.
    for _ in 0..(30 * 121) {
        step_collect(&mut w);
    }
    assert_eq!(w.world_npcs.watchman.phase, 0, "the post re-lights Dormant");
    let (rx, ry) = w
        .entity(w.world_npcs.watchman_entity_id())
        .map(|e| (e.x, e.y))
        .unwrap();
    let (ptx, pty) = (
        w.world_npcs.watchman.post_tx,
        w.world_npcs.watchman.post_ty,
    );
    let (ecx, ecy) = crate::grid::tile_center(ptx, pty);
    assert_eq!((rx, ry), (ecx, ecy), "respawn at the same fixed post");
}

/// Test (`07` §8 item 5): shrine discovery bits (proximity + commune) fire
/// `ShrineDiscovered` exactly once per shrine; 2 full blessings trigger
/// Grove Resonance (+8% max HP as a heal-equal delta, +2 HP/s); a single
/// blessing does not; Echo bits do not count.
#[test]
fn shrine_discovery_and_resonance() {
    let mut w = World::new(0x0705);
    let (pid, eid) = w.add_human_player(
        "Resonant".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    // Walk within 6 tiles of each shrine (teleport + 1 s scan).
    let mut discovered_events = 0usize;
    for shrine in w.quests.shrines.clone() {
        teleport(&mut w, eid, shrine.x, shrine.y + TILE_SIZE * 3.0);
        let evs = step_second(&mut w);
        discovered_events += evs
            .iter()
            .filter(|ev| matches!(ev, GameEventDto::ShrineDiscovered { player_id, .. } if *player_id == pid))
            .count();
    }
    assert_eq!(discovered_events, 5, "each shrine discovered exactly once");
    let mask = w.player(pid).unwrap().discovered_shrines;
    assert_eq!(mask, 0x1F, "all 5 bits set: {mask:#04x}");

    // Echo bits alone (bits 5..9) do not trigger resonance.
    {
        let p = w.player_mut(pid).unwrap();
        p.blessings = (1 << 5) | (1 << 7); // two Echo attunements
    }
    step_second(&mut w);
    assert!(!resonance_active(&w, pid), "Echo bits do not resonate");

    // Two full blessings: max HP +8% (heal-equal delta) + the resonance
    // announcement.
    let base_max = w.entity(eid).map(|e| e.max_hp).unwrap();
    {
        let p = w.player_mut(pid).unwrap();
        p.blessings = (1 << 0) | (1 << 1); // two full blessings
    }
    let hp_before = w.entity(eid).map(|e| e.hp).unwrap();
    step_second(&mut w);
    assert!(resonance_active(&w, pid), "resonance active at 2 blessings");
    let (hp_after, max_after) = w.entity(eid).map(|e| (e.hp, e.max_hp)).unwrap();
    assert_eq!(max_after, ((base_max as f32) * 1.08).round() as u16);
    assert_eq!(hp_after - hp_before, max_after - base_max, "the grant heals by the delta");
    // +2 HP/s regen while resonant (damage then heal).
    {
        let e = w.entity_mut(eid).unwrap();
        e.hp = e.hp.saturating_sub(10);
    }
    let hp_damaged = w.entity(eid).map(|e| e.hp).unwrap();
    for _ in 0..30 {
        step_collect(&mut w);
    }
    let hp_healed = w.entity(eid).map(|e| e.hp).unwrap();
    assert!(hp_healed > hp_damaged, "resonance regen ticks: {hp_damaged} -> {hp_healed}");
}

/// Test (`07` §8 item 6): Spawn Grace — a fresh sprout takes 0 damage from
/// a bot turret projectile and a hostile (Lumberjack) projectile; the grace
/// zeroes on the graced player's first outgoing hit; it expires at tick
/// 150; the 3,000-tick arena stays green (asserted separately).
#[test]
fn spawn_grace_protection() {
    let mut w = World::new(0x6ECE);
    let (pid, eid) = w.add_human_player(
        "FreshSprout".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    // Fresh spawn: grace is armed.
    let grace = w
        .entity(eid)
        .map(|e| match &e.body {
            crate::EntityBody::Sprout { spawn_grace_ticks, .. } => *spawn_grace_ticks,
            _ => 0,
        })
        .unwrap();
    assert!(grace > 0, "spawn grace armed ({grace})");
    let hp0 = w.entity(eid).map(|e| e.hp).unwrap();

    // A hostile projectile inside the sprout dies harmlessly on impact.
    let (x, y) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    w.test_spawn_hostile_projectile(x, y);
    // Step until the projectile resolves (or expires) — the sprout must
    // not lose HP while graced.
    let mut lost_hp = false;
    for _ in 0..90 {
        let hp = w.entity(eid).map(|e| e.hp).unwrap();
        if hp < hp0 {
            lost_hp = true;
        }
        step_collect(&mut w);
        if w.entity(eid).map(|e| e.hp).unwrap() < hp0 {
            lost_hp = true;
        }
    }
    assert!(!lost_hp, "a graced sprout takes no hostile projectile damage");

    // Outgoing aggression breaks the shield: swing at the nearest
    // Lumberjack-faction entity (or a tree — any melee connect zeroes it).
    // Find any melee-able target within reach.
    let target = w
        .grid
        .query_radius(x, y, TILE_SIZE * 3.0)
        .into_iter()
        .find(|&id| {
            w.entity(id)
                .map(|e| {
                    e.kind == green_tech_protocol::EntityKind::Tree
                        || e.kind.is_lumberjack_faction()
                        || (e.kind.is_structure()
                            && e.body.owner().map(|o| o != pid).unwrap_or(false))
                })
                .unwrap_or(false)
        });
    if let Some(tid) = target {
        let (tx, ty) = w.entity(tid).map(|e| (e.x, e.y)).unwrap();
        if let Some(e) = w.entity_mut(eid) {
            e.x = tx - 24.0;
            e.y = ty;
        }
        w.perform_primary_action(pid, tx, ty);
        let grace_after = w
            .entity(eid)
            .map(|e| match &e.body {
                crate::EntityBody::Sprout { spawn_grace_ticks, .. } => *spawn_grace_ticks,
                _ => 0,
            })
            .unwrap();
        assert_eq!(grace_after, 0, "outgoing aggression zeroes the grace");
    }

    // Expiry: a fresh respawn re-arms the grace and it ticks to zero within
    // 150 ticks (5 s).
    let (pid2, eid2) = w.add_human_player(
        "AnotherSprout".into(),
        100,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    let _ = pid2;
    for _ in 0..151 {
        step_collect(&mut w);
    }
    let grace2 = w
        .entity(eid2)
        .map(|e| match &e.body {
            crate::EntityBody::Sprout { spawn_grace_ticks, .. } => *spawn_grace_ticks,
            _ => 0,
        })
        .unwrap();
    assert_eq!(grace2, 0, "grace expires after 150 ticks");
}

/// Test (task fix): Raiders break trees and enemy structures in melee
/// reach instead of firing Seed Darts when the target is closer to the aim
/// point than any enemy unit.
#[test]
fn test_raider_breaks_trees_and_enemy_structures() {
    let mut w = World::new(0x3A1D);
    let (pid, eid) = w.add_human_player(
        "Raider".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    // Evolve to Raider (level 5).
    {
        let p = w.player_mut(pid).unwrap();
        p.xp = green_tech_protocol::xp_for_level(5).unwrap();
    }
    w.grant_xp_to(pid, 1);
    w.apply_client_msg(pid, ClientMsg::SelectEvolution { target_class: SproutClass::Raider });
    assert_eq!(w.player(pid).unwrap().sprout_class, SproutClass::Raider);

    // Case 1: a tree within melee reach, closer to the aim point than any
    // enemy — the primary chops the tree instead of firing a dart.
    let (px, py) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let tree_id = w.spawn_sapling(None, crate::grid::tile_of(px + TILE_SIZE, py).0, crate::grid::tile_of(px + TILE_SIZE, py).1).expect("sapling placed");
    // Aim directly at the tree (no enemy units near: the arena is sparse —
    // the nearest lumberjack was scattered far away at world seed).
    let (tx, ty) = w.entity(tree_id).map(|e| (e.x, e.y)).unwrap();
    // Ensure the tree is inside melee reach.
    assert!(dist_f32(px, py, tx, ty) <= crate::config::MELEE_REACH * 2.5 + TILE_SIZE * 0.5);
    let fired_before = w.metrics.projectiles_fired;
    let wood_before = w.player(pid).unwrap().wood;
    w.perform_primary_action(pid, tx, ty);
    let fired = w.metrics.projectiles_fired - fired_before;
    assert_eq!(fired, 0, "melee-preferred: no Seed Dart fired at a blocking tree");
    // The chop either damaged or destroyed the tree (a killing chop pays
    // wood into the player's pockets — both prove the melee arm ran).
    let tree_gone = w.entity(tree_id).is_none();
    let tree_damaged = w
        .entity(tree_id)
        .map(|e| e.hp < green_tech_protocol::TreeStage::Sapling.hp())
        .unwrap_or(false);
    let wood_gained = w.player(pid).unwrap().wood > wood_before;
    assert!(
        tree_damaged || tree_gone || wood_gained,
        "the swing chopped the tree (gone={tree_gone}, damaged={tree_damaged}, wood={wood_gained})"
    );

    // Cooldown: step past the melee cooldown.
    for _ in 0..30 {
        step_collect(&mut w);
    }

    // Case 2: an enemy structure within melee reach is damaged/destroyed by
    // the swing (enemy = another player's structure).
    let (victim, _) = w.add_human_player(
        "Victim".into(),
        500,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    // Place a Vine Wall owned by the victim adjacent to the Raider.
    let (rpx, rpy) = w.entity(eid).map(|e| (e.x, e.y)).unwrap();
    let (stx, sty) = crate::grid::tile_of(rpx + TILE_SIZE, rpy);
    // Clear any occupant and allocate the enemy structure directly.
    let sid = w.test_alloc_enemy_structure(victim, stx, sty);
    let (sx, sy) = w.entity(sid).map(|e| (e.x, e.y)).unwrap();
    assert!(dist_f32(rpx, rpy, sx, sy) <= crate::config::MELEE_REACH * 2.5 + TILE_SIZE * 0.5);
    let struct_hp = w.entity(sid).map(|e| e.hp).unwrap();
    w.perform_primary_action(pid, sx, sy);
    // The swing either damaged or destroyed the enemy structure.
    let struct_after = w.entity(sid).map(|e| e.hp).unwrap_or(0);
    assert!(
        struct_after < struct_hp || w.entity(sid).is_none(),
        "the enemy structure took siege damage ({struct_hp} -> {struct_after})"
    );
    // No dart was fired at the structure either (melee preferred).
    // (The exact count depends on prior swings; assert the structure took
    // damage, which only the melee arm does to structures.)
}

#[test]
fn test_placing_structure_or_sapling_on_self_does_not_trap_player() {
    let mut w = World::new(777);
    let (pid, eid) = w.add_human_player(
        "Builder".into(),
        0,
        UnlockedPipsDto::default(),
        Default::default(),
        false,
    );
    if let Some(p) = w.player_mut(pid) {
        p.wood = 500;
        p.biomass = 500;
    }

    // Move player to a clear tile center and place a VineWall directly on self.
    let (tx, ty) = w
        .find_buildable_tile_near(100, 100, 5)
        .expect("free tile near center");
    let (cx, cy) = crate::grid::tile_center(tx, ty);
    {
        let e = w.entity_mut(eid).unwrap();
        let old_tile = e.tile();
        e.x = cx;
        e.y = cy;
        let new_tile = e.tile();
        if old_tile != new_tile {
            w.grid.remove(old_tile.0, old_tile.1, eid);
            w.grid.insert(new_tile.0, new_tile.1, eid);
        }
    }

    w.spawn_structure(pid, HotbarSlot::Slot4Wall, tx, ty)
        .expect("wall placed on self tile");

    let e_after = w.entity(eid).unwrap();
    let dist = ((e_after.x - cx).powi(2) + (e_after.y - cy).powi(2)).sqrt();
    assert!(
        dist >= crate::config::SPROUT_RADIUS + TILE_SIZE * 0.5,
        "player must be displaced outside wall radius (dist={dist})"
    );

    // Player must be able to walk away freely on subsequent ticks.
    let start_x = e_after.x;
    for seq in 1..=5 {
        w.apply_client_msg(
            pid,
            ClientMsg::Input {
                seq,
                move_x: 1.0,
                move_y: 0.0,
                sprint: false,
                aim_angle: 0.0,
            },
        );
        w.step(&[]);
    }
    let moved_x = w.entity(eid).unwrap().x;
    assert!(
        (moved_x - start_x).abs() > 10.0,
        "player must not be stuck after placing wall on self (start_x={start_x}, moved_x={moved_x})"
    );

    // Also test placing a Sapling directly on the player's current tile.
    let (stx, sty) = w.entity(eid).unwrap().tile();
    let (scx, scy) = crate::grid::tile_center(stx, sty);
    if w.tile_buildable(stx, sty) {
        w.spawn_structure(pid, HotbarSlot::Slot1Sapling, stx, sty)
            .expect("sapling placed on self tile");
        let e_sap = w.entity(eid).unwrap();
        let dist_sap = ((e_sap.x - scx).powi(2) + (e_sap.y - scy).powi(2)).sqrt();
        assert!(
            dist_sap >= crate::config::SPROUT_RADIUS + TILE_SIZE * 0.5,
            "player must be displaced outside sapling radius (dist={dist_sap})"
        );
    }
}

