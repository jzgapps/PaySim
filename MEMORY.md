# MEMORY — PaySim

## Qué es
Pasarela de pagos **simulada** estilo PSE escrita 100% en Rust. Los comercios consumen una API
con APIKey; el pagador es redirigido a un portal bancario simulado (5 bancos colombianos) donde
"paga" con saldo falso (2× el monto) y valida con OTP por email; al final se redirige a la
URL de callback del comercio con el estado.

> **Aviso**: es un simulador educativo/de demo. No moverá dinero real y no debe usarse en producción
> con datos reales de terceros.

## Estructura
```
paysim/
├── AGENTS.md            # reglas (leer antes de tocar)
├── MEMORY.md            # este archivo
├── README.md            # doc comercial + técnica (pendiente)
├── docs/                # API.md, COMMERCIAL.md (pendiente)
├── api/                 # workspace Cargo: servidor Axum (API + consola + bancos)
│   ├── Cargo.toml
│   ├── migrations/      # SQLx migrations
│   └── src/
├── site/                # consola de APIKeys estática (GH Pages) (pendiente)
├── client-windows/      # app Tauri de administración (pendiente)
└── recibos/             # MUESTRAS originales del usuario (NO borrar)
    ├── recibo_bancolombia.jpg
    └── recibo_bbva.jpg
```

## Decisiones tomadas (2026-12-05)
- **PostgreSQL** sobre Mongo/MySQL (integridad relacional usuarios→apikey→transacciones; nativo en Vercel vía Neon).
- **Bancos**: Bancolombia, BBVA, Davivienda, Banco de Bogotá, Banco Popular.
- **OAuth2 Google**: el usuario SÍ tiene Client ID/Secret reales (variables de entorno).
- **OTP solo por email SMTP** (decisión explícita del usuario que reemplaza el flujo SMS→WhatsApp→QR→email del enunciado original).
- **Cliente Windows**: Tauri (solo administración del dueño, no de los clientes).
- **Login bancario dinámico**: usuario = contraseña = número de cédula del payload.
- **Saldo simulado** = 2 × monto a debitar. **Divisa** siempre COP; si el payload trae otra moneda se convierte a COP con TRM (API gratuita).
- **Comercio** (nombre/id) viene en el payload o en la configuración de la APIKey; se muestra en el portal del banco y en el recibo PDF.

## Historial de cambios
- 2026-12-05: Proyecto creado desde cero; alcance y decisiones confirmadas con el usuario.
- 2026-12-06: **Backend completo y probado de punta a punta.** Workspace `api/` (Axum+SQLx+Postgres),
  migración `0001_init`, OAuth2 Google (PKCE), APIKeys, `POST/GET /v1/payments`, flujo de pago en
  5 portales bancarios simulados, OTP por email (SMTP real o demo en pantalla), TRM vía
  open.er-api.com (probado:25,5 USD → $88.404 COP), recibo PDF (genpdf + fuentes built-in,
  ~670KB), callback firmado HMAC-SHA256, endpoints admin. `cargo test`:5/5. DB local `paysim`
  (postgres:postgres). Bugs corregidos: SMTP_URL vacío, cuenta_de_documento con9 dígitos (panic),
  raw strings SVG con `"#`, `Option<String>` en askama, `build_async` de lettre, `with_font_size`.
- 2026-12-06: **Fix redirección OAuth GH Pages.** `origin` ahora incluye `/PaySim` para que Google
  regrese a `https://jzgapps.github.io/PaySim/#session=...` en lugar de `https://jzgapps.github.io/`
  (404). **Cliente Tauri** compilado y ejecutándose (`npx tauri dev` terminó sin errores).
- 2026-12-06: **Favicon SVG agregado** a la consola de APIKeys (`api/favicon.svg` en `gh-pages`)
  y al sitio de prueba (`paysim-frontend/favicon.svg` en `main`). Ambos repos pusheados y desplegados.
- 2026-12-06: **tauri.conf.json** con `bundle.active: true` para generar ejecutable Windows.

