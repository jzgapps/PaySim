# PaySim — Pasarela de pagos simulada estilo PSE

> **Simulación educativa.** Ningún dinero real se mueve. Los portales bancarios son copias de
> demostración **no afiliadas** a ninguna entidad financiera.

PaySim es una pasarela de pagos completa escrita en **Rust**: los comercios crean pagos desde su
backend con una APIKey, el pagador elige entre **5 portales bancarios colombianos simulados**,
valida su identidad con un **OTP por correo** y recibe un **recibo PDF**. Al terminar, el comercio
recibe un **callback firmado** con el resultado.

---

## ¿Para qué sirve?

| Para ti (desarrollador) | Para tu cliente (pagador) |
|---|---|
| Integrar pagos estilo PSE sin montar un banco | Elegir entre Bancolombia, BBVA, Davivienda, Banco de Bogotá y Banco Popular |
| Recibir notificación firmada (HMAC-SHA256) del resultado | Entrar con su cédula (usuario = clave = cédula) |
| Consultar el estado de cualquier transacción | Recibir un código OTP de 6 dígitos en su correo |
| Administrar APIKeys desde una consola web | Descargar un recibo PDF y volver al comercio |

### Flujo en 6 pasos

```
Comercio ──POST /v1/payments──► PaySim ──payment_url──► Pagador
                                                             │
        1. Elige banco (5 portales simulados)                │
        2. Ingresa cédula (usuario = clave) ◄────────────────┤
        3. Ve su cuenta: saldo = 2 × monto                   │
        4. Recibe OTP por email (6 dígitos) ◄────────────────┤
        5. Descarga recibo PDF                               │
        6. "Volver al comercio"                              │
Comercio ◄──callback firmado (EXITOSO | CANCELADA | FALLIDA)──┘
```

---

## Empezar en 2 minutos

```bash
# 1. Clona e instala
git clone https://github.com/jzgapps/PaySim.git
cd PaySim/api && cargo build

# 2. Configura (PostgreSQL local o Neon)
cp .env.example .env   # edita DATABASE_URL, CALLBACK_SECRET, ADMIN_TOKEN
cargo run              # aplica migraciones y sirve en :3000

# 3. Crea un pago de prueba
curl -X POST http://localhost:3000/v1/payments \
  -H "X-API-Key: psk_tu_clave" \
  -H "Content-Type: application/json" \
  -d '{"amount":100000,"currency":"COP",
       "customer":{"doc_number":"1010101010","name":"Maria Perez",
                   "email":"maria@ejemplo.com"}}'
# → { "payment_url": "http://localhost:3000/pago/XXXXXXXXXX", ... }
```

Abre `payment_url` y sigue el flujo completo. **Documentación de la API: [`api/docs/API.md`](api/docs/API.md).**

## Manuales para desarrolladores

- [Despliegue completo](docs/DEPLOYMENT.md)
- [Configuración de la API](docs/API-SETUP.md)
- [Frontend de prueba](docs/FRONTEND-PRUEBA.md)
- [Administración](docs/ADMINISTRATION.md)
- [Servicios alternativos](docs/ALTERNATIVE-HOSTING.md)

---

## Componentes

| Componente | Carpeta | Tecnología | Estado |
|---|---|---|---|
| **API + portales bancarios** | `api/` | Rust · Axum · SQLx · PostgreSQL | ✅ Completo y probado |
| **Consola de APIKeys** | `site/` | HTML/JS estático (GitHub Pages) | ✅ Completo |
| **Cliente de administración** | `client-windows/` | Tauri (Windows) | 🚧 En construcción |
| **Recibo PDF** | `api/src/receipt.rs` | genpdf + fuentes Helvetica/Arial | ✅ |

### Stack decidido

- **Rust + Axum + SQLx** — rendimiento, seguridad de tipos y un solo binario.
- **PostgreSQL** — integridad relacional entre usuarios, APIKeys y transacciones.
- **OAuth2 Google real** (PKCE) para la consola de APIKeys.
- **OTP solo por email SMTP** (con modo demo si no hay SMTP configurado).
- **TRM en vivo** vía `open.er-api.com` para montos en USD/EUR y otras monedas.

### Comparativa: ¿por qué PostgreSQL?

