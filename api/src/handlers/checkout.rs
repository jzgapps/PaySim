use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use serde::Deserialize;
use std::collections::HashMap;

use crate::app::AppState;
use crate::banks::{self, Bank};
use crate::handlers::{cargar_txn, html, ir_a_callback, no_encontrado, pagina_error};
use crate::models::TxnRow;
use crate::otp;
use crate::util::*;
use crate::views::*;

// ---------- helpers ----------

const MESES: [&str; 12] = [
    "Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic",
];

fn fecha_larga(t: chrono::DateTime<chrono::Utc>) -> String {
    use chrono::{Datelike, Timelike};
    let l = t.with_timezone(&chrono::Local);
    format!(
        "{} {} {} {:02}:{:02}",
        l.day(),
        MESES[l.month0() as usize],
        l.year(),
        l.hour(),
        l.minute()
    )
}

fn iniciales(nombre: &str) -> String {
    let mut it = nombre.split_whitespace();
    let a = it.next().unwrap_or("P").chars().next().unwrap_or('P');
    let b = it.next().map(|w| w.chars().next().unwrap_or(' ')).unwrap_or(' ');
    format!("{}{}", a.to_uppercase(), b.to_uppercase()).trim().to_string()
}

fn fmt_trm(r: f64) -> String {
    let ent = r.floor() as i64;
    let dec = ((r - ent as f64) * 100.0).round() as i32;
    format!("{},{}", fmt_miles(ent), dec)
}

/// Carga o redirige: macro manual para no repetir el match en cada handler.
macro_rules! cargar {
    ($st:expr, $refe:expr) => {
        match cargar_txn($st, $refe).await {
            Ok(t) => t,
            Err(Some(t)) => return ir_a_callback($st, &t),
            Err(None) => return no_encontrado($st),
        }
    };
}

fn redirect_to(url: &str) -> Response {
    Redirect::to(url).into_response()
}

fn pago_url(st: &AppState, refe: &str, ruta: &str) -> String {
    format!("{}/pago/{}{}", st.cfg.base_url, refe, ruta)
}

// ---------- Paso 1: datos + selección de banco (req. 4) ----------

pub async fn selection_page(State(st): State<AppState>, Path(refe): Path<String>) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status != "PENDIENTE" {
        return ir_a_callback(&st, &txn);
    }
    if txn.step >= 1 {
        return redirect_to(&pago_url(&st, &refe, "/cuenta"));
    }
    let hay_conversion = txn.currency != "COP";
    html(SelectionTpl {
        txn: &txn,
        banks: banks::all(),
        base_url: &st.cfg.base_url,
        monto_cop: fmt_cop(txn.amount_cop),
        monto_orig: fmt_moneda(txn.amount_minor),
        moneda_orig: txn.currency.clone(),
        hay_conversion,
        trm_txt: fmt_trm(txn.trm),
        iniciales: iniciales(&txn.customer_name),
        seleccionado: txn.bank.clone().unwrap_or_default(),
    })
}

#[derive(Deserialize)]
pub struct SelectionForm {
    #[serde(default)]
    doc_type: String,
    #[serde(default)]
    doc_number: String,
    #[serde(default)]
    customer_name: String,
    #[serde(default)]
    customer_email: String,
    #[serde(default)]
    customer_phone: String,
    #[serde(default)]
    customer_address: String,
    #[serde(default)]
    bank: String,
}

pub async fn save_selection(
    State(st): State<AppState>,
    Path(refe): Path<String>,
    Form(f): Form<SelectionForm>,
) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status != "PENDIENTE" {
        return ir_a_callback(&st, &txn);
    }

    let doc = f.doc_number.trim();
    let nombre = f.customer_name.trim();
    let email = f.customer_email.trim().to_lowercase();
    if doc.is_empty() || nombre.is_empty() || !email.contains('@') {
        return pagina_error(
            &st.cfg.base_url,
            "Datos incompletos",
            "El número de documento, el nombre y un correo válido son obligatorios.",
            Some(pago_url(&st, &refe, "")),
        );
    }
    if banks::by_slug(&f.bank).is_none() {
        return pagina_error(
            &st.cfg.base_url,
            "Banco no válido",
            "Elige uno de los 5 bancos disponibles.",
            Some(pago_url(&st, &refe, "")),
        );
    }

    let upd = sqlx::query(
        "UPDATE transactions SET doc_type=$1, doc_number=$2, customer_name=$3, customer_email=$4, \
         customer_phone=$5, customer_address=$6, bank=$7, updated_at=now() WHERE reference=$8",
    )
    .bind(if f.doc_type.trim().is_empty() { "CC" } else { f.doc_type.trim() })
    .bind(doc)
    .bind(nombre)
    .bind(&email)
    .bind(f.customer_phone.trim())
    .bind(f.customer_address.trim())
    .bind(f.bank.trim())
    .bind(&refe)
    .execute(&st.pool)
    .await;
    if let Err(e) = upd {
        tracing::error!("save selection: {e}");
        return pagina_error(&st.cfg.base_url, "Error", "No se pudieron guardar los datos.", None);
    }
    redirect_to(&pago_url(&st, &refe, "/login"))
}

