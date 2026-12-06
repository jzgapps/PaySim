/// Registro de los 5 bancos simulados: identidad visual y textos (req. 5).
/// Los logotipos son recreaciones en SVG/CSS con los colores característicos
/// de cada entidad (no se usan archivos de marca originales).
#[derive(Debug, Clone)]
pub struct Bank {
    pub slug: &'static str,
    pub name: &'static str,
    /// Texto del logo (fallback accesible)
    pub logo: &'static str,
    /// CSS con variables + particularidades del portal
    pub css: &'static str,
    /// Título de la página de ingreso
    pub login_title: &'static str,
    pub login_subtitle: &'static str,
    /// Items de navegación del portal (ambientación, req. 8)
    pub nav: &'static [&'static str],
    /// Producto que se debita
    pub product: &'static str,
    pub footer: &'static str,
    /// Etiqueta de portada "Personas" (req. 4)
    pub portal: &'static str,
}

const BANCOLOMBIA: Bank = Bank {
    slug: "bancolombia",
    name: "Bancolombia",
    logo: r##"<svg width="190" height="30" viewBox="0 0 190 30" aria-label="Bancolombia"><g fill="#111111"><path d="M2 22 L14 4 L20 4 L8 22 Z"/><path d="M10 22 L22 4 L28 4 L16 22 Z"/><path d="M18 22 L30 4 L36 4 L24 22 Z"/></g><text x="44" y="22" font-family="Arial" font-size="20" font-weight="bold" fill="#111111">Bancolombia</text><circle cx="176" cy="9" r="5" fill="#FFCC00"/></svg>"##,
    css: r#"
    :root{--brand:#111111;--accent:#FFCC00;--bg:#f5f5f5;--radius:6px}
    .bank-header{background:#fff;border-bottom:1px solid #e5e5e5}
    .bank-topbar{background:#111;color:#fff;font-size:12px;padding:6px 24px;display:flex;justify-content:space-between}
    .bank-nav{background:#fff;border-bottom:3px solid #FFCC00}
    .bank-nav a{color:#333}
    .btn-primary{background:#111;color:#fff;border-radius:2px}
    .btn-primary:hover{background:#333}
    .btn-danger{background:#fff;color:#d00;border:1px solid #d00;border-radius:2px}
    .card{border-top:4px solid #FFCC00;border-radius:4px}
    .login-card{border-radius:4px;border:1px solid #e0e0e0}
    .amount-box{background:#111;color:#fff}
    .success-ring{background:#00a651}
    .badge-personas{background:#FFCC00;color:#111}
    "#,
    login_title: "Banca Virtual Personas",
    login_subtitle: "Ingresa con tu usuario y clave",
    nav: &["Inicio", "Transferencias", "Pagos y recargas", "Extractos", "Tarjetas"],
    product: "Cuenta de ahorros",
    footer: "Bancolombia S.A. · Atención al cliente 01 8000 514514 · Entidad de intermediación financiera vigilada. Portal simulado con fines educativos.",
    portal: "Personas",
};

const BBVA: Bank = Bank {
    slug: "bbva",
    name: "BBVA Colombia",
    logo: r##"<svg width="140" height="34" viewBox="0 0 140 34" aria-label="BBVA"><rect x="0" y="2" width="46" height="30" rx="3" fill="#0071CE"/><text x="7" y="24" font-family="Arial" font-size="17" font-weight="bold" fill="#ffffff" letter-spacing="1">BBVA</text><rect x="52" y="2" width="46" height="30" rx="3" fill="#004481"/><text x="59" y="24" font-family="Arial" font-size="17" font-weight="bold" fill="#ffffff" letter-spacing="1">BBVA</text><text x="104" y="24" font-family="Arial" font-size="14" fill="#004481">Colombia</text></svg>"##,
    css: r#"
    :root{--brand:#004481;--accent:#0071CE;--bg:#eef3f9;--radius:8px}
    .bank-header{background:#004481}
    .bank-topbar{background:#003366;color:#cfe3f7;font-size:12px;padding:6px 24px;display:flex;justify-content:space-between}
    .bank-nav{background:#0071CE}
    .bank-nav a{color:#fff}
    .btn-primary{background:#0071CE;color:#fff;border-radius:20px}
    .btn-primary:hover{background:#005ea6}
    .btn-danger{background:#fff;color:#004481;border:1px solid #004481;border-radius:20px}
    .card{border-radius:12px;box-shadow:0 4px 14px rgba(0,68,129,.10);border:1px solid #dce7f4}
    .login-card{border-radius:16px;border:1px solid #dce7f4;box-shadow:0 8px 24px rgba(0,68,129,.14)}
    .amount-box{background:#004481;color:#fff}
    .success-ring{background:#00a651}
    .badge-personas{background:#0071CE;color:#fff}
    "#,
    login_title: "Acceso Personas",
    login_subtitle: "Usuario y clave de BBVA Personas",
    nav: &["Inicio", "Mis cuentas", "Transferir", "Pagar", "Reportes"],
    product: "Cuenta de ahorros BBVA",
    footer: "BBVA Colombia S.A. · Línea de servicio 01 8000 910510 · Entidad vigilada por la Superintendencia Financiera. Portal simulado con fines educativos.",
    portal: "Personas",
};

const DAVIVIENDA: Bank = Bank {
    slug: "davivienda",
    name: "Davivienda",
    logo: r##"<svg width="180" height="32" viewBox="0 0 180 32" aria-label="Davivienda"><path d="M14 27 C4 20 1 14 4 9 C7 4 13 4 16 9 L19 13 L22 9 C25 4 31 4 34 9 C37 14 34 20 24 27 L19 31 Z" fill="#E30613"/><text x="44" y="24" font-family="Arial" font-size="21" font-weight="bold" fill="#E30613">Davivienda</text></svg>"##,
    css: r#"
    :root{--brand:#E30613;--accent:#FF6F00;--bg:#fdf4f4;--radius:10px}
    .bank-header{background:#fff;border-bottom:4px solid #E30613}
    .bank-topbar{background:#B00410;color:#fff;font-size:12px;padding:6px 24px;display:flex;justify-content:space-between}
    .bank-nav{background:#fff;border-bottom:1px solid #f0d5d5}
    .bank-nav a{color:#444}
    .btn-primary{background:#E30613;color:#fff;border-radius:8px}
    .btn-primary:hover{background:#b8050f}
    .btn-danger{background:#fff;color:#E30613;border:1px solid #E30613;border-radius:8px}
    .card{border-radius:12px;border:1px solid #f3dcdc;box-shadow:0 3px 12px rgba(227,6,19,.08)}
    .login-card{border-radius:14px;border:1px solid #f3dcdc;box-shadow:0 10px 26px rgba(227,6,19,.12)}
    .amount-box{background:#E30613;color:#fff}
    .success-ring{background:#E30613}
    .badge-personas{background:#E30613;color:#fff}
    "#,
    login_title: "Davivienda Personas",
    login_subtitle: "Ingresa con tu usuario y clave de Davivienda",
    nav: &["Inicio", "Mis productos", "Transferencias", "Pagos", "Ayuda"],
    product: "Cuenta de ahorros Davivienda",
    footer: "Davivienda S.A. · Atención 01 8000 110010 · Entidad de intermediación financiera vigilada. Portal simulado con fines educativos.",
    portal: "Personas",
};

const BOGOTA: Bank = Bank {
    slug: "bogota",
    name: "Banco de Bogotá",
    logo: r##"<svg width="190" height="32" viewBox="0 0 190 32" aria-label="Banco de Bogota"><rect x="0" y="3" width="26" height="26" rx="13" fill="#003DA5"/><text x="7" y="23" font-family="Arial" font-size="16" font-weight="bold" fill="#fff">B</text><text x="34" y="16" font-family="Arial" font-size="15" font-weight="bold" fill="#003DA5">Banco de</text><text x="34" y="30" font-family="Arial" font-size="15" font-weight="bold" fill="#003DA5">Bogotá</text><rect x="150" y="4" width="6" height="24" fill="#FFCC00"/></svg>"##,
    css: r#"
    :root{--brand:#003DA5;--accent:#FFCC00;--bg:#f2f5fb;--radius:4px}
    .bank-header{background:#002E72}
    .bank-topbar{background:#001E52;color:#cdd9f2;font-size:12px;padding:6px 24px;display:flex;justify-content:space-between}
    .bank-nav{background:#003DA5}
    .bank-nav a{color:#fff}
    .btn-primary{background:#003DA5;color:#fff;border-radius:4px}
    .btn-primary:hover{background:#002E72}
    .btn-danger{background:#fff;color:#003DA5;border:1px solid #003DA5;border-radius:4px}
    .card{border-radius:4px;border:1px solid #d8e0f2;border-left:6px solid #FFCC00}
    .login-card{border-radius:4px;border:1px solid #d8e0f2}
    .amount-box{background:#002E72;color:#fff}
    .success-ring{background:#003DA5}
    .badge-personas{background:#FFCC00;color:#002E72}
    "#,
    login_title: "Banca Personal · Personas",
    login_subtitle: "Usuario y clave del Banco de Bogotá",
    nav: &["Inicio", "Cuentas", "Transferencias", "Pagos de servicios", "Puntos Colombia"],
    product: "Cuenta de ahorros Bogotá",
    footer: "Banco de Bogotá S.A. · Línea de atención 01 8000 912222 · Entidad vigilada por la Superintendencia Financiera. Portal simulado con fines educativos.",
    portal: "Personas",
};

const POPULAR: Bank = Bank {
    slug: "popular",
    name: "Banco Popular",
    logo: r##"<svg width="180" height="32" viewBox="0 0 180 32" aria-label="Banco Popular"><rect x="0" y="4" width="24" height="24" rx="4" fill="#0033A0"/><text x="6" y="22" font-family="Arial" font-size="15" font-weight="bold" fill="#fff">P</text><text x="32" y="16" font-family="Arial" font-size="15" font-weight="bold" fill="#0033A0">Banco</text><text x="32" y="30" font-family="Arial" font-size="15" font-weight="bold" fill="#0033A0">Popular</text><circle cx="132" cy="12" r="6" fill="#E30613"/><circle cx="146" cy="12" r="6" fill="#FFCC00"/><circle cx="160" cy="12" r="6" fill="#0033A0"/></svg>"##,
    css: r#"
    :root{--brand:#0033A0;--accent:#E30613;--bg:#f4f6fb;--radius:6px}
    .bank-header{background:#fff;border-bottom:1px solid #dfe4f2}
    .bank-topbar{background:#0033A0;color:#fff;font-size:12px;padding:6px 24px;display:flex;justify-content:space-between}
    .bank-nav{background:#0033A0}
    .bank-nav a{color:#fff}
    .btn-primary{background:#E30613;color:#fff;border-radius:6px}
    .btn-primary:hover{background:#b8050f}
    .btn-danger{background:#fff;color:#0033A0;border:1px solid #0033A0;border-radius:6px}
    .card{border-radius:8px;border:1px solid #e2e7f5;box-shadow:0 3px 10px rgba(0,51,160,.07)}
    .login-card{border-radius:8px;border:1px solid #e2e7f5;box-shadow:0 8px 22px rgba(0,51,160,.10)}
    .amount-box{background:#0033A0;color:#fff}
    .success-ring{background:#0033A0}
    .badge-personas{background:#0033A0;color:#fff}
    "#,
    login_title: "Banca Personal en Línea",
    login_subtitle: "Ingresa con tu usuario y clave del Banco Popular",
    nav: &["Inicio", "Mis cuentas", "Transferencias", "Pago de facturas", "Puntos Colombia"],
    product: "Cuenta de ahorros Popular",
    footer: "Banco Popular S.A. · Atención 01 8000 514514 · Entidad de intermediación financiera vigilada. Portal simulado con fines educativos.",
    portal: "Personas",
};

pub fn all() -> &'static [Bank] {
    &[BANCOLOMBIA, BBVA, DAVIVIENDA, BOGOTA, POPULAR]
}

pub fn by_slug(slug: &str) -> Option<&'static Bank> {
    all().iter().find(|b| b.slug == slug)
}