## Pendientes
- [x] Consola estática site/ (GH Pages) — https://jzgapps.github.io/PaySim
- [x] README.md comercial + docs/API.md
- [x] Repo GitHub jzgapps/PaySim + push (main + gh-pages)
- [x] Cliente Tauri Windows (client-windows/) — compilado y ejecutándose
- [x] Despliegue API: api/Dockerfile + docker-compose.yml (servicio web, no serverless de Vercel)
- [x] Despliegue Render: https://paysim-rbem.onrender.com
- [x] Sitio de prueba: https://jzgapps.github.io/paysim-frontend/ + retorno.html
- [x] Favicon en ambos sitios GH Pages
- [x] Cliente Tauri: edición de usuarios y APIKeys (modales PATCH /v1/admin/users/{id} y /v1/admin/apikeys/{id})
- [x] Cliente Tauri: exportar PDF de transacciones (impresión del navegador)
- [x] API: nuevo endpoint PATCH /v1/admin/users/{id} para editar nombre/correo
- [x] Modo claro/oscuro QUITADO de todos los sitios (fondo oscuro #0b1220 fijo)
- [x] PDF recibo mejorado: encabezado banco, monto centrado, filas label: valor en misma línea
- [x] Consola de APIKeys: botón "Editar" en cada APIKey para modificar nombre, callback, comercio y revocación
- [x] AGENTS.md: regla para cerrar Tauri antes de ejecutar tauri build
- [x] Consola de APIKeys (gh-pages) desplegada y funcionando: https://jzgapps.github.io/PaySim/
- [x] Fix: `await` fuera de función async en `setTimeout` del modal editar APIKey (causaba error de sintaxis que rompía todo el sitio)
- [x] Fix: `k is not defined` en onclick de botón "Editar" de APIKey en consola GH Pages
- [x] API: nuevo endpoint `GET /v1/admin/config` para obtener email del admin (público)
- [x] Consola de APIKeys: al editar una APIKey, muestra mensaje con los datos para enviar al admin por correo (obtiene email de `/v1/admin/config`)
- [x] Consola de APIKeys: removido todo uso de ADMIN_TOKEN
- [x] Fondo oscuro #0b1220 en landing page de API (api/templates/base.html e index.html)
- [x] Fondo oscuro #0b1220 en consola de APIKeys (gh-pages)
- [x] Fondo oscuro #0b1220 en sitio de prueba y retorno.html (paysim-frontend)
- [x] Quitado modo claro/oscuro de todos los sitios (fondo oscuro fijo)
- [x] Responsive móvil mejorado en consola de APIKeys y sitio de prueba (tabla apilada en móviles)
- [x] Frontend: secciones renumeradas (1. Configuración, 2. Datos del pago, 3. Simular callback, 4. Consultar estado)
- [x] Frontend: sección de "Configurar URL de callback" ELIMINADA (no se usa)
- [x] Fix: cliente Tauri - `tabla()` pasaba `f[c]` (undefined para columnas como "accion") en lugar del objeto completo `f` a las funciones de formateo, causando error "cannot read properties of undefined" al hacer clic en "Editar" de usuarios/APIKeys
- [x] Cliente Tauri Windows .msi instalador compilado (bundle/msi/PaySim Admin_0.1.0_x64_en-US.msi)
- [x] Ícono .ico agregado a client-windows/src-tauri/icons/icon.ico
- [x] tauri.conf.json con bundle.active: true e icon: ["icons/icon.ico"]

## Trampas / avisos
- **Credenciales de prueba local:** PostgreSQL18 local con usuario `postgres` / contraseña `postgres`,
  BD `paysim`. `.env` listo en `api/.env` (no subirlo a git).
- APIKey de prueba sembrada en la BD: `psk_test_demo_0123456789abcdefghijklmnopqrstuvwxyz`
  (callback `https://example.com/return`, comercio "Tienda Ejemplo S.A.S").
- Docker Desktop está instalado pero el daemon no corre.
- El `recibos/` del usuario son JPG de muestra; no borrar originales.
- Para probar: `cargo run` en `api/` y seguir el flujo en `http://localhost:3000/pago/{ref}`.
- SMTP_URL vacío = modo demo (el OTP se muestra en pantalla).

- 2026-12-06: Exportar PDF en el .exe (Opción B): API GET /v1/admin/transactions.pdf (ADMIN_TOKEN, genpdf, receipt::listado); Tauri con comando guardar_pdf (guarda en Descargas y abre) + withGlobalTauri. Probado el endpoint en local (401 sin token, PDF válido); el .exe lo prueba el usuario. Hay que redesplegar Render.

- 2026-12-06: Recibo PDF del banco: quitados caracteres fuera de WinAnsi (caja ─ y —) que corrompían el PDF; verificado con pypdf (parsea, 1 página). retorno.html del frontend: botón 'Volver al inicio' (index.html) y arreglado </script> duplicado.

- 2026-12-06: paysim-frontend index.html: URL API y X-API-Key persisten en localStorage; campos de la sección 2 envueltos en div (label+input) para alinear bien; 'Respuesta de la API' sin número.

- 2026-12-06: SMTP: nuevas variables SMTP_USER y SMTP_PASSWORD (se quitan espacios de la contraseña de aplicación de Google); SMTP_URL ahora puede ser solo smtps://smtp.gmail.com:465. Documentado en .env.example. Render: añadir SMTP_USER/SMTP_PASSWORD.

- 2026-12-06: Selección de banco usa los PNG de logos/ (copiados a api/logos, servidos en GET /logos/{slug}; también se añadió la ruta /favicon.svg que faltaba). Logos en caja blanca 48px object-fit:contain; banco elegido resaltado con borde verde (:has(input:checked)).

- 2026-12-06: Logos PNG en todas las páginas del banco (bank_base/bank_login); fix 500 en /reenviar (el Location llevaba 'ó' sin codificar: ahora %C3%B3); el código OTP se muestra siempre en /otp (modo demo); timeout SMTP de 10 s. Pendiente: Render free bloquea puertos SMTP (25/465/587) -> el correo Gmail no sale; usar API HTTP (Resend/Brevo) o plan de pago.

- 2026-12-06: Recibo PDF rehecho: fuentes Arial subseteadas (16 KB c/u, api/fonts) y embebidas (sin BuiltinFont: el espaciado de letras era enorme), monto sin solapes, datos en tabla de 2 columnas, últimos 4 dígitos solo numéricos. Verificado renderizando con PyMuPDF. Carpetas /recibos y /logos de la raíz sacadas del repo (git rm --cached + .gitignore; siguen en disco); los logos usados viven en api/logos. SMTP_URL se vaciará en Render por ahora.

- 2026-12-06: paysim-frontend index.html: eliminado el JS huérfano de 'actualizar callback' (la sección ya no existía en el HTML y lanzaba TypeError onclick null).

- 2026-12-06: Favicon PaySim en todas las páginas: <link rel=icon> añadido a bank_base.html (faltaba) y ruta /favicon.ico (mismo SVG) para endpoints sin HTML (JSON/PDF).

- 2026-12-06: Panel Tauri: eliminación reversible de usuarios. DELETE /v1/admin/users/{id} marca users.deleted_at, revoca APIKeys, cierra sesiones y conserva transacciones; login/APIKey rechazan usuarios eliminados. Migración 0002. Se añadieron manuales docs/DEPLOYMENT.md, API-SETUP.md, FRONTEND-PRUEBA.md, ADMINISTRATION.md y ALTERNATIVE-HOSTING.md; README enlaza todos. render.yaml documenta SMTP_USER/PASSWORD y ADMIN_EMAIL. Verificación local: cargo test 5/5, DELETE 204, deleted=t, revoked=t, historial=1. Tauri build completado: MSI y NSIS.

- 2026-12-06: Último commit 6d5ab65 desplegado en Render y verificado: /health 200, GET /v1/admin/transactions.pdf 401 sin token (requiere ADMIN_TOKEN). Usuario probó el .exe con ADMIN_TOKEN real. Endpoint PDF del banco verificado en Render. SMTP queda sin configurar en Render (se configurará al cambiar de servidor). Todo subido a main. Releases v0.1.0 publicadas en jzgapps/PaySim y jzgapps/paysim-frontend.
