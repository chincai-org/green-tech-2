//! SQLite WAL persistence: users, sessions, profiles, and the idempotent
//! store ledger (`SPEC.md` §5.1 / §5.3).

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use green_tech_protocol::{
    battle_pass_s1_tiers, get_sku, AuthSessionDto, CheckoutResponse, CosmeticCategory,
    DeclineErrorDto, EquippedCosmeticsDto, LedgerEntryDto, ProfileDto, ProfileResponseDto,
    UnlockedPipsDto, UserDto,
};
use rusqlite::{params, Connection, OptionalExtension};

pub(crate) type DbResult<T> = Result<T, DbError>;

/// Persistence-layer error mapped to HTTP statuses by the REST handlers:
/// `BadRequest` is a client rejection (400), everything else is internal
/// (500).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbError {
    BadRequest(String),
    Internal(String),
}

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DbError::BadRequest(msg) | DbError::Internal(msg) => write!(f, "{msg}"),
        }
    }
}

impl From<rusqlite::Error> for DbError {
    fn from(e: rusqlite::Error) -> Self {
        DbError::Internal(e.to_string())
    }
}

/// Wraps a raw string error as an internal error.
pub(crate) fn internal(e: impl std::fmt::Display) -> DbError {
    DbError::Internal(e.to_string())
}

/// Wraps a raw string error as a client bad request.
fn bad_request(msg: impl std::fmt::Display) -> DbError {
    DbError::BadRequest(msg.to_string())
}

/// Single-writer handle around a WAL-mode SQLite connection.
#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn parse_json<T: serde::de::DeserializeOwned>(s: &str, fallback: T) -> T {
    serde_json::from_str(s).unwrap_or(fallback)
}

fn is_cosmetic_sku(s: &str) -> bool {
    ["skin_", "tree_", "drone_", "kill_", "emote_"]
        .iter()
        .any(|p| s.starts_with(p))
}

// Column orders shared by every row-mapping helper below.
fn user_row(r: &rusqlite::Row) -> rusqlite::Result<UserDto> {
    Ok(UserDto {
        id: r.get(0)?,
        google_sub: r.get(1)?,
        is_guest: r.get::<_, i64>(2)? != 0,
        email: r.get(3)?,
        display_name: r.get(4)?,
        avatar_url: r.get(5)?,
    })
}

fn profile_row(r: &rusqlite::Row) -> rusqlite::Result<ProfileDto> {
    let owned_default: Vec<String> = [
        "skin_default",
        "tree_default",
        "drone_default",
        "kill_default",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    Ok(ProfileDto {
        carbon_credits: r.get::<_, i64>(1)?.max(0) as u32,
        lifetime_xp: r.get::<_, i64>(2)?.max(0) as u32,
        matches_played: r.get::<_, i64>(3)?.max(0) as u32,
        high_eco_score: r.get::<_, i64>(4)?.max(0) as u32,
        supporter_pass: r.get::<_, i64>(5)? != 0,
        battle_pass_premium: r.get::<_, i64>(6)? != 0,
        battle_pass_xp: r.get::<_, i64>(7)?.max(0) as u32,
        unlocked_pips: parse_json(&r.get::<_, String>(8)?, UnlockedPipsDto::default()),
        owned_cosmetics: parse_json(&r.get::<_, String>(9)?, owned_default),
        equipped_cosmetics: parse_json(&r.get::<_, String>(10)?, EquippedCosmeticsDto::default()),
    })
}

fn ledger_row(r: &rusqlite::Row) -> rusqlite::Result<LedgerEntryDto> {
    Ok(LedgerEntryDto {
        id: r.get(0)?,
        idem_key: r.get(1)?,
        tx_type: r.get(2)?,
        sku: r.get(3)?,
        amount_cents: r.get(4)?,
        credits_delta: r.get(5)?,
        status: r.get(6)?,
        created_at: r.get(7)?,
    })
}

const USER_SQL: &str =
    "SELECT id, google_sub, is_guest, email, display_name, avatar_url FROM users";
const PROFILE_SQL: &str = "SELECT user_id, carbon_credits, lifetime_xp, matches_played, \
    high_eco_score, supporter_pass, battle_pass_premium, battle_pass_xp, unlocked_pips_json, \
    owned_cosmetics_json, equipped_cosmetics_json FROM profiles";
const LEDGER_SQL: &str =
    "SELECT id, idem_key, tx_type, sku, amount_cents, credits_delta, status, created_at FROM ledger";

fn load_user(conn: &Connection, id: i64) -> DbResult<UserDto> {
    conn.query_row(&format!("{USER_SQL} WHERE id = ?1"), params![id], user_row)
        .map_err(internal)
}

fn load_profile(conn: &Connection, id: i64) -> DbResult<ProfileDto> {
    conn.query_row(
        &format!("{PROFILE_SQL} WHERE user_id = ?1"),
        params![id],
        profile_row,
    )
    .map_err(internal)
}

fn session_user_id(conn: &Connection, token: &str) -> DbResult<Option<i64>> {
    conn.query_row(
        "SELECT user_id FROM sessions WHERE token = ?1 AND expires_at > ?2",
        params![token, now_secs()],
        |r| r.get(0),
    )
    .optional()
    .map_err(internal)
}

fn create_session(conn: &Connection, user_id: i64) -> DbResult<String> {
    let token = uuid::Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO sessions (token, user_id, expires_at) VALUES (?1, ?2, ?3)",
        params![token, user_id, now_secs() + 30 * 24 * 3600],
    )
    .map_err(internal)?;
    Ok(token)
}

