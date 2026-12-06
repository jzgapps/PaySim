use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// TRM: COP por 1 unidad de la moneda indicada.
/// Usa la API gratuita open.er-api.com (sin clave). Cache 1 hora.
pub struct TrmCache {
    client: reqwest::Client,
    cache: Mutex<HashMap<String, (f64, Instant)>>,
}

impl TrmCache {
    pub fn new(client: reqwest::Client) -> Self {
        Self {
            client,
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub async fn rate(&self, moneda: &str) -> anyhow::Result<f64> {
        let moneda = moneda.to_uppercase();
        if moneda == "COP" {
            return Ok(1.0);
        }
        if let Some((r, t)) = self.cache.lock().unwrap().get(&moneda) {
            if t.elapsed() < Duration::from_secs(3600) {
                return Ok(*r);
            }
        }
        let url = format!("https://open.er-api.com/v6/latest/{moneda}");
        let v: serde_json::Value = self.client.get(&url).timeout(Duration::from_secs(10)).send().await?.json().await?;
        let rate = v
            .get("rates")
            .and_then(|r| r.get("COP"))
            .and_then(|r| r.as_f64())
            .ok_or_else(|| anyhow::anyhow!("no vino la TRM para {moneda}"))?;
        self.cache
            .lock()
            .unwrap()
            .insert(moneda, (rate, Instant::now()));
        Ok(rate)
    }
}

/// Convierte un monto en `moneda` a pesos enteros COP (req. 9).
pub fn a_cop(minor: i64, rate: f64) -> i64 {
    let original = (minor as f64) / 100.0;
    (original * rate).round() as i64
}
