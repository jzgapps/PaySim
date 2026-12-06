use crate::config::Config;
use crate::models::TxnRow;
use anyhow::{Context, Result};
use lettre::message::header::ContentType;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

/// Código OTP de 6 dígitos (req. 10).
pub fn nuevo_codigo() -> String {
    use rand::Rng;
    format!("{:06}", rand::thread_rng().gen_range(0..1_000_000u32))
}

pub fn html_email(codigo: &str, comercio: &str) -> String {
    format!(
        r#"<!doctype html><html><body style="margin:0;background:#f4f6fb;font-family:Arial,Helvetica,sans-serif">
<div style="max-width:520px;margin:24px auto;background:#fff;border-radius:12px;overflow:hidden;border:1px solid #e3e8f0">
  <div style="background:#111827;color:#fff;padding:20px 28px;font-size:22px;font-weight:bold">PaySim</div>
  <div style="padding:28px">
    <p style="font-size:16px;color:#111827">Hola,</p>
    <p style="font-size:15px;color:#374151">Recibiste una solicitud de pago de <b>{comercio}</b>. Ingresa este código para confirmar:</p>
    <div style="margin:26px 0;text-align:center;font-size:44px;letter-spacing:10px;font-weight:bold;color:#111827;background:#f4f6fb;border-radius:10px;padding:18px">{codigo}</div>
    <p style="font-size:13px;color:#6b7280">El código vence en 5 minutos. Si no solicitaste este pago, ignora este correo.</p>
  </div>
  <div style="padding:16px 28px;background:#f9fafb;font-size:12px;color:#9ca3af">PaySim — pasarela de pagos simulada. Ningún dinero real se mueve.</div>
</div></body></html>"#,
        codigo = codigo,
        comercio = html_escape(comercio)
    )
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Envía el OTP al email del payload. Devuelve `true` si salió correo real
/// y `false` si estamos en modo demo (sin SMTP_URL: el código se muestra en pantalla).
pub async fn enviar(cfg: &Config, txn: &TxnRow, codigo: &str) -> Result<bool> {
    let Some(smtp_url) = &cfg.smtp_url else {
        tracing::warn!("SMTP_URL no configurado: OTP en modo demo para {}", txn.reference);
        return Ok(false);
    };

    let email = Message::builder()
        .from(format!("{} <{}>", cfg.from_name, cfg.from_email).parse().context("SMTP_FROM inválido")?)
        .to(txn.customer_email.parse().context("email del payload inválido")?)
        .subject(format!("Tu código de verificación — pago a {}", txn.merchant_name))
        .header(ContentType::TEXT_HTML)
        .body(html_email(codigo, &txn.merchant_name))?;

    let mut builder = AsyncSmtpTransport::<Tokio1Executor>::from_url(smtp_url)?;
    if let (Some(u), Some(p)) = (&cfg.smtp_user, &cfg.smtp_password) {
        builder = builder.credentials(lettre::transport::smtp::authentication::Credentials::new(u.clone(), p.clone()));
    }
    let transport = builder.timeout(Some(std::time::Duration::from_secs(10))).build();
    transport.send(email).await.context("falló el envío SMTP")?;
    Ok(true)
}

pub async fn registrar_log(
    pool: &sqlx::PgPool,
    txn: &TxnRow,
    to: &str,
    ok: bool,
    err: &str,
) {
    let _ = sqlx::query(
        "INSERT INTO email_log (transaction_id, to_email, subject, ok, error) VALUES ($1,$2,$3,$4,$5)",
    )
    .bind(txn.id)
    .bind(to)
    .bind("Codigo OTP PaySim")
    .bind(ok)
    .bind(err)
    .execute(pool)
    .await;
}