#[allow(clippy::too_many_arguments)]
fn insert_ledger(
    conn: &Connection,
    user_id: i64,
    idem_key: &str,
    tx_type: &str,
    sku: &str,
    amount_cents: i64,
    credits_delta: i64,
    status: &str,
) -> DbResult<LedgerEntryDto> {
    conn.execute(
        "INSERT INTO ledger (user_id, idem_key, tx_type, sku, amount_cents, credits_delta, status, \
         created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![user_id, idem_key, tx_type, sku, amount_cents, credits_delta, status, now_secs()],
    )
    .map_err(internal)?;
    conn.query_row(
        &format!("{LEDGER_SQL} WHERE idem_key = ?1"),
        params![idem_key],
        ledger_row,
    )
    .map_err(internal)
}

/// Rewrites an existing (previously declined) ledger row in place so a retry
/// with the same `idem_key` never trips the UNIQUE constraint.
#[allow(clippy::too_many_arguments)]
fn update_ledger(
    conn: &Connection,
    row_id: i64,
    user_id: i64,
    idem_key: &str,
    tx_type: &str,
    sku: &str,
    amount_cents: i64,
    credits_delta: i64,
    status: &str,
) -> DbResult<LedgerEntryDto> {
    conn.execute(
        "UPDATE ledger SET user_id = ?2, idem_key = ?3, tx_type = ?4, sku = ?5, \
         amount_cents = ?6, credits_delta = ?7, status = ?8, created_at = ?9 WHERE id = ?1",
        params![
            row_id,
            user_id,
            idem_key,
            tx_type,
            sku,
            amount_cents,
            credits_delta,
            status,
            now_secs()
        ],
    )
    .map_err(internal)?;
    conn.query_row(
        &format!("{LEDGER_SQL} WHERE id = ?1"),
        params![row_id],
        ledger_row,
    )
    .map_err(internal)
}

fn save_profile_core(conn: &Connection, id: i64, p: &ProfileDto) -> DbResult<()> {
    conn.execute(
        "UPDATE profiles SET carbon_credits = ?2, lifetime_xp = ?3, matches_played = ?4, \
         high_eco_score = ?5, unlocked_pips_json = ?6, owned_cosmetics_json = ?7, \
         supporter_pass = ?8, battle_pass_premium = ?9 WHERE user_id = ?1",
        params![
            id,
            p.carbon_credits,
            p.lifetime_xp,
            p.matches_played,
            p.high_eco_score,
            serde_json::to_string(&p.unlocked_pips).unwrap_or_default(),
            serde_json::to_string(&p.owned_cosmetics).unwrap_or_default(),
            p.supporter_pass as i64,
            p.battle_pass_premium as i64,
        ],
    )
    .map_err(internal)?;
    Ok(())
}

impl Database {
    /// Opens and migrates the SQLite database at `path` with WAL pragmas.
    pub fn open(path: &str) -> Result<Self, rusqlite::Error> {
        Self::init(Connection::open(path)?)
    }

