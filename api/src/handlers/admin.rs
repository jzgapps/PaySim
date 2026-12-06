use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde::Serialize;
use sqlx::Row;

use crate::app::AppState;
use crate::handlers::es_admin;
use crate::models::UpdateApiKeyRequest;

fn no_admin() -> Response {
    (StatusCode::UNAUTHORIZED, "token de administrador inválido").into_response()
}

#[derive(Serialize)]
pub struct AdminConfig {
    pub admin_email: String,
}

/// GET /v1/admin/config — configuración de administración (email del admin, público).
pub async fn admin_config(State(st): State<AppState>, _headers: HeaderMap) -> Response {
    axum::Json(AdminConfig {
        admin_email: st.cfg.admin_email.clone(),
    })
    .into_response()
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AdminUser {
    pub id: uuid::Uuid,
    pub email: String,
    pub name: String,
    pub picture: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub apikeys: i32,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// GET /v1/admin/users — personas registradas (req. 18).
pub async fn admin_users(State(st): State<AppState>, headers: HeaderMap) -> Response {
    if !es_admin(&st, &headers) {
        return no_admin();
    }
    let rows = sqlx::query_as::<_, AdminUser>(
        "SELECT u.id, u.email, u.name, u.picture, u.created_at, \
         (SELECT count(*)::int FROM api_keys k WHERE k.user_id = u.id) AS apikeys, u.deleted_at \
         FROM users u ORDER BY u.created_at DESC",
    )
    .fetch_all(&st.pool)
    .await;
    match rows {
        Ok(r) => Json(r).into_response(),
        Err(e) => {
            tracing::error!("admin users: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error consultando").into_response()
        }
    }
}

/// DELETE /v1/admin/users/{id} — baja reversible; revoca sus APIKeys y conserva transacciones.
pub async fn admin_delete_user(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !es_admin(&st, &headers) {
        return no_admin();
    }
    let Ok(id) = uuid::Uuid::parse_str(&id) else {
        return (StatusCode::BAD_REQUEST, "id inválido").into_response();
    };
    let mut tx = match st.pool.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            tracing::error!("delete user transaction: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error eliminando usuario").into_response();
        }
    };
    let user = sqlx::query("UPDATE users SET deleted_at=COALESCE(deleted_at, now()) WHERE id=$1 RETURNING id")
        .bind(id).fetch_optional(&mut *tx).await;
    let Some(_) = (match user {
        Ok(row) => row,
        Err(e) => {
            tracing::error!("delete user: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error eliminando usuario").into_response();
        }
    }) else {
        return (StatusCode::NOT_FOUND, "Usuario no encontrado").into_response();
    };
    if let Err(e) = sqlx::query("UPDATE api_keys SET revoked=true WHERE user_id=$1")
        .bind(id).execute(&mut *tx).await {
        tracing::error!("revoke user keys: {e}");
        return (StatusCode::INTERNAL_SERVER_ERROR, "error revocando APIKeys").into_response();
    }
    if let Err(e) = sqlx::query("DELETE FROM sessions WHERE user_id=$1")
        .bind(id).execute(&mut *tx).await {
        tracing::error!("delete user sessions: {e}");
        return (StatusCode::INTERNAL_SERVER_ERROR, "error cerrando sesiones").into_response();
    }
    if let Err(e) = tx.commit().await {
        tracing::error!("commit delete user: {e}");
        return (StatusCode::INTERNAL_SERVER_ERROR, "error eliminando usuario").into_response();
    }
    (StatusCode::NO_CONTENT, "").into_response()
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AdminApiKey {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub user_email: String,
    pub app_name: String,
    pub key: String,
    pub callback_url: String,
    pub merchant_name: String,
    pub merchant_id: String,
    pub months: i32,
    pub revoked: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

/// GET /v1/admin/apikeys — todas las APIKeys con su dueño (req. 18).
pub async fn admin_apikeys(State(st): State<AppState>, headers: HeaderMap) -> Response {
    if !es_admin(&st, &headers) {
        return no_admin();
    }
    let rows = sqlx::query_as::<_, AdminApiKey>(
        "SELECT k.id, k.user_id, u.email AS user_email, k.app_name, k.key, k.callback_url, \
         k.merchant_name, k.merchant_id, k.months, k.revoked, k.created_at, k.expires_at \
         FROM api_keys k JOIN users u ON u.id = k.user_id ORDER BY k.created_at DESC",
    )
    .fetch_all(&st.pool)
    .await;
    match rows {
        Ok(r) => Json(r).into_response(),
        Err(e) => {
            tracing::error!("admin apikeys: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error consultando").into_response()
        }
    }
}

#[derive(Deserialize)]
pub struct UpdateUserRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}

/// PATCH /v1/admin/users/{id} — editar nombre/correo de usuario (req. 18).
pub async fn admin_update_user(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateUserRequest>,
) -> Response {
    if !es_admin(&st, &headers) {
        return no_admin();
    }
    let Ok(id) = uuid::Uuid::parse_str(&id) else {
        return (StatusCode::BAD_REQUEST, "id inválido").into_response();
    };

    let actual = sqlx::query(
        "SELECT email, name FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await;
    let Some(row) = actual.ok().flatten() else {
        return (StatusCode::NOT_FOUND, "Usuario no encontrado").into_response();
    };

    let name = req.name.unwrap_or_else(|| row.get::<String, _>(1));
    let email = req.email.unwrap_or_else(|| row.get::<String, _>(0));

    let upd = sqlx::query(
        "UPDATE users SET name=$1, email=$2 WHERE id=$3 RETURNING id",
    )
    .bind(name.trim())
    .bind(email.trim())
    .bind(id)
    .fetch_optional(&st.pool)
    .await;

    match upd {
        Ok(Some(_)) => (StatusCode::NO_CONTENT, "").into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "Usuario no encontrado").into_response(),
        Err(e) => {
            tracing::error!("admin patch user: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error actualizando").into_response()
        }
    }
}

/// GET /v1/admin/apikeys/{id} — obtiene una APIKey individual (req. 18).
pub async fn admin_get_apikey(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !es_admin(&st, &headers) {
        return no_admin();
    }
    let Ok(id) = uuid::Uuid::parse_str(&id) else {
        return (StatusCode::BAD_REQUEST, "id inválido").into_response();
    };

    let row = sqlx::query_as::<_, AdminApiKey>(
        "SELECT k.id, k.user_id, u.email AS user_email, k.app_name, k.key, k.callback_url, \
         k.merchant_name, k.merchant_id, k.months, k.revoked, k.created_at, k.expires_at \
         FROM api_keys k JOIN users u ON u.id = k.user_id WHERE k.id = $1",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await;

    match row {
        Ok(Some(k)) => axum::Json(k).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "APIKey no encontrada").into_response(),
        Err(e) => {
            tracing::error!("admin get apikey: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error consultando").into_response()
        }
    }
}

/// PATCH /v1/admin/apikeys/{id} — configuración/revocación (req. 18).
pub async fn admin_update_apikey(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateApiKeyRequest>,
) -> Response {
    if !es_admin(&st, &headers) {
        return no_admin();
    }
    let Ok(id) = uuid::Uuid::parse_str(&id) else {
        return (StatusCode::BAD_REQUEST, "id inválido").into_response();
    };

    let actual = sqlx::query(
        "SELECT app_name, callback_url, merchant_name, merchant_id, revoked FROM api_keys WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await;
    let Some(row) = actual.ok().flatten() else {
        return (StatusCode::NOT_FOUND, "APIKey no encontrada").into_response();
    };

    let app_name = req.app_name.unwrap_or_else(|| row.get::<String, _>(0));
    let callback = req.callback_url.unwrap_or_else(|| row.get::<String, _>(1));
    let m_name = req.merchant_name.unwrap_or_else(|| row.get::<String, _>(2));
    let m_id = req.merchant_id.unwrap_or_else(|| row.get::<String, _>(3));
    let revoked = req.revoked.unwrap_or_else(|| row.get::<bool, _>(4));

    let upd = sqlx::query(
        "UPDATE api_keys SET app_name=$1, callback_url=$2, merchant_name=$3, merchant_id=$4, revoked=$5 \
         WHERE id=$6 RETURNING key",
    )
    .bind(app_name.trim())
    .bind(callback.trim())
    .bind(m_name.trim())
    .bind(m_id.trim())
    .bind(revoked)
    .bind(id)
    .fetch_optional(&st.pool)
    .await;

    match upd {
        Ok(Some(_)) => (StatusCode::NO_CONTENT, "").into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "APIKey no encontrada").into_response(),
        Err(e) => {
            tracing::error!("admin patch apikey: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error actualizando").into_response()
        }
    }
}

#[derive(Deserialize)]
pub struct TxQuery {
    #[serde(default)]
    pub limit: Option<i64>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AdminTxn {
    pub reference: String,
    pub status: String,
    pub amount_cop: i64,
    pub currency: String,
    pub amount_minor: i64,
    pub merchant_name: String,
    pub customer_name: String,
    pub customer_email: String,
    pub doc_number: String,
    pub bank: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

async fn consultar_txns(st: &AppState, limit: i64) -> Result<Vec<AdminTxn>, sqlx::Error> {
    sqlx::query_as::<_, AdminTxn>(
        "SELECT reference, status, amount_cop, currency, amount_minor, merchant_name, customer_name, \
         customer_email, doc_number, bank, created_at, updated_at \
         FROM transactions ORDER BY created_at DESC LIMIT $1",
    )
    .bind(limit.clamp(1, 500))
    .fetch_all(&st.pool)
    .await
}

/// GET /v1/admin/transactions?limit=100 — historial (req. 18).
pub async fn admin_transactions(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<TxQuery>,
) -> Response {
    if !es_admin(&st, &headers) {
        return no_admin();
    }
    match consultar_txns(&st, q.limit.unwrap_or(100)).await {
        Ok(r) => Json(r).into_response(),
        Err(e) => {
            tracing::error!("admin txns: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error consultando").into_response()
        }
    }
}

/// GET /v1/admin/transactions.pdf?limit=100 — resumen de transacciones en PDF.
pub async fn admin_transactions_pdf(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<TxQuery>,
) -> Response {
    if !es_admin(&st, &headers) {
        return no_admin();
    }
    let rows = match consultar_txns(&st, q.limit.unwrap_or(100)).await {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("admin txns pdf: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "error consultando").into_response();
        }
    };
    match crate::receipt::listado(&rows) {
        Ok(bytes) => (
            [
                (axum::http::header::CONTENT_TYPE, "application/pdf"),
                (
                    axum::http::header::CONTENT_DISPOSITION,
                    "attachment; filename=\"transacciones.pdf\"",
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => {
            tracing::error!("pdf listado: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "no se pudo generar el PDF").into_response()
        }
    }
}
