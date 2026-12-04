//! Loop 4 — the Six Interlocking Threads (`09` Part II, Loop 4):
//! the match-wide `QuestEcho` resonance raisers and their 1 Hz idle decay.
//!
//! All 60 Almanac entries belong to six overlapping thematic conspiracies
//! (~10 entries per thread). Threads never gate each other's *progress* —
//! they gate each other's *visibility* and world mood: at resonance `>= 3`
//! NPC murmurs deepen and torn signposts restore words; at `>= 6` the
//! thread's capstone signpost arms. The six capstone locations:
//!
//! | # | Thread | Capstone signpost |
//! | :--- | :--- | :--- |
//! | I | The Debt of Warmth | outside Ugol'noye Prilogie |
//! | II | The Salt & Bell | the Mokraya Zvonnitsa pier |
//! | III | The Stolen Lightning | inside Gromovoy's 9-rod ring |
//! | IV | The Turncoat Seed | Mile-Zero of the Rail-Scar |
//! | V | The Silent Choir | under The Weeping Font's willow |
//! | VI | Koschei's Accounting | the Rzhavaya Vetka payroll office |
//!
//! Invariants: bot-inert (Q9-7 — bots never raise a thread, so
//! `headless_bot_arena_3000_ticks` stays timing-stable), deterministic
//! (pure `QuestEcho` state, hashed in `World::state_hash()`), zero tick
//! cost (written at event sites; decay evaluated at 1 Hz).

use green_tech_protocol::{GameEventDto, PlayerId};

use crate::World;

/// Thread I — The Debt of Warmth: every fire in Lukomorye is a loan;
/// warmth is billed by the hour (`09` Part II).
pub const THREAD_WARMTH: usize = 0;
/// Thread II — The Salt & Bell: water is the world's ledger of loss; the
/// sea keeps every bell (`09` Part II).
pub const THREAD_SALT_BELL: usize = 1;
/// Thread III — The Stolen Lightning: Guild smoke grounds Perun's bolts
/// before they land — defrauded weather (`09` Part II).
pub const THREAD_LIGHTNING: usize = 2;
/// Thread IV — The Turncoat Seed: planting in bad faith vs. redemption on
/// the scar (`09` Part II).
pub const THREAD_TURNCOAT_SEED: usize = 3;
/// Thread V — The Silent Choir: the drowned voices of the marsh singing
/// in one hidden key (`09` Part II).
pub const THREAD_SILENT_CHOIR: usize = 4;
/// Thread VI — Koschei's Accounting: the Deathless cannot be killed, only
/// bankrupted (`09` Part II).
pub const THREAD_ACCOUNTING: usize = 5;

/// The canonical thread raiser (`09` Part II, Loop 4): attempts to raise
/// `thread_idx` resonance by 1 through `QuestEcho::raise` (which enforces
/// its own 90 s anti-farm cooldown and the 6-level capstone cap) and
/// announces the visibility tier crossings — level 3 (murmurs deepen) and
/// level 6 (capstone armed) — as `ThreadResonanceRaised` events.
///
/// Bot-inert (Q9-7): a bot or missing player id returns immediately, so
/// bot-only lobbies never move the resonance meters.
pub fn raise_thread_for_human(w: &mut World, player_id: PlayerId, thread_idx: usize) {
    if thread_idx >= 6 {
        return; // only the six interlocking threads exist
    }
    // Bots never progress quests (Q9-7); a missing player is equally inert.
    let is_bot = w.players.get(&player_id).map(|p| p.is_bot).unwrap_or(true);
    if is_bot {
        return;
    }
    let tick = w.tick;
    if let Some(lvl) = w.quest_echo.raise(thread_idx, tick) {
        if lvl == 3 || lvl == 6 {
            w.pending_events.push(GameEventDto::ThreadResonanceRaised {
                thread: thread_idx as u8,
                new_level: lvl,
            });
        }
    }
}

/// The 1 Hz thread upkeep (`09` §1.4 `QuestEcho`): idle threads decay
/// 1 resonance bit per 2 min (3,600 ticks). Pure function of `tick`.
pub fn step_threads_1hz(w: &mut World) {
    let tick = w.tick;
    w.quest_echo.tick_decay(tick);
}

#[cfg(test)]
mod tests {
    use super::*;
    use green_tech_protocol::{GameEventDto, UnlockedPipsDto};

    /// Fresh world + one human player (initial credits 100).
    fn world_with_human() -> (World, PlayerId) {
        let mut w = World::new(0x7C8F);
        let (pid, _) = w.add_human_player(
            "Threader".into(),
            100,
            UnlockedPipsDto::default(),
            Default::default(),
            false,
        );
        (w, pid)
    }

    /// The six thread constants are dense, ordered `0..=5`, and every one
    /// raises through the canonical raiser; a missing player id is a
    /// no-op (no panic).
    #[test]
    fn all_six_threads_raise() {
        let threads = [
            THREAD_WARMTH,
            THREAD_SALT_BELL,
            THREAD_LIGHTNING,
            THREAD_TURNCOAT_SEED,
            THREAD_SILENT_CHOIR,
            THREAD_ACCOUNTING,
        ];
        for (i, &t) in threads.iter().enumerate() {
            assert_eq!(t, i, "thread constants are dense and ordered");
        }
        let (mut w, pid) = world_with_human();
        for &t in &threads {
            w.tick = 1_000 + (t as u64) * 10_000;
            raise_thread_for_human(&mut w, pid, t);
            assert_eq!(w.quest_echo.resonance[t], 1, "thread {t} raised");
            // A missing player never moves the meters.
            raise_thread_for_human(&mut w, 9_999, t);
            assert_eq!(w.quest_echo.resonance[t], 1);
        }
        // Out-of-range indices are inert (defensive, no panic).
        raise_thread_for_human(&mut w, pid, 6);
        raise_thread_for_human(&mut w, pid, usize::MAX);
    }

