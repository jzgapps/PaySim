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
    decorator.set_margins(20);
    doc.set_page_decorator(decorator);

    let center = Alignment::Center;
    let left = Alignment::Left;

    // Encabezado con nombre del banco y línea separadora
    let bank_style = Style::new().with_font_size(17).bold();
    doc.push(Paragraph::new(StyledString::new(bank.name.to_string(), bank_style)).aligned(center));
    let sub_style = Style::new().with_font_size(9);
    doc.push(Paragraph::new(StyledString::new("RECIBO DE PAGO — SIMULACIÓN PSE".to_string(), sub_style)).aligned(center));
    doc.push(Break::new(1));

    // Línea divisoria visual (usando una tabla de 1 fila con borde)
    let sep = Paragraph::new(StyledString::new(
        "──────────────────────────────────────────────────────────────────".to_string(),
        Style::new().with_font_size(8),
    )).aligned(center);
    doc.push(sep);
    doc.push(Break::new(1));

    // Monto grande centrado
    doc.push(Paragraph::new(StyledString::new("PAGO EXITOSO".to_string(), Style::new().with_font_size(13).bold())).aligned(center));
    doc.push(Paragraph::new(StyledString::new(fmt_cop(txn.amount_cop), Style::new().with_font_size(28).bold())).aligned(center));
    doc.push(Paragraph::new(StyledString::new(fecha.to_string(), Style::new().with_font_size(10))).aligned(center));
    doc.push(Break::new(2));

    // Helper: fila label: valor en la misma línea
    let fila = |k: &str, v: &str| {
        let texto = format!("{}: {}", k, v);
        Paragraph::new(StyledString::new(texto, Style::new().with_font_size(10))).aligned(left)
    };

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
        doc.push(fila(&k, &v));
        doc.push(Break::new(0.5));
    }

    doc.push(Break::new(1));
    doc.push(Paragraph::new(StyledString::new(
        "──────────────────────────────────────────────────────────────────".to_string(),
        Style::new().with_font_size(8),
    )).aligned(center));
    doc.push(Break::new(1));

    // Pie de página
    doc.push(Paragraph::new(
        StyledString::new(
            "Documento generado por PaySim. Simulación educativa: no corresponde a una operación bancaria real.".to_string(),
            Style::new().with_font_size(7),
        )
    ).aligned(center));
    doc.push(Paragraph::new(
        StyledString::new(bank.footer.to_string(), Style::new().with_font_size(7))
    ).aligned(center));

    let mut out = Vec::new();
    doc.render(&mut out)?;
    Ok(out)
}
