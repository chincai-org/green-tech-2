//! The unified additive momentum law (`02` §1.2 / `05` §2.1 M1).
//!
//! One channel per Sprout: knockback, dash, recoil and wind are all
//! impulses added to `vel`; friction decays it each tick; the channel is
//! hard-capped at `MOMENTUM_CHANNEL_CAP` (480 u/s) and the *composed* speed
//! (input + momentum) passes a soft cap (`0.25` slope, `640` asymptote).
//! `WALK_SPEED` / `SPRINT_SPEED` are never touched (compatibility
//! contract C1) — this channel is purely additive.
//!
//! Also owns: Knock-Surfing (`02` §1.5.1), Mortar Recoil-Glide
//! (`02` §1.5.2), Thorn-Skip / dash-break (`02` §1.6), Grove-Glide
//! (`02` §1.4), Flow State (`02` §1.9), and the binned trap law
//! (`02` §1.7, Erratum #2 snap telegraph on Vine Snares).

use green_tech_protocol::{MomentumState, PlayerId};

use crate::config::*;

/// How a granted impulse should be treated on the channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Impulse {
    /// Magnitude in u/s (pre-decay).
    pub magnitude: f32,
    /// Unit direction (normalized by the caller or here).
    pub dir_x: f32,
    pub dir_y: f32,
    /// True when the impulse comes from a hostile source (Erratum #1:
    /// only hostile impulses can feed the Flow meter / Eco-Combo verbs).
    pub hostile: bool,
}

/// The per-Sprout authoritative momentum channel state. NOT serialized —
/// the snapshot projection is [`MomentumState`] in the protocol crate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MomentumChannel {
    /// Additive momentum velocity (u/s), hard-capped at 480.
    pub vx: f32,
    pub vy: f32,
    /// Surf-tail ticks remaining (friction 0.89 window after a surf).
    pub surf_tail_ticks: u32,
    /// Thorn-Skip tail ticks remaining (friction 0.90 window).
    pub thorn_tail_ticks: u32,
    /// Thorn-Skip lockout ticks remaining (one conversion per slow).
    pub skip_lockout_ticks: u32,
    /// Rolling count of distinct (hostile) impulse grants inside the
    /// 90-tick Flow window.
    pub flow_grants: u8,
    /// Ticks since the last impulse grant (resets the Flow window).
    pub ticks_since_grant: u32,
    /// Flow State active flag (`02` §1.9).
    pub flow: bool,
}

impl Default for MomentumChannel {
    fn default() -> Self {
        Self::new()
    }
}

impl MomentumChannel {
    pub fn new() -> Self {
        MomentumChannel {
            vx: 0.0,
            vy: 0.0,
            surf_tail_ticks: 0,
            thorn_tail_ticks: 0,
            skip_lockout_ticks: 0,
            flow_grants: 0,
            ticks_since_grant: u32::MAX,
            flow: false,
        }
    }

    /// Friction for this tick (surf/thorn tails override the base 0.78).
    fn friction(&self) -> f32 {
        if self.surf_tail_ticks > 0 {
            SURF_TAIL_FRICTION
        } else if self.thorn_tail_ticks > 0 {
            THORN_SKIP_TAIL_FRICTION
        } else {
            MOMENTUM_FRICTION
        }
    }

    /// Grants an impulse. Surfed impulses (caller pre-boosted) carry the
    /// surf tail; chain-born impulses arrive pre-decayed by the caller.
    pub fn grant_impulse(&mut self, imp: Impulse, surfed: bool) {
        let (dx, dy) = normalize(imp.dir_x, imp.dir_y);
        self.vx += dx * imp.magnitude;
        self.vy += dy * imp.magnitude;
        if surfed {
            self.surf_tail_ticks = SURF_TAIL_TICKS;
        }
        if imp.hostile {
            if self.ticks_since_grant > FLOW_WINDOW_TICKS as u32 {
                self.flow_grants = 0;
            }
            self.flow_grants = self.flow_grants.saturating_add(1);
        }
        self.ticks_since_grant = 0;
        self.clamp_channel();
    }

    /// Channel hard cap (G4).
    fn clamp_channel(&mut self) {
        let len = (self.vx * self.vx + self.vy * self.vy).sqrt();
        if len > MOMENTUM_CHANNEL_CAP {
            let k = MOMENTUM_CHANNEL_CAP / len.max(1e-6);
            self.vx *= k;
            self.vy *= k;
        }
    }

