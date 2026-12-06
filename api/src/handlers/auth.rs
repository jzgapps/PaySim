use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use serde::Deserialize;
use sqlx::Row;
use std::collections::HashMap;

use crate::app::AppState;
use crate::db::nueva_api_key;
use crate::handlers::{pagina_error, usuario_de_sesion};
use crate::models::*;

// ---------- OAuth2 Google (req. 2) ----------

#[derive(Deserialize)]
pub struct OriginQuery {
    #[serde(default)]
    pub origin: Option<String>,
}

pub async fn google_login(
    State(st): State<AppState>,
    Query(q): Query<OriginQuery>,
) -> Response {
    if !st.cfg.google_configured() {
        return pagina_error(
            &st.cfg.base_url,
            "OAuth no configurado",
            "Faltan GOOGLE_CLIENT_ID y GOOGLE_CLIENT_SECRET en el entorno del servidor.",
            Some(st.cfg.console_url.clone()),
        );
    }

    let state = uuid::Uuid::new_v4().to_string();
    let verifier = uuid::Uuid::new_v4().to_string() + &uuid::Uuid::new_v4().to_string();
    // PKCE S256
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(verifier.as_bytes());
    let challenge = base64url(&digest);

    let origin = q
        .origin
        .filter(|o| o.starts_with("http://") || o.starts_with("https://"))
        .unwrap_or_else(|| st.cfg.console_url.clone());

    let res = sqlx::query("INSERT INTO oauth_states (state, verifier, origin) VALUES ($1,$2,$3)")
        .bind(&state)
        .bind(&verifier)
        .bind(&origin)
        .execute(&st.pool)
        .await;
    if let Err(e) = res {
        tracing::error!("oauth state: {e}");
        return pagina_error(&st.cfg.base_url, "Error", "No se pudo iniciar la sesión con Google.", None);
    }

    let redirect = format!("{}/auth/google/callback", st.cfg.base_url);
    let url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth\
         ?client_id={cid}&redirect_uri={ru}&response_type=code\
         &scope=openid%20email%20profile&state={state}\
         &code_challenge={chal}&code_challenge_method=S256\
         &access_type=offline&prompt=select_account",
        cid = urlencode(&st.cfg.google_client_id),
        ru = urlencode(&redirect),
        state = urlencode(&state),
        chal = urlencode(&challenge),
    );
    Redirect::to(&url).into_response()
}

