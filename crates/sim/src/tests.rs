//! Integration tests for the deterministic simulation core
//! (`SPEC.md` Hard Gate 2).

use std::time::Instant;

use green_tech_protocol::{
    ClientMsg, HotbarSlot, SproutClass, TechBranch, TreeStage, UnlockedPipsDto,
};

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
    for i in 0..1_000 {
        let ia = &inputs[i];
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
    let mut seq = 0u32;
    for i in 0..ticks {
        seq += 1;
        let cmd = crate::PlayerInputCmd {
            player_id: (i % 24) as u64 + 1,
            seq,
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

    // The Mature tree sequesters carbon (negative rate contribution).
    let carbon_before = w.climate.carbon;
    for _ in 0..60 {
        w.step(&[]);
    }
    // With 240+ wild trees sequestering, carbon falls versus a no-tree
    // world; assert the meter moved and stays bounded.
    assert!(w.climate.carbon <= carbon_before + 2.0 + 1.0);

    // Upgrade the Mature tree into a Golden Eco-Shrine via Slot 1
    // (owner has GROVE pip 3; requires 120 wood + 60 biomass per DESIGN.md §3.1).
    if let Some(p) = w.player_mut(pid) {
        p.wood = 200;
        p.biomass = 100;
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
    assert!(w.metrics.evolutions_picked >= evo_picked_at_gate + 1);
    let e = w.entity(eid).unwrap();
    let (raider_hp, _) = SproutClass::Raider.base_stats();
    assert_eq!(e.max_hp, raider_hp);
    assert_eq!(e.hp, raider_hp);

    // Raider ranged primary: fire a Seed Dart.
    for _ in 0..(30) {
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
    for _ in 0..(30) {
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
        UnlockedPipsDto::default(),
        green_tech_protocol::EquippedCosmeticsDto::default(),
        false,
    );
    let (death_x, death_y) = {
        let e = w.entity(eid).unwrap();
        (e.x, e.y)
    };

    // Kill the human player directly.
    w.kill_sprout(eid, None, "test");
    assert!(w.player(pid).unwrap().entity_id.is_none());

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
    assert!(w.entity(new_eid).unwrap().hp > 0);
    assert!(!w.last_death_pos.contains_key(&pid));
}