    /// One tick of friction → input brake → cap. `input_x/input_y` is the
    /// (normalized) input direction; opposing input bleeds 0.85×.
    pub fn tick(&mut self, input_x: f32, input_y: f32) {
        let f = self.friction();
        self.vx *= f;
        self.vy *= f;
        // Input brake: moving against momentum.
        let dot = self.vx * input_x + self.vy * input_y;
        if dot < 0.0 {
            self.vx *= MOMENTUM_INPUT_BRAKE;
            self.vy *= MOMENTUM_INPUT_BRAKE;
        }
        self.clamp_channel();
        if self.surf_tail_ticks > 0 {
            self.surf_tail_ticks -= 1;
        }
        if self.thorn_tail_ticks > 0 {
            self.thorn_tail_ticks -= 1;
        }
        if self.skip_lockout_ticks > 0 {
            self.skip_lockout_ticks -= 1;
        }
        self.ticks_since_grant = self.ticks_since_grant.saturating_add(1);
        if self.ticks_since_grant > FLOW_WINDOW_TICKS as u32 {
            self.flow_grants = 0;
        }
    }

    /// Composed speed from input + momentum through the soft cap:
    /// `|v| ≤ 480 → v; else 480 + (|v| − 480) × 0.25` (asymptote 640).
    pub fn composed_speed(&self, v_move: f32) -> f32 {
        let total = v_move + (self.vx * self.vx + self.vy * self.vy).sqrt();
        clamp_soft(total)
    }

    /// Effective speed zeroing (trap bins, snare root) — kills the channel.
    pub fn zero(&mut self) {
        self.vx = 0.0;
        self.vy = 0.0;
        self.surf_tail_ticks = 0;
        self.thorn_tail_ticks = 0;
        self.flow = false;
    }

    /// Surf check: is the input within ±60° of the impulse direction on
    /// the grant tick (`02` §1.5.1 — 1-tick window)?
    pub fn surfed(input_x: f32, input_y: f32, imp_x: f32, imp_y: f32) -> bool {
        let (ix, iy) = normalize(input_x, input_y);
        let (px, py) = normalize(imp_x, imp_y);
        let dot = ix * px + iy * py;
        dot >= 0.5 // cos(60°)
    }

    /// Thorn-Skip (`02` §1.6): converts the remaining slow fraction into a
    /// burst. `remaining/max` is the slow fraction; `self_inflicted` halves
    /// the conversion.
    pub fn thorn_skip(&mut self, slow_frac: f32, self_inflicted: bool) -> f32 {
        if self.skip_lockout_ticks > 0 {
            return 0.0;
        }
        self.skip_lockout_ticks = THORN_SKIP_LOCKOUT_TICKS;
        let frac = if self_inflicted {
            slow_frac * THORN_SKIP_SELF_FRAC
        } else {
            slow_frac
        };
        let bonus = THORN_SKIP_BONUS_FRAC * SPRINT_SPEED * frac;
        self.thorn_tail_ticks = THORN_SKIP_TAIL_TICKS;
        bonus
    }

    /// Flow State evaluation (`02` §1.9): 3+ distinct hostile impulse
    /// grants in the 90-tick window with speed never below the floor.
    /// Returns the new flow flag.
    pub fn evaluate_flow(&mut self, composed_speed: f32) -> bool {
        if !self.flow {
            if self.flow_grants >= FLOW_TECH_COUNT && composed_speed >= FLOW_SPEED_FLOOR {
                self.flow = true;
            }
        } else {
            // Exit: speed dips below the floor, or the window expires
            // without a new grant.
            if composed_speed < FLOW_SPEED_FLOOR
                || self.ticks_since_grant > FLOW_WINDOW_TICKS as u32
            {
                self.flow = false;
            }
        }
        self.flow
    }

    /// Snapshot projection (`02` §1.2; only serialized for Sprout entities
    /// in the local viewport).
    pub fn projection(&self) -> MomentumState {
        MomentumState {
            vx: self.vx,
            vy: self.vy,
            impulse_events: self.flow_grants as u32,
            flow: self.flow,
        }
    }

    /// Hostile-only Flow meter contribution guard (Erratum #1): own Spike
    /// Walls, own Willow pools and own Mortar recoil never increment the
    /// meter — the caller passes `hostile: false` for those impulses.
    pub fn hostile_or_zero(&self) -> u32 {
        self.flow_grants as u32
    }
}

/// The composed-speed soft cap: `|v| ≤ 480 → v`, else
/// `480 + (|v| − 480) × 0.25` (asymptote 640).
pub fn clamp_soft(v: f32) -> f32 {
    if v <= SOFT_CAP_ONSET {
        v
    } else {
        SOFT_CAP_ONSET + (v - SOFT_CAP_ONSET) * SOFT_CAP_SLOPE
    }
}