pub async fn google_callback(
    State(st): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let Some(state) = params.get("state").cloned() else {
        return pagina_error(&st.cfg.base_url, "Google", "Falta el parámetro state.", None);
    };
    let Some(code) = params.get("code").cloned() else {
        let err = params
            .get("error_description")
            .cloned()
            .unwrap_or_else(|| "No llegó el código de Google.".into());
        return pagina_error(&st.cfg.base_url, "Google", &err, Some(st.cfg.console_url.clone()));
    };

    let row = sqlx::query("SELECT verifier, origin FROM oauth_states WHERE state = $1")
        .bind(&state)
        .fetch_optional(&st.pool)
        .await;
    let (verifier, origin) = match row {
        Ok(Some(r)) => {
            let _ = sqlx::query("DELETE FROM oauth_states WHERE state = $1")
                .bind(&state)
                .execute(&st.pool)
                .await;
            (r.get::<String, _>(0), r.get::<String, _>(1))
        }
        _ => {
            return pagina_error(
                &st.cfg.base_url,
                "Google",
                "La sesión OAuth expiró. Intenta de nuevo.",
                Some(st.cfg.console_url.clone()),
            )
        }
    };

    // Intercambio de código por token
    let redirect = format!("{}/auth/google/callback", st.cfg.base_url);
    let form = [
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("redirect_uri", redirect.as_str()),
        ("client_id", st.cfg.google_client_id.as_str()),
        ("client_secret", st.cfg.google_client_secret.as_str()),
        ("code_verifier", verifier.as_str()),
    ];
    let tok = st
        .http
        .post("https://oauth2.googleapis.com/token")
        .form(&form)
        .send()
        .await;
    let tok = match tok {
        Ok(r) if r.status().is_success() => r,
        Ok(r) => {
            let t = r.text().await.unwrap_or_default();
            tracing::error!("token exchange: {t}");
            return pagina_error(&st.cfg.base_url, "Google", "No se pudo canjear el código.", Some(origin));
        }
        Err(e) => {
            tracing::error!("token exchange red: {e}");
            return pagina_error(&st.cfg.base_url, "Google", "Error de red con Google.", Some(origin));
        }
    };
    let tok: serde_json::Value = match tok.json().await {
        Ok(v) => v,
        Err(_) => {
            return pagina_error(&st.cfg.base_url, "Google", "Respuesta inválida de Google.", Some(origin))
        }
    };
    let access = tok.get("access_token").and_then(|v| v.as_str()).unwrap_or_default();
    if access.is_empty() {
        return pagina_error(&st.cfg.base_url, "Google", "Google no devolvió access_token.", Some(origin));
    }

    // Datos del usuario
    let ui = st
        .http
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(access)
        .send()
        .await;
    let ui: serde_json::Value = match ui {
        Ok(r) if r.status().is_success() => r.json().await.unwrap_or_default(),
        _ => serde_json::Value::Null,
    };
    let sub = ui.get("sub").and_then(|v| v.as_str()).unwrap_or_default();
    let email = ui.get("email").and_then(|v| v.as_str()).unwrap_or_default();
    if sub.is_empty() || email.is_empty() {
        return pagina_error(&st.cfg.base_url, "Google", "No se pudieron leer tus datos de Google.", Some(origin));
    }
    let name = ui.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let picture = ui.get("picture").and_then(|v| v.as_str()).unwrap_or("").to_string();

    let user = sqlx::query_as::<_, UserRow>(
        "INSERT INTO users (google_sub, email, name, picture) VALUES ($1,$2,$3,$4) \
         ON CONFLICT (google_sub) DO UPDATE SET email = EXCLUDED.email, name = EXCLUDED.name, picture = EXCLUDED.picture, deleted_at = NULL \
         RETURNING *",
    )
    .bind(sub)
    .bind(email)
    .bind(&name)
    .bind(&picture)
    .fetch_one(&st.pool)
    .await;

    let user = match user {
        Ok(u) => u,
        Err(e) => {
            tracing::error!("user upsert: {e}");
            return pagina_error(&st.cfg.base_url, "Google", "No se pudo crear el usuario.", Some(origin));
        }
    };

    let token = uuid::Uuid::new_v4().simple().to_string() + &uuid::Uuid::new_v4().simple().to_string();
    let res = sqlx::query(
        "INSERT INTO sessions (token, user_id, origin, expires_at) VALUES ($1,$2,$3, now() + interval '7 days')",
    )
    .bind(&token)
    .bind(user.id)
    .bind(&origin)
    .execute(&st.pool)
    .await;
    if let Err(e) = res {
        tracing::error!("session: {e}");
        return pagina_error(&st.cfg.base_url, "Google", "No se pudo crear la sesión.", Some(origin));
    }

    // Vuelve a la consola estática con el token en el fragmento
    let destino = format!("{}/#session={}", origin.trim_end_matches('/'), token);
    Redirect::to(&destino).into_response()
}

pub async fn logout(State(st): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(t) = crate::handlers::bearer(&headers) {
        let _ = sqlx::query("DELETE FROM sessions WHERE token = $1")
            .bind(t)
            .execute(&st.pool)
            .await;
    }
    (StatusCode::NO_CONTENT, "").into_response()
}

// ---------- Consola: usuario + APIKeys ----------

pub async fn me(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let Some(user) = usuario_de_sesion(&st, &headers).await else {
        return (StatusCode::UNAUTHORIZED, "sesión inválida").into_response();
    };
    let keys = sqlx::query_as::<_, ApiKeyRow>("SELECT * FROM api_keys WHERE user_id = $1 ORDER BY created_at DESC")
        .bind(user.id)
        .fetch_all(&st.pool)
        .await
        .unwrap_or_default();
    let resp = MeResponse {
        id: user.id.to_string(),
        email: user.email,
        name: user.name,
        picture: user.picture,
        apikeys: keys.into_iter().map(ApiKeyView::from).collect(),
    };
    axum::Json(resp).into_response()
}

pub async fn list_apikeys(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let Some(user) = usuario_de_sesion(&st, &headers).await else {
        return (StatusCode::UNAUTHORIZED, "sesión inválida").into_response();
    };
    let keys = sqlx::query_as::<_, ApiKeyRow>("SELECT * FROM api_keys WHERE user_id = $1 ORDER BY created_at DESC")
        .bind(user.id)
        .fetch_all(&st.pool)
        .await
        .unwrap_or_default();
    axum::Json(keys.into_iter().map(ApiKeyView::from).collect::<Vec<_>>()).into_response()
}

