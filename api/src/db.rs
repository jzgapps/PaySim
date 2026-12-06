use anyhow::Result;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

pub async fn connect(url: &str) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Genera una referencia corta y legible para la transacción (req. 11/12).
pub fn nueva_referencia() -> String {
    use rand::Rng;
    const ALFA: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..10)
        .map(|_| ALFA[rng.gen_range(0..ALFA.len())] as char)
        .collect()
}

/// Clave API con formato `psk_...` (req. 2).
pub fn nueva_api_key() -> String {
    use rand::Rng;
    const ALFA: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::thread_rng();
    let body: String = (0..40)
        .map(|_| ALFA[rng.gen_range(0..ALFA.len())] as char)
        .collect();
    format!("psk_{body}")
}
