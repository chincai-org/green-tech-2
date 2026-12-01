-- Green Tech 2: Eco-Wars — initial SQLite schema (SPEC.md §5.1).
-- Applied by crates/server/src/db.rs on boot with:
--   PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;
--   PRAGMA foreign_keys = ON;  PRAGMA busy_timeout = 5000;

CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    google_sub TEXT UNIQUE,
    is_guest INTEGER NOT NULL DEFAULT 0,
    email TEXT,
    display_name TEXT NOT NULL,
    avatar_url TEXT,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS sessions (
    token TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS profiles (
    user_id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    carbon_credits INTEGER NOT NULL DEFAULT 150 CHECK (carbon_credits >= 0),
    lifetime_xp INTEGER NOT NULL DEFAULT 0,
    matches_played INTEGER NOT NULL DEFAULT 0,
    high_eco_score INTEGER NOT NULL DEFAULT 0,
    supporter_pass INTEGER NOT NULL DEFAULT 0,
    battle_pass_premium INTEGER NOT NULL DEFAULT 0,
    battle_pass_xp INTEGER NOT NULL DEFAULT 0,
    unlocked_pips_json TEXT NOT NULL DEFAULT '{"grove":0,"law":0,"tech":0}',
    owned_cosmetics_json TEXT NOT NULL DEFAULT '["skin_default","tree_default","drone_default","kill_default"]',
    equipped_cosmetics_json TEXT NOT NULL DEFAULT '{"skin":"skin_default","tree":"tree_default","drone":"drone_default","kill":"kill_default","emote":"emote_wave"}'
);

CREATE TABLE IF NOT EXISTS ledger (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    idem_key TEXT UNIQUE NOT NULL,
    tx_type TEXT NOT NULL,            -- 'stripe_checkout', 'sandbox_checkout', 'credit_purchase', 'match_reward'
    sku TEXT,
    amount_cents INTEGER NOT NULL DEFAULT 0,
    credits_delta INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL,             -- 'completed', 'declined', 'pending'
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_sessions_user_id ON sessions(user_id);
CREATE INDEX IF NOT EXISTS idx_ledger_user_id ON ledger(user_id);
