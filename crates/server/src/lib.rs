//! Green Tech 2: Eco-Wars — server application router (Phase 3 target).
//!
//! The full HTTP + WebSocket app (`/ws`, `/api/*`, static `client/` serving)
//! lands in Phase 3; this module only pins the server port default shared with
//! `.env.example`.

/// Default HTTP port when `PORT` is unset.
pub const DEFAULT_PORT: u16 = 3000;
