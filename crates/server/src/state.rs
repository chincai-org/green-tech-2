//! Shared application state (`AppState`) and environment configuration (`AppConfig`).

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

use green_tech_protocol::EquippedCosmeticsDto;
use green_tech_protocol::PlayerId;
use green_tech_protocol::ServerMsg;
use green_tech_sim::World;
use tokio::sync::mpsc::UnboundedSender;

use crate::almanac::MatchDiscoveries;
use crate::db::Database;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub port: u16,
    pub sqlite_path: String,
    pub google_client_id: Option<String>,
    pub stripe_secret_key: Option<String>,
    pub stripe_webhook_secret: Option<String>,
    pub public_base_url: String,
    pub client_dir: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let non_empty = |key: &str| {
            std::env::var(key)
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        Self {
            port: non_empty("PORT")
                .and_then(|p| p.parse().ok())
                .unwrap_or(3000),
            sqlite_path: non_empty("SQLITE_PATH").unwrap_or_else(|| "./green-tech.db".to_string()),
            google_client_id: non_empty("GOOGLE_CLIENT_ID"),
            stripe_secret_key: non_empty("STRIPE_SECRET_KEY"),
            stripe_webhook_secret: non_empty("STRIPE_WEBHOOK_SECRET"),
            public_base_url: non_empty("PUBLIC_BASE_URL")
                .unwrap_or_else(|| "http://localhost:3000".to_string()),
            client_dir: non_empty("CLIENT_DIR").unwrap_or_else(|| "client".to_string()),
        }
    }

    pub fn for_test() -> Self {
        Self {
            port: 0,
            sqlite_path: ":memory:".to_string(),
            google_client_id: None,
            stripe_secret_key: None,
            stripe_webhook_secret: None,
            public_base_url: "http://localhost:3000".to_string(),
            client_dir: "client".to_string(),
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub config: AppConfig,
    pub world: Arc<Mutex<World>>,
    pub user_to_player: Arc<Mutex<HashMap<i64, PlayerId>>>,
    pub player_to_user: Arc<Mutex<HashMap<PlayerId, i64>>>,
    pub client_senders: Arc<Mutex<HashMap<PlayerId, UnboundedSender<ServerMsg>>>>,
    /// Per-player Almanac discovery + trophy accumulation for the live
    /// match (`03` §5.3: the sim emits `AlmanacDiscovery` events; the server
    /// accumulates and flushes on disconnect without blocking the tick
    /// loop — the map is only touched by the async WS task).
    pub match_discoveries: Arc<Mutex<MatchDiscoveries>>,
    /// Sockets that advertised the `living_world` capability (05 §0.2): the
    /// sim loop gates new `GameEventDto` variants and accepts
    /// `DropRelic`/`BreakBargain`/`AcceptHybridEvo` only from them.
    pub living_world_players: Arc<Mutex<std::collections::BTreeSet<PlayerId>>>,
}

impl AppState {
    pub fn new(db: Database, config: AppConfig) -> Self {
        Self {
            db,
            config,
            world: Arc::new(Mutex::new(World::new(2026))),
            user_to_player: Arc::new(Mutex::new(HashMap::new())),
            player_to_user: Arc::new(Mutex::new(HashMap::new())),
            client_senders: Arc::new(Mutex::new(HashMap::new())),
            match_discoveries: Arc::new(Mutex::new(MatchDiscoveries::new())),
            living_world_players: Arc::new(Mutex::new(std::collections::BTreeSet::new())),
        }
    }

    /// Synchronizes a database user's newly equipped cosmetics into their active arena Sprout (if connected).
    pub fn sync_user_cosmetics(&self, user_id: i64, cosmetics: EquippedCosmeticsDto) {
        let maybe_pid = self
            .user_to_player
            .lock()
            .ok()
            .and_then(|map| map.get(&user_id).copied());
        if let Some(pid) = maybe_pid {
            if let Ok(mut w) = self.world.lock() {
                w.update_player_cosmetics(pid, cosmetics);
            }
        }
    }

    /// Synchronizes a database user's updated Carbon Credit balance into their active arena Sprout (if connected).
    pub fn sync_user_credits(&self, user_id: i64, credits: u32) {
        let maybe_pid = self
            .user_to_player
            .lock()
            .ok()
            .and_then(|map| map.get(&user_id).copied());
        if let Some(pid) = maybe_pid {
            if let Ok(mut w) = self.world.lock() {
                w.sync_player_credits(pid, credits);
            }
        }
    }
}
