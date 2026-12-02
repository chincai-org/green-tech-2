//! Fever micro-objective ground state (`04` §2.3): Pollen Clouds,
//! Temperate Stumps, Smog Towers, Rainshield Crystals, Cooling
//! Ley-Nodes/Ley-Springs, plus the Catastrophe window bookkeeping
//! (Carbon Kill-Relay, Great Planting, Avenger pip, contributor set).
//!
//! This module owns *state + math only*; the sim call sites live in
//! `step.rs`. All entity bodies are reused kinds (OvergrowthPatch-class
//! nodes / Saplings / structures) with event-scoped flags, so the wire
//! protocol and the A* occupancy semantics are untouched (`04` §2.3 wire
//! contract).

use green_tech_protocol::{PlayerId, TreeStrain};

/// One fever micro-objective node on the ground (a Cryptid/Overgrowth-class
/// body carries the site; this row is the director's per-site state).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectiveNode {
    /// Owning entity id in the arena.
    pub entity_id: u64,
    pub x: f32,
    pub y: f32,
    /// Despawn tick (lifetime).
    pub despawn_at: u64,
    /// Player currently attuning/channeling on this node, if any.
    pub claimant: Option<PlayerId>,
    /// Ticks the claimant has stood adjacent (attune + channel progress).
    pub channel_ticks: u64,
    /// Resolved (harvested / captured / planted / destroyed).
    pub resolved: bool,
}

impl ObjectiveNode {
    pub fn state_hash(&self, h: &mut crate::rng::Fnv1a) {
        h.write_u64(self.entity_id);
        h.write_f32(self.x);
        h.write_f32(self.y);
        h.write_u64(self.despawn_at);
        h.write_bool(self.claimant.is_some());
        if let Some(p) = self.claimant {
            h.write_u64(p);
        }
        h.write_u64(self.channel_ticks);
        h.write_bool(self.resolved);
    }
}

/// The fever micro-objective director (one per world, fully hashed).
#[derive(Debug, Clone, Default)]
pub struct FeverObjectives {
    /// Pollen Clouds live during Gaia Bloom.
    pub pollen_clouds: Vec<ObjectiveNode>,
    /// Smog Bellows Towers live during Smog Haze.
    pub smog_towers: Vec<ObjectiveNode>,
    /// Rainshield crystals live during Acid Rain.
    pub rainshield_crystals: Vec<ObjectiveNode>,
    /// Cooling Ley-Nodes live during the Catastrophe window.
    pub ley_nodes: Vec<ObjectiveNode>,
    /// Ley-Spring structures planted from captured nodes: `(owner, x, y,
    /// despawn_at)` — a Sapling body carries the site.
    pub ley_springs: Vec<(PlayerId, f32, f32, u64)>,
    /// Event the objective wave was armed for (re-arms on a fresh event).
    pub armed_event: Option<green_tech_protocol::ClimateEvent>,
    /// Players with an active Rainshield (charm-grade protection).
    pub rainshield_until: std::collections::BTreeMap<PlayerId, u64>,
    /// Catastrophe window bookkeeping: per-player contributions
    /// `(ley_node_captures, saplings_planted, polluters_killed)` for the
    /// Era-Averted payout (04 §2.3.6).
    pub catastrophe_contrib: std::collections::BTreeMap<PlayerId, (u32, u32, u32)>,
    /// Carbon relief already granted in this Catastrophe window via the
    /// Kill-Relay (guards against double relief for one kill).
    pub kill_reliefs: std::collections::BTreeSet<u64>,
}

impl FeverObjectives {
    /// Records one Catastrophe-window contribution for `pid`.
    pub fn record_contribution(&mut self, pid: PlayerId, kind: ContributionKind) {
        let e = self.catastrophe_contrib.entry(pid).or_insert((0, 0, 0));
        match kind {
            ContributionKind::LeyNode => e.0 += 1,
            ContributionKind::Planting => e.1 += 1,
            ContributionKind::PolluterKill => e.2 += 1,
        }
    }

    /// True when `pid` qualifies for the Era-Averted `+50 ⚡` payout
    /// (channeled a node, planted ≥ 5 saplings, or killed ≥ 2 polluters).
    pub fn qualifies_for_era_payout(&self, pid: PlayerId) -> bool {
        self.catastrophe_contrib
            .get(&pid)
            .map(|&(ley, plants, kills)| ley >= 1 || plants >= 5 || kills >= 2)
            .unwrap_or(false)
    }

    /// Resets the Catastrophe window bookkeeping (on avert or expiry).
    pub fn clear_catastrophe_window(&mut self) {
        self.catastrophe_contrib.clear();
        self.kill_reliefs.clear();
    }

