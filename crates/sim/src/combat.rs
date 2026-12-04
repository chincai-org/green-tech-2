//! Combat: damage application, projectiles, the legacy `moveBy` knockback
//! impulse, and axis-separated sliding collision (`SPEC.md` §4.2).

use green_tech_protocol::{EntityId, EntityKind, PlayerId, ProjectileKind};

use crate::config::*;
use crate::entities::{Entity, EntityBody, Knockback, Projectile};

/// Result of applying damage to an entity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DamageOutcome {
    pub killed: bool,
    pub target: EntityId,
}

/// Applies `raw` damage to `target`, returns whether the entity died.
/// The caller resolves drops/XP/banners on death.
pub fn apply_damage(target: &mut Entity, raw: u16) -> bool {
    if matches!(target.body, EntityBody::Tree { regrow_in: Some(_), .. }) {
        return false;
    }
    let raw = raw.max(1);
    target.take_damage(raw)
}

/// Legacy `moveBy` knockback: pushes a Sprout away from the attacker with a
/// velocity impulse decaying over `KNOCKBACK_TICKS` (6 ticks / 200ms),
/// unless the Sprout is a knockback-immune `GaiaTitan` or dashing (i-frames)
/// (`SPEC.md` §4.2); the additive momentum channel in `momentum.rs` layers on
/// top of this legacy impulse.
pub fn apply_knockback(target: &mut Entity, from_x: f32, from_y: f32) {
    let (knockback_immune, is_sprout) = match &target.body {
        EntityBody::Sprout { sprout_class, .. } => {
            let immune =
                sprout_class.knockback_immune() || target.statuses.dashing > 0.0;
            (immune, true)
        }
        _ => (false, false),
    };
    if !is_sprout || knockback_immune {
        return;
    }
    let dx = target.x - from_x;
    let dy = target.y - from_y;
    let len = (dx * dx + dy * dy).sqrt().max(1e-3);
    // Impulse covers KNOCKBACK_DISTANCE over the 6-tick window.
    let speed = KNOCKBACK_DISTANCE / (KNOCKBACK_TICKS as f32 * DT);
    let vx = dx / len * speed;
    let vy = dy / len * speed;
    if let EntityBody::Sprout { knockback, .. } = &mut target.body {
        *knockback = Some(Knockback {
            vx,
            vy,
            ticks_remaining: KNOCKBACK_TICKS,
            total_ticks: KNOCKBACK_TICKS,
        });
    }
}

/// Damage taken by trees from Lumberjack-faction attackers (Brutes do `2×`).
pub fn tree_damage(attacker: EntityKind, base: u16) -> u16 {
    if attacker == EntityKind::ChainsawBrute {
        (base as f32 * BRUTE_TREE_DAMAGE_FACTOR) as u16
    } else {
        base
    }
}

/// Axis-separated sliding movement: tries X then Y, blocked by the given
/// blocking body positions (`try_move_x`, `try_move_y` in `SPEC.md` §4.2).
/// Returns the final position.
pub fn slide_move(
    mover: &Entity,
    dx: f32,
    dy: f32,
    blockers: &[(f32, f32, f32, EntityId)],
) -> (f32, f32) {
    let radius = mover.radius();
    let (mut x, mut y) = (mover.x, mover.y);

    // X axis.
    let new_x = (x + dx).clamp(radius, WORLD_SIZE - radius);
    if !circle_blocked(x, y, new_x, y, radius, blockers, mover.id) {
        x = new_x;
    }
    // Y axis (sliding: X moves independently).
    let new_y = (y + dy).clamp(radius, WORLD_SIZE - radius);
    if !circle_blocked(x, y, x, new_y, radius, blockers, mover.id) {
        y = new_y;
    }
    (x, y)
}

fn circle_blocked(
    cur_x: f32,
    cur_y: f32,
    new_x: f32,
    new_y: f32,
    radius: f32,
    blockers: &[(f32, f32, f32, EntityId)],
    self_id: EntityId,
) -> bool {
    for &(bx, by, br, id) in blockers {
        if id == self_id {
            continue;
        }
        let min_dist = radius + br;
        let min_dist_sq = min_dist * min_dist;
        let dx = new_x - bx;
        let dy = new_y - by;
        let new_dist_sq = dx * dx + dy * dy;
        if new_dist_sq < min_dist_sq {
            // If already overlapping this blocker, allow steps that move
            // strictly further away from its center so entities never get
            // permanently wedged inside a newly placed structure or tree.
            let cdx = cur_x - bx;
            let cdy = cur_y - by;
            let cur_dist_sq = cdx * cdx + cdy * cdy;
            if cur_dist_sq < min_dist_sq && new_dist_sq > cur_dist_sq {
                continue;
            }
            return true;
        }
    }
    false
}