    /// Bots never raise threads (Q9-7): a bot player id leaves every
    /// resonance meter at zero even far off cooldown.
    #[test]
    fn bots_are_inert() {
        let (mut w, _pid) = world_with_human();
        let bot_id = *w
            .players()
            .iter()
            .find(|(_, p)| p.is_bot)
            .map(|(id, _)| id)
            .expect("a bot in the lobby");
        w.tick = 50_000;
        for t in 0..6 {
            raise_thread_for_human(&mut w, bot_id, t);
        }
        assert!(
            w.quest_echo.resonance.iter().all(|&r| r == 0),
            "bot raises never land"
        );
    }

    /// The 90 s (2,700-tick) anti-farm cooldown: a second raise inside
    /// the window is refused; at expiry it lands.
    #[test]
    fn ninety_second_anti_farm_cooldown() {
        let (mut w, pid) = world_with_human();
        w.tick = 100;
        raise_thread_for_human(&mut w, pid, THREAD_WARMTH);
        assert_eq!(w.quest_echo.resonance[THREAD_WARMTH], 1);
        w.tick = 100 + 2_699;
        raise_thread_for_human(&mut w, pid, THREAD_WARMTH);
        assert_eq!(w.quest_echo.resonance[THREAD_WARMTH], 1, "cooldown holds");
        w.tick = 100 + 2_700;
        raise_thread_for_human(&mut w, pid, THREAD_WARMTH);
        assert_eq!(w.quest_echo.resonance[THREAD_WARMTH], 2, "expiry lands");
    }

    /// `step_threads_1hz` decays an idle thread 1 bit per 2 min (3,600
    /// ticks) and leaves a still-warm thread alone.
    #[test]
    fn two_minute_idle_decay() {
        let (mut w, pid) = world_with_human();
        w.tick = 100;
        raise_thread_for_human(&mut w, pid, THREAD_SALT_BELL);
        // First decay pass runs (last_decay_tick 0 -> tick); the thread is
        // not yet a full window idle, so nothing decays.
        w.tick = 3_610;
        step_threads_1hz(&mut w);
        assert_eq!(w.quest_echo.resonance[THREAD_SALT_BELL], 1);
        // The next pass (>= 3,610 + 3,600) finds the thread idle since
        // tick 100 and decays it by one bit.
        w.tick = 7_299;
        step_threads_1hz(&mut w);
        assert_eq!(
            w.quest_echo.resonance[THREAD_SALT_BELL], 0,
            "one full idle window decays one bit (level was 1)"
        );
    }

    /// `ThreadResonanceRaised` fires exactly at levels 3 and 6 — never in
    /// between — and the events flush with the next `step`.
    #[test]
    fn resonance_events_at_levels_three_and_six() {
        let (mut w, pid) = world_with_human();
        for k in 0..6u64 {
            w.tick = 1_000 + k * 3_000;
            raise_thread_for_human(&mut w, pid, THREAD_ACCOUNTING);
        }
        assert_eq!(w.quest_echo.resonance[THREAD_ACCOUNTING], 6);
        let events = w.step(&[]).events;
        let raised: Vec<u8> = events
            .iter()
            .filter_map(|ev| match ev {
                GameEventDto::ThreadResonanceRaised { thread, new_level }
                    if *thread as usize == THREAD_ACCOUNTING =>
                {
                    Some(*new_level)
                }
                _ => None,
            })
            .collect();
        assert_eq!(raised, vec![3, 6], "tier crossings only: {events:?}");
    }

    /// `World::state_hash()` determinism: identical seeds + identical
    /// raise sequences produce identical hashes; a divergent raise
    /// sequence hashes differently.
    #[test]
    fn state_hash_determinism() {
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
        let (mut a, pid_a) = mk(0x7C9F);
        let (mut b, pid_b) = mk(0x7C9F);
        for k in 0..4u64 {
            a.tick = 500 + k * 3_000;
            raise_thread_for_human(&mut a, pid_a, THREAD_LIGHTNING);
            b.tick = 500 + k * 3_000;
            raise_thread_for_human(&mut b, pid_b, THREAD_LIGHTNING);
        }
        for _ in 0..60 {
            a.step(&[]);
            b.step(&[]);
        }
        assert_eq!(a.state_hash(), b.state_hash(), "identical seeds + raises");

        let (mut c, pid_c) = mk(0x7C9F);
        for k in 0..4u64 {
            c.tick = 500 + k * 3_000;
            raise_thread_for_human(&mut c, pid_c, THREAD_SILENT_CHOIR);
        }
        for _ in 0..60 {
            c.step(&[]);
        }
        assert_ne!(a.state_hash(), c.state_hash(), "divergent thread raises");
    }
}