// ---------- Paso 2: ingreso al banco (req. 6: usuario = clave = cédula) ----------

pub async fn login_page(State(st): State<AppState>, Path(refe): Path<String>) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.step >= 1 {
        return redirect_to(&pago_url(&st, &refe, "/cuenta"));
    }
    let Some(bank) = txn.bank.as_deref().and_then(banks::by_slug) else {
        return redirect_to(&pago_url(&st, &refe, ""));
    };
    html(LoginTpl {
        bank,
        txn: &txn,
        base_url: &st.cfg.base_url,
        error: None,
    })
}

#[derive(Deserialize)]
pub struct LoginForm {
    #[serde(default)]
    user: String,
    #[serde(default)]
    pass: String,
}

pub async fn login_post(
    State(st): State<AppState>,
    Path(refe): Path<String>,
    Form(f): Form<LoginForm>,
) -> Response {
    let txn = cargar!(&st, &refe);
    let Some(bank) = txn.bank.as_deref().and_then(banks::by_slug) else {
        return redirect_to(&pago_url(&st, &refe, ""));
    };

    let esperado = txn.doc_number.trim();
    let ok = !esperado.is_empty()
        && f.user.trim() == esperado
        && f.pass.trim() == esperado;

    if !ok {
        return html(LoginTpl {
            bank,
            txn: &txn,
            base_url: &st.cfg.base_url,
            error: Some("Usuario o clave incorrectos. Recuerda: en esta simulación ambos son tu número de cédula.".into()),
        });
    }

    let _ = sqlx::query("UPDATE transactions SET step = 1, updated_at = now() WHERE reference = $1")
        .bind(&refe)
        .execute(&st.pool)
        .await;
    redirect_to(&pago_url(&st, &refe, "/cuenta"))
}

// ---------- Paso 3: cuenta + confirmación (req. 7, 8, 14) ----------

pub async fn account_page(State(st): State<AppState>, Path(refe): Path<String>) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status != "PENDIENTE" {
        return ir_a_callback(&st, &txn);
    }
    if txn.step < 1 {
        return redirect_to(&pago_url(&st, &refe, "/login"));
    }
    let Some(bank) = txn.bank.as_deref().and_then(banks::by_slug) else {
        return redirect_to(&pago_url(&st, &refe, ""));
    };
    html(AccountTpl {
        bank,
        txn: &txn,
        base_url: &st.cfg.base_url,
        saldo: fmt_cop(txn.saldo_simulado()),
        monto: fmt_cop(txn.amount_cop),
        cuenta: cuenta_de_documento(&txn.doc_number),
        fecha: fecha_larga(chrono::Utc::now()),
        iniciales: iniciales(&txn.customer_name),
        email_mascarado: email_mascarado(&txn.customer_email),
    })
}

/// Genera y envía el OTP por email (req. 10).
pub async fn pagar_post(State(st): State<AppState>, Path(refe): Path<String>) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status != "PENDIENTE" {
        return ir_a_callback(&st, &txn);
    }
    if txn.step < 1 {
        return redirect_to(&pago_url(&st, &refe, "/login"));
    }

    let codigo = otp::nuevo_codigo();
    let res = sqlx::query(
        "UPDATE transactions SET otp_code=$1, otp_expires_at = now() + interval '5 minutes', \
         otp_sent_at = now(), step = 2, updated_at = now() WHERE reference=$2",
    )
    .bind(&codigo)
    .bind(&refe)
    .execute(&st.pool)
    .await;
    if let Err(e) = res {
        tracing::error!("otp update: {e}");
        return pagina_error(&st.cfg.base_url, "Error", "No se pudo preparar la verificación.", None);
    }

    // Recargamos para tener los datos actualizados del envío
    let txn = cargar!(&st, &refe);
    match otp::enviar(&st.cfg, &txn, &codigo).await {
        Ok(real) => {
            otp::registrar_log(&st.pool, &txn, &txn.customer_email, true, "").await;
            if !real {
                tracing::info!("OTP en modo demo para {}", txn.reference);
            }
        }
        Err(e) => {
            tracing::error!("otp send: {e}");
            otp::registrar_log(&st.pool, &txn, &txn.customer_email, false, &e.to_string()).await;
            // Aun así se permite continuar: el código se muestra en pantalla (modo demo).
        }
    }
    redirect_to(&pago_url(&st, &refe, "/otp"))
}

