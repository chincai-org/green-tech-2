-- Lifetime feat counters for the almanac family (03 §5.5 lifetime thresholds,
-- 06 §5.1). Cosmetic/feat layer ONLY: no FK or shared column with
-- profiles/ledger/cosmetics — the zero-P2W schema-isolation audit
-- (`schema_is_isolated_from_wallet_and_ledger`) covers this table too.
--
-- Idempotent by construction (`IF NOT EXISTS`): safe to re-run on existing
-- WAL databases with zero downtime (05 §3.1).
CREATE TABLE IF NOT EXISTS almanac_counters (
    user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    counter_key TEXT    NOT NULL,   -- 'cryptid_01'..'cryptid_12', 'jackpot'
    value       INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, counter_key)
);

CREATE INDEX IF NOT EXISTS idx_almanac_counters_user ON almanac_counters(user_id);
