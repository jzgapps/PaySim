use genpdf::elements::{Break, Paragraph};
use genpdf::style::{Style, StyledString};
use genpdf::Alignment;

use crate::banks::Bank;
use crate::models::TxnRow;
use crate::util::{cuenta_de_documento, fmt_cop, fmt_moneda, referencia_producto};

/// Recibo PDF del pago (req. 13), inspirado en los recibos de muestra
/// de Bancolombia y BBVA que están en /recibos.
pub fn generar(bank: &Bank, txn: &TxnRow, fecha: &str) -> anyhow::Result<Vec<u8>> {
    // Fuentes built-in de PDF (Helvetica) con métricas de Arial: PDFs de pocos KB
    let family = genpdf::fonts::FontFamily {
        regular: genpdf::fonts::FontData::new(
            include_bytes!("../fonts/arial.ttf").to_vec(),
            Some(printpdf::BuiltinFont::Helvetica),
        )?,
        bold: genpdf::fonts::FontData::new(
            include_bytes!("../fonts/arialbd.ttf").to_vec(),
            Some(printpdf::BuiltinFont::HelveticaBold),
        )?,
        italic: genpdf::fonts::FontData::new(
            include_bytes!("../fonts/arial.ttf").to_vec(),
            Some(printpdf::BuiltinFont::HelveticaOblique),
        )?,
        bold_italic: genpdf::fonts::FontData::new(
            include_bytes!("../fonts/arialbd.ttf").to_vec(),
            Some(printpdf::BuiltinFont::HelveticaBoldOblique),
        )?,
    };

    let mut doc = genpdf::Document::new(family);
    doc.set_title(format!("Recibo de pago {}", txn.reference));
    let mut decorator = genpdf::SimplePageDecorator::new();
    decorator.set_margins(18);
    doc.set_page_decorator(decorator);

    let center = Alignment::Center;
    let left = Alignment::Left;
    let t = |txt: &str, size: u8, bold: bool, align: Alignment| {
        let mut style = Style::new().with_font_size(size);
        if bold {
            style = style.bold();
        }
        Paragraph::new(StyledString::new(txt.to_string(), style)).aligned(align)
    };
    let label = |txt: &str| Paragraph::new(StyledString::new(txt.to_string(), Style::new().with_font_size(10))).aligned(left);
    let valor = |txt: &str| Paragraph::new(StyledString::new(txt.to_string(), Style::new().with_font_size(13).bold())).aligned(left);

    doc.push(t(bank.name, 20, true, center));
    doc.push(t("RECIBO DE PAGO — SIMULACIÓN", 9, false, center));
    doc.push(Break::new(2));
    doc.push(t("Pago exitoso", 18, true, center));
    doc.push(t(&fmt_cop(txn.amount_cop), 26, true, center));
    doc.push(t(fecha, 11, false, center));
    doc.push(Break::new(2));

    let cuenta = cuenta_de_documento(&txn.doc_number);
    let ultimos4: String = cuenta.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
    let filas: Vec<(&str, String)> = vec![
        ("No. comprobante", txn.reference.clone()),
        ("Fecha y hora", fecha.to_string()),
        ("Comercio", {
            if txn.merchant_id.is_empty() {
                txn.merchant_name.clone()
            } else {
                format!("{} ({})", txn.merchant_name, txn.merchant_id)
            }
        }),
        ("Producto origen", format!("{} **** {}", bank.product, ultimos4)),
        ("Cuenta destino", bank.name.to_string()),
        ("Pagador", txn.customer_name.clone()),
        ("Documento", format!("{} {}", txn.doc_type, txn.doc_number)),
        ("Correo", txn.customer_email.clone()),
        ("Moneda", "COP — Peso colombiano".into()),
        ("Valor original", format!("{} {}", fmt_moneda(txn.amount_minor), txn.currency)),
        ("TRM aplicada", format!("{:.4} COP", txn.trm)),
        ("Costo transacción", "$ 0 COP".into()),
        ("Producto referencia", referencia_producto(&txn.doc_number)),
        ("Tipo de persona", "Persona natural".into()),
        ("Estado", "EXITOSO".into()),
    ];
    for (k, v) in filas {
        doc.push(label(&k));
        doc.push(valor(&v));
        doc.push(Break::new(1));
    }

    doc.push(Break::new(2));
    doc.push(t(
        "Documento generado por PaySim. Simulación educativa: no corresponde a una operación bancaria real.",
        8,
        false,
        center,
    ));
    doc.push(t(bank.footer, 8, false, center));

    let mut out = Vec::new();
    doc.render(&mut out)?;
    Ok(out)
}
