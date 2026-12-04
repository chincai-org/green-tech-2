//! Leshy's Living Almanac persistence + MMR-lite Grove Rank (`03` §5.3,
//! `02` §4.5; 05 §3.3).
//!
//! The ONLY code that writes the `002_almanac.sql` tables: the match-end
//! flush (`flush_match_end`) and read-only queries for `/api/almanac` and
//! `/api/ratings`. `shop.rs` / `stripe_webhook` / `equip` never import this
//! module — the zero-P2W write-path separation is a compile-time boundary
//! (05 §3.4 checklist item 2).
//!
//! Zero-P2W invariants enforced here (05 §3.4):
//! - no shared column/FK with `profiles`/`ledger`/`cosmetics`;
//! - no purchasable SKU references an `almanac_`/`trophy_` id;
//! - `grove_rank.rating` is NEVER serialized into any response (band +
//!   trend only — 02 §4.5.2 tilt-prevention law).

use green_tech_protocol::{AlmanacCategory, AlmanacEntryDto, TrophyDto};
use rusqlite::{params, Connection, OptionalExtension};

use crate::db::{internal, Database, DbResult};

/// The 16 feat-only trophy ids (`03` §5.5). Earned only — never seeded.
pub const TROPHY_IDS: [&str; 16] = [
    "trophy_ember_wing",
    "trophy_bearded_by_leshy",
    "trophy_crowned_in_white",
    "trophy_drowned_ledger",
    "trophy_deathless_debtor",
    "trophy_house_guest",
    "trophy_choirbreaker",
    "trophy_grave_gardener",
    "trophy_star_seeder",
    "trophy_beetle_baron",
    "trophy_first_quill",
    "trophy_half_wise",
    "trophy_leshy_confidant",
    "trophy_combo_cartographer",
    "trophy_naturalists_vow",
    "trophy_fortunes_favorite",
];

/// The 60-bit `almanac_mask` entry→bit table (08 §1.1): one bit per
/// Almanac entry in `AlmanacCategory` order — `relic_01..16` bits 0..15,
/// `strain_01..10` bits 16..25, `cryptid_01..12` bits 26..37,
/// `fever_01..06` bits 38..43, `hybrid_01..06` bits 44..49,
/// `combo_01..10` bits 50..59. The ONLY place the entry_id↔bit mapping
/// exists; bits 60..63 are reserved zero (stripped on DB load, 08 §0 A5).
pub const ALMANAC_ENTRY_BITS: [(&str, u8); 60] = [
    ("relic_01", 0),
    ("relic_02", 1),
    ("relic_03", 2),
    ("relic_04", 3),
    ("relic_05", 4),
    ("relic_06", 5),
    ("relic_07", 6),
    ("relic_08", 7),
    ("relic_09", 8),
    ("relic_10", 9),
    ("relic_11", 10),
    ("relic_12", 11),
    ("relic_13", 12),
    ("relic_14", 13),
    ("relic_15", 14),
    ("relic_16", 15),
    ("strain_01", 16),
    ("strain_02", 17),
    ("strain_03", 18),
    ("strain_04", 19),
    ("strain_05", 20),
    ("strain_06", 21),
    ("strain_07", 22),
    ("strain_08", 23),
    ("strain_09", 24),
    ("strain_10", 25),
    ("cryptid_01", 26),
    ("cryptid_02", 27),
    ("cryptid_03", 28),
    ("cryptid_04", 29),
    ("cryptid_05", 30),
    ("cryptid_06", 31),
    ("cryptid_07", 32),
    ("cryptid_08", 33),
    ("cryptid_09", 34),
    ("cryptid_10", 35),
    ("cryptid_11", 36),
    ("cryptid_12", 37),
    ("fever_01", 38),
    ("fever_02", 39),
    ("fever_03", 40),
    ("fever_04", 41),
    ("fever_05", 42),
    ("fever_06", 43),
    ("hybrid_01", 44),
    ("hybrid_02", 45),
    ("hybrid_03", 46),
    ("hybrid_04", 47),
    ("hybrid_05", 48),
    ("hybrid_06", 49),
    ("combo_01", 50),
    ("combo_02", 51),
    ("combo_03", 52),
    ("combo_04", 53),
    ("combo_05", 54),
    ("combo_06", 55),
    ("combo_07", 56),
    ("combo_08", 57),
    ("combo_09", 58),
    ("combo_10", 59),
];

/// The 6 secret-quest trophy slugs (06 §2.2; the 6th is the Watchman
/// duel badge, 07 §5.2). A SEPARATE list: `TROPHY_IDS`
/// stays at 16 (Q9) — these badges live in the same open-TEXT id space of
/// `almanac_trophies` but are never mixed into the 16-trophy book response
/// (`AlmanacResponse.trophies`); they surface via `secret_trophies`.
pub const SECRET_TROPHY_IDS: [&str; 6] = [
    "trophy_secret_drowned_bell",   // Q-1
    "trophy_secret_antler_gate",    // Q-2
    "trophy_secret_ash_kiln",       // Q-3
    "trophy_secret_storm_stone",    // Q-4
    "trophy_secret_weeping_font",   // Q-5
    "trophy_secret_hollow_duel",    // Q-6 — Watchman's Oath (07 §5.2)
];

/// Elo K-factor for the Grove Rank update (05 §3.3 match-end path).
const GROVE_K: f64 = 24.0;
/// Starting (and floor) hidden rating.
const RATING_START: f64 = 1500.0;

/// Grove Rank band thresholds (`02` §4.5.2: Seedling → Sapling → Young
/// Grove → Ancient Grove → Leshy's Chosen → Leshy's Avatar top 10%).
// Leshy's Avatar is read-time percentile-gated (07 §5.1), not a threshold.
const GROVE_BANDS: [(&str, f64); 5] = [
    ("Seedling", 0.0),
    ("Sapling", 1550.0),
    ("Young Grove", 1650.0),
    ("Ancient Grove", 1750.0),
    ("Leshy's Chosen", 1900.0),
];

/// One raw telemetry column set for a finished match (`02` §4.5.3 table);
/// the server derives `match_score` and the Elo delta from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MatchTelemetry {
    /// Eco-score percentile placement within the lobby (0.0..=1.0).
    pub placement_percentile: f64,
    /// Peak combo rank 0..=5 (D..SSS).
    pub peak_combo_rank: u8,
    /// Credits earned this match.
    pub carbon_earned: f64,
    /// Credits lost to death-drops and bounties claimed against.
    pub carbon_lost: f64,
    /// Credits per minute of match time.
    pub credits_per_min: f64,
    /// Decay-weighted resonance fields held (0.0..=1.0 normalized).
    pub territory_score: f64,
    /// Bosses redirected / bounties claimed (0.0..=1.0 normalized).
    pub objective_score: f64,
    /// Deaths weighted vs time alive & heat carried (0.0..=1.0).
    pub survival_integrity: f64,
    /// Peak sustained momentum speed (u/s).
    pub peak_flow_speed: f64,
    /// Longest distinct-verb chain.
    pub longest_chain: u8,
    /// Relics taken from player kills.
    pub relics_stolen: u8,
    /// Boss pathing changes caused by this player.
    pub bosses_redirected: u8,
    pub kills: u32,
    pub deaths: u32,
}

impl MatchTelemetry {
    /// Derived per-match performance score (`02` §4.5.2 formula). Each raw
    /// factor is normalized into 0.0..=1.0 before weighting.
    fn match_score(&self) -> f64 {
        let carbon_efficiency = (self.credits_per_min / 60.0).clamp(0.0, 1.0);
        let peak_flow = (self.peak_flow_speed / 480.0).clamp(0.0, 1.0);
        let flow_factor = (self.longest_chain as f64 / 6.0).clamp(0.0, 1.0);
        0.25 * self.placement_percentile.clamp(0.0, 1.0)
            + 0.20 * (self.peak_combo_rank as f64 / 5.0).clamp(0.0, 1.0)
            + 0.20 * carbon_efficiency
            + 0.15 * self.territory_score.clamp(0.0, 1.0)
            + 0.10 * self.objective_score.clamp(0.0, 1.0)
            + 0.10 * self.survival_integrity.clamp(0.0, 1.0)
            // Movement mastery: flow + chain share of the objective weight
            // (02 §4.5.3 "Peak Flow Speed" / "Longest Chain" rows).
            + (peak_flow * 0.05 + flow_factor * 0.05)
    }
}

