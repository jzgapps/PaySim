use crate::config::Config;
use crate::models::TxnRow;
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Percent-encode mínimo para query string (RFC 3986).
pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Parámetros que llegan al callback del comercio (req. 11 y 12).
pub fn params(txn: &TxnRow) -> Vec<(String, String)> {
    vec![
        ("transaction_id".into(), txn.id.to_string()),
        ("reference".into(), txn.reference.clone()),
        ("status".into(), txn.status.clone()),
        ("amount_cop".into(), txn.amount_cop.to_string()),
        ("currency".into(), "COP".into()),
        ("original_amount".into(), format!("{:.2}", txn.amount_minor as f64 / 100.0)),
        ("original_currency".into(), txn.currency.clone()),
        ("trm".into(), format!("{:.4}", txn.trm)),
        ("merchant_id".into(), txn.merchant_id.clone()),
        ("merchant_name".into(), txn.merchant_name.clone()),
        ("bank".into(), txn.bank.clone().unwrap_or_default()),
        ("doc_number".into(), txn.doc_number.clone()),
        ("customer_name".into(), txn.customer_name.clone()),
        ("customer_email".into(), txn.customer_email.clone()),
        ("timestamp".into(), chrono::Utc::now().to_rfc3339()),
    ]
}

/// HMAC-SHA256 hex sobre el query string ordenado (sin la firma).
pub fn firma(secret: &str, q: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("hmac acepta cualquier llave");
    mac.update(q.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// URL completa de retorno al comercio con parámetros + firma.
pub fn url_callback(cfg: &Config, txn: &TxnRow) -> Option<String> {
    if txn.callback_url.is_empty() {
        return None;
    }
    let mut ps = params(txn);
    ps.sort_by(|a, b| a.0.cmp(&b.0));
    let q: Vec<String> = ps
        .iter()
        .map(|(k, v)| format!("{}={}", encode(k), encode(v)))
        .collect();
    let q = q.join("&");
    let sig = firma(&cfg.callback_secret, &q);
    let sep = if txn.callback_url.contains('?') { "&" } else { "?" };
    Some(format!("{}{sep}{q}&signature={sig}", txn.callback_url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firma_estable() {
        let a = firma("sec", "a=1&b=2");
        let b = firma("sec", "a=1&b=2");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
        assert_ne!(a, firma("otro", "a=1&b=2"));
    }

    #[test]
    fn encode_espacios() {
        assert_eq!(encode("hola mundo"), "hola%20mundo");
        assert_eq!(encode("a@b.co"), "a%40b.co");
        assert_eq!(encode("PEPE-1_2.3~"), "PEPE-1_2.3~");
    }
}