fn cooldown_de(txn: &TxnRow) -> i64 {
    match txn.otp_sent_at {
        Some(t) => {
            let transcurrido = (chrono::Utc::now() - t).num_seconds();
            (60 - transcurrido).max(0)
        }
        None => 0,
    }
}

fn tpl_otp<'a>(
    st: &'a AppState,
    bank: &'a Bank,
    txn: &'a TxnRow,
    error: Option<String>,
    ok: Option<String>,
) -> OtpTpl<'a> {
    let demo = if st.cfg.smtp_url.is_none() {
        txn.otp_code.clone()
    } else {
        None
    };
    OtpTpl {
        bank,
        txn,
        base_url: &st.cfg.base_url,
        email_mascarado: email_mascarado(&txn.customer_email),
        codigo_demo: demo,
        error,
        ok,
        cooldown: cooldown_de(txn),
        intentos: txn.otp_attempts,
        monto: fmt_cop(txn.amount_cop),
    }
}

pub async fn otp_page(
    State(st): State<AppState>,
    Path(refe): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status == "EXITOSO" {
        return redirect_to(&pago_url(&st, &refe, "/exito"));
    }
    if txn.status != "PENDIENTE" {
        return ir_a_callback(&st, &txn);
    }
    if txn.step < 2 {
        return redirect_to(&pago_url(&st, &refe, "/cuenta"));
    }
    let Some(bank) = txn.bank.as_deref().and_then(banks::by_slug) else {
        return redirect_to(&pago_url(&st, &refe, ""));
    };
    let error = params.get("error").cloned();
    let ok = params.get("ok").cloned();
    html(tpl_otp(&st, bank, &txn, error, ok))
}

#[derive(Deserialize)]
pub struct OtpForm {
    #[serde(default)]
    code: String,
}

pub async fn otp_post(
    State(st): State<AppState>,
    Path(refe): Path<String>,
    Form(f): Form<OtpForm>,
) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status == "EXITOSO" {
        return redirect_to(&pago_url(&st, &refe, "/exito"));
    }
    if txn.status != "PENDIENTE" || txn.step < 2 {
        return ir_a_callback(&st, &txn);
    }
    let Some(bank) = txn.bank.as_deref().and_then(banks::by_slug) else {
        return redirect_to(&pago_url(&st, &refe, ""));
    };

    let vencido = txn
        .otp_expires_at
        .is_some_and(|t| t < chrono::Utc::now());
    let correcto = !vencido
        && txn.otp_code.as_deref().is_some_and(|c| c == f.code.trim());

    if correcto {
        let upd = sqlx::query(
            "UPDATE transactions SET status='EXITOSO', step=3, otp_code=NULL, updated_at=now() \
             WHERE reference=$1",
        )
        .bind(&refe)
        .execute(&st.pool)
        .await;
        if let Err(e) = upd {
            tracing::error!("exit txn: {e}");
            return pagina_error(&st.cfg.base_url, "Error", "No se pudo confirmar el pago.", None);
        }
        return redirect_to(&pago_url(&st, &refe, "/exito"));
    }

    if vencido {
        return html(tpl_otp(
            &st,
            bank,
            &txn,
            Some("El código venció. Solicita uno nuevo con «Reenviar código».".into()),
            None,
        ));
    }

    let intentos = txn.otp_attempts + 1;
    if intentos >= 5 {
        let _ = sqlx::query(
            "UPDATE transactions SET status='FALLIDA', otp_attempts=$1, updated_at=now() WHERE reference=$2",
        )
        .bind(intentos)
        .bind(&refe)
        .execute(&st.pool)
        .await;
        let mut t = txn;
        t.status = "FALLIDA".into();
        return ir_a_callback(&st, &t);
    }

    let _ = sqlx::query("UPDATE transactions SET otp_attempts=$1, updated_at=now() WHERE reference=$2")
        .bind(intentos)
        .bind(&refe)
        .execute(&st.pool)
        .await;
    let mut txn = txn;
    txn.otp_attempts = intentos;
    html(tpl_otp(
        &st,
        bank,
        &txn,
        Some(format!("Código incorrecto. Intento {intentos} de 5.")),
        None,
    ))
}