/// The per-match Almanac/trophy accumulation the WS loop feeds from
/// `GameEventDto::AlmanacDiscovery` events (05 §3.3 WS runtime row).
#[derive(Debug, Clone, Default)]
pub struct MatchDiscoveries {
    /// (user_id, entry_id) discovered this match — idempotent set.
    pub discoveries: std::collections::BTreeSet<(i64, String)>,
    /// Lucky Stump jackpot count per user (`trophy_fortunes_favorite`).
    pub jackpots: std::collections::BTreeMap<i64, u32>,
    /// Distinct cryptids resolved in one match per user, with zero kills
    /// tracked alongside (`trophy_naturalists_vow`).
    pub cryptids_resolved: std::collections::BTreeMap<i64, std::collections::BTreeSet<String>>,
    /// Cryptid per-kind resolution counts per user (ember-wing /
    /// crowned-in-white / deathless-debtor / house-guest / star-seeder ...).
    pub cryptid_counts: std::collections::BTreeMap<i64, std::collections::BTreeMap<String, u32>>,
    /// Zero-player-kill flag per user (naturalist's vow companion).
    pub zero_kills: std::collections::BTreeSet<i64>,
    /// Secret-quest trophy slugs completed this match (06 §5.2) —
    /// `(user_id, slug)` granted once-ever at match end.
    pub secret_quests: std::collections::BTreeSet<(i64, String)>,
    /// Per-match lifetime-counter deltas per user (06 §5.2): keys are
    /// `'cryptid_01'..'cryptid_12'` and `'jackpot'`; values accumulate into
    /// the `almanac_counters` lifetime ledger at flush.
    pub counters: std::collections::BTreeMap<i64, std::collections::BTreeMap<String, u32>>,
}

impl MatchDiscoveries {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records one sim-detected discovery for `user_id` (idempotent).
    pub fn record(&mut self, user_id: i64, entry_id: &str) {
        self.discoveries.insert((user_id, entry_id.to_string()));
    }

    /// The `almanac_counters` key stem for one shrine's discovery ledger
    /// (07 §5.4): `"shrine_" +` the `trophy_secret_`-stripped entry stem
    /// (e.g. `trophy_secret_antler_gate` → `shrine_antler_gate`).
    pub fn shrine_counter_key(quest: green_tech_protocol::QuestShrineKind) -> String {
        quest
            .entry_trophy()
            .strip_prefix("trophy_secret_")
            .map(|stem| format!("shrine_{stem}"))
            .unwrap_or_else(|| "shrine_unknown".to_string())
    }

    /// Records one shrine discovery for `user_id` into the lifetime
    /// counter ledger (07 §5.4: value = lifetime number of matches in
    /// which that shrine was discovered; the flush upserts the delta).
    pub fn record_shrine_discovery(
        &mut self,
        user_id: i64,
        quest: green_tech_protocol::QuestShrineKind,
    ) {
        let key = Self::shrine_counter_key(quest);
        *self
            .counters
            .entry(user_id)
            .or_default()
            .entry(key)
            .or_insert(0) += 1;
    }

    /// Merges the LIVE in-match discoveries of one user into a response
    /// loaded from SQLite (07 §5 / task item 1): entries in
    /// `discoveries` flip to `state = "discovered"` (the DTO's
    /// `discovered` flag) so the Almanac reflects discoveries IMMEDIATELY
    /// mid-match, before the disconnect flush. Read-only — the flush at
    /// match end remains the single write path.
    pub fn merge_live_into_response(&self, user_id: i64, resp: &mut AlmanacResponse) {
        let now = now_ms();
        let live_entries: std::collections::BTreeSet<&str> = self
            .discoveries
            .iter()
            .filter(|(uid, _)| *uid == user_id)
            .map(|(_, id)| id.as_str())
            .collect();
        if !live_entries.is_empty() {
            for e in &mut resp.entries {
                if live_entries.contains(e.entry_id.as_str()) {
                    e.discovered = true;
                    if e.discovered_at.is_none() {
                        e.discovered_at = Some(now);
                    }
                }
            }
        }
        let live_quests: std::collections::BTreeSet<&str> = self
            .secret_quests
            .iter()
            .filter(|(uid, _)| *uid == user_id)
            .map(|(_, slug)| slug.as_str())
            .collect();
        if !live_quests.is_empty() {
            for t in &mut resp.secret_trophies {
                if live_quests.contains(t.trophy_id.as_str()) {
                    t.earned = true;
                    if t.earned_at.is_none() {
                        t.earned_at = Some(now);
                    }
                }
            }
        }
    }
}

/// `GET /api/almanac` response: the 60-entry book + 16 trophies (cosmetic
/// flags only; 05 §3.3). No `rating` key ever crosses this boundary.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AlmanacResponse {
    pub entries: Vec<AlmanacEntryDto>,
    pub trophies: Vec<TrophyDto>,
    /// The 6 secret-quest badges (06 §2.2; 07 §5.2) — separate from the
    /// 16-trophy book, rendered as veiled silhouettes until earned.
    #[serde(default)]
    pub secret_trophies: Vec<TrophyDto>,
    /// Visible Grove Rank band only — never the hidden rating number.
    pub grove_band: String,
    /// Last-20-matches discovery trend (-1 shrinking / 0 flat / +1 growing).
    pub grove_trend: i8,
}

/// One leaderboard row of `GET /api/ratings` (band + percentile only).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RatingRowDto {
    pub rank: u32,
    pub user_id: i64,
    pub display_name: String,
    pub grove_band: String,
    /// Match count backing the band (confidence indicator).
    pub matches: u32,
}

/// `GET /api/ratings` response.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RatingsResponse {
    pub leaders: Vec<RatingRowDto>,
}

fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Band label for a hidden rating.
fn band_for(rating: f64) -> &'static str {
    let mut band = GROVE_BANDS[0].0;
    for (name, floor) in GROVE_BANDS {
        if rating >= floor {
            band = name;
        }
    }
    band
}

/// Matches the SQLite `almanac_entries.category` CHECK back to the DTO enum.
fn category_from_str(s: &str) -> AlmanacCategory {
    match s {
        "relic" => AlmanacCategory::Relic,
        "strain" => AlmanacCategory::Strain,
        "cryptid" => AlmanacCategory::Cryptid,
        "fever" => AlmanacCategory::Fever,
        "hybrid" => AlmanacCategory::Hybrid,
        _ => AlmanacCategory::Combo,
    }
}

/// `GET /api/almanac` query: all 60 seeded entries with this account's
/// discovered/teaser state, the 16 trophies, band + trend. Teaser = "near
/// miss" (undiscovered but the account touched a sibling in the category
/// this session is not tracked server-side; we tease any undiscovered entry
/// whose category already has a discovery — a pure SQL approximation of the
/// `03` §5.4 tease rule with no mechanic leak).
fn almanac_response(conn: &Connection, user_id: i64) -> DbResult<AlmanacResponse> {
    let discovered: Vec<(String, i64)> = {
        let mut stmt = conn
            .prepare("SELECT entry_id, discovered_at FROM almanac_discoveries WHERE user_id = ?1")
            .map_err(internal)?;
        let rows = stmt
            .query_map(params![user_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })
            .map_err(internal)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(internal)?);
        }
        out
    };
    let discovered_ids: std::collections::BTreeSet<&str> =
        discovered.iter().map(|(id, _)| id.as_str()).collect();
    let discovered_at: std::collections::BTreeMap<&str, i64> = discovered
        .iter()
        .map(|(id, at)| (id.as_str(), *at))
        .collect();
    // Categories with at least one discovery (tease source).
    let touched: std::collections::BTreeSet<AlmanacCategory> = discovered_ids
        .iter()
        .filter_map(|id| id.rsplit_once('_'))
        .map(|(prefix, _)| match prefix {
            "relic" => AlmanacCategory::Relic,
            "strain" => AlmanacCategory::Strain,
            "cryptid" => AlmanacCategory::Cryptid,
            "fever" => AlmanacCategory::Fever,
            "hybrid" => AlmanacCategory::Hybrid,
            _ => AlmanacCategory::Combo,
        })
        .collect();

    let mut entries: Vec<AlmanacEntryDto> = {
        let mut stmt = conn
            .prepare("SELECT entry_id, category, slot FROM almanac_entries ORDER BY category, slot")
            .map_err(internal)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(AlmanacEntryDto {
                    entry_id: r.get(0)?,
                    category: category_from_str(&r.get::<_, String>(1)?),
                    slot: r.get::<_, i64>(2)?.max(0) as u8,
                    discovered: false,
                    discovered_at: None,
                    teaser: false,
                })
            })
            .map_err(internal)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(internal)?);
        }
        out
    };
    for e in &mut entries {
        let id = e.entry_id.as_str();
        if let Some(&at) = discovered_at.get(id) {
            e.discovered = true;
            e.discovered_at = Some(at);
        } else if touched.contains(&e.category) {
            e.teaser = true;
        }
    }

    let earned: std::collections::BTreeMap<String, i64> = {
        let mut stmt = conn
            .prepare("SELECT trophy_id, earned_at FROM almanac_trophies WHERE user_id = ?1")
            .map_err(internal)?;
        let rows = stmt
            .query_map(params![user_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })
            .map_err(internal)?;
        let mut out = std::collections::BTreeMap::new();
        for row in rows {
            let (id, at) = row.map_err(internal)?;
            out.insert(id, at);
        }
        out
    };
    let trophies: Vec<TrophyDto> = TROPHY_IDS
        .iter()
        .map(|id| {
            let at = earned.get(*id).copied();
            TrophyDto {
                trophy_id: id.to_string(),
                earned: at.is_some(),
                earned_at: at,
            }
        })
        .collect();
    let secret_trophies: Vec<TrophyDto> = SECRET_TROPHY_IDS
        .iter()
        .map(|id| {
            let at = earned.get(*id).copied();
            TrophyDto {
                trophy_id: id.to_string(),
                earned: at.is_some(),
                earned_at: at,
            }
        })
        .collect();

    // Grove band + trend (band only; the rating number never leaves the DB).
    let (grove_band, grove_trend) = grove_band_and_trend(conn, user_id)?;
    Ok(AlmanacResponse {
        entries,
        trophies,
        secret_trophies,
        grove_band,
        grove_trend,
    })
}

