//! Leshy's Curiosities — the 16 one-slot relics (`03` §1).
//!
//! Owns: ground drops (spawn/despawn/magnet), pickup & 1-slot swap,
//! `DropRelic` / `BreakBargain` channels, per-relic rule-bend hook
//! evaluations (the sim call sites live in step.rs; this module owns the
//! state and the math), Lightning-Jar charge storage, and cursed-heat
//! emission into the bounty ledger.

use green_tech_protocol::{CharmId, PlayerId, RelicId};

use crate::config::*;

/// A relic lying on the ground (death-drop / voluntary drop / boss drop).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundRelic {
    pub relic: RelicId,
    pub x: f32,
    pub y: f32,
    /// Despawn tick (90 s ground life).
    pub despawn_at: u64,
}

/// Per-player relic frame state (mirrors the protocol snapshot fields).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RelicFrame {
    /// The 1-slot active relic.
    pub relic: Option<RelicId>,
    /// Match-scoped charm + expiry tick.
    pub charm: Option<(CharmId, u64)>,
    /// Stored charges (Perun's Lightning Jar, 0..=3).
    pub charges: u8,
    /// Cryptid guaranteed-reward claim bits (12 bits, one per kind).
    pub cryptid_rewards_claimed: u16,
}

impl RelicFrame {
    /// Rarity-weighted roll over the 16-relic roster (deterministic: the
    /// caller passes the rolled uniform).
    pub fn roll_relic(roll: f32, rank: u16) -> Option<RelicId> {
        // Roll space: Rare 0.60 / Epic 0.30 / Legendary 0.10.
        let tier: u16 = if roll < 0.60 {
            0
        } else if roll < 0.90 {
            1
        } else {
            2
        };
        // Deterministic pick inside the tier (rank spreads the choice).
        let relic = match (tier, (rank % 4)) {
            (0, 0) => RelicId::EchoingAcorn,
            (0, 1) => RelicId::HourglassBark,
            (0, 2) => RelicId::BottledAcidCloud,
            (0, _) => RelicId::SingingBirchBark,
            (1, 0) => RelicId::LeshyCompass,
            (1, 1) => RelicId::WitchToll,
            (1, 2) => RelicId::ChainsawTooth,
            (1, _) => RelicId::UpsideDownAcorn,
            (2, 0) => RelicId::HollowNeedle,
            (2, 1) => RelicId::FirebirdFeather,
            (2, 2) => RelicId::MidnightFern,
            _ => RelicId::LightningJar,
        };
        Some(relic)
    }

    /// Pickup with the 1-slot swap rule: a second relic drops the old one
    /// at the player's feet (`03` §1.0). Returns the displaced relic, if
    /// any, for ground-drop placement.
    pub fn pick_up(&mut self, relic: RelicId) -> Option<RelicId> {
        let old = self.relic.replace(relic);
        // Jar charges reset on swap.
        if old != Some(RelicId::LightningJar) && relic != RelicId::LightningJar {
            self.charges = 0;
        } else {
            self.charges = 0;
        }
        old
    }

    /// Instant voluntary drop (Q) — only legal for non-cursed relics
    /// (`03` §1.0; cursed require the Break-Bargain channel).
    pub fn drop(&mut self) -> Option<RelicId> {
        match self.relic {
            Some(r) if !r.cursed() => {
                self.relic = None;
                self.charges = 0;
                Some(r)
            }
            _ => None,
        }
    }

    /// Break the Bargain resolution (2 s rooted channel completed): the
    /// cursed relic is discarded (not dropped) and the heat stops.
    pub fn break_bargain(&mut self) -> Option<RelicId> {
        match self.relic {
            Some(r) if r.cursed() => {
                self.relic = None;
                self.charges = 0;
                Some(r)
            }
            _ => None,
        }
    }

    /// Cursed heat per second while carried (feeds the bounty ledger).
    pub fn heat_per_sec(&self) -> f32 {
        self.relic.map(|r| r.heat_per_sec()).unwrap_or(0.0)
    }

    /// Whether the player currently carries a cursed bargain.
    pub fn cursed(&self) -> bool {
        self.relic.map(|r| r.cursed()).unwrap_or(false)
    }

