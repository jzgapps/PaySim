pub mod admin;
pub mod auth;
pub mod checkout;
pub mod merchant;

pub use admin::*;
pub use auth::*;
pub use checkout::*;
pub use merchant::*;

use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use askama::Template;

use crate::app::AppState;
use crate::models::{ApiKeyRow, TxnRow, UserRow};
use crate::views::{ErrorTpl, IndexTpl};

/// Renderiza una plantilla a HTML.
pub fn html<T: Template>(t: T) -> Response {
    match t.render() {
        Ok(s) => Html(s).into_response(),
        Err(e) => {
            tracing::error!("error de plantilla: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "error de plantilla").into_response()
        }
    }
}

/// Página de error con botón de vuelta.
pub fn pagina_error(base: &str, titulo: &str, mensaje: &str, volver: Option<String>) -> Response {
    html(ErrorTpl {
        titulo: titulo.into(),
        mensaje: mensaje.into(),
        volver,
        volver_txt: "Volver".into(),
        base_url: base.into(),
    })
}

pub async fn index(axum::extract::State(st): axum::extract::State<AppState>) -> Response {
    html(IndexTpl {
        console_url: &st.cfg.console_url,
        base_url: &st.cfg.base_url,
    })
}

pub async fn api_doc() -> Response {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/markdown; charset=utf-8",
        )],
        include_str!("../../docs/API.md"),
    )
        .into_response()
}

/// Token de la cabecera Authorization: Bearer xxx (sesión de consola).
pub fn bearer(headers: &HeaderMap) -> Option<String> {
    let v = headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    v.strip_prefix("Bearer ").map(|s| s.trim().to_string())
}

/// APIKey del comercio: X-API-Key o Authorization: Bearer psk_...
pub fn apikey_header(headers: &HeaderMap) -> Option<String> {
    if let Some(v) = headers.get("x-api-key") {
        if let Ok(s) = v.to_str() {
            if !s.trim().is_empty() {
                return Some(s.trim().to_string());
            }
        }
    }
    bearer(headers)
}

pub async fn usuario_de_sesion(st: &AppState, headers: &HeaderMap) -> Option<UserRow> {
    let token = bearer(headers)?;
    sqlx::query_as::<_, UserRow>(
        "SELECT u.* FROM sessions s JOIN users u ON u.id = s.user_id \
         WHERE s.token = $1 AND s.expires_at > now() AND u.deleted_at IS NULL",
    )
    .bind(&token)
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten()
}

pub async fn apikey_por_header(st: &AppState, headers: &HeaderMap) -> Option<ApiKeyRow> {
    let key = apikey_header(headers)?;
    sqlx::query_as::<_, ApiKeyRow>("SELECT k.* FROM api_keys k JOIN users u ON u.id=k.user_id WHERE k.key = $1 AND u.deleted_at IS NULL AND k.revoked=false")
        .bind(&key)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten()
}

pub fn es_admin(st: &AppState, headers: &HeaderMap) -> bool {
    bearer(headers).is_some_and(|t| t == st.cfg.admin_token)
}

/// Carga la transacción; si está vencida la marca FALLIDA y devuelve None
/// (el caller debe redirigir al callback).
pub async fn cargar_txn(st: &AppState, referencia: &str) -> Result<TxnRow, Option<TxnRow>> {
    let txn = sqlx::query_as::<_, TxnRow>("SELECT * FROM transactions WHERE reference = $1")
        .bind(referencia)
        .fetch_optional(&st.pool)
        .await
        .map_err(|e| {
            tracing::error!("db: {e}");
            None
        })?
        .ok_or(None)?;

    if txn.vencida() {
        sqlx::query("UPDATE transactions SET status = 'FALLIDA', updated_at = now() WHERE reference = $1")
            .bind(referencia)
            .execute(&st.pool)
            .await
            .ok();
        let mut t = txn;
        t.status = "FALLIDA".into();
        return Err(Some(t));
    }
    Ok(txn)
}

/// Redirige al callback del comercio; si no hay callback, muestra una página.
pub fn ir_a_callback(st: &AppState, txn: &TxnRow) -> Response {
    match crate::callback::url_callback(&st.cfg, txn) {
        Some(url) => Redirect::to(&url).into_response(),
        None => pagina_error(
            &st.cfg.base_url,
            "Operación finalizada",
            &format!(
                "La transacción {} quedó en estado {}. Este comercio no configuró URL de callback.",
                txn.reference, txn.status
            ),
            None,
        ),
    }
}

pub fn no_encontrado(st: &AppState) -> Response {
    pagina_error(
        &st.cfg.base_url,
        "Transacción no encontrada",
        "No existe ninguna operación con esa referencia o el enlace expiró.",
        None,
    )
}