| Criterio | **PostgreSQL** | MongoDB | MySQL/MariaDB |
|---|---|---|---|
| Integridad referencial (FK) | ✅ Nativa | ❌ Sin FK reales | ✅ Nativa |
| Transacciones ACID completas | ✅ | ⚠️ Solo multi-doc | ✅ |
| SQL relacional para reportes | ✅ | ❌ Consultas propias | ✅ |
| Hospedaje gratis (Neon/Vercel) | ✅ Nativo en Vercel | ⚠️ Atlas | ✅ |
| Escalabilidad horizontal | ⚠️ Con réplicas | ✅ | ⚠️ Con réplicas |

**Conclusión:** PaySim relaciona 4 entidades (usuarios → APIKeys → transacciones → logs de OTP) con
consultas del tipo "todas las APIKeys de un usuario con su dueño". Eso es SQL clásico: la
integridad relacional ahorra bugs enteros de código. No hay documentos semiestructurados que
justifiquen un NoSQL.

---

## Seguridad

- **APIKeys** `psk_...` con duración exacta de 1, 2, 3 o 6 meses; revocables al instante.
- **Callback firmado** con HMAC-SHA256 sobre el query string ordenado → el comercio verifica con
  `timingSafeEqual` que nadie manipuló el resultado.
- **OTP** de 6 dígitos: vigencia 5 min, máximo 5 intentos, reenvío con espera de 60 s.
- **Contraseñas bancarias nunca se guardan**: el login compara contra el documento del payload.
- El correo del pagador se **enmascara** en pantalla (`m***a@ejemplo.com`).

## Límites

| Regla | Valor |
|---|---|
| Duración de APIKey | 1 · 2 · 3 · 6 meses |
| Expiración de transacción | 30 minutos → `FALLIDA` |
| OTP | 5 min · 5 intentos · reenvío cada 60 s |
| Saldo simulado | 2 × monto a debitar |
| Moneda | Siempre se liquida en **COP** (TRM del día) |

## Despliegue

### Consola de APIKeys (GitHub Pages) ✅

Ya desplegada: **https://jzgapps.github.io/PaySim** (rama `gh-pages`, solo `site/index.html`).
Es un sitio estático que habla con la API por `Authorization: Bearer <token>` y CORS
permisivo. Configura su URL como `CONSOLE_URL` en la API para que el login de Google
regrese con `#session=...`.

### API (servidor Rust + PostgreSQL)

La API es un servidor Axum que escucha en `$PORT` (default `3000`) y se conecta a una
base PostgreSQL. No es una función serverless de Vercel: desplázala como servicio web
estándar (Render, Railway, Fly, VPS o tu propio servidor con Docker).

**Con Docker Compose (local o cualquier host con Docker):**

```bash
docker compose up -d
```

Levanta PostgreSQL 18 y la API en `http://localhost:3000`. Luego crea una APIKey desde la
consola o inserta una directamente en la BD para probar.

**Variables de entorno (`api/.env` → `api/.env.example`):**

| Variable | Ejemplo |
|---|---|
| `DATABASE_URL` | `postgres://postgres:pass@host:5432/paysim` |
| `BASE_URL` | `https://paysim.tudominio.com` |
| `PORT` | `3000` |
| `CONSOLE_URL` | `https://jzgapps.github.io/PaySim` |
| `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` | de Google Cloud Console |
| `SMTP_URL` | `smtps://...` (vacío = modo demo, OTP en pantalla) |
| `SMTP_FROM` | `no-reply@paysim.test` |
| `ADMIN_TOKEN` | para `/v1/admin/*` (cliente Tauri) |
| `CALLBACK_SECRET` | HMAC para firmar el callback al comercio |

**Sin Docker:** compila con `cargo build --release` en `api/` y ejecuta el binario
`target/release/payapi` con las variables de entorno. Requiere PostgreSQL accesible
(Neon, Render DB, o local).

### Despliegue recomendado

| Parte | Donde | Cómo |
|---|---|---|
| API + PostgreSQL | Render / Railway / VPS | Docker Compose o binario + `DATABASE_URL` |
| Consola APIKeys | GitHub Pages | rama `gh-pages` (ya desplegada) |
| Cliente Windows | TU máquina | `cargo tauri build` desde `client-windows/` |

## Licencia y aviso

Proyecto de demostración educativa bajo la organización
[jzgapps](https://github.com/jzgapps). Los nombres, colores y estilos de los bancos se han
recreado con SVG/CSS **sin usar archivos de marca originales**, con fines exclusivamente de
simulación. No está afiliado ni respaldado por Bancolombia, BBVA, Davivienda, Banco de Bogotá ni
Banco Popular.
