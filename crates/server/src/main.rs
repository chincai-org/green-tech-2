//! Green Tech 2: Eco-Wars — authoritative server entrypoint.

use green_tech_server::db;
use green_tech_server::state::AppConfig;
use green_tech_server::state::AppState;
use green_tech_server::ws;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let config = AppConfig::from_env();
    let database = db::Database::open(&config.sqlite_path).expect("open sqlite database");
    let state = AppState::new(database, config.clone());
    let router = green_tech_server::build_router(state.clone());

    // 30 TPS authoritative arena simulation.
    let _sim_loop = ws::spawn_simulation_loop(state);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("bind port");
    tracing::info!("green-tech-server listening on http://{addr}");
    tracing::info!("client_dir: {}", config.client_dir);
    tracing::info!(
        "google_oauth: {} | stripe: {}",
        if config.google_client_id.is_some() {
            "real"
        } else {
            "mock"
        },
        if config.stripe_secret_key.is_some() {
            "real"
        } else {
            "sandbox"
        }
    );

    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c().await.ok();
        })
        .await
        .expect("server run");
}