pub async fn create_apikey(
    State(st): State<AppState>,
    headers: HeaderMap,
    axum::Json(req): axum::Json<CreateApiKeyRequest>,
) -> Response {
    let Some(user) = usuario_de_sesion(&st, &headers).await else {
        return (StatusCode::UNAUTHORIZED, "sesión inválida").into_response();
    };
    let app_name = req.app_name.trim();
    if app_name.is_empty() || app_name.len() > 60 {
        return (StatusCode::BAD_REQUEST, "app_name obligatorio (máx. 60 caracteres)").into_response();
    }
    if ![1, 2, 3, 6].contains(&req.months) {
        return (StatusCode::BAD_REQUEST, "months debe ser 1, 2, 3 o 6").into_response();
    }
    if !req.callback_url.is_empty() && !req.callback_url.starts_with("http") {
        return (StatusCode::BAD_REQUEST, "callback_url debe ser http(s)").into_response();
    }

    let key = nueva_api_key();
    let row = sqlx::query_as::<_, ApiKeyRow>(
        "INSERT INTO api_keys (user_id, key, app_name, callback_url, merchant_name, merchant_id, months, expires_at) \
         VALUES ($1,$2,$3,$4,$5,$6,$7, now() + ($7 || ' months')::interval) RETURNING *",
    )
    .bind(user.id)
    .bind(&key)
    .bind(app_name)
    .bind(req.callback_url.trim())
    .bind(req.merchant_name.trim())
    .bind(req.merchant_id.trim())
    .bind(req.months)
    .fetch_one(&st.pool)
    .await;

    match row {
        Ok(k) => axum::Json(ApiKeyView::from(k)).into_response(),
        Err(e) => {
            tracing::error!("create apikey: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "no se pudo crear la APIKey").into_response()
        }
    }
}

pub async fn update_apikey(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    axum::Json(req): axum::Json<UpdateApiKeyRequest>,
) -> Response {
    let Some(user) = usuario_de_sesion(&st, &headers).await else {
        return (StatusCode::UNAUTHORIZED, "sesión inválida").into_response();
    };
    let Some(id) = uuid::Uuid::parse_str(&id).ok() else {
        return (StatusCode::BAD_REQUEST, "id inválido").into_response();
    };
    let Some(k) = sqlx::query_as::<_, ApiKeyRow>("SELECT * FROM api_keys WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten()
    else {
        return (StatusCode::NOT_FOUND, "APIKey no encontrada").into_response();
    };

    let app_name = req.app_name.unwrap_or(k.app_name);
    let callback = req.callback_url.unwrap_or(k.callback_url);
    let merchant_name = req.merchant_name.unwrap_or(k.merchant_name);
    let merchant_id = req.merchant_id.unwrap_or(k.merchant_id);
    let revoked = req.revoked.unwrap_or(k.revoked);

    let row = sqlx::query_as::<_, ApiKeyRow>(
        "UPDATE api_keys SET app_name=$1, callback_url=$2, merchant_name=$3, merchant_id=$4, revoked=$5 \
         WHERE id=$6 RETURNING *",
    )
    .bind(app_name.trim())
    .bind(callback.trim())
    .bind(merchant_name.trim())
    .bind(merchant_id.trim())
    .bind(revoked)
    .bind(k.id)
    .fetch_one(&st.pool)
    .await;
    match row {
        Ok(k) => axum::Json(ApiKeyView::from(k)).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "error actualizando").into_response(),
    }
}

pub async fn revoke_apikey(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let Some(user) = usuario_de_sesion(&st, &headers).await else {
        return (StatusCode::UNAUTHORIZED, "sesión inválida").into_response();
    };
    let Ok(id) = uuid::Uuid::parse_str(&id) else {
        return (StatusCode::BAD_REQUEST, "id inválido").into_response();
    };
    let n = sqlx::query("UPDATE api_keys SET revoked = TRUE WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&st.pool)
        .await
        .map(|r| r.rows_affected())
        .unwrap_or(0);
    if n == 0 {
        return (StatusCode::NOT_FOUND, "APIKey no encontrada").into_response();
    }
    (StatusCode::NO_CONTENT, "").into_response()
}

// ---------- helpers ----------

fn base64url(bytes: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(T[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(T[n as usize & 63] as char);
        }
    }
    out
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
