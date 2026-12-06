mod app;
mod banks;
mod callback;
mod config;
mod db;
mod handlers;
mod models;
mod otp;
mod receipt;
mod trm;
mod util;
mod views;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    let cfg = config::Config::from_env()?;
    let pool = db::connect(&cfg.database_url).await?;
    let http = reqwest::Client::builder()
        .user_agent("PaySim/0.1")
        .timeout(std::time::Duration::from_secs(15))
        .build()?;

    let state = app::AppState {
        trm: std::sync::Arc::new(trm::TrmCache::new(http.clone())),
        cfg: std::sync::Arc::new(cfg),
        http,
        pool,
    };

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    tracing::info!("PaySim escuchando en http://localhost:{port}");
    axum::serve(listener, app::router(state)).await?;
    Ok(())
}