    /// FNV-1a hash contribution (deterministic order via BTree collections).
    pub fn state_hash(&self, h: &mut crate::rng::Fnv1a) {
        for set in [
            &self.pollen_clouds,
            &self.smog_towers,
            &self.rainshield_crystals,
            &self.ley_nodes,
        ] {
            h.write_u64(set.len() as u64);
            for n in set {
                n.state_hash(h);
            }
        }
        h.write_u64(self.ley_springs.len() as u64);
        for &(pid, x, y, at) in &self.ley_springs {
            h.write_u64(pid);
            h.write_f32(x);
            h.write_f32(y);
            h.write_u64(at);
        }
        h.write_bool(self.armed_event.is_some());
        if let Some(e) = self.armed_event {
            h.write_u64(e as u64);
        }
        h.write_u64(self.rainshield_until.len() as u64);
        for (&pid, &until) in &self.rainshield_until {
            h.write_u64(pid);
            h.write_u64(until);
        }
        h.write_u64(self.catastrophe_contrib.len() as u64);
        for (&pid, &(a, b, c)) in &self.catastrophe_contrib {
            h.write_u64(pid);
            h.write_u32(a);
            h.write_u32(b);
            h.write_u32(c);
        }
        h.write_u64(self.kill_reliefs.len() as u64);
        for &id in &self.kill_reliefs {
            h.write_u64(id);
        }
    }
}

/// A Catastrophe-window contribution kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContributionKind {
    LeyNode,
    Planting,
    PolluterKill,
}

/// Per-player fever buff state (speed petals, ley aura, avenger pip) that
/// does not belong on the RelicFrame (event-scoped, not item-scoped).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FeverBuffs {
    /// Pollen petal-trail speed bonus expiry tick (Gaia Bloom harvest).
    pub pollen_speed_until: Option<u64>,
    /// Cooling Ley-Node Gaia-Bloom-grade personal aura expiry tick.
    pub ley_aura_until: Option<u64>,
}

impl FeverBuffs {
    pub fn state_hash(&self, h: &mut crate::rng::Fnv1a) {
        h.write_bool(self.pollen_speed_until.is_some());
        if let Some(u) = self.pollen_speed_until {
            h.write_u64(u);
        }
        h.write_bool(self.ley_aura_until.is_some());
        if let Some(u) = self.ley_aura_until {
            h.write_u64(u);
        }
    }
}

/// Rolls the 16-relic drop table for a gameplay source (`03` §1.1:
/// Stump Jackpot 20% share, tree fell 0.8%, Chainsaw Brute kill 3%,
/// CEO kill 40%, Mega kill guaranteed). `roll` is the gate draw;
/// `rank` spreads the deterministic pick inside the tier.
pub fn roll_relic_drop(
    rng: &mut crate::rng::Rng,
    gate_chance: f32,
    rank: u16,
) -> Option<green_tech_protocol::RelicId> {
    if rng.next_f32() >= gate_chance {
        return None;
    }
    let roll = rng.next_f32();
    crate::relics::RelicFrame::roll_relic(roll, rank)
}

/// The Midnight Fern strain-bloom roll (`03` §1.2.16): a uniform pick over
/// the 10 strains.
pub fn random_strain(rng: &mut crate::rng::Rng) -> TreeStrain {
    use green_tech_protocol::TreeStrain::*;
    const ALL: [TreeStrain; 10] = [
        IronbarkOak,
        GaiaCherry,
        GoldenGinkgo,
        BrambleThorn,
        VoltBirch,
        SporeCapAsh,
        FrostPine,
        BloodAlder,
        CharcoalBonsai,
        WeepingWillow,
    ];
    ALL[(rng.next_u64() % 10) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contribution_gate_and_reset() {
        let mut f = FeverObjectives::default();
        f.record_contribution(1, ContributionKind::LeyNode);
        f.record_contribution(2, ContributionKind::Planting);
        for _ in 0..5 {
            f.record_contribution(2, ContributionKind::Planting);
        }
        f.record_contribution(3, ContributionKind::PolluterKill);
        f.record_contribution(3, ContributionKind::PolluterKill);
        assert!(f.qualifies_for_era_payout(1));
        assert!(f.qualifies_for_era_payout(2));
        assert!(f.qualifies_for_era_payout(3));
        assert!(!f.qualifies_for_era_payout(4));
        f.clear_catastrophe_window();
        assert!(!f.qualifies_for_era_payout(1));
    }

    #[test]
    fn relic_drop_roll_gates_and_determinism() {
        let mut a = crate::rng::Rng::new(7);
        let mut b = crate::rng::Rng::new(7);
        // Same seed: identical gate decisions.
        for _ in 0..64 {
            assert_eq!(
                roll_relic_drop(&mut a, 0.4, 3),
                roll_relic_drop(&mut b, 0.4, 3)
            );
        }
        // A zero gate never drops.
        let mut r = crate::rng::Rng::new(9);
        assert!(roll_relic_drop(&mut r, 0.0, 0).is_none());
        // A full gate always drops one of the 16.
        let mut r = crate::rng::Rng::new(11);
        for _ in 0..32 {
            assert!(roll_relic_drop(&mut r, 1.0, 5).is_some());
        }
    }
}
