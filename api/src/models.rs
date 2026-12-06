use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ---------- Filas de BD ----------

#[derive(Debug, Clone, FromRow)]
pub struct UserRow {
    pub id: uuid::Uuid,
    pub email: String,
    pub name: String,
    pub picture: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct ApiKeyRow {
    pub id: uuid::Uuid,
    pub key: String,
    pub app_name: String,
    pub callback_url: String,
    pub merchant_name: String,
    pub merchant_id: String,
    pub months: i32,
    pub revoked: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

impl ApiKeyRow {
    pub fn activa(&self) -> bool {
        !self.revoked && self.expires_at > chrono::Utc::now()
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct TxnRow {
    pub id: uuid::Uuid,
    pub reference: String,
    pub api_key_id: uuid::Uuid,
    pub status: String,
    pub step: i32,

    pub doc_type: String,
    pub doc_number: String,
    pub customer_name: String,
    pub customer_email: String,
    pub customer_phone: String,
    pub customer_address: String,

    pub currency: String,
    pub amount_minor: i64,
    pub amount_cop: i64,
    pub trm: f64,

    pub merchant_name: String,
    pub merchant_id: String,

    pub bank: Option<String>,

    pub otp_code: Option<String>,
    pub otp_expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub otp_attempts: i32,
    pub otp_sent_at: Option<chrono::DateTime<chrono::Utc>>,
    pub otp_resends: i32,

    pub callback_url: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl TxnRow {
    /// Saldo simulado: siempre el doble del monto a debitar (req. 7).
    pub fn saldo_simulado(&self) -> i64 {
        self.amount_cop * 2
    }

    /// Vencida: 30 minutos sin completar.
    pub fn vencida(&self) -> bool {
        self.status == "PENDIENTE"
            && chrono::Utc::now() - self.created_at > chrono::Duration::minutes(30)
    }
}

// ---------- Payload de la API (req. 4) ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentCustomer {
    #[serde(default = "default_doc_type")]
    pub doc_type: String,
    #[serde(default)]
    pub doc_number: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
}

fn default_doc_type() -> String {
    "CC".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentMerchant {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRequest {
    /// Monto a cobrar (obligatorio, viene del carrito).
    pub amount: f64,
    #[serde(default = "default_currency")]
    pub currency: String,
    #[serde(default)]
    pub customer: Option<PaymentCustomer>,
    #[serde(default)]
    pub merchant: Option<PaymentMerchant>,
}

fn default_currency() -> String {
    "COP".into()
}

#[derive(Debug, Serialize)]
pub struct PaymentResponse {
    pub transaction_id: String,
    pub reference: String,
    pub payment_url: String,
    pub status: String,
    pub amount_cop: i64,
    pub currency: String,
    pub amount_original: f64,
    pub trm: f64,
}

// ---------- Respuestas de la consola ----------

#[derive(Debug, Serialize)]
pub struct MeResponse {
    pub id: String,
    pub email: String,
    pub name: String,
    pub picture: String,
    pub apikeys: Vec<ApiKeyView>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ApiKeyView {
    pub id: uuid::Uuid,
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

impl From<ApiKeyRow> for ApiKeyView {
    fn from(k: ApiKeyRow) -> Self {
        Self {
            id: k.id,
            app_name: k.app_name,
            key: k.key,
            callback_url: k.callback_url,
            merchant_name: k.merchant_name,
            merchant_id: k.merchant_id,
            months: k.months,
            revoked: k.revoked,
            created_at: k.created_at,
            expires_at: k.expires_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateApiKeyRequest {
    pub app_name: String,
    pub months: i32,
    #[serde(default)]
    pub callback_url: String,
    #[serde(default)]
    pub merchant_name: String,
    #[serde(default)]
    pub merchant_id: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateApiKeyRequest {
    #[serde(default)]
    pub callback_url: Option<String>,
    #[serde(default)]
    pub merchant_name: Option<String>,
    #[serde(default)]
    pub merchant_id: Option<String>,
    #[serde(default)]
    pub app_name: Option<String>,
    #[serde(default)]
    pub revoked: Option<bool>,
}
