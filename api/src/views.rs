use askama::Template;

use crate::banks::Bank;
use crate::models::TxnRow;

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTpl<'a> {
    pub console_url: &'a str,
    pub base_url: &'a str,
}

#[derive(Template)]
#[template(path = "selection.html")]
pub struct SelectionTpl<'a> {
    pub txn: &'a TxnRow,
    pub banks: &'static [Bank],
    pub base_url: &'a str,
    pub monto_cop: String,
    pub monto_orig: String,
    pub moneda_orig: String,
    pub hay_conversion: bool,
    pub trm_txt: String,
    pub iniciales: String,
    pub seleccionado: String,
}

#[derive(Template)]
#[template(path = "error.html")]
pub struct ErrorTpl {
    pub titulo: String,
    pub mensaje: String,
    pub volver: Option<String>,
    pub volver_txt: String,
    pub base_url: String,
}

#[derive(Template)]
#[template(path = "bank_login.html")]
pub struct LoginTpl<'a> {
    pub bank: &'a Bank,
    pub txn: &'a TxnRow,
    pub base_url: &'a str,
    pub error: Option<String>,
}

#[derive(Template)]
#[template(path = "bank_account.html")]
pub struct AccountTpl<'a> {
    pub bank: &'a Bank,
    pub txn: &'a TxnRow,
    pub base_url: &'a str,
    pub saldo: String,
    pub monto: String,
    pub cuenta: String,
    pub fecha: String,
    pub iniciales: String,
    pub email_mascarado: String,
}

#[derive(Template)]
#[template(path = "bank_otp.html")]
pub struct OtpTpl<'a> {
    pub bank: &'a Bank,
    pub txn: &'a TxnRow,
    pub base_url: &'a str,
    pub email_mascarado: String,
    pub codigo_demo: Option<String>,
    pub error: Option<String>,
    pub ok: Option<String>,
    pub cooldown: i64,
    pub intentos: i32,
    pub monto: String,
}

#[derive(Template)]
#[template(path = "bank_success.html")]
pub struct SuccessTpl<'a> {
    pub bank: &'a Bank,
    pub txn: &'a TxnRow,
    pub base_url: &'a str,
    pub monto: String,
    pub fecha: String,
    pub ultimos4: String,
}