#[inline]
fn normalize(x: f32, y: f32) -> (f32, f32) {
    let len = (x * x + y * y).sqrt();
    if len < 1e-5 {
        (0.0, 0.0)
    } else {
        (x / len, y / len)
    }
}

/// The binned trap effect for an incoming speed (`02` §1.7). Returns the
/// (root_secs, slow_secs, slow_factor) triple; `None` = no trigger.
pub fn trap_effect(v_in: f32) -> Option<(f32, f32, f32)> {
    if v_in < TRAP_TRIGGER_FLOOR {
        return None;
    }
    if v_in <= TRAP_BIN1_MAX {
        Some((0.0, TRAP_BIN1_SLOW_SECS, TRAP_BIN1_SLOW_FACTOR))
    } else if v_in <= TRAP_BIN2_MAX {
        Some((
            TRAP_BIN2_ROOT_SECS,
            TRAP_BIN2_SLOW_SECS,
            TRAP_BIN2_SLOW_FACTOR,
        ))
    } else {
        // Bin 3 (> 480): shatter — root + residual slow falls out of the
        // root itself; slow fields are zeroed.
        Some((TRAP_BIN3_ROOT_SECS, 0.0, 0.0))
    }
}

/// Per-Sprout Vine Snare record (the trapper's own state).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VineSnare {
    /// Owner of the snare.
    pub owner: PlayerId,
    /// Tile the snare occupies.
    pub tx: u16,
    pub ty: u16,
    /// Armed at tick (spawn + `VINE_SNARE_ARM_TICKS`).
    pub armed_at: u64,
    /// Despawn tick.
    pub despawn_at: u64,
    /// Snap telegraph window: once a victim steps on it, the root locks
    /// `VINE_SNARE_SNAP_TICKS` later (Erratum #2 / Three-Tell Rule).
    pub snap_until: Option<u64>,
    /// Victim already committed (the snap is resolving for them).
    pub snap_victim: Option<PlayerId>,
}

