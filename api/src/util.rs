/// Formato de miles con punto: 100000 -> "100.000"
pub fn fmt_miles(n: i64) -> String {
    let neg = n < 0;
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if neg {
        format!("-{out}")
    } else {
        out
    }
}

/// Monto en COP con símbolo: 100000 -> "$ 100.000"
pub fn fmt_cop(n: i64) -> String {
    format!("$ {}", fmt_miles(n))
}

/// Monto original (centavos) en su moneda: 1000000 -> "10.000,00"
pub fn fmt_moneda(minor: i64) -> String {
    let ent = minor / 100;
    let dec = (minor % 100).abs();
    format!("{},{:02}", fmt_miles(ent), dec)
}

/// Email enmascarado (req. 10): juan.perez@gmail.com -> j*****z@gmail.com
pub fn email_mascarado(email: &str) -> String {
    let Some((local, dom)) = email.split_once('@') else {
        return "***".into();
    };
    let chars: Vec<char> = local.chars().collect();
    let masked = match chars.len() {
        0 => "***".to_string(),
        1 => format!("{}*", chars[0]),
        2 => format!("{}*", chars[0]),
        n => {
            let cabeza = chars[0];
            let cola = chars[n - 1];
            format!("{cabeza}{}{cola}", "*".repeat(n - 2))
        }
    };
    format!("{masked}@{dom}")
}

/// Número de cuenta bancaria simulado, estable por documento (req. 8).
pub fn cuenta_de_documento(doc: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    doc.hash(&mut h);
    //10 dígitos:1_000_000_000..9_999_999_999
    let v = h.finish() % 9_000_000_000 + 1_000_000_000;
    let s = v.to_string();
    format!("{}-{}-{}", &s[0..4], &s[4..7], &s[7..10])
}

/// Referencia interna de producto para el recibo (req. 13).
pub fn referencia_producto(doc: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    doc.hash(&mut h);
    (h.finish() % 90_000_000 + 10_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miles() {
        assert_eq!(fmt_miles(100000), "100.000");
        assert_eq!(fmt_miles(107094), "107.094");
        assert_eq!(fmt_miles(999), "999");
        assert_eq!(fmt_miles(1000000), "1.000.000");
    }

    #[test]
    fn mascara() {
        assert_eq!(email_mascarado("juan.perez@gmail.com"), "j********z@gmail.com");
        assert_eq!(email_mascarado("ab@x.co"), "a*@x.co");
        assert_eq!(email_mascarado("sin-arroba"), "***");
    }

    #[test]
    fn cuenta() {
        let c = cuenta_de_documento("1023456789");
        assert_eq!(c.len(), 12, "formato XXXX-XXX-XXX: {c}");
        assert_eq!(c, cuenta_de_documento("1023456789"));
        assert_ne!(c, cuenta_de_documento("1023456788"));
    }
}
