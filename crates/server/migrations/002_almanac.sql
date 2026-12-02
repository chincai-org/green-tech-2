-- Leshy's Living Almanac + mastery telemetry (03 §5.3, 02 §4.5).
-- Cosmetic/feat layer ONLY: orthogonal to profiles power columns and the
-- shop/ledger schema (R7). No column here is writable by any shop,
-- checkout, webhook, or equip code path (see 05 §3.4 zero-P2W audit).
--
-- Idempotent by construction (`IF NOT EXISTS` / `INSERT OR IGNORE`): safe
-- to re-run on existing WAL databases with zero downtime (05 §3.1).

-- ---- The 60-entry discovery book ----------------------------------------
CREATE TABLE IF NOT EXISTS almanac_entries (
    entry_id  TEXT PRIMARY KEY,           -- 'relic_01' .. 'combo_10'
    category  TEXT NOT NULL CHECK (category IN ('relic','strain','cryptid','fever','hybrid','combo')),
    slot      INTEGER NOT NULL            -- display order within category (1-based)
);

CREATE TABLE IF NOT EXISTS almanac_discoveries (
    user_id       INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    entry_id      TEXT    NOT NULL REFERENCES almanac_entries(entry_id),
    discovered_at INTEGER NOT NULL,       -- unix ms
    match_key     TEXT,                   -- server match instance id, audit trail
    PRIMARY KEY (user_id, entry_id)
);

CREATE TABLE IF NOT EXISTS almanac_trophies (
    user_id   INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    trophy_id TEXT    NOT NULL,           -- 'trophy_ember_wing' .. 16 total (03 §5.5)
    earned_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, trophy_id)
);

-- ---- MMR-lite telemetry (02 §4.5) ---------------------------------------
-- One row per human per finished match; written once, never updated.
CREATE TABLE IF NOT EXISTS mastery_matches (
    match_key           TEXT PRIMARY KEY,
    user_id             INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    started_at          INTEGER NOT NULL,          -- unix ms
    ended_at            INTEGER NOT NULL,
    -- raw telemetry (deterministic sim output, 02 §4.5.3 table):
    placement_percentile REAL NOT NULL,
    peak_combo_rank      INTEGER NOT NULL,         -- 0..=5 (D..SSS)
    carbon_earned        REAL NOT NULL,
    carbon_lost          REAL NOT NULL,            -- drops + bounties claimed against
    credits_per_min      REAL NOT NULL,
    territory_score      REAL NOT NULL,            -- decay-weighted resonance fields held
    objective_score      REAL NOT NULL,            -- bosses redirected, bounties claimed
    survival_integrity   REAL NOT NULL,
    peak_flow_speed      REAL NOT NULL,            -- u/s, sustained >= 3 s
    longest_chain        INTEGER NOT NULL,         -- distinct verbs
    relics_stolen        INTEGER NOT NULL,
    bosses_redirected    INTEGER NOT NULL,
    kills                INTEGER NOT NULL,
    deaths               INTEGER NOT NULL,
    -- derived (computed server-side from the above, 02 §4.5.2 formula):
    match_score          REAL NOT NULL,
    grove_band           TEXT    NOT NULL          -- visible band only
);

-- Hidden rating; the API exposes band + trend arrow, never the number.
CREATE TABLE IF NOT EXISTS grove_rank (
    user_id    INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    rating     REAL    NOT NULL DEFAULT 1500.0,
    band       TEXT    NOT NULL DEFAULT 'Seedling',
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_almanac_disc_user ON almanac_discoveries(user_id);
CREATE INDEX IF NOT EXISTS idx_almanac_troph_user ON almanac_trophies(user_id);
CREATE INDEX IF NOT EXISTS idx_mastery_user      ON mastery_matches(user_id, ended_at);

-- ---- Seed data: the canonical 60 entries (03 §5.2; Appendix A order) ----
INSERT OR IGNORE INTO almanac_entries (entry_id, category, slot) VALUES
 ('relic_01','relic',1),('relic_02','relic',2),('relic_03','relic',3),
 ('relic_04','relic',4),('relic_05','relic',5),('relic_06','relic',6),
 ('relic_07','relic',7),('relic_08','relic',8),('relic_09','relic',9),
 ('relic_10','relic',10),('relic_11','relic',11),('relic_12','relic',12),
 ('relic_13','relic',13),('relic_14','relic',14),('relic_15','relic',15),
 ('relic_16','relic',16),
 ('strain_01','strain',1),('strain_02','strain',2),('strain_03','strain',3),
 ('strain_04','strain',4),('strain_05','strain',5),('strain_06','strain',6),
 ('strain_07','strain',7),('strain_08','strain',8),('strain_09','strain',9),
 ('strain_10','strain',10),
 ('cryptid_01','cryptid',1),('cryptid_02','cryptid',2),('cryptid_03','cryptid',3),
 ('cryptid_04','cryptid',4),('cryptid_05','cryptid',5),('cryptid_06','cryptid',6),
 ('cryptid_07','cryptid',7),('cryptid_08','cryptid',8),('cryptid_09','cryptid',9),
 ('cryptid_10','cryptid',10),('cryptid_11','cryptid',11),('cryptid_12','cryptid',12),
 ('fever_01','fever',1),('fever_02','fever',2),('fever_03','fever',3),
 ('fever_04','fever',4),('fever_05','fever',5),('fever_06','fever',6),
 ('hybrid_01','hybrid',1),('hybrid_02','hybrid',2),('hybrid_03','hybrid',3),
 ('hybrid_04','hybrid',4),('hybrid_05','hybrid',5),('hybrid_06','hybrid',6),
 ('combo_01','combo',1),('combo_02','combo',2),('combo_03','combo',3),
 ('combo_04','combo',4),('combo_05','combo',5),('combo_06','combo',6),
 ('combo_07','combo',7),('combo_08','combo',8),('combo_09','combo',9),
 ('combo_10','combo',10);