/// Trap-bin entry helper: does this entity trip the snare at `v`?
pub fn snare_trips(v: f32) -> bool {
    v >= TRAP_TRIGGER_FLOOR
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `momentum_law` (02 §5.9.2): channel ≤ 480, composed ≤ 640.1, slope
    /// ≤ 0.25 + ε above the onset, single impulse decay and drift.
    #[test]
    fn momentum_channel_caps_and_soft_cap() {
        let mut ch = MomentumChannel::new();
        // Stack boss slams (the biggest hostile impulse) in one direction.
        for _ in 0..10 {
            ch.grant_impulse(
                Impulse {
                    magnitude: IMPULSE_BOSS_SLAM,
                    dir_x: 1.0,
                    dir_y: 0.0,
                    hostile: true,
                },
                false,
            );
        }
        let len = (ch.vx * ch.vx + ch.vy * ch.vy).sqrt();
        assert!(
            len <= MOMENTUM_CHANNEL_CAP + 1e-3,
            "channel must hard-cap at 480, got {len}"
        );
        // Composed with sprint through the soft cap.
        let composed = ch.composed_speed(SPRINT_SPEED);
        assert!(
            composed <= SPEED_ASYMPTOTE + 0.1,
            "composed speed must stay under the 640 asymptote, got {composed}"
        );
        // Laser surf case: 320 sprint + 412 surfed laser = 732 raw → 543.
        let soft = clamp_soft(732.0);
        assert!(
            (soft - 543.0).abs() < 1.0,
            "laser case 732 → ~543, got {soft}"
        );
        // Slope: d(clamp_soft)/d(raw) = 0.25 above the onset.
        let d = clamp_soft(600.0) - clamp_soft(599.0);
        assert!((d - SOFT_CAP_SLOPE).abs() < 1e-4);
    }

    #[test]
    fn single_impulse_decays_fast() {
        let mut ch = MomentumChannel::new();
        ch.grant_impulse(
            Impulse {
                magnitude: 480.0,
                dir_x: 1.0,
                dir_y: 0.0,
                hostile: true,
            },
            false,
        );
        // 0.5 s = 15 ticks of 0.78 friction.
        for _ in 0..15 {
            ch.tick(0.0, 0.0);
        }
        assert!(
            ch.vx.abs() < 480.0 * 0.05,
            "impulse must decay below 5% in 0.5 s, got {}",
            ch.vx
        );
        // Total drift of a single 480 impulse: sum 480 * 0.78^i * dt ≈ 72 u
        // (within the legacy ±10% feel band of 19.2 u per legacy tick-share
        // × 6 ≈ 72 u over the 6-tick shove at this magnitude).
        let mut ch2 = MomentumChannel::new();
        ch2.grant_impulse(
            Impulse {
                magnitude: IMPULSE_MELEE,
                dir_x: 1.0,
                dir_y: 0.0,
                hostile: true,
            },
            false,
        );
        let mut travel = 0.0;
        for _ in 0..30 {
            ch2.tick(0.0, 0.0);
            travel += ch2.vx * DT;
        }
        // 180 u/s impulse ≈ 4.5 * 180 / 30 ≈ 27 u total drift.
        assert!(travel > 0.0 && travel < 60.0, "drift {travel}");
    }

    /// `surf_timing` (02 §5.9.3): ±60° one-tick window; boost ×1.25.
    #[test]
    fn surf_window_and_boost() {
        assert!(MomentumChannel::surfed(1.0, 0.0, 1.0, 0.0));
        // 30° off: still inside ±60°.
        assert!(MomentumChannel::surfed(0.866, 0.5, 1.0, 0.0));
        // 90° off: outside.
        assert!(!MomentumChannel::surfed(0.0, 1.0, 1.0, 0.0));
        // Laser 330 → surfed 412.5.
        let boosted = IMPULSE_LASER * SURF_BOOST;
        assert!((boosted - 412.5).abs() < 0.1);
    }

    /// `thorn_skip_consumes_slow` (02 §5.9.4): conversion + lockout +
    /// self-inflicted halves.
    #[test]
    fn thorn_skip_conversion_and_lockout() {
        let mut ch = MomentumChannel::new();
        let bonus = ch.thorn_skip(1.0, false);
        assert!((bonus - 0.25 * SPRINT_SPEED).abs() < 1e-3);
        assert_eq!(ch.thorn_tail_ticks, THORN_SKIP_TAIL_TICKS);
        // Locked out: a second attempt during the window converts nothing.
        assert_eq!(ch.thorn_skip(1.0, false), 0.0);
        // Self-inflicted converts at half.
        let mut ch2 = MomentumChannel::new();
        let self_bonus = ch2.thorn_skip(1.0, true);
        assert!((self_bonus - 0.25 * SPRINT_SPEED * THORN_SKIP_SELF_FRAC).abs() < 1e-3);
    }

    /// `trap_bins` (02 §5.9.5): exact bin boundaries, < 260 never triggers.
    #[test]
    fn trap_bins_exact() {
        assert_eq!(trap_effect(259.9), None);
        assert_eq!(trap_effect(180.0), None);
        // Bin 1.
        assert_eq!(
            trap_effect(300.0),
            Some((0.0, TRAP_BIN1_SLOW_SECS, TRAP_BIN1_SLOW_FACTOR))
        );
        // Bin 2.
        assert_eq!(
            trap_effect(400.0),
            Some((
                TRAP_BIN2_ROOT_SECS,
                TRAP_BIN2_SLOW_SECS,
                TRAP_BIN2_SLOW_FACTOR
            ))
        );
        // Bin 3.
        assert_eq!(trap_effect(500.0), Some((TRAP_BIN3_ROOT_SECS, 0.0, 0.0)));
        // Shatter-payoff identity: 1.8 s × 480 ≥ 864 u.
        const { assert!(TRAP_BIN3_ROOT_SECS * 480.0 >= 864.0) };
    }

    /// Flow State: 3 hostile grants in the window + speed floor; hostile-only
    /// meter (Erratum #1: own-recoil never feeds it).
    #[test]
    fn flow_state_hostile_only() {
        let mut ch = MomentumChannel::new();
        // Own recoil impulses (hostile = false) never count.
        for _ in 0..5 {
            ch.grant_impulse(
                Impulse {
                    magnitude: 60.0,
                    dir_x: 1.0,
                    dir_y: 0.0,
                    hostile: false,
                },
                false,
            );
        }
        assert_eq!(ch.flow_grants, 0);
        assert!(!ch.evaluate_flow(300.0));
        // Three hostile grants + floor speed → flow.
        for _ in 0..3 {
            ch.grant_impulse(
                Impulse {
                    magnitude: 180.0,
                    dir_x: 1.0,
                    dir_y: 0.0,
                    hostile: true,
                },
                false,
            );
        }
        assert!(ch.evaluate_flow(ch.composed_speed(0.0)));
        // Speed dip below the floor breaks flow.
        assert!(!ch.evaluate_flow(100.0));
    }
}
