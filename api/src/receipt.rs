use genpdf::elements::{Break, Paragraph};
use genpdf::style::{Style, StyledString};
use genpdf::Alignment;

use crate::banks::Bank;
use crate::models::TxnRow;
use crate::util::{cuenta_de_documento, fmt_cop, fmt_moneda, referencia_producto};

fn familia() -> anyhow::Result<genpdf::fonts::FontFamily<genpdf::fonts::FontData>> {
    // Fuentes built-in de PDF (Helvetica) con métricas de Arial: PDFs de pocos KB
    Ok(genpdf::fonts::FontFamily {
        regular: genpdf::fonts::FontData::new(
            include_bytes!("../fonts/arial.ttf").to_vec(),
            None,
        )?,
        bold: genpdf::fonts::FontData::new(
            include_bytes!("../fonts/arialbd.ttf").to_vec(),
            None,
        )?,
        italic: genpdf::fonts::FontData::new(
            include_bytes!("../fonts/arial.ttf").to_vec(),
            None,
        )?,
        bold_italic: genpdf::fonts::FontData::new(
            include_bytes!("../fonts/arialbd.ttf").to_vec(),
            None,
        )?,
    })
}

/// Resumen de transacciones para el panel de administración (A4 horizontal).
pub fn listado(rows: &[crate::handlers::admin::AdminTxn]) -> anyhow::Result<Vec<u8>> {
    use genpdf::elements::{FrameCellDecorator, TableLayout};
    use genpdf::Element;

    let mut doc = genpdf::Document::new(familia()?);
    doc.set_title("PaySim - Resumen de transacciones");
    doc.set_paper_size(genpdf::Size::new(297, 210));
    let mut decorator = genpdf::SimplePageDecorator::new();
    decorator.set_margins(10);
    doc.set_page_decorator(decorator);

    let bogota = chrono::FixedOffset::west_opt(5 * 3600).unwrap();
    let fmt = |t: chrono::DateTime<chrono::Utc>| t.with_timezone(&bogota).format("%d/%m/%Y %H:%M").to_string();
    let celda = |s: String, bold: bool| {
        let mut st = Style::new().with_font_size(7);
        if bold {
            st = st.bold();
        }
        Paragraph::new(StyledString::new(s, st)).padded(1)
    };

    doc.push(Paragraph::new(StyledString::new(
        "PaySim - Resumen de transacciones".to_string(),
        Style::new().with_font_size(15).bold(),
    )));
    doc.push(Paragraph::new(StyledString::new(
        format!("Generado: {}  |  Registros: {}", fmt(chrono::Utc::now()), rows.len()),
        Style::new().with_font_size(8),
    )));
    doc.push(Break::new(1));

    let mut tabla = TableLayout::new(vec![2, 2, 2, 1, 3, 3, 2, 2, 3]);
    tabla.set_cell_decorator(FrameCellDecorator::new(true, true, false));
    let mut cab = tabla.row();
    for h in ["Referencia", "Estado", "Monto COP", "Moneda", "Comercio", "Cliente", "Documento", "Banco", "Fecha"] {
        cab = cab.element(celda(h.to_string(), true));
    }
    cab.push().map_err(|e| anyhow::anyhow!("{e}"))?;

    for t in rows {
        tabla
            .row()
            .element(celda(t.reference.clone(), false))
            .element(celda(t.status.clone(), false))
            .element(celda(fmt_cop(t.amount_cop), false))
            .element(celda(t.currency.clone(), false))
            .element(celda(t.merchant_name.clone(), false))
            .element(celda(t.customer_name.clone(), false))
            .element(celda(t.doc_number.clone(), false))
            .element(celda(t.bank.clone().unwrap_or_else(|| "-".into()), false))
            .element(celda(fmt(t.created_at), false))
            .push()
            .map_err(|e| anyhow::anyhow!("{e}"))?;
    }
    doc.push(tabla);

    let mut out = Vec::new();
    doc.render(&mut out)?;
    Ok(out)
}

/// Recibo PDF del pago (req. 13), inspirado en los recibos de muestra
/// de Bancolombia y BBVA que están en /recibos.
pub fn generar(bank: &Bank, txn: &TxnRow, fecha: &str) -> anyhow::Result<Vec<u8>> {
    let family = familia()?;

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
    doc.push(Paragraph::new(StyledString::new("RECIBO DE PAGO - SIMULACION PSE".to_string(), sub_style)).aligned(center));
    doc.push(Break::new(1));

    // Línea divisoria visual (usando una tabla de 1 fila con borde)
    let sep = Paragraph::new(StyledString::new(
        "-----------------------------------------------------------------------------".to_string(),
        Style::new().with_font_size(8),
    )).aligned(center);
    doc.push(sep);
    doc.push(Break::new(1));

    // Monto grande centrado
    doc.push(Paragraph::new(StyledString::new("PAGO EXITOSO".to_string(), Style::new().with_font_size(13).bold())).aligned(center));
    doc.push(Break::new(1));
    doc.push(Paragraph::new(StyledString::new(fmt_cop(txn.amount_cop), Style::new().with_font_size(26).bold())).aligned(center));
    doc.push(Break::new(0.8));
    doc.push(Paragraph::new(StyledString::new(fecha.to_string(), Style::new().with_font_size(10))).aligned(center));
    doc.push(Break::new(2));

    let cuenta = cuenta_de_documento(&txn.doc_number);
    let ultimos4: String = cuenta.chars().filter(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();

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
        ("Moneda", "COP - Peso colombiano".into()),
        ("Valor original", format!("{} {}", fmt_moneda(txn.amount_minor), txn.currency)),
        ("TRM aplicada", format!("{:.4} COP", txn.trm)),
        ("Costo transacción", "$ 0 COP".into()),
        ("Producto referencia", referencia_producto(&txn.doc_number)),
        ("Tipo de persona", "Persona natural".into()),
        ("Estado", "EXITOSO".into()),
    ];

    use genpdf::Element;
    let mut tabla = genpdf::elements::TableLayout::new(vec![2, 3]);
    tabla.set_cell_decorator(genpdf::elements::FrameCellDecorator::new(false, false, true));
    for (k, v) in filas {
        tabla
            .row()
            .element(Paragraph::new(StyledString::new(k.to_string(), Style::new().with_font_size(10).bold())).padded(genpdf::Margins::trbl(2, 2, 2, 0)))
            .element(Paragraph::new(StyledString::new(v, Style::new().with_font_size(10))).aligned(Alignment::Right).padded(genpdf::Margins::trbl(2, 0, 2, 2)))
            .push()
            .map_err(|e| anyhow::anyhow!("{e}"))?;
    }
    doc.push(tabla);

    doc.push(Break::new(1.5));
    doc.push(Paragraph::new(StyledString::new(
        "-----------------------------------------------------------------------------".to_string(),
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
