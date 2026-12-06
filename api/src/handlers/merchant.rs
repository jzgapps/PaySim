use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::app::AppState;
use crate::db::nueva_referencia;
use crate::handlers::apikey_por_header;
use crate::models::*;
use crate::trm::a_cop;

fn err(code: StatusCode, msg: &str) -> Response {
    (code, Json(json!({ "error": msg }))).into_response()
}

/// POST /v1/payments — crea una transacción y devuelve la URL de pago (req. 3, 4, 9, 14).
pub async fn create_payment(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<PaymentRequest>,
) -> Response {
    let Some(key) = apikey_por_header(&st, &headers).await else {
        return err(StatusCode::UNAUTHORIZED, "APIKey faltante o inválida (usa X-API-Key)");
    };
    if !key.activa() {
        return err(StatusCode::UNAUTHORIZED, "La APIKey está revocada o vencida");
    }

    // Monto obligatorio (viene del carrito)
    if !req.amount.is_finite() || req.amount <= 0.0 {
        return err(StatusCode::BAD_REQUEST, "amount es obligatorio y debe ser mayor que 0");
    }
    let minor = (req.amount * 100.0).round();
    if minor > 100_000_000_000.0 {
        return err(StatusCode::BAD_REQUEST, "amount demasiado grande");
    }
    let minor = minor as i64;

    let moneda = req.currency.trim().to_uppercase();
    if moneda.len() != 3 || !moneda.chars().all(|c| c.is_ascii_alphabetic()) {
        return err(StatusCode::BAD_REQUEST, "currency debe ser un código ISO-4217 de 3 letras (ej: COP, USD)");
    }

    // TRM: se convierte todo a COP (req. 9)
    let rate = match st.trm.rate(&moneda).await {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("trm {moneda}: {e}");
            return err(StatusCode::BAD_GATEWAY, "no fue posible obtener la TRM de cambio");
        }
    };
    let amount_cop = a_cop(minor, rate);

    let c = req.customer.unwrap_or(PaymentCustomer {
        doc_type: "CC".into(),
        doc_number: None,
        name: None,
        email: None,
        phone: None,
        address: None,
    });
    let m = req.merchant.unwrap_or(PaymentMerchant { id: None, name: None });

    // Comercio: del payload, si no de la configuración de la APIKey (req. 14)
    let merchant_name = m
        .name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if key.merchant_name.is_empty() {
                key.app_name.clone()
            } else {
                key.merchant_name.clone()
            }
        });
    let merchant_id = m
        .id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| key.merchant_id.clone());

    // Referencia única (reintento por colisión)
    let mut referencia = nueva_referencia();
    for _ in 0..5 {
        let ok = sqlx::query("SELECT 1 FROM transactions WHERE reference = $1")
            .bind(&referencia)
            .fetch_optional(&st.pool)
            .await
            .map(|r| r.is_none())
            .unwrap_or(false);
        if ok {
            break;
        }
        referencia = nueva_referencia();
    }

    let insert = sqlx::query_as::<_, TxnRow>(
        "INSERT INTO transactions \
         (reference, api_key_id, doc_type, doc_number, customer_name, customer_email, customer_phone, customer_address, \
          currency, amount_minor, amount_cop, trm, merchant_name, merchant_id, callback_url) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15) RETURNING *",
    )
    .bind(&referencia)
    .bind(key.id)
    .bind(c.doc_type.trim())
    .bind(c.doc_number.unwrap_or_default().trim())
    .bind(c.name.unwrap_or_default().trim())
    .bind(c.email.unwrap_or_default().trim().to_lowercase())
    .bind(c.phone.unwrap_or_default().trim())
    .bind(c.address.unwrap_or_default().trim())
    .bind(&moneda)
    .bind(minor)
    .bind(amount_cop)
    .bind(rate)
    .bind(&merchant_name)
    .bind(&merchant_id)
    .bind(key.callback_url.trim())
    .fetch_one(&st.pool)
    .await;

    let txn = match insert {
        Ok(t) => t,
        Err(e) => {
            tracing::error!("insert txn: {e}");
            return err(StatusCode::INTERNAL_SERVER_ERROR, "no se pudo crear la transacción");
        }
    };

    tracing::info!("pago creado {} monto={} {} cop={}", txn.reference, req.amount, moneda, amount_cop);
    Json(PaymentResponse {
        transaction_id: txn.id.to_string(),
        reference: txn.reference.clone(),
        payment_url: format!("{}/pago/{}", st.cfg.base_url, txn.reference),
        status: txn.status.clone(),
        amount_cop: txn.amount_cop,
        currency: "COP".into(),
        amount_original: req.amount,
        trm: txn.trm,
    })
    .into_response()
}

/// GET /v1/payments/{reference} — consulta de estado (req. 12).
pub async fn get_payment(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(referencia): Path<String>,
) -> Response {
    let Some(key) = apikey_por_header(&st, &headers).await else {
        return err(StatusCode::UNAUTHORIZED, "APIKey faltante o inválida");
    };
    let txn = sqlx::query_as::<_, TxnRow>("SELECT * FROM transactions WHERE reference = $1")
        .bind(&referencia)
        .fetch_optional(&st.pool)
        .await
        .map_err(|e| {
            tracing::error!("get payment: {e}");
        })
        .ok()
        .flatten();

    let Some(txn) = txn else {
        return err(StatusCode::NOT_FOUND, "transacción no encontrada");
    };
    if txn.api_key_id != key.id {
        return err(StatusCode::FORBIDDEN, "la transacción no pertenece a esta APIKey");
    }

    Json(json!({
        "transaction_id": txn.id,
        "reference": txn.reference,
        "status": txn.status,
        "amount_cop": txn.amount_cop,
        "currency": "COP",
        "original_amount": txn.amount_minor as f64 / 100.0,
        "original_currency": txn.currency,
        "trm": txn.trm,
        "merchant_name": txn.merchant_name,
        "merchant_id": txn.merchant_id,
        "bank": txn.bank,
        "customer": {
            "doc_type": txn.doc_type,
            "doc_number": txn.doc_number,
            "name": txn.customer_name,
            "email": txn.customer_email,
            "phone": txn.customer_phone,
            "address": txn.customer_address,
        },
        "created_at": txn.created_at,
        "updated_at": txn.updated_at,
    }))
    .into_response()
}