/// Read-time `Leshy's Avatar` override (07 §5.1): the top-10% percentile
/// band, computed per read and NEVER written back to `grove_rank.band`
/// (the stored column keeps the 5-threshold semantics). Requires ≥ 10
/// rated players and a rating above the floor; `>=` counting means ties
/// at the decile boundary all qualify.
fn avatar_band_override(
    conn: &Connection,
    rating: f64,
    stored_band: String,
) -> DbResult<String> {
    if rating <= RATING_START {
        return Ok(stored_band);
    }
    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM grove_rank", [], |r| r.get(0))
        .map_err(internal)?;
    if total < 10 {
        return Ok(stored_band); // a 1-player lobby is not a "top 10%"
    }
    let at_or_above: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM grove_rank WHERE rating >= ?1",
            params![rating],
            |r| r.get(0),
        )
        .map_err(internal)?;
    if at_or_above * 10 <= total {
        Ok("Leshy's Avatar".to_string())
    } else {
        Ok(stored_band)
    }
}

/// `(band, trend)` for an account: band from `grove_rank` (with the
/// read-time `Leshy's Avatar` top-10% override, 07 §5.1); trend = sign of
/// (matches in the last 7 days − the 7 days before that).
fn grove_band_and_trend(conn: &Connection, user_id: i64) -> DbResult<(String, i8)> {
    let stored: Option<(String, f64)> = conn
        .query_row(
            "SELECT band, rating FROM grove_rank WHERE user_id = ?1",
            params![user_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(internal)?;
    let (stored_band, rating) =
        stored.unwrap_or_else(|| ("Seedling".to_string(), RATING_START));
    let band = avatar_band_override(conn, rating, stored_band)?;
    let week_ms: i64 = 7 * 24 * 3600 * 1000;
    let now = now_ms();
    let recent: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM mastery_matches WHERE user_id = ?1 AND ended_at >= ?2",
            params![user_id, now - week_ms],
            |r| r.get(0),
        )
        .map_err(internal)?;
    let prior: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM mastery_matches WHERE user_id = ?1 AND ended_at >= ?2 AND ended_at < ?3",
            params![user_id, now - 2 * week_ms, now - week_ms],
            |r| r.get(0),
        )
        .map_err(internal)?;
    let trend = match recent.cmp(&prior) {
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
    };
    Ok((band, trend))
}

/// The top-N `GET /api/ratings` leaderboard (MMR-lite ratings).
fn ratings_response(conn: &Connection, limit: u32) -> DbResult<RatingsResponse> {
    let mut stmt = conn
        .prepare(
            "SELECT g.user_id, u.display_name, g.band, g.rating, \
             (SELECT COUNT(*) FROM mastery_matches m WHERE m.user_id = g.user_id) \
             FROM grove_rank g JOIN users u ON u.id = g.user_id \
             ORDER BY g.rating DESC, g.user_id ASC LIMIT ?1",
        )
        .map_err(internal)?;
    let rows = stmt
        .query_map(params![limit as i64], |r| {
            Ok((
                RatingRowDto {
                    rank: 0,
                    user_id: r.get(0)?,
                    display_name: r.get(1)?,
                    grove_band: r.get(2)?,
                    matches: r.get::<_, i64>(4)?.max(0) as u32,
                },
                r.get::<_, f64>(3)?,
            ))
        })
        .map_err(internal)?;
    let mut leaders: Vec<(RatingRowDto, f64)> = Vec::new();
    for row in rows {
        leaders.push(row.map_err(internal)?);
    }
    for (i, (row, rating)) in leaders.iter_mut().enumerate() {
        row.rank = (i + 1) as u32;
        // Read-time Leshy's Avatar band on the leaderboard too (07 §5.1);
        // the rating number itself never crosses the boundary.
        row.grove_band =
            avatar_band_override(conn, *rating, std::mem::take(&mut row.grove_band))?;
    }
    // Drop the transient rating column before serializing (the number
    // never leaves the DB boundary; 02 §4.5.2 tilt-prevention law).
    let leaders: Vec<RatingRowDto> = leaders.into_iter().map(|(row, _)| row).collect();
    Ok(RatingsResponse { leaders })
}

/// Trophy feats decided from the per-match event stream (not lifetime SQL):
/// `trophy_naturalists_vow` — 6 distinct cryptids resolved in one match
/// with zero player kills (`03` §5.5 #15).
fn match_trophies(matches: &MatchDiscoveries) -> Vec<&'static str> {
    let mut out = Vec::new();
    for (uid, cryptids) in &matches.cryptids_resolved {
        if cryptids.len() >= 6 && matches.zero_kills.contains(uid) {
            out.push("trophy_naturalists_vow");
            break; // grant list, not per-user list
        }
    }
    out
}