pub async fn reenviar_post(State(st): State<AppState>, Path(refe): Path<String>) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status != "PENDIENTE" || txn.step < 2 {
        return ir_a_callback(&st, &txn);
    }
    let Some(bank) = txn.bank.as_deref().and_then(banks::by_slug) else {
        return redirect_to(&pago_url(&st, &refe, ""));
    };

    let cd = cooldown_de(&txn);
    if cd > 0 {
        return html(tpl_otp(
            &st,
            bank,
            &txn,
            Some(format!("Espera {cd} segundos antes de reenviar el código.")),
            None,
        ));
    }
    if txn.otp_resends >= 5 {
        return html(tpl_otp(
            &st,
            bank,
            &txn,
            Some("Se alcanzó el límite de reenvíos. Cancela e intenta de nuevo.".into()),
            None,
        ));
    }

    let codigo = otp::nuevo_codigo();
    let upd = sqlx::query(
        "UPDATE transactions SET otp_code=$1, otp_expires_at = now() + interval '5 minutes', \
         otp_sent_at = now(), otp_resends = otp_resends + 1, updated_at = now() WHERE reference=$2",
    )
    .bind(&codigo)
    .bind(&refe)
    .execute(&st.pool)
    .await;
    if let Err(e) = upd {
        tracing::error!("otp resend: {e}");
        return pagina_error(&st.cfg.base_url, "Error", "No se pudo reenviar el código.", None);
    }

    let txn = cargar!(&st, &refe);
    match otp::enviar(&st.cfg, &txn, &codigo).await {
        Ok(_) => {
            otp::registrar_log(&st.pool, &txn, &txn.customer_email, true, "").await;
        }
        Err(e) => {
            tracing::error!("otp resend send: {e}");
            otp::registrar_log(&st.pool, &txn, &txn.customer_email, false, &e.to_string()).await;
        }
    }
    redirect_to(&pago_url(&st, &refe, "/otp?ok=Código%20reenviado%20al%20correo"))
}

// ---------- Paso 4: éxito + recibo + callback (req. 12, 13) ----------

pub async fn exito_page(State(st): State<AppState>, Path(refe): Path<String>) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status != "EXITOSO" {
        return ir_a_callback(&st, &txn);
    }
    let Some(bank) = txn.bank.as_deref().and_then(banks::by_slug) else {
        return redirect_to(&pago_url(&st, &refe, ""));
    };
    let cuenta = cuenta_de_documento(&txn.doc_number);
    let ultimos4 = cuenta.chars().rev().take(4).collect::<String>().chars().rev().collect::<String>();
    html(SuccessTpl {
        bank,
        txn: &txn,
        base_url: &st.cfg.base_url,
        monto: fmt_cop(txn.amount_cop),
        fecha: fecha_larga(txn.updated_at),
        ultimos4,
    })
}

pub async fn recibo_pdf(State(st): State<AppState>, Path(refe): Path<String>) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status != "EXITOSO" {
        return pagina_error(
            &st.cfg.base_url,
            "Recibo no disponible",
            "El recibo solo existe cuando el pago es exitoso.",
            None,
        );
    }
    let Some(bank) = txn.bank.as_deref().and_then(banks::by_slug) else {
        return no_encontrado(&st);
    };
    match crate::receipt::generar(bank, &txn, &fecha_larga(txn.updated_at)) {
        Ok(bytes) => (
            [
                (axum::http::header::CONTENT_TYPE, "application/pdf"),
                (
                    axum::http::header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"recibo_{}.pdf\"", txn.reference).as_str(),
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => {
            tracing::error!("pdf: {e}");
            pagina_error(&st.cfg.base_url, "Error", "No se pudo generar el recibo PDF.", None)
        }
    }
}

pub async fn callback_get(State(st): State<AppState>, Path(refe): Path<String>) -> Response {
    let txn = cargar!(&st, &refe);
    ir_a_callback(&st, &txn)
}

/// Cancelar el pago (req. 11): estado CANCELADA → callback.
pub async fn cancelar_post(State(st): State<AppState>, Path(refe): Path<String>) -> Response {
    let txn = cargar!(&st, &refe);
    if txn.status == "EXITOSO" {
        return redirect_to(&pago_url(&st, &refe, "/exito"));
    }
    if txn.status == "PENDIENTE" {
        let _ = sqlx::query(
            "UPDATE transactions SET status='CANCELADA', updated_at=now() WHERE reference=$1",
        )
        .bind(&refe)
        .execute(&st.pool)
        .await;
        let mut t = txn;
        t.status = "CANCELADA".into();
        return ir_a_callback(&st, &t);
    }
    ir_a_callback(&st, &txn)
}
