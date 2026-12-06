use anyhow::{Context, Result};

/// Configuración desde variables de entorno (con .env opcional).
#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    /// URL pública de esta API (portales bancarios + callback).
    pub base_url: String,
    /// URL de la consola estática (GH Pages) a la que se devuelve el login.
    pub console_url: String,
    pub google_client_id: String,
    pub google_client_secret: String,
    /// smtps://user:pass@host:465 o smtp://user:pass@host:587?tls=required
    /// Si no está, el OTP se muestra en pantalla (modo demo).
    pub smtp_url: Option<String>,
    /// Credenciales aparte de la URL (Gmail: contraseña de aplicación).
    pub smtp_user: Option<String>,
    pub smtp_password: Option<String>,
    pub from_email: String,
    pub from_name: String,
    /// Token Bearer para /v1/admin/* (cliente Windows Tauri).
    pub admin_token: String,
    /// Correo del administrador para solicitudes de cambios en APIKeys.
    pub admin_email: String,
    /// Secreto HMAC para firmar los parámetros del callback.
    pub callback_secret: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();
        let get = |k: &str| std::env::var(k).ok();
        Ok(Self {
            database_url: get("DATABASE_URL").context("DATABASE_URL es obligatorio")?,
            base_url: get("BASE_URL").unwrap_or_else(|| "http://localhost:3000".into()),
            console_url: get("CONSOLE_URL").unwrap_or_else(|| "http://localhost:8080".into()),
            google_client_id: get("GOOGLE_CLIENT_ID").unwrap_or_default(),
            google_client_secret: get("GOOGLE_CLIENT_SECRET").unwrap_or_default(),
            smtp_url: get("SMTP_URL").filter(|s| !s.trim().is_empty()),
            smtp_user: get("SMTP_USER").filter(|s| !s.trim().is_empty()),
            smtp_password: get("SMTP_PASSWORD").map(|s| s.replace(' ', "")).filter(|s| !s.is_empty()),
            from_email: get("SMTP_FROM").unwrap_or_else(|| "no-reply@paysim.test".into()),
            from_name: get("SMTP_FROM_NAME").unwrap_or_else(|| "PaySim".into()),
            admin_token: get("ADMIN_TOKEN").unwrap_or_else(|| "paysim-admin-local".into()),
            admin_email: get("ADMIN_EMAIL").unwrap_or_else(|| "admin@paysim.test".into()),
            callback_secret: get("CALLBACK_SECRET").unwrap_or_else(|| "paysim-callback-local".into()),
        })
    }

    pub fn google_configured(&self) -> bool {
        !self.google_client_id.is_empty() && !self.google_client_secret.is_empty()
    }
}