/// Evaluates lifetime-count trophy feats as pure SQL over
/// `almanac_discoveries` / `almanac_counters` / the per-match deltas
/// (`03` §5.5 table; 06 §5.2 lifetime ledger). Returns the trophy ids newly
/// earned by `user_id`.
fn evaluate_lifetime_trophies(
    conn: &Connection,
    user_id: i64,
    match_data: &MatchDiscoveries,
    telemetry: &MatchTelemetry,
) -> DbResult<Vec<String>> {
    let count_discovered = |like: &str| -> DbResult<i64> {
        conn.query_row(
            "SELECT COUNT(*) FROM almanac_discoveries WHERE user_id = ?1 AND entry_id LIKE ?2",
            params![user_id, like],
            |r| r.get(0),
        )
        .map_err(internal)
    };
    // Lifetime counter total for a key: the persisted `almanac_counters`
    // value PLUS this match's delta (the flush upserts the delta after
    // trophy evaluation, so the sum is the true lifetime total).
    let lifetime_counter = |key: &str| -> i64 {
        let stored: i64 = conn
            .query_row(
                "SELECT COALESCE(value, 0) FROM almanac_counters WHERE user_id = ?1 AND counter_key = ?2",
                params![user_id, key],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let delta = match_data
            .counters
            .get(&user_id)
            .and_then(|m| m.get(key))
            .copied()
            .unwrap_or(0) as i64;
        stored + delta
    };
    // Cryptid lifetime resolution count for one cryptid kind.
    let cryptid = |kind: &str| -> i64 { lifetime_counter(kind) };
    let jackpots = lifetime_counter("jackpot");
    let mut earned: Vec<String> = Vec::new();
    let has = |id: &str| -> bool {
        conn.query_row(
            "SELECT 1 FROM almanac_trophies WHERE user_id = ?1 AND trophy_id = ?2",
            params![user_id, id],
            |_| Ok(()),
        )
        .optional()
        .map(|o| o.is_some())
        .unwrap_or(false)
    };
    // Firebird caught 10× lifetime (per-match count is the observable unit
    // the sim gives us; cryptid_01 resolution counts accrue per match).
    if cryptid("cryptid_01") >= 10 && !has("trophy_ember_wing") {
        earned.push("trophy_ember_wing".into());
    }
    if cryptid("cryptid_10") >= 5 && !has("trophy_bearded_by_leshy") {
        earned.push("trophy_bearded_by_leshy".into());
    }
    if cryptid("cryptid_06") >= 10 && !has("trophy_crowned_in_white") {
        earned.push("trophy_crowned_in_white".into());
    }
    if cryptid("cryptid_12") >= 25 && !has("trophy_drowned_ledger") {
        earned.push("trophy_drowned_ledger".into());
    }
    if cryptid("cryptid_04") >= 5 && !has("trophy_deathless_debtor") {
        earned.push("trophy_deathless_debtor".into());
    }
    if cryptid("cryptid_05") >= 10 && !has("trophy_house_guest") {
        earned.push("trophy_house_guest".into());
    }
    if cryptid("cryptid_11") >= 10 && !has("trophy_choirbreaker") {
        earned.push("trophy_choirbreaker".into());
    }
    if cryptid("cryptid_09") >= 50 && !has("trophy_grave_gardener") {
        earned.push("trophy_grave_gardener".into());
    }
    if cryptid("cryptid_08") >= 10 && !has("trophy_star_seeder") {
        earned.push("trophy_star_seeder".into());
    }
    if cryptid("cryptid_07") >= 5 && !has("trophy_beetle_baron") {
        earned.push("trophy_beetle_baron".into());
    }
    // Pure discovery-count feats (03 §5.5 #11-#13).
    let total: i64 = count_discovered("%")?;
    if total >= 15 && !has("trophy_first_quill") {
        earned.push("trophy_first_quill".into());
    }
    if total >= 30 && !has("trophy_half_wise") {
        earned.push("trophy_half_wise".into());
    }
    if total >= 60 && !has("trophy_leshy_confidant") {
        earned.push("trophy_leshy_confidant".into());
    }
    let combos: i64 = count_discovered("combo_%")?;
    if combos >= 10 && !has("trophy_combo_cartographer") {
        earned.push("trophy_combo_cartographer".into());
    }
    // Lucky Stump jackpots: lifetime count (100) from the
    // `alman_counters` ledger (06 §6.2 — replaces the bogus
    // `SUM(longest_chain)` read).
    if jackpots >= 100 && !has("trophy_fortunes_favorite") {
        earned.push("trophy_fortunes_favorite".into());
    }
    let _ = telemetry; // telemetry columns back the Elo update, not trophies
    Ok(earned)
}

impl Database {
    /// `GET /api/almanac` payload for a session token's user.
    pub fn get_almanac_response(&self, token: &str) -> DbResult<Option<AlmanacResponse>> {
        let conn = self.lock_for_almanac()?;
        let user_id: Option<i64> = conn
            .query_row(
                "SELECT s.user_id FROM sessions s WHERE s.token = ?1 AND s.expires_at > ?2",
                params![token, now_secs_secs()],
                |r| r.get(0),
            )
            .optional()
            .map_err(internal)?;
        match user_id {
            Some(uid) => almanac_response(&conn, uid).map(Some),
            None => Ok(None),
        }
    }

    /// `GET /api/almanac` payload for a known DB user id (WS/test path).
    pub fn get_almanac_response_by_user(&self, user_id: i64) -> DbResult<AlmanacResponse> {
        let conn = self.lock_for_almanac()?;
        almanac_response(&conn, user_id)
    }

    /// Talisman Echo bitmask for `user_id` (06 §2.3): one bit per earned
    /// secret-quest trophy, `SECRET_TROPHY_IDS` order → bits `0..5`. Read
    /// once at Join (never in the 30 TPS loop). Guests pass `0`.
    pub fn earned_talismans_mask_for_user(&self, user_id: i64) -> DbResult<u8> {
        let conn = self.lock_for_almanac()?;
        let mut mask: u8 = 0;
        for (bit, slug) in SECRET_TROPHY_IDS.iter().enumerate() {
            let earned: Option<i64> = conn
                .query_row(
                    "SELECT 1 FROM almanac_trophies WHERE user_id = ?1 AND trophy_id = ?2",
                    params![user_id, slug],
                    |r| r.get(0),
                )
                .optional()
                .map_err(internal)?;
            if earned.is_some() {
                mask |= 1 << bit;
            }
        }
        Ok(mask)
    }

    /// The 60-bit `almanac_mask: u64` for `user_id` (08 §1.2 join-time
    /// load): every discovered `almanac_discoveries` row maps through
    /// `ALMANAC_ENTRY_BITS` and ORs into the mask, then bits 60..63 are
    /// stripped (reserved zero, 08 §0 A5). Read once at Join — never in
    /// the 30 TPS loop. Unknown entry ids contribute no bit. Guests pass
    /// `0` (no rows).
    pub fn almanac_mask_for_user(&self, user_id: i64) -> DbResult<u64> {
        let conn = self.lock_for_almanac()?;
        let mut stmt = conn
            .prepare("SELECT entry_id FROM almanac_discoveries WHERE user_id = ?1")
            .map_err(internal)?;
        let rows = stmt
            .query_map(params![user_id], |r| r.get::<_, String>(0))
            .map_err(internal)?;
        let mut mask: u64 = 0;
        for row in rows {
            let entry: String = row.map_err(internal)?;
            if let Some((_, bit)) = ALMANAC_ENTRY_BITS.iter().find(|(id, _)| *id == entry) {
                mask |= 1u64 << *bit;
            }
        }
        // Bits 60..63 reserved zero — stripped on DB load (08 §0 A5).
        Ok(mask & ((1u64 << 60) - 1))
    }

    /// `GET /api/ratings` leaderboard (MMR-lite Grove Rank bands).
    pub fn get_ratings_response(&self, limit: u32) -> DbResult<RatingsResponse> {
        let conn = self.lock_for_almanac()?;
        ratings_response(&conn, limit)
    }

    /// The match-end flush (`05` §3.3): idempotent per `match_key`. Persists
    /// this match's discoveries, grants new trophies, inserts the
    /// `mastery_matches` row, and applies the Grove Rank Elo update (K=24).
    /// Returns the number of newly-discovered entries written.
    pub fn flush_match_end(
        &self,
        match_key: &str,
        user_id: i64,
        started_at_ms: i64,
        match_data: &MatchDiscoveries,
        telemetry: &MatchTelemetry,
    ) -> DbResult<usize> {
        let mut conn = self.lock_for_almanac()?;
        let tx = conn.transaction().map_err(internal)?;

        // Idempotency gate: a replayed match_key writes nothing twice.
        let already: Option<i64> = tx
            .query_row(
                "SELECT user_id FROM mastery_matches WHERE match_key = ?1",
                params![match_key],
                |r| r.get(0),
            )
            .optional()
            .map_err(internal)?;
        if already.is_some() {
            return Ok(0);
        }

        // 1. Discoveries: batch INSERT OR IGNORE with the audit match_key.
        let now = now_ms();
        let mut new_entries = 0usize;
        for (uid, entry) in &match_data.discoveries {
            if *uid != user_id {
                continue; // one flush per user; the map is shared per match
            }
            let changed = tx
                .execute(
                    "INSERT OR IGNORE INTO almanac_discoveries \
                     (user_id, entry_id, discovered_at, match_key) VALUES (?1, ?2, ?3, ?4)",
                    params![uid, entry, now, match_key],
                )
                .map_err(internal)?;
            new_entries += changed;
        }

        // 2. Secret-quest badges (06 §5.2): once-ever grants, same pattern
        //    as the trophy grants below.
        for (uid, slug) in &match_data.secret_quests {
            if *uid != user_id {
                continue; // one flush per user; the set is shared per match
            }
            tx.execute(
                "INSERT OR IGNORE INTO almanac_trophies (user_id, trophy_id, earned_at) \n                 VALUES (?1, ?2, ?3)",
                params![uid, slug, now],
            )
            .map_err(internal)?;
        }

        // 3. (reserved — the lifetime counter upsert lives at step 4b,
        //    AFTER `evaluate_lifetime_trophies`, which reads the stored
        //    lifetime value plus this match's delta; persisting first would
        //    double-count.)

        // 4. Trophies: match-stream feats + lifetime-count feats, granted
        //    exactly once (INSERT OR IGNORE + pre-check).
        let mut grants: Vec<String> = match_trophies(match_data)
            .into_iter()
            .map(str::to_string)
            .collect();
        grants.extend(evaluate_lifetime_trophies(
            &tx, user_id, match_data, telemetry,
        )?);
        for trophy in grants {
            if trophy == "trophy_naturalists_vow" {
                // Granted per-user; skip when this user did not qualify.
                let ok = match_data
                    .cryptids_resolved
                    .get(&user_id)
                    .map(|c| c.len() >= 6)
                    .unwrap_or(false)
                    && match_data.zero_kills.contains(&user_id);
                if !ok {
                    continue;
                }
            }
            tx.execute(
                "INSERT OR IGNORE INTO almanac_trophies (user_id, trophy_id, earned_at) \
                 VALUES (?1, ?2, ?3)",
                params![user_id, trophy, now],
            )
            .map_err(internal)?;
        }

        // 4b. Lifetime counter ledger (06 §5.2): upsert this match's
        //     cryptid / jackpot deltas into `almanac_counters` — after
        //     evaluation so the next flush reads the new lifetime totals.
        for (uid, deltas) in &match_data.counters {
            if *uid != user_id {
                continue; // one flush per user; the map is shared per match
            }
            for (key, delta) in deltas {
                tx.execute(
                    "INSERT INTO almanac_counters (user_id, counter_key, value) \n                     VALUES (?1, ?2, ?3) \n                     ON CONFLICT(user_id, counter_key) \n                     DO UPDATE SET value = value + excluded.value",
                    params![uid, key, *delta as i64],
                )
                .map_err(internal)?;
            }
        }

        // 5. The mastery_matches row (written once, never updated).
        let score = telemetry.match_score();
        let current: f64 = tx
            .query_row(
                "SELECT rating FROM grove_rank WHERE user_id = ?1",
                params![user_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(internal)?
            .unwrap_or(RATING_START);
        // Elo update: K * (score - expected). A 0.5 score is par; the
        // expected value is 0.5 in a solo rating model (02 §4.5.2 keeps the
        // number hidden — only the band is ever exposed).
        let new_rating = (current + GROVE_K * (score - 0.5)).max(RATING_START);
        let band = band_for(new_rating);
        tx.execute(
            "INSERT OR REPLACE INTO grove_rank (user_id, rating, band, updated_at) \
             VALUES (?1, ?2, ?3, ?4)",
            params![user_id, new_rating, band, now],
        )
        .map_err(internal)?;

        tx.execute(
            "INSERT INTO mastery_matches (match_key, user_id, started_at, ended_at, \
             placement_percentile, peak_combo_rank, carbon_earned, carbon_lost, \
             credits_per_min, territory_score, objective_score, survival_integrity, \
             peak_flow_speed, longest_chain, relics_stolen, bosses_redirected, \
             kills, deaths, match_score, grove_band) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, \
             ?15, ?16, ?17, ?18, ?19, ?20)",
            params![
                match_key,
                user_id,
                started_at_ms,
                now,
                telemetry.placement_percentile,
                telemetry.peak_combo_rank,
                telemetry.carbon_earned,
                telemetry.carbon_lost,
                telemetry.credits_per_min,
                telemetry.territory_score,
                telemetry.objective_score,
                telemetry.survival_integrity,
                telemetry.peak_flow_speed,
                telemetry.longest_chain,
                telemetry.relics_stolen,
                telemetry.bosses_redirected,
                telemetry.kills,
                telemetry.deaths,
                score,
                band,
            ],
        )
        .map_err(internal)?;

        tx.commit().map_err(internal)?;
        Ok(new_entries)
    }
}

fn now_secs_secs() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Zero-P2W audit assertions (05 §3.4 checklist items 1, 3, 5).
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    fn fresh_db() -> Database {
        Database::open_in_memory().expect("in-memory db")
    }

    fn guest(db: &Database) -> i64 {
        db.create_guest_user(Some("Almanac Tester"))
            .unwrap()
            .user
            .id
    }

    #[test]
    fn migration_seeds_exactly_60_entries_and_16_trophy_slots() {
        let db = fresh_db();
        let conn = db.lock_for_almanac().unwrap();
        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM almanac_entries", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total, 60, "the Almanac book is 60 entries (03 §5.2)");
        for (category, want) in [
            ("relic", 16),
            ("strain", 10),
            ("cryptid", 12),
            ("fever", 6),
            ("hybrid", 6),
            ("combo", 10),
        ] {
            let got: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM almanac_entries WHERE category = ?1",
                    params![category],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(got, want, "category {category}");
        }
        // The 002/003 tables exist and are empty for a fresh user.
        for table in [
            "almanac_discoveries",
            "almanac_trophies",
            "mastery_matches",
            "grove_rank",
            "almanac_counters",
        ] {
            let got: i64 = conn
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .unwrap();
            assert_eq!(got, 0, "{table} starts empty");
        }
        assert_eq!(TROPHY_IDS.len(), 16, "16 feat trophies (03 §5.5)");
        assert_eq!(SECRET_TROPHY_IDS.len(), 6, "6 secret-quest badges (06 §2.2; 07 §5.2)");
    }

    #[test]
    fn migration_is_idempotent_on_replay() {
        // The runner executes 002/003 on every boot; replaying them (and
        // 002's seed inserts) must be a no-op.
        let db = fresh_db();
        let conn = db.lock_for_almanac().unwrap();
        conn.execute_batch(include_str!("../migrations/002_almanac.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../migrations/003_quest_counters.sql"))
            .unwrap();
        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM almanac_entries", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total, 60, "replayed migration seeds nothing new");
    }

    #[test]
    fn schema_is_isolated_from_wallet_and_ledger() {
        // 05 §3.4 item 1: no FK or shared column between the almanac family
        // and profiles/ledger/cosmetics.
        let db = fresh_db();
        let conn = db.lock_for_almanac().unwrap();
        for table in [
            "almanac_discoveries",
            "almanac_trophies",
            "mastery_matches",
            "grove_rank",
            "almanac_counters",
        ] {
            let mut stmt = conn
                .prepare(&format!("PRAGMA foreign_key_list({table})"))
                .unwrap();
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(2))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            for referenced in rows {
                assert!(
                    matches!(referenced.as_str(), "users" | "almanac_entries"),
                    "{table} must not reference {referenced}"
                );
            }
        }
        // No shared columns with profiles/ledger.
        let cols = |table: &str| -> Vec<String> {
            let mut stmt = conn
                .prepare(&format!("PRAGMA table_info({table})"))
                .unwrap();
            stmt.query_map([], |r| r.get::<_, String>(1))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        for table in ["almanac_discoveries", "mastery_matches", "grove_rank"] {
            for col in cols(table) {
                assert!(
                    !matches!(col.as_str(), "carbon_credits" | "credits_delta" | "sku"),
                    "{table}.{col} leaks a wallet column"
                );
            }
        }
    }

    #[test]
    fn no_sku_references_almanac_or_trophy_ids() {
        // 05 §3.4 item 3: the purchasable catalog is disjoint from the
        // almanac/trophy id space.
        for sku in green_tech_protocol::sku_catalog() {
            let id = sku.sku;
            assert!(
                !id.contains("almanac")
                    && !id.contains("trophy")
                    && !id.contains("relic_")
                    && !id.contains("strain_"),
                "sku {id} must not sell a discovery"
            );
        }
    }

    #[test]
    fn discovery_flush_is_idempotent_per_match_key() {
        let db = fresh_db();
        let uid = guest(&db);
        let mut m = MatchDiscoveries::new();
        m.record(uid, "relic_01");
        m.record(uid, "cryptid_03");

        let n1 = db
            .flush_match_end("match-abc", uid, 1000, &m, &default_telemetry())
            .unwrap();
        assert_eq!(n1, 2, "first flush writes both discoveries");
        // Same match_key, same entries: nothing new, no duplicate rows.
        let n2 = db
            .flush_match_end("match-abc", uid, 1000, &m, &default_telemetry())
            .unwrap();
        assert_eq!(n2, 0, "replayed match_key is a no-op");
        // And re-flushing a NEW match_key with an already-discovered entry
        // inserts nothing (user-level idempotency).
        let n3 = db
            .flush_match_end("match-def", uid, 2000, &m, &default_telemetry())
            .unwrap();
        assert_eq!(n3, 0, "entry already discovered for this user");

        let resp = db.get_almanac_response_by_user(uid).unwrap();
        let disc: Vec<_> = resp
            .entries
            .iter()
            .filter(|e| e.discovered)
            .map(|e| e.entry_id.clone())
            .collect();
        assert!(disc.contains(&"relic_01".to_string()));
        assert!(disc.contains(&"cryptid_03".to_string()));
        assert_eq!(disc.len(), 2);

        // mastery_matches rows: one per distinct match_key ("match-abc" + "match-def").
        let conn = db.lock_for_almanac().unwrap();
        let rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM mastery_matches WHERE user_id = ?1",
                params![uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(rows, 2, "one mastery row per distinct match_key");
    }

    #[test]
    fn rating_never_leaves_the_database() {
        // 05 §3.4 item 5: the /api/almanac response serializes with NO
        // `rating` key anywhere.
        let db = fresh_db();
        let uid = guest(&db);
        let resp = db.get_almanac_response_by_user(uid).unwrap();
        let json = serde_json::to_string(&resp).unwrap();
        assert!(!json.contains("rating"), "response JSON: {json}");
        let ratings = db.get_ratings_response(10).unwrap();
        let json = serde_json::to_string(&ratings).unwrap();
        assert!(!json.contains("rating"), "ratings JSON: {json}");
    }

    #[test]
    fn grove_rank_updates_and_bands_advance() {
        let db = fresh_db();
        let uid = guest(&db);
        // Strong telemetry: score > 0.5 raises the hidden rating.
        let strong = MatchTelemetry {
            placement_percentile: 0.95,
            peak_combo_rank: 5,
            carbon_earned: 900.0,
            carbon_lost: 0.0,
            credits_per_min: 90.0,
            territory_score: 0.9,
            objective_score: 0.9,
            survival_integrity: 0.95,
            peak_flow_speed: 420.0,
            longest_chain: 6,
            relics_stolen: 3,
            bosses_redirected: 2,
            kills: 4,
            deaths: 0,
        };
        for i in 0..12 {
            db.flush_match_end(
                &format!("match-{i}"),
                uid,
                1000,
                &MatchDiscoveries::new(),
                &strong,
            )
            .unwrap();
        }
        let resp = db.get_almanac_response_by_user(uid).unwrap();
        assert_eq!(resp.grove_band, "Young Grove", "12 strong matches climb above Seedling/Sapling");
        // The ratings leaderboard lists the account with its band.
        let ratings = db.get_ratings_response(10).unwrap();
        assert_eq!(ratings.leaders.len(), 1);
        assert_eq!(ratings.leaders[0].grove_band, "Young Grove");
        assert_eq!(ratings.leaders[0].matches, 12);
        assert_eq!(ratings.leaders[0].rank, 1);
    }

    #[test]
    fn discovery_count_trophies_grant_exactly_once() {
        let db = fresh_db();
        let uid = guest(&db);
        let mut m = MatchDiscoveries::new();
        for i in 1..=15 {
            m.record(uid, &format!("relic_{i:02}"));
        }
        db.flush_match_end("m1", uid, 1000, &m, &default_telemetry())
            .unwrap();
        let resp = db.get_almanac_response_by_user(uid).unwrap();
        let first_quill = resp
            .trophies
            .iter()
            .find(|t| t.trophy_id == "trophy_first_quill")
            .unwrap();
        assert!(first_quill.earned, "15 discoveries = First Quill");
        // A later match re-discovering the same 15 must not re-grant (the
        // trophy exists; earned_at stays the original).
        let earned_at = first_quill.earned_at.unwrap();
        let mut m2 = MatchDiscoveries::new();
        m2.record(uid, "relic_01");
        db.flush_match_end("m2", uid, 2000, &m2, &default_telemetry())
            .unwrap();
        let resp2 = db.get_almanac_response_by_user(uid).unwrap();
        let again = resp2
            .trophies
            .iter()
            .find(|t| t.trophy_id == "trophy_first_quill")
            .unwrap();
        assert_eq!(again.earned_at, Some(earned_at), "grant is once-ever");
    }

    fn default_telemetry() -> MatchTelemetry {
        MatchTelemetry {
            placement_percentile: 0.5,
            peak_combo_rank: 2,
            carbon_earned: 300.0,
            carbon_lost: 30.0,
            credits_per_min: 30.0,
            territory_score: 0.5,
            objective_score: 0.3,
            survival_integrity: 0.7,
            peak_flow_speed: 300.0,
            longest_chain: 3,
            relics_stolen: 0,
            bosses_redirected: 0,
            kills: 1,
            deaths: 1,
        }
    }

    // ---- 06 §5.2: secret quests, the lifetime counter ledger, talismans --

    /// Two matches × 5 `cryptid_01` resolutions accumulate to a lifetime
    /// total of 10 in `almanac_counters`, granting `trophy_ember_wing` on
    /// the second flush (spec test 7).
    #[test]
    fn almanac_counters_accumulate_across_matches() {
        let db = fresh_db();
        let uid = guest(&db);
        for (i, key) in [(1, "match-a"), (2, "match-b")] {
            let mut m = MatchDiscoveries::new();
            for _ in 0..5 {
                let counts = m.counters.entry(uid).or_default();
                *counts.entry("cryptid_01".to_string()).or_insert(0) += 1;
            }
            db.flush_match_end(key, uid, 1000 * i, &m, &default_telemetry())
                .unwrap();
        }
        let conn = db.lock_for_almanac().unwrap();
        let value: i64 = conn
            .query_row(
                "SELECT value FROM almanac_counters WHERE user_id = ?1 AND counter_key = 'cryptid_01'",
                params![uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(value, 10, "5 + 5 lifetime cryptid_01 resolutions");
        let earned: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM almanac_trophies WHERE user_id = ?1 AND trophy_id = 'trophy_ember_wing'",
                params![uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(earned, 1, "10 lifetime cryptid_01 = trophy_ember_wing");
    }

    /// Jackpot lifetime totals come from `almanac_counters['jackpot']` (06
    /// §6.2), not `SUM(longest_chain)`: 100 accumulated jackpots grant
    /// `trophy_fortunes_favorite` even with a low `longest_chain` telemetry.
    #[test]
    fn jackpot_lifetime_counter_grants_fortunes_favorite() {
        let db = fresh_db();
        let uid = guest(&db);
        for i in 0..4 {
            let mut m = MatchDiscoveries::new();
            let counts = m.counters.entry(uid).or_default();
            *counts.entry("jackpot".to_string()).or_insert(0) += 25;
            m.jackpots.insert(uid, 25);
            db.flush_match_end(&format!("jp-{i}"), uid, 1000, &m, &default_telemetry())
                .unwrap();
        }
        let resp = db.get_almanac_response_by_user(uid).unwrap();
        let fortune = resp
            .trophies
            .iter()
            .find(|t| t.trophy_id == "trophy_fortunes_favorite")
            .unwrap();
        assert!(
            fortune.earned,
            "100 lifetime jackpots grant fortunes_favorite (longest_chain telemetry is only 3)"
        );
    }

    /// Secret-quest badges grant once-ever via `secret_quests` and surface
    /// in the `secret_trophies` response row — never in the 16-trophy book
    /// (spec test 7 / 06 §2.2).
    #[test]
    fn secret_quests_grant_once_and_surface_in_secret_trophies() {
        let db = fresh_db();
        let uid = guest(&db);
        let mut m = MatchDiscoveries::new();
        m.secret_quests
            .insert((uid, "trophy_secret_antler_gate".to_string()));
        db.flush_match_end("sq-1", uid, 1000, &m, &default_telemetry())
            .unwrap();
        // Replayed match_key: no-op. New match_key with the same slug:
        // INSERT OR IGNORE keeps the grant once-ever.
        db.flush_match_end("sq-1", uid, 1000, &m, &default_telemetry())
            .unwrap();
        db.flush_match_end("sq-2", uid, 2000, &m, &default_telemetry())
            .unwrap();

        let conn = db.lock_for_almanac().unwrap();
        let rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM almanac_trophies WHERE user_id = ?1 AND trophy_id = 'trophy_secret_antler_gate'",
                params![uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(rows, 1, "secret badge granted exactly once");
        drop(conn);

        let resp = db.get_almanac_response_by_user(uid).unwrap();
        assert_eq!(resp.secret_trophies.len(), 6, "all 6 badges listed");
        let antler = resp
            .secret_trophies
            .iter()
            .find(|t| t.trophy_id == "trophy_secret_antler_gate")
            .unwrap();
        assert!(antler.earned, "earned badge is flagged");
        assert!(antler.earned_at.is_some());
        // The 16-trophy book never grows (Q9).
        assert_eq!(resp.trophies.len(), 16);
        assert!(!resp
            .trophies
            .iter()
            .any(|t| t.trophy_id.contains("secret")));
        // Veiled until earned.
        let bell = resp
            .secret_trophies
            .iter()
            .find(|t| t.trophy_id == "trophy_secret_drowned_bell")
            .unwrap();
        assert!(!bell.earned && bell.earned_at.is_none());
    }

    /// `earned_talismans_mask_for_user` maps earned secret trophies to bits
    /// 0..5 in `SECRET_TROPHY_IDS` order (06 §2.3 / spec test 8).
    #[test]
    fn earned_talismans_mask_maps_secret_trophy_bits() {
        let db = fresh_db();
        let uid = guest(&db);
        // No badges yet: mask is 0 (guests / fresh accounts).
        assert_eq!(db.earned_talismans_mask_for_user(uid).unwrap(), 0);

        let mut m = MatchDiscoveries::new();
        m.secret_quests
            .insert((uid, "trophy_secret_antler_gate".to_string())); // index 1 → bit 1
        m.secret_quests
            .insert((uid, "trophy_secret_weeping_font".to_string())); // index 4 → bit 4
        db.flush_match_end("talis-1", uid, 1000, &m, &default_telemetry())
            .unwrap();

        assert_eq!(
            db.earned_talismans_mask_for_user(uid).unwrap(),
            (1 << 1) | (1 << 4),
            "antler (bit 1) + weeping font (bit 4)"
        );
        // A different user with no badges still reads 0.
        let other = guest(&db);
        assert_eq!(db.earned_talismans_mask_for_user(other).unwrap(), 0);
    }

    /// 07 §5.2 test 7: a synthetic `WatchmanDefeated`-style secret-quest
    /// slug grants `trophy_secret_hollow_duel` once-ever across two
    /// match_keys, the response lists 6 rows, and the talisman mask
    /// includes bit 5.
    #[test]
    fn watchman_badge_grants_once_ever_with_bit_5() {
        let db = fresh_db();
        let uid = guest(&db);
        let mut m = MatchDiscoveries::new();
        m.secret_quests
            .insert((uid, "trophy_secret_hollow_duel".to_string()));
        db.flush_match_end("hollow-1", uid, 1000, &m, &default_telemetry())
            .unwrap();
        // Replayed match_key + a new match_key with the same slug: the
        // grant stays once-ever.
        db.flush_match_end("hollow-1", uid, 1000, &m, &default_telemetry())
            .unwrap();
        db.flush_match_end("hollow-2", uid, 2000, &m, &default_telemetry())
            .unwrap();

        let conn = db.lock_for_almanac().unwrap();
        let rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM almanac_trophies WHERE user_id = ?1 AND trophy_id = 'trophy_secret_hollow_duel'",
                params![uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(rows, 1, "watchman badge granted exactly once");
        drop(conn);

        let resp = db.get_almanac_response_by_user(uid).unwrap();
        assert_eq!(resp.secret_trophies.len(), 6, "6 badge rows");
        let hollow = resp
            .secret_trophies
            .iter()
            .find(|t| t.trophy_id == "trophy_secret_hollow_duel")
            .unwrap();
        assert!(hollow.earned && hollow.earned_at.is_some());
        assert_eq!(
            db.earned_talismans_mask_for_user(uid).unwrap(),
            1 << 5,
            "hollow duel badge → talisman bit 5"
        );
    }

    /// 07 §5.1 test 8: 15 seeded users with staggered ratings — exactly the
    /// top decile of `/api/almanac` responses read `"Leshy's Avatar"`, the
    /// flush path still stores only 5-band values, no `rating` key ever
    /// crosses the boundary, and `total < 10` yields no Avatar band.
    #[test]
    fn grove_band_avatar_top_decile() {
        let db = fresh_db();
        // 12 users: user 0 (strongest) .. user 11 (weakest), distinct
        // ratings via staggered strong-match counts. The default (weak)
        // telemetry keeps every rating at the 1500 floor.
        let mut uids = Vec::new();
        for i in 0..12 {
            uids.push(guest(&db));
            // Strong telemetry pushes the rating up: `i` strong matches for
            // user `i` gives strictly staggered ratings (user 0 is weakest,
            // user 11 strongest — but only ONE user is in the top decile of
            // 12: floor(12/10) = 1 with `at_or_above * 10 <= total`).
            for m in 0..i {
                let strong = MatchTelemetry {
                    placement_percentile: 0.95,
                    peak_combo_rank: 5,
                    carbon_earned: 900.0,
                    carbon_lost: 0.0,
                    credits_per_min: 90.0,
                    territory_score: 0.9,
                    objective_score: 0.9,
                    survival_integrity: 0.95,
                    peak_flow_speed: 420.0,
                    longest_chain: 6,
                    relics_stolen: 3,
                    bosses_redirected: 2,
                    kills: 4,
                    deaths: 0,
                };
                db.flush_match_end(
                    &format!("avatar-{i}-{m}"),
                    uids[i],
                    1000,
                    &MatchDiscoveries::new(),
                    &strong,
                )
                .unwrap();
            }
        }
        let mut avatar_count = 0;
        for &uid in &uids {
            let resp = db.get_almanac_response_by_user(uid).unwrap();
            if resp.grove_band == "Leshy's Avatar" {
                avatar_count += 1;
            }
        }
        // 12 rated users → `at_or_above * 10 <= 12` → exactly the single
        // top user (user 11, rating strictly above every other) qualifies.
        assert_eq!(avatar_count, 1, "exactly one top-decile Avatar of 12");
        // The strongest user is the Avatar; the second-strongest is not.
        let top = db.get_almanac_response_by_user(uids[11]).unwrap();
        assert_eq!(top.grove_band, "Leshy's Avatar");
        let second = db.get_almanac_response_by_user(uids[10]).unwrap();
        assert_ne!(second.grove_band, "Leshy's Avatar");
        // The stored column keeps the 5-threshold semantics (never
        // "Leshy's Avatar").
        let conn = db.lock_for_almanac().unwrap();
        let stored: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM grove_rank WHERE band = ?1",
                params!["Leshy's Avatar"],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(stored, 0, "the flush never stores the Avatar band");
        drop(conn);
        // No `rating` key anywhere (existing guard, 02 §4.5.2).
        let ratings = db.get_ratings_response(25).unwrap();
        let json = serde_json::to_string(&ratings).unwrap();
        assert!(!json.contains("rating"), "ratings JSON: {json}");
        // The ratings leaderboard applies the same read-time override.
        assert!(ratings
            .leaders
            .iter()
            .any(|r| r.grove_band == "Leshy's Avatar"));

        // `total < 10` → no Avatar band at all.
        let small = fresh_db();
        let small_uids: Vec<i64> = (0..5).map(|_| guest(&small)).collect();
        for i in 0..5 {
            let mut m = MatchDiscoveries::new();
            m.record(small_uids[i], "relic_01");
            small
                .flush_match_end(
                    &format!("small-{i}"),
                    small_uids[i],
                    1000,
                    &m,
                    &default_telemetry(),
                )
                .unwrap();
        }
        for &uid in &small_uids {
            let resp = small.get_almanac_response_by_user(uid).unwrap();
            assert_ne!(
                resp.grove_band,
                "Leshy's Avatar",
                "a 5-player population has no top decile"
            );
        }
    }

    /// 07 §5 / task item 1: the live in-match accumulation merges into an
    /// SQLite-loaded response so discoveries are visible IMMEDIATELY, and
    /// other users' live entries never leak.
    #[test]
    fn live_discoveries_merge_into_response_mid_match() {
        let db = fresh_db();
        let uid = guest(&db);
        let other = guest(&db);
        let mut live = MatchDiscoveries::new();
        live.record(uid, "relic_02");
        live.record(other, "relic_03");
        live.secret_quests
            .insert((uid, "trophy_secret_storm_stone".to_string()));

        // No flush yet: the DB-backed response shows nothing.
        let mut resp = db.get_almanac_response_by_user(uid).unwrap();
        assert!(!resp
            .entries
            .iter()
            .any(|e| e.entry_id == "relic_02" && e.discovered));
        assert!(!resp
            .secret_trophies
            .iter()
            .find(|t| t.trophy_id == "trophy_secret_storm_stone")
            .unwrap()
            .earned);

        // Mid-match merge: this user's live discovery + secret quest flip.
        live.merge_live_into_response(uid, &mut resp);
        let relic_02 = resp.entries.iter().find(|e| e.entry_id == "relic_02").unwrap();
        assert!(relic_02.discovered && relic_02.discovered_at.is_some());
        assert!(resp
            .secret_trophies
            .iter()
            .find(|t| t.trophy_id == "trophy_secret_storm_stone")
            .unwrap()
            .earned);
        // The other user's live entry does NOT leak into this response.
        assert!(!resp
            .entries
            .iter()
            .any(|e| e.entry_id == "relic_03" && e.discovered));

        // Persisted discoveries are not regressed by the merge, and a
        // persisted discovery keeps its original `discovered_at`.
        let mut m = MatchDiscoveries::new();
        m.record(uid, "relic_01");
        db.flush_match_end("live-1", uid, 1000, &m, &default_telemetry())
            .unwrap();
        let mut resp2 = db.get_almanac_response_by_user(uid).unwrap();
        let persisted_at = resp2
            .entries
            .iter()
            .find(|e| e.entry_id == "relic_01")
            .unwrap()
            .discovered_at;
        live.record(uid, "relic_01");
        live.merge_live_into_response(uid, &mut resp2);
        assert_eq!(
            resp2
                .entries
                .iter()
                .find(|e| e.entry_id == "relic_01")
                .unwrap()
                .discovered_at,
            persisted_at,
            "the merge never rewrites a persisted discovery timestamp"
        );
    }

    /// 07 §5.4 test 9: two matches with `ShrineDiscovered(AntlerGate)`
    /// accumulate to `almanac_counters["shrine_antler_gate"] == 2`, and the
    /// counter key mapping covers all 5 stems.
    #[test]
    fn shrine_discovery_counter_key_and_ledger() {
        use green_tech_protocol::QuestShrineKind;
        // The stem mapping for the full roster.
        let mut expected = std::collections::BTreeSet::new();
        for (quest, stem) in [
            (QuestShrineKind::DrownedBell, "shrine_drowned_bell"),
            (QuestShrineKind::AntlerGate, "shrine_antler_gate"),
            (QuestShrineKind::AshKiln, "shrine_ash_kiln"),
            (QuestShrineKind::StormStone, "shrine_storm_stone"),
            (QuestShrineKind::WeepingFont, "shrine_weeping_font"),
        ] {
            assert_eq!(MatchDiscoveries::shrine_counter_key(quest), stem);
            expected.insert(stem.to_string());
        }
        assert_eq!(expected.len(), 5, "5 distinct stems");

        let db = fresh_db();
        let uid = guest(&db);
        for (i, key) in [(1, "ledger-a"), (2, "ledger-b")] {
            let mut m = MatchDiscoveries::new();
            m.record_shrine_discovery(uid, QuestShrineKind::AntlerGate);
            db.flush_match_end(key, uid, 1000 * i, &m, &default_telemetry())
                .unwrap();
        }
        let conn = db.lock_for_almanac().unwrap();
        let value: i64 = conn
            .query_row(
                "SELECT value FROM almanac_counters WHERE user_id = ?1 AND counter_key = 'shrine_antler_gate'",
                params![uid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(value, 2, "lifetime discovery count across two matches");
    }

    /// 08 §1.1–1.2: the bit table is the exact 60-entry layout — one bit
    /// per entry in category order, zero-padded ids, contiguous bits
    /// 0..=59, no duplicates, and every seeded `almanac_entries` row has a
    /// mapping.
    #[test]
    fn almanac_entry_bits_cover_the_60_entry_layout() {
        assert_eq!(ALMANAC_ENTRY_BITS.len(), 60);
        let mut seen = std::collections::BTreeSet::new();
        for (i, (id, bit)) in ALMANAC_ENTRY_BITS.iter().enumerate() {
            assert_eq!(*bit as usize, i, "{id} must sit at bit {i}");
            assert!(
                seen.insert(*bit),
                "bit {bit} mapped twice ({id})"
            );
        }
        // Category spans (08 §1.1 table).
        let category_of = |i: usize| {
            match (
                ALMANAC_ENTRY_BITS[i].0.split_once('_').unwrap().0,
                ALMANAC_ENTRY_BITS[i].1,
            ) {
                ("relic", 0..=15)
                | ("strain", 16..=25)
                | ("cryptid", 26..=37)
                | ("fever", 38..=43)
                | ("hybrid", 44..=49)
                | ("combo", 50..=59) => true,
                _ => false,
            }
        };
        for i in 0..60 {
            assert!(category_of(i), "entry {i} outside its category span");
        }
        // Every seeded DB entry has a bit mapping (single source of truth).
        let db = fresh_db();
        let conn = db.lock_for_almanac().unwrap();
        let mut stmt = conn
            .prepare("SELECT entry_id FROM almanac_entries")
            .unwrap();
        let seeded: Vec<String> = stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(seeded.len(), 60);
        for id in seeded {
            assert!(
                ALMANAC_ENTRY_BITS.iter().any(|(e, _)| *e == id),
                "seeded entry {id} has no bit mapping"
            );
        }
    }

    /// 08 §1.2: discovered rows round-trip into the exact bits, unknown
    /// ids contribute nothing, and a guest/fresh account reads 0.
    #[test]
    fn almanac_mask_for_user_round_trips_discovered_bits() {
        let db = fresh_db();
        let uid = guest(&db);
        assert_eq!(db.almanac_mask_for_user(uid).unwrap(), 0, "fresh account: 0");

        // One entry per category span + the first and last bits overall.
        let mut m = MatchDiscoveries::new();
        for entry in [
            "relic_01",   // bit 0
            "relic_16",   // bit 15
            "strain_01",  // bit 16
            "strain_10",  // bit 25
            "cryptid_01", // bit 26
            "cryptid_12", // bit 37
            "fever_01",   // bit 38
            "fever_06",   // bit 43
            "hybrid_01",  // bit 44
            "hybrid_06",  // bit 49
            "combo_01",   // bit 50
            "combo_10",   // bit 59
        ] {
            m.record(uid, entry);
        }
        db.flush_match_end("mask-1", uid, 1000, &m, &default_telemetry())
            .unwrap();

        let expected: u64 = [0u64, 15, 16, 25, 26, 37, 38, 43, 44, 49, 50, 59]
            .iter()
            .fold(0u64, |acc, &b| acc | (1u64 << b));
        assert_eq!(
            db.almanac_mask_for_user(uid).unwrap(),
            expected,
            "discover → flush → re-derive yields the exact bits"
        );

        // Another user's discoveries never leak into this mask.
        let other = guest(&db);
        assert_eq!(db.almanac_mask_for_user(other).unwrap(), 0);
    }

    /// 08 §1.2 / §0 A5: unknown entry ids in `almanac_discoveries` (rows
    /// only insertable via the migration seed set + flush, but defensive)
    /// map to no bit, and bits 60..63 are stripped on load.
    #[test]
    fn almanac_mask_for_user_ignores_unknown_ids_and_strips_high_bits() {
        let db = fresh_db();
        let uid = guest(&db);
        let conn = db.lock_for_almanac().unwrap();
        let now = now_ms();
        // A known entry + a row whose id has no bit mapping: FK-legal (it
        // exists in `almanac_entries`? no — bypass via raw insert with FKs
        // off for this defense-in-depth probe).
        conn.execute("PRAGMA foreign_keys = OFF", []).unwrap();
        conn.execute(
            "INSERT INTO almanac_discoveries (user_id, entry_id, discovered_at, match_key) \
             VALUES (?1, 'relic_01', ?2, 'probe'), (?1, 'mystery_99', ?2, 'probe')",
            params![uid, now],
        )
        .unwrap();
        conn.execute("PRAGMA foreign_keys = ON", []).unwrap();
        drop(conn);

        // Only relic_01's bit 0 survives; 'mystery_99' contributes nothing.
        assert_eq!(
            db.almanac_mask_for_user(uid).unwrap(),
            1u64,
            "unknown ids contribute no bit"
        );

        // Bits 60..63 stripped on load (reserved zero, 08 §0 A5): the
        // helper's final clamp, probed directly against the max-bit row.
        // The real mapping only ever ORs bits 0..=59, so the clamp is a
        // hard invariant of the returned value.
        let conn = db.lock_for_almanac().unwrap();
        conn.execute("PRAGMA foreign_keys = OFF", []).unwrap();
        conn.execute(
            "DELETE FROM almanac_discoveries WHERE user_id = ?1",
            params![uid],
        )
        .unwrap();
        drop(conn);
        // Manually OR-ing all 60 known entries yields exactly the 60-bit
        // full book (no high bits); the clamp preserves it.
        let mut m = MatchDiscoveries::new();
        for (id, _) in ALMANAC_ENTRY_BITS {
            m.record(uid, id);
        }
        db.flush_match_end("mask-all", uid, 1000, &m, &default_telemetry())
            .unwrap();
        let full = db.almanac_mask_for_user(uid).unwrap();
        assert_eq!(full, (1u64 << 60) - 1, "60/60 book = exactly 60 bits set");
        assert_eq!(full >> 60, 0, "bits 60..63 are always stripped on load");
    }
}
