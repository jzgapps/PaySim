use std::sync::Arc;

use axum::routing::{get, patch, post};
use axum::{Router};
use sqlx::PgPool;
use tower_http::cors::CorsLayer;

use crate::config::Config;
use crate::trm::TrmCache;

#[derive(Clone)]
pub struct AppState {
    pub cfg: Arc<Config>,
    pub pool: PgPool,
    pub http: reqwest::Client,
    pub trm: Arc<TrmCache>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(crate::handlers::index))
        .route("/health", get(|| async { "ok" }))
        .route("/docs/API.md", get(crate::handlers::api_doc))
        // Auth consola (OAuth2 Google)
        .route("/auth/google", get(crate::handlers::google_login))
        .route("/auth/google/callback", get(crate::handlers::google_callback))
        .route("/auth/logout", post(crate::handlers::logout))
        // Consola (sesión de usuario)
        .route("/v1/me", get(crate::handlers::me))
        .route("/v1/apikeys", get(crate::handlers::list_apikeys).post(crate::handlers::create_apikey))
        .route(
            "/v1/apikeys/{id}",
            get(crate::handlers::admin_get_apikey)
                .patch(crate::handlers::admin_update_apikey)
                .delete(crate::handlers::revoke_apikey),
        )
        // API para comercios (APIKey)
        .route("/v1/payments", post(crate::handlers::create_payment))
        .route("/v1/payments/{referencia}", get(crate::handlers::get_payment))
        // Administración (cliente Windows Tauri)
        .route("/v1/admin/users", get(crate::handlers::admin_users))
        .route("/v1/admin/users/{id}", patch(crate::handlers::admin_update_user))
        .route("/v1/admin/apikeys", get(crate::handlers::admin_apikeys))
        .route("/v1/admin/apikeys/{id}", patch(crate::handlers::admin_update_apikey))
        .route("/v1/admin/transactions", get(crate::handlers::admin_transactions))
        .route("/v1/admin/transactions.pdf", get(crate::handlers::admin_transactions_pdf))
        .route("/v1/admin/config", get(crate::handlers::admin_config))
        // Flujo de pago en el portal bancario simulado
        .route("/pago/{referencia}", get(crate::handlers::selection_page).post(crate::handlers::save_selection))
        .route("/pago/{referencia}/login", get(crate::handlers::login_page).post(crate::handlers::login_post))
        .route("/pago/{referencia}/cuenta", get(crate::handlers::account_page))
        .route("/pago/{referencia}/pagar", post(crate::handlers::pagar_post))
        .route("/pago/{referencia}/otp", get(crate::handlers::otp_page).post(crate::handlers::otp_post))
        .route("/pago/{referencia}/reenviar", post(crate::handlers::reenviar_post))
        .route("/pago/{referencia}/exito", get(crate::handlers::exito_page))
        .route("/pago/{referencia}/recibo.pdf", get(crate::handlers::recibo_pdf))
        .route("/pago/{referencia}/callback", get(crate::handlers::callback_get))
        .route("/pago/{referencia}/cancelar", post(crate::handlers::cancelar_post))
        // La consola estática (GH Pages) llama a la API desde otro origen
        .layer(CorsLayer::very_permissive())
        .with_state(state)
}