/// Spawns a projectile description (the World materializes it into the arena).
#[allow(clippy::too_many_arguments)]
pub fn spawn_projectile(
    owner: PlayerId,
    kind: ProjectileKind,
    x: f32,
    y: f32,
    dir_x: f32,
    dir_y: f32,
    speed: f32,
    damage: u16,
    life_secs: f32,
) -> Projectile {
    let len = (dir_x * dir_x + dir_y * dir_y).sqrt().max(1e-3);
    Projectile {
        id: 0, // assigned by the World
        owner,
        kind,
        x,
        y,
        vx: dir_x / len * speed,
        vy: dir_y / len * speed,
        damage,
        life: life_secs,
        radius: 3.0,
        slow: None,
        aoe_radius: None,
        hostile: false,
        sprout_sapling: false,
        color: match kind {
            ProjectileKind::PoliceLaser => "#ffff00",
            ProjectileKind::CryoRound => "#a8e6ff",
            ProjectileKind::TwinLaser => "#40E0D0",
            ProjectileKind::SeedShot => "#2e8b57",
            ProjectileKind::MortarShell => "#8B4513",
            ProjectileKind::SeedDart => "#7c521d",
            ProjectileKind::SmogGlob => "#808080",
            ProjectileKind::FlameWave => "#ff6a00",
            ProjectileKind::ScorchBolt => "#ff4500",
            ProjectileKind::BossSawblade => "#c0c0c0",
            ProjectileKind::ThornLance => "#7cfc00",
            ProjectileKind::ArcBolt => "#00e5ff",
            ProjectileKind::GaleChakram => "#b0e0e6",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use green_tech_protocol::TILE_SIZE;

    fn sprout(id: EntityId, x: f32, y: f32) -> Entity {
        Entity {
            id,
            kind: EntityKind::Sprout,
            x,
            y,
            hp: 100,
            max_hp: 100,
            statuses: crate::entities::Statuses::idle(),
            body: EntityBody::Sprout {
                owner: 1,
                is_bot: false,
                sprout_class: green_tech_protocol::SproutClass::Sproutling,
                level: 1,
                facing: green_tech_protocol::Direction::Front,
                melee_cooldown: 0.0,
                ability_cooldown: 0.0,
                knockback: None,
                hotbar_cooldowns: [0.0; 5],
                brain: None,
                aoe_stomp: false,
                firebird_until: None,
                momentum: crate::momentum::MomentumChannel::new(),
                relic_frame: crate::relics::RelicFrame::default(),
                hybrid: None,
                hybrid_offer_until: None,
                hybrid_counters: crate::chains::HybridCounters::default(),
                bloom_charge_at: None,
                parry_until: None,
                parry_lockout_until: None,
                secondary_cooldown: 0.0,
                overdrive_secs: 0.0,
                spawn_grace_ticks: 0,
            },
            angle: 0.0,
            last_hit_by: None,
            shield: 0,
            boss_phase: None,
        }
    }

    #[test]
    fn damage_kills_at_zero() {
        let mut e = sprout(1, 100.0, 100.0);
        assert!(!apply_damage(&mut e, 40));
        assert_eq!(e.hp, 60);
        assert!(apply_damage(&mut e, 60));
        assert_eq!(e.hp, 0);
    }

    #[test]
    fn knockback_applies_to_sproutling() {
        let mut e = sprout(1, 500.0, 500.0);
        apply_knockback(&mut e, 480.0, 500.0);
        match &e.body {
            EntityBody::Sprout { knockback, .. } => {
                let kb = knockback.expect("knockback applied");
                assert_eq!(kb.ticks_remaining, KNOCKBACK_TICKS);
                // Pushed away from the attacker (+x direction).
                assert!(kb.vx > 0.0 && kb.vy.abs() < kb.vx.abs());
            }
            _ => panic!("not a sprout"),
        }
    }

    #[test]
    fn gaia_titan_and_dash_are_knockback_immune() {
        let mut titan = sprout(1, 500.0, 500.0);
        if let EntityBody::Sprout { sprout_class, .. } = &mut titan.body {
            *sprout_class = green_tech_protocol::SproutClass::GaiaTitan;
        }
        apply_knockback(&mut titan, 480.0, 500.0);
        if let EntityBody::Sprout { knockback, .. } = &titan.body {
            assert!(knockback.is_none());
        }

        let mut dashing = sprout(2, 500.0, 500.0);
        dashing.statuses.dashing = 0.2;
        apply_knockback(&mut dashing, 480.0, 500.0);
        if let EntityBody::Sprout { knockback, .. } = &dashing.body {
            assert!(knockback.is_none());
        }
    }

    #[test]
    fn slide_move_blocks_on_wall_and_slides_along_it() {
        let mover = sprout(1, 500.0, 500.0);
        // A wall tile centered at (600, 500) with tile radius.
        let wall = (600.0, 500.0, TILE_SIZE * 0.5, 99u64);
        let blockers = vec![wall];

        // Moving right (+x) into the wall: X blocked, stays ~500.
        let (x, y) = slide_move(&mover, 60.0, 0.0, &blockers);
        assert!(x < 545.0, "x = {x}");
        assert_eq!(y, 500.0);

        // Moving diagonally down-right: X blocked by wall but Y slides.
        let (x, y) = slide_move(&mover, 60.0, 60.0, &blockers);
        assert!(x < 545.0, "x = {x}");
        assert_eq!(y, 560.0);
    }

    #[test]
    fn slide_move_allows_escaping_existing_overlap() {
        // Mover placed directly on top of a wall center (500, 500).
        let mover = sprout(1, 500.0, 500.0);
        let wall = (500.0, 500.0, TILE_SIZE * 0.5, 99u64);
        let blockers = vec![wall];

        // Moving away (+6, 0) must not be blocked even though still < min_dist.
        let (x, y) = slide_move(&mover, 6.0, 0.0, &blockers);
        assert_eq!(x, 506.0);
        assert_eq!(y, 500.0);

        // Mover slightly offset inside the wall (510, 500): moving further out
        // (+6, 0) succeeds, while moving deeper (-6, 0) is blocked.
        let mover_off = sprout(1, 510.0, 500.0);
        let (x_out, _) = slide_move(&mover_off, 6.0, 0.0, &blockers);
        assert_eq!(x_out, 516.0);
        let (x_in, _) = slide_move(&mover_off, -6.0, 0.0, &blockers);
        assert_eq!(x_in, 510.0);
    }

    #[test]
    fn tree_damage_double_for_brutes() {
        assert_eq!(tree_damage(EntityKind::ChainsawBrute, 10), 20);
        assert_eq!(tree_damage(EntityKind::RegularLumberjack, 10), 10);
    }
}