    /// In-memory database for tests.
    pub fn open_in_memory() -> Result<Self, rusqlite::Error> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self, rusqlite::Error> {
        for pragma in [
            "PRAGMA journal_mode = WAL;",
            "PRAGMA synchronous = NORMAL;",
            "PRAGMA foreign_keys = ON;",
            "PRAGMA busy_timeout = 5000;",
        ] {
            conn.execute_batch(pragma)?;
        }
        // Ordered migration list: 001 base schema, 002 Leshy's Almanac +
        // mastery telemetry, 003 lifetime quest/feat counters. All files are
        // fully `IF NOT EXISTS` / `INSERT OR IGNORE` so re-running on an
        // existing WAL database is idempotent (05 §3.1).
        const MIGRATIONS: &[&str] = &[
            include_str!("../migrations/001_init.sql"),
            include_str!("../migrations/002_almanac.sql"),
            include_str!("../migrations/003_quest_counters.sql"),
        ];
        for sql in MIGRATIONS {
            conn.execute_batch(sql)?;
        }
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    fn lock(&self) -> DbResult<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| internal("db mutex poisoned"))
    }

    /// Locks the connection for the almanac module (match-end flush +
    /// read-only /api/almanac, /api/ratings queries). Visible only inside
    /// the crate so the shop/ledger/equip code paths cannot touch the 002
    /// tables (05 §3.4 write-path separation).
    pub(crate) fn lock_for_almanac(
        &self,
    ) -> DbResult<MutexGuard<'_, Connection>> {
        self.lock()
    }

    /// Creates a guest user + profile (150 starting Carbon Credits) + session.
    pub fn create_guest_user(&self, display_name: Option<&str>) -> DbResult<AuthSessionDto> {
        let conn = self.lock()?;
        let name = display_name
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 24)
            .map(str::to_string)
            .unwrap_or_else(|| format!("Guest Sprout #{}", now_secs() % 100_000));
        conn.execute(
            "INSERT INTO users (google_sub, is_guest, email, display_name, avatar_url, created_at) \
             VALUES (NULL, 1, NULL, ?1, NULL, ?2)",
            params![name, now_secs()],
        )
        .map_err(internal)?;
        let user_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO profiles (user_id) VALUES (?1)",
            params![user_id],
        )
        .map_err(internal)?;
        let token = create_session(&conn, user_id)?;
        Ok(AuthSessionDto {
            session_token: token,
            user: load_user(&conn, user_id)?,
            profile: load_profile(&conn, user_id)?,
        })
    }

    /// Resolves a session token into its `(user, profile)` pair.
    pub fn get_session_user(&self, token: &str) -> DbResult<Option<(UserDto, ProfileDto)>> {
        let conn = self.lock()?;
        match session_user_id(&conn, token)? {
            Some(id) => Ok(Some((load_user(&conn, id)?, load_profile(&conn, id)?))),
            None => Ok(None),
        }
    }

    /// Resolves a session token into its DB user id (token → user lookup
    /// without loading the full profile; used by the `/api/almanac`
    /// live-merge path).
    pub fn get_session_user_id(&self, token: &str) -> DbResult<Option<i64>> {
        let conn = self.lock()?;
        session_user_id(&conn, token)
    }

    /// Loads one account's profile by DB user id (webhook wallet sync).
    pub fn get_profile(&self, user_id: i64) -> DbResult<ProfileDto> {
        let conn = self.lock()?;
        load_profile(&conn, user_id)
    }

    /// `GET /api/profile` payload: user + profile + last 20 ledger rows.
    pub fn get_profile_response(&self, token: &str) -> DbResult<Option<ProfileResponseDto>> {
        let conn = self.lock()?;
        let Some(user_id) = session_user_id(&conn, token)? else {
            return Ok(None);
        };
        let mut stmt = conn
            .prepare(&format!(
                "{LEDGER_SQL} WHERE user_id = ?1 ORDER BY id DESC LIMIT 20"
            ))
            .map_err(internal)?;
        let recent = stmt
            .query_map(params![user_id], ledger_row)
            .map_err(internal)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(internal)?;
        Ok(Some(ProfileResponseDto {
            user: load_user(&conn, user_id)?,
            profile: load_profile(&conn, user_id)?,
            recent_transactions: recent,
        }))
    }

    /// Deletes a session token (logout).
    pub fn logout_session(&self, token: &str) -> DbResult<()> {
        let conn = self.lock()?;
        conn.execute("DELETE FROM sessions WHERE token = ?1", params![token])
            .map_err(internal)?;
        Ok(())
    }

    /// Upserts a Google-verified user. When `link_session_token` points at a
    /// guest account: upgrades it in place if the Google identity is new, or
    /// merges its wallet/XP/cosmetics into the existing Google account (minus
    /// the 150 free guest credits) and deletes the guest. Single transaction.
    pub fn upsert_google_user(
        &self,
        google_sub: &str,
        email: &str,
        display_name: &str,
        avatar_url: Option<&str>,
        link_session_token: Option<&str>,
    ) -> DbResult<AuthSessionDto> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(internal)?;
        let existing_google: Option<i64> = tx
            .query_row(
                "SELECT id FROM users WHERE google_sub = ?1",
                params![google_sub],
                |r| r.get(0),
            )
            .optional()
            .map_err(internal)?;
        let linked_guest: Option<i64> = match link_session_token {
            Some(token) => tx
                .query_row(
                    "SELECT u.id FROM sessions s JOIN users u ON u.id = s.user_id \
                     WHERE s.token = ?1 AND u.is_guest = 1",
                    params![token],
                    |r| r.get(0),
                )
                .optional()
                .map_err(internal)?,
            None => None,
        };

        let user_id = match (linked_guest, existing_google) {
            // In-place upgrade: credits, XP, and cosmetics stay on the row.
            (Some(guest_id), None) => {
                tx.execute(
                    "UPDATE users SET google_sub = ?1, is_guest = 0, email = ?2, display_name = ?3, \
                     avatar_url = ?4 WHERE id = ?5",
                    params![google_sub, email, display_name, avatar_url, guest_id],
                )
                .map_err(internal)?;
                guest_id
            }
            // Merge: fold guest progress into the Google account, drop the guest.
            (Some(guest_id), Some(google_id)) => {
                let guest = load_profile(&tx, guest_id)?;
                let mut target = load_profile(&tx, google_id)?;
                target.carbon_credits += guest.carbon_credits.saturating_sub(150);
                target.lifetime_xp += guest.lifetime_xp;
                target.matches_played += guest.matches_played;
                target.high_eco_score = target.high_eco_score.max(guest.high_eco_score);
                target.unlocked_pips.grove =
                    target.unlocked_pips.grove.max(guest.unlocked_pips.grove);
                target.unlocked_pips.law = target.unlocked_pips.law.max(guest.unlocked_pips.law);
                target.unlocked_pips.tech = target.unlocked_pips.tech.max(guest.unlocked_pips.tech);
                for item in guest.owned_cosmetics {
                    if !target.owned_cosmetics.contains(&item) {
                        target.owned_cosmetics.push(item);
                    }
                }
                save_profile_core(&tx, google_id, &target)?;
                tx.execute("DELETE FROM users WHERE id = ?1", params![guest_id])
                    .map_err(internal)?;
                google_id
            }
            (_, Some(google_id)) => google_id,
            (None, None) => {
                tx.execute(
                    "INSERT INTO users (google_sub, is_guest, email, display_name, avatar_url, \
                     created_at) VALUES (?1, 0, ?2, ?3, ?4, ?5)",
                    params![google_sub, email, display_name, avatar_url, now_secs()],
                )
                .map_err(internal)?;
                let id = tx.last_insert_rowid();
                tx.execute("INSERT INTO profiles (user_id) VALUES (?1)", params![id])
                    .map_err(internal)?;
                id
            }
        };

        let token = create_session(&tx, user_id)?;
        let session = AuthSessionDto {
            session_token: token,
            user: load_user(&tx, user_id)?,
            profile: load_profile(&tx, user_id)?,
        };
        tx.commit().map_err(internal)?;
        Ok(session)
    }

    /// Applies a signed credit delta and returns the new balance.
    pub fn add_user_credits(&self, user_id: i64, delta: i64) -> DbResult<u32> {
        let conn = self.lock()?;
        let current: i64 = conn
            .query_row(
                "SELECT carbon_credits FROM profiles WHERE user_id = ?1",
                params![user_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(internal)?
            .ok_or_else(|| bad_request(format!("no profile for user {user_id}")))?;
        let new_balance = (current + delta).max(0) as u32;
        conn.execute(
            "UPDATE profiles SET carbon_credits = ?2 WHERE user_id = ?1",
            params![user_id, new_balance],
        )
        .map_err(internal)?;
        Ok(new_balance)
    }

    /// Persists post-match wallet/XP/eco-score state.
    pub fn set_user_credits_and_xp(
        &self,
        user_id: i64,
        credits: u32,
        add_xp: u32,
        eco_score: u32,
    ) -> DbResult<()> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE profiles SET carbon_credits = ?2, lifetime_xp = lifetime_xp + ?3, \
             high_eco_score = MAX(high_eco_score, ?4) WHERE user_id = ?1",
            params![user_id, credits, add_xp, eco_score],
        )
        .map_err(internal)?;
        Ok(())
    }

    /// Persists wallet + unlocked tech pips (mid-session, after a pip purchase).
    pub fn set_user_credits_and_pips(
        &self,
        user_id: i64,
        credits: u32,
        pips: &UnlockedPipsDto,
    ) -> DbResult<()> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE profiles SET carbon_credits = ?2, unlocked_pips_json = ?3 WHERE user_id = ?1",
            params![
                user_id,
                credits,
                serde_json::to_string(pips).unwrap_or_default()
            ],
        )
        .map_err(internal)?;
        Ok(())
    }

    /// Persists wallet + unlocked tech pips + XP/eco-score (on disconnect).
    /// Earned XP also accumulates into `battle_pass_xp`, which gates Season 1
    /// tier claims (`claim_battle_pass_tier`).
    pub fn set_user_credits_pips_and_xp(
        &self,
        user_id: i64,
        credits: u32,
        pips: &UnlockedPipsDto,
        add_xp: u32,
        eco_score: u32,
    ) -> DbResult<()> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE profiles SET carbon_credits = ?2, unlocked_pips_json = ?3, \
             lifetime_xp = lifetime_xp + ?4, battle_pass_xp = battle_pass_xp + ?4, \
             high_eco_score = MAX(high_eco_score, ?5) \
             WHERE user_id = ?1",
            params![
                user_id,
                credits,
                serde_json::to_string(pips).unwrap_or_default(),
                add_xp,
                eco_score
            ],
        )
        .map_err(internal)?;
        Ok(())
    }

    /// Idempotent store fulfillment: a completed `idem_key` replays its
    /// receipt without touching the wallet twice; declines and entitlement
    /// grants run inside one transaction.
    pub fn process_checkout(
        &self,
        user_id: i64,
        sku_id: &str,
        idem_key: &str,
        tx_type: &str,
        amount_cents: i64,
        card_declined: bool,
    ) -> DbResult<Result<CheckoutResponse, DeclineErrorDto>> {
        let mut conn = self.lock()?;
        let existing: Option<LedgerEntryDto> = conn
            .query_row(
                &format!("{LEDGER_SQL} WHERE idem_key = ?1 AND user_id = ?2"),
                params![idem_key, user_id],
                ledger_row,
            )
            .optional()
            .map_err(internal)?;
        if let Some(receipt) = existing.clone().filter(|r| r.status == "completed") {
            return Ok(Ok(CheckoutResponse::Completed {
                sku: receipt.sku.clone().unwrap_or_else(|| sku_id.to_string()),
                credits_granted: receipt.credits_delta.max(0) as u32,
                receipt,
            }));
        }
        let retrying_after_decline = existing
            .as_ref()
            .map(|r| r.status == "declined")
            .unwrap_or(false);

        let sku = get_sku(sku_id).ok_or_else(|| bad_request(format!("unknown sku: {sku_id}")))?;
        let tx = conn.transaction().map_err(internal)?;
        let mut profile = load_profile(&tx, user_id)?;

        if card_declined {
            // Reuse the prior declined row (or insert one) instead of tripping
            // the `idem_key` UNIQUE constraint on a repeat decline.
            match existing.as_ref().map(|r| r.id) {
                Some(prior_id) => {
                    update_ledger(
                        &tx,
                        prior_id,
                        user_id,
                        idem_key,
                        tx_type,
                        sku_id,
                        amount_cents,
                        0,
                        "declined",
                    )?;
                }
                None => {
                    insert_ledger(
                        &tx,
                        user_id,
                        idem_key,
                        tx_type,
                        sku_id,
                        amount_cents,
                        0,
                        "declined",
                    )?;
                }
            }
            tx.commit().map_err(internal)?;
            return Ok(Err(DeclineErrorDto {
                error: "card_declined".into(),
                message: "Your card was declined.".into(),
            }));
        }

        let mut credits_delta: i64 = 0;
        if tx_type == "credit_purchase" {
            let price = sku
                .price_credits
                .ok_or_else(|| bad_request(format!("sku {sku_id} is not purchasable with credits")))?
                as i64;
            if (profile.carbon_credits as i64) < price {
                return Ok(Err(DeclineErrorDto {
                    error: "insufficient_credits".into(),
                    message: "Not enough Carbon Credits for this purchase.".into(),
                }));
            }
            credits_delta -= price;
            profile.carbon_credits -= price as u32;
        }

        match sku_id {
            "supporter_pass" => {
                profile.supporter_pass = true;
                credits_delta += 1000;
                for id in ["tree_cherry_blossom", "skin_solar_knight"] {
                    if !profile.owned_cosmetics.iter().any(|c| c == id) {
                        profile.owned_cosmetics.push(id.to_string());
                    }
                }
            }
            "battle_pass_s1" => {
                profile.battle_pass_premium = true;
                credits_delta += 200;
            }
            "credits_pack_1000" => credits_delta += 1000,
            "credits_pack_5000" => credits_delta += 5000,
            _ if is_cosmetic_sku(sku_id) => {
                if !profile.owned_cosmetics.iter().any(|c| c == sku_id) {
                    profile.owned_cosmetics.push(sku_id.to_string());
                }
            }
            _ => return Err(internal(format!("unsupported sku: {sku_id}"))),
        }
        if credits_delta > 0 {
            profile.carbon_credits += credits_delta as u32;
        }

        save_profile_core(&tx, user_id, &profile)?;
        let receipt = if retrying_after_decline {
            // Retry after a prior decline: flip the existing declined row to
            // completed instead of tripping the `idem_key` UNIQUE constraint.
            update_ledger(
                &tx,
                existing.as_ref().map(|r| r.id).unwrap_or(0),
                user_id,
                idem_key,
                tx_type,
                sku_id,
                amount_cents,
                credits_delta,
                "completed",
            )?
        } else {
            insert_ledger(
                &tx,
                user_id,
                idem_key,
                tx_type,
                sku_id,
                amount_cents,
                credits_delta,
                "completed",
            )?
        };
        tx.commit().map_err(internal)?;
        Ok(Ok(CheckoutResponse::Completed {
            sku: sku_id.to_string(),
            credits_granted: credits_delta.max(0) as u32,
            receipt,
        }))
    }

    /// Equips an owned (or default/emote) cosmetic into its slot.
    ///
    /// Bad-request rejections (surfaced as HTTP 400 by the REST equip
    /// handler): the `item_id` must match the requested `category` — bare
    /// `"default"` fits any slot, otherwise the item prefix must match
    /// (`Skin` -> `skin_`, `Tree` -> `tree_`, `Drone` -> `drone_`,
    /// `Kill` -> `kill_`, `Emote` -> `emote_`).
    pub fn equip_cosmetic(
        &self,
        user_id: i64,
        category: CosmeticCategory,
        item_id: &str,
    ) -> DbResult<ProfileDto> {
        let expected_prefix = match category {
            CosmeticCategory::Skin => "skin_",
            CosmeticCategory::Tree => "tree_",
            CosmeticCategory::Drone => "drone_",
            CosmeticCategory::Kill => "kill_",
            CosmeticCategory::Emote => "emote_",
            _ => return Err(bad_request("category is not equippable")),
        };
        if item_id != "default" && !item_id.starts_with(expected_prefix) {
            return Err(bad_request(format!(
                "item '{item_id}' does not match the {expected_prefix} category slot"
            )));
        }
        let owned = {
            let conn = self.lock()?;
            load_profile(&conn, user_id)?
                .owned_cosmetics
                .iter()
                .any(|c| c == item_id)
        };
        if !(item_id == "default"
            || item_id.ends_with("_default")
            || item_id.starts_with("emote_")
            || owned)
        {
            return Err(bad_request(format!("cosmetic not owned: {item_id}")));
        }
        let conn = self.lock()?;
        let mut profile = load_profile(&conn, user_id)?;
        match category {
            CosmeticCategory::Skin => profile.equipped_cosmetics.skin = item_id.to_string(),
            CosmeticCategory::Tree => profile.equipped_cosmetics.tree = item_id.to_string(),
            CosmeticCategory::Drone => profile.equipped_cosmetics.drone = item_id.to_string(),
            CosmeticCategory::Kill => profile.equipped_cosmetics.kill = item_id.to_string(),
            CosmeticCategory::Emote => profile.equipped_cosmetics.emote = item_id.to_string(),
            _ => return Err(bad_request("category is not equippable")),
        }
        conn.execute(
            "UPDATE profiles SET equipped_cosmetics_json = ?2 WHERE user_id = ?1",
            params![
                user_id,
                serde_json::to_string(&profile.equipped_cosmetics).unwrap_or_default()
            ],
        )
        .map_err(internal)?;
        Ok(profile)
    }

    /// Claims a Season 1 battle pass tier reward (idempotent per tier).
    /// Claiming tier N (1..=10) is gated on `battle_pass_xp >= N * 500`
    /// (bad request below the threshold).
    pub fn claim_battle_pass_tier(&self, user_id: i64, tier: u8) -> DbResult<ProfileDto> {
        if !battle_pass_s1_tiers().iter().any(|t| t.tier == tier) {
            return Err(bad_request(format!("invalid battle pass tier: {tier}")))
        }
        let conn = self.lock()?;
        let mut profile = load_profile(&conn, user_id)?;
        if !profile.battle_pass_premium {
            return Err(bad_request("battle pass premium required"));
        }
        if profile.battle_pass_xp < tier as u32 * 500 {
            return Err(bad_request("insufficient battle pass XP"));
        }
        let marker = format!("bp_s1_tier_{tier}");
        if profile.owned_cosmetics.contains(&marker) {
            return Ok(profile); // already claimed
        }
        let (credits, cosmetic): (u32, Option<&str>) = match tier {
            1 => (100, None),
            2 => (0, Some("emote_nature_salute")),
            3 => (300, None),
            4 => (0, Some("skin_daisy")),
            5 => (500, None),
            6 => (0, Some("kill_petal_burst")),
            7 => (800, None),
            8 => (0, Some("drone_bumblebee")),
            9 => (1000, None),
            10 => (0, Some("skin_gaia_avatar")),
            _ => return Err(internal(format!("invalid battle pass tier: {tier}"))),
        };
        profile.carbon_credits += credits;
        profile.owned_cosmetics.push(marker);
        if let Some(id) = cosmetic {
            if !profile.owned_cosmetics.iter().any(|c| c == id) {
                profile.owned_cosmetics.push(id.to_string());
            }
        }
        save_profile_core(&conn, user_id, &profile)?;
        Ok(profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guest_checkout_is_idempotent_and_supporter_grants_entitlements() {
        let db = Database::open_in_memory().unwrap();
        let session = db.create_guest_user(Some("Tester")).unwrap();
        assert_eq!(session.profile.carbon_credits, 150);
        let uid = session.user.id;

        let first = db
            .process_checkout(
                uid,
                "supporter_pass",
                "idem-1",
                "sandbox_checkout",
                999,
                false,
            )
            .unwrap()
            .unwrap();
        let CheckoutResponse::Completed {
            receipt: first_receipt,
            ..
        } = first
        else {
            panic!("expected completed checkout")
        };
        let credits_after_first = db
            .get_session_user(&session.session_token)
            .unwrap()
            .unwrap()
            .1
            .carbon_credits;
        // Replay: wallet untouched, receipt identical.
        let replay = db
            .process_checkout(
                uid,
                "supporter_pass",
                "idem-1",
                "sandbox_checkout",
                999,
                false,
            )
            .unwrap()
            .unwrap();
        let CheckoutResponse::Completed {
            receipt: replay_receipt,
            ..
        } = replay
        else {
            panic!("expected completed replay checkout")
        };
        assert_eq!(replay_receipt.id, first_receipt.id);
        assert_eq!(
            db.get_session_user(&session.session_token)
                .unwrap()
                .unwrap()
                .1
                .carbon_credits,
            credits_after_first
        );
        assert_eq!(credits_after_first, 1150); // 150 start + 1000 supporter grant
        let profile = db
            .get_session_user(&session.session_token)
            .unwrap()
            .unwrap()
            .1;
        assert!(profile.supporter_pass);
        assert!(profile
            .owned_cosmetics
            .contains(&"skin_solar_knight".to_string()));

        // Declined card records a declined ledger row.
        let declined = db
            .process_checkout(uid, "skin_daisy", "idem-2", "sandbox_checkout", 99, true)
            .unwrap()
            .unwrap_err();
        assert_eq!(declined.error, "card_declined");
        let resp = db
            .get_profile_response(&session.session_token)
            .unwrap()
            .unwrap();
        assert!(resp
            .recent_transactions
            .iter()
            .any(|t| t.status == "declined"));

        // Insufficient credits for a credit purchase (skin_gaia_avatar: 1800).
        db.add_user_credits(uid, -1150).unwrap(); // 0 credits left
        let poor = db
            .process_checkout(
                uid,
                "skin_gaia_avatar",
                "idem-3",
                "credit_purchase",
                0,
                false,
            )
            .unwrap()
            .unwrap_err();
        assert_eq!(poor.error, "insufficient_credits");
    }

    #[test]
    fn guest_upgrade_preserves_credits_and_cosmetics() {
        let db = Database::open_in_memory().unwrap();
        let guest = db.create_guest_user(Some("Guesty")).unwrap();
        let uid = guest.user.id;
        db.process_checkout(uid, "skin_daisy", "idem-a", "sandbox_checkout", 99, false)
            .unwrap()
            .unwrap();

        // Guest -> Google upgrade in place via the link session token.
        let linked = db
            .upsert_google_user(
                "google-sub-1",
                "hero@gmail.com",
                "Eco Hero",
                None,
                Some(&guest.session_token),
            )
            .unwrap();
        assert!(!linked.user.is_guest);
        assert_eq!(linked.user.id, uid);
        assert_eq!(linked.user.google_sub.as_deref(), Some("google-sub-1"));
        // Sandbox purchases cost no credits: the 150 starting credits survive.
        assert_eq!(linked.profile.carbon_credits, 150);
        assert!(linked
            .profile
            .owned_cosmetics
            .contains(&"skin_daisy".to_string()));

        // Equipping an unowned cosmetic fails; owned succeeds.
        assert!(db
            .equip_cosmetic(uid, CosmeticCategory::Skin, "skin_gaia_avatar")
            .is_err());
        let equipped = db
            .equip_cosmetic(uid, CosmeticCategory::Skin, "skin_daisy")
            .unwrap();
        assert_eq!(equipped.equipped_cosmetics.skin, "skin_daisy");
    }

    #[test]
    fn equip_cosmetic_rejects_category_item_mismatch() {
        let db = Database::open_in_memory().unwrap();
        let guest = db.create_guest_user(Some("Mismatcher")).unwrap();
        let uid = guest.user.id;
        // Own a skin + a tree variant so ownership cannot mask the mismatch.
        db.process_checkout(uid, "skin_daisy", "idem-mm-1", "sandbox_checkout", 99, false)
            .unwrap()
            .unwrap();
        db.process_checkout(
            uid,
            "tree_cherry_blossom",
            "idem-mm-2",
            "sandbox_checkout",
            199,
            false,
        )
        .unwrap()
        .unwrap();

        // Cross-category equips are rejected as bad requests: a skin id
        // cannot ride the tree slot, a tree id cannot ride the skin slot,
        // and a fully unrelated id is rejected too.
        for (category, item_id) in [
            (CosmeticCategory::Tree, "skin_daisy"),
            (CosmeticCategory::Skin, "tree_cherry_blossom"),
            (CosmeticCategory::Drone, "emote_nature_salute"),
            (CosmeticCategory::Kill, "credits_pack_1000"),
        ] {
            match db.equip_cosmetic(uid, category, item_id) {
                Err(DbError::BadRequest(msg)) => assert!(
                    msg.contains("does not match"),
                    "expected mismatch error for {item_id}, got: {msg}"
                ),
                other => panic!(
                    "expected BadRequest for {item_id} in category {category:?}, got {other:?}"
                ),
            }
        }

        // Matching slots still equip fine, including the bare "default".
        let equipped = db
            .equip_cosmetic(uid, CosmeticCategory::Tree, "tree_cherry_blossom")
            .unwrap();
        assert_eq!(equipped.equipped_cosmetics.tree, "tree_cherry_blossom");
        let reset = db
            .equip_cosmetic(uid, CosmeticCategory::Skin, "default")
            .unwrap();
        assert_eq!(reset.equipped_cosmetics.skin, "default");
    }

    #[test]
    fn claim_battle_pass_tier_requires_sufficient_battle_pass_xp() {
        let db = Database::open_in_memory().unwrap();
        let guest = db.create_guest_user(Some("Grinder")).unwrap();
        let uid = guest.user.id;

        // Premium track unlocked, but zero battle pass XP: every tier is
        // gated (tier N requires battle_pass_xp >= N * 500).
        db.process_checkout(
            uid,
            "battle_pass_s1",
            "idem-bp-1",
            "sandbox_checkout",
            499,
            false,
        )
        .unwrap()
        .unwrap();

        let err = db.claim_battle_pass_tier(uid, 1).unwrap_err();
        assert_eq!(
            err,
            DbError::BadRequest("insufficient battle pass XP".to_string()),
            "tier 1 must require >= 500 battle pass XP"
        );
        assert_eq!(db.claim_battle_pass_tier(uid, 10).unwrap_err(), DbError::BadRequest("insufficient battle pass XP".to_string()));

        // Simulate earned match XP: `set_user_credits_pips_and_xp` must
        // accumulate `battle_pass_xp` alongside `lifetime_xp`.
        db.set_user_credits_pips_and_xp(uid, 150, &UnlockedPipsDto::default(), 2_600, 0)
            .unwrap();
        let profile = db.get_profile(uid).unwrap();
        assert_eq!(profile.battle_pass_xp, 2_600, "disconnect XP must feed battle_pass_xp");

        // Tier 1 (>= 500 XP) and tier 5 (>= 2_500 XP) now claim; tier 6
        // (>= 3_000 XP) is still rejected.
        let claimed_1 = db.claim_battle_pass_tier(uid, 1).unwrap();
        assert!(claimed_1.owned_cosmetics.contains(&"bp_s1_tier_1".to_string()));
        assert_eq!(claimed_1.carbon_credits, 150 + 100);
        let claimed_5 = db.claim_battle_pass_tier(uid, 5).unwrap();
        assert!(claimed_5.owned_cosmetics.contains(&"bp_s1_tier_5".to_string()));
        assert_eq!(db.claim_battle_pass_tier(uid, 6).unwrap_err(), DbError::BadRequest("insufficient battle pass XP".to_string()));

        // Claiming is idempotent per tier: the reward is granted once.
        let replay = db.claim_battle_pass_tier(uid, 1).unwrap();
        assert_eq!(replay.carbon_credits, 150 + 100 + 500); // no double grant
    }
}