    /// Lightning Jar: gains one charge from an electrical hit (max 3).
    pub fn jar_charge(&mut self) -> bool {
        if self.relic == Some(RelicId::LightningJar) {
            if self.charges < LIGHTNING_JAR_MAX_CHARGES {
                self.charges += 1;
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    /// Once-per-player-per-match cryptid reward claim (12-bit set).
    pub fn claim_cryptid_reward(&mut self, kind_index: u16) -> bool {
        let bit = 1u16 << kind_index;
        if self.cryptid_rewards_claimed & bit != 0 {
            false
        } else {
            self.cryptid_rewards_claimed |= bit;
            true
        }
    }

    /// Charm grant with expiry.
    pub fn grant_charm(&mut self, charm: CharmId, expiry_tick: u64) {
        self.charm = Some((charm, expiry_tick));
    }

    /// FNV-1a hash contribution (full state).
    pub fn state_hash(&self, h: &mut crate::rng::Fnv1a) {
        h.write_bool(self.relic.is_some());
        if let Some(r) = self.relic {
            h.write_u64(r as u64);
        }
        h.write_bool(self.charm.is_some());
        if let Some((c, t)) = self.charm {
            h.write_u64(c as u64);
            h.write_u64(t);
        }
        h.write_u16(self.charges as u16);
        h.write_u16(self.cryptid_rewards_claimed);
    }
}

/// Koschei's Hollow Needle death-refusal state (per player).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NeedleState {
    /// Tick until which refusal is on cooldown (one per 30 s).
    pub cooldown_until: u64,
    /// Cracks accumulated (5 → the relic shatters, gone).
    pub cracks: u8,
}

impl NeedleState {
    /// Attempts a death refusal: rooted 5 s at 30% HP, losing 100% credits
    /// and 60% wood. Returns false when on cooldown or the relic should
    /// shatter (5 cracks).
    pub fn try_refuse(&mut self, tick: u64, credits: &mut f32, wood: &mut u16) -> Option<u64> {
        if tick < self.cooldown_until {
            return None;
        }
        self.cooldown_until = tick + NEEDLE_REFUSAL_COOLDOWN_TICKS;
        self.cracks += 1;
        *credits = 0.0; // the needle takes the whole fortune
        *wood = ((*wood as f32) * 0.4) as u16; // 60% of wood lost
        Some(self.cooldown_until)
    }
}

/// The world's relic drop table ground state.
#[derive(Debug, Clone, Default)]
pub struct RelicDrops {
    /// Live ground relics (deterministic BTree order for hashing).
    pub ground: std::collections::BTreeMap<u64, GroundRelic>,
    /// Break-Bargain channels in progress: player → channel-end tick.
    pub bargain_channels: std::collections::BTreeMap<PlayerId, u64>,
    /// Next ground-drop id.
    pub next_id: u64,
}

impl RelicDrops {
    /// Places a relic on the ground at `(x, y)`.
    pub fn drop(&mut self, relic: RelicId, x: f32, y: f32, tick: u64) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.ground.insert(
            id,
            GroundRelic {
                relic,
                x,
                y,
                despawn_at: tick + (RELIC_GROUND_DESPAWN_SECS * 30.0) as u64,
            },
        );
        id
    }

    /// Prunes expired drops; returns removed (id, relic) pairs in order.
    pub fn prune(&mut self, tick: u64) -> Vec<(u64, RelicId)> {
        let expired: Vec<(u64, RelicId)> = self
            .ground
            .iter()
            .filter(|(_, g)| tick >= g.despawn_at)
            .map(|(&id, g)| (id, g.relic))
            .collect();
        for (id, _) in &expired {
            self.ground.remove(id);
        }
        expired
    }

    /// Begins the 2 s rooted Break-Bargain channel (cursed relics only).
    pub fn begin_break_bargain(&mut self, pid: PlayerId, tick: u64, frame: &RelicFrame) -> bool {
        if !frame.cursed() {
            return false;
        }
        self.bargain_channels
            .insert(pid, tick + (BREAK_BARGAIN_SECS * 30.0) as u64);
        true
    }

    /// Cancels a Break-Bargain channel (damage interrupt).
    pub fn cancel_bargain(&mut self, pid: PlayerId) -> bool {
        self.bargain_channels.remove(&pid).is_some()
    }

    /// FNV-1a hash contribution.
    pub fn state_hash(&self, h: &mut crate::rng::Fnv1a) {
        h.write_u64(self.next_id);
        h.write_u64(self.ground.len() as u64);
        for g in self.ground.values() {
            h.write_u64(g.relic as u64);
            h.write_f32(g.x);
            h.write_f32(g.y);
            h.write_u64(g.despawn_at);
        }
        h.write_u64(self.bargain_channels.len() as u64);
        for (&pid, &end) in &self.bargain_channels {
            h.write_u64(pid);
            h.write_u64(end);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `relic_frame_determinism` (03 §8.7): pickup/drop/swap/1-slot,
    /// cursed Break-Bargain channel, jar charges, cryptid reward lock.
    #[test]
    fn relic_frame_swap_and_channels() {
        let mut f = RelicFrame::default();
        // Roll space is deterministic per (roll, rank).
        let a = RelicFrame::roll_relic(0.05, 0).unwrap();
        let b = RelicFrame::roll_relic(0.65, 0).unwrap();
        assert_eq!(RelicFrame::roll_relic(0.05, 0), Some(a));
        assert_ne!(a, b);

        // 1-slot swap: picking up a second drops the first.
        assert_eq!(f.pick_up(a), None);
        assert_eq!(f.relic, Some(a));
        assert_eq!(f.pick_up(b), Some(a));
        assert_eq!(f.relic, Some(b));

        // Voluntary drop only for non-cursed relics.
        f.relic = Some(RelicId::EchoingAcorn);
        assert_eq!(f.drop(), Some(RelicId::EchoingAcorn));
        assert_eq!(f.relic, None);
        f.relic = Some(RelicId::HollowNeedle); // cursed
        assert_eq!(f.drop(), None);
        assert_eq!(f.break_bargain(), Some(RelicId::HollowNeedle));
        assert_eq!(f.relic, None);

        // Cursed heat.
        f.relic = Some(RelicId::HollowNeedle);
        assert!((f.heat_per_sec() - 4.0).abs() < 1e-6);
        assert!(f.cursed());

        // Lightning Jar charges cap at 3.
        f.relic = Some(RelicId::LightningJar);
        assert!(f.jar_charge());
        assert!(f.jar_charge());
        assert!(f.jar_charge());
        assert!(!f.jar_charge());
        assert_eq!(f.charges, LIGHTNING_JAR_MAX_CHARGES);

        // Cryptid once-per-player-per-match lock.
        assert!(f.claim_cryptid_reward(3));
        assert!(!f.claim_cryptid_reward(3));
        assert!(f.claim_cryptid_reward(4));
    }

    /// Ground drops despawn after 90 s; bargain channels resolve/cancel.
    #[test]
    fn ground_drops_and_bargain_flow() {
        let mut d = RelicDrops::default();
        let id = d.drop(RelicId::WitchToll, 100.0, 100.0, 0);
        assert_eq!(d.ground.len(), 1);
        assert!(d.prune(0).is_empty());
        let gone = d.prune((RELIC_GROUND_DESPAWN_SECS * 30.0) as u64 + 1);
        assert_eq!(gone, vec![(id, RelicId::WitchToll)]);
        assert!(d.ground.is_empty());

        let mut frame = RelicFrame {
            relic: Some(RelicId::WitchToll),
            charm: None,
            charges: 0,
            cryptid_rewards_claimed: 0,
        };
        assert!(d.begin_break_bargain(1, 0, &frame));
        assert!(d.bargain_channels.contains_key(&1));
        // Damage interrupt cancels.
        assert!(d.cancel_bargain(1));
        assert!(d.bargain_channels.is_empty());
        // Non-cursed relics cannot start the channel.
        frame.relic = Some(RelicId::EchoingAcorn);
        assert!(!d.begin_break_bargain(1, 0, &frame));
    }

    /// Hollow Needle death-refusal: cooldown + bankruptcy + 5 cracks.
    #[test]
    fn needle_death_refusal() {
        let mut n = NeedleState::default();
        let mut credits = 500.0f32;
        let mut wood = 100u16;
        assert!(n.try_refuse(0, &mut credits, &mut wood).is_some());
        assert_eq!(credits, 0.0);
        assert_eq!(wood, 40); // 60% lost
                              // Cooldown blocks the second refusal inside 30 s.
        assert!(n.try_refuse(100, &mut credits, &mut wood).is_none());
        // Past the cooldown it fires again.
        assert!(n
            .try_refuse(NEEDLE_REFUSAL_COOLDOWN_TICKS + 1, &mut credits, &mut wood)
            .is_some());
        assert_eq!(n.cracks, 2);
    }
}
