# PaySim — Documentación de la API

**Pasarela de pagos simulada estilo PSE.** Ningún dinero real se mueve: todo el flujo es una
demostración educativa. Los portales bancarios son copias de demostración y no están afiliados
a ninguna entidad financiera.

- **Base URL (producción):** `https://paysim.vercel.app` *(reemplaza por tu dominio)*
- **Base URL (local):** `http://localhost:3000`
- **Formato:** JSON · **Codificación:** UTF-8
- **Autenticación:** APIKey en la cabecera `X-API-Key` (también acepta `Authorization: Bearer psk_...`)

---

## 1. Conceptos

| Concepto | Descripción |
|---|---|
| **APIKey** | Clave `psk_...` que identifica tu aplicación. Se crea desde la consola con login Google y dura 1, 2, 3 o 6 meses. |
| **Comercio** | Quien recibe el pago. Su nombre/ID viene en el payload o en la configuración de la APIKey. |
| **Transacción** | Un intento de pago. Siempre termina en `EXITOSO`, `CANCELADA` o `FALLIDA`. |
| **Callback** | Tu URL de retorno; recibe los datos firmados con HMAC-SHA256. |
| **TRM** | Si el monto viene en otra moneda se convierte a COP con la TRM del día (API gratuita). |

## 2. Crear una transacción

```
POST /v1/payments
X-API-Key: psk_tu_clave
Content-Type: application/json
```

### Body

| Campo | Tipo | Obligatorio | Descripción |
|---|---|---|---|
| `amount` | number | ✅ | Monto a cobrar (del carrito). Debe ser > 0. |
| `currency` | string | ❌ (def. `COP`) | ISO-4217 de 3 letras. Si no es COP se convierte a COP con TRM. |
| `customer.doc_type` | string | ❌ (def. `CC`) | `CC`, `CE`, `NIT`, `PAS`. |
| `customer.doc_number` | string | ❌ | Número de documento. **Es el usuario y la clave del portal bancario.** |
| `customer.name` | string | ❌ | Nombre completo del pagador. |
| `customer.email` | string | ❌ | Email donde llegará el **OTP de 6 dígitos**. |
| `customer.phone` | string | ❌ | Teléfono (se muestra en el portal). |
| `customer.address` | string | ❌ | Dirección. |
| `merchant.id` | string | ❌ | ID del comercio (si no va, se usa el de la APIKey). |
| `merchant.name` | string | ❌ | Nombre del comercio (si no va, se usa el de la APIKey). |

> Cualquier dato del cliente que falte o quieras corregir **se puede editar en la página del
> checkout** antes de elegir el banco. El campo *Tipo de persona* siempre es **Persona natural**
> y no es editable (el portal siempre abre la sección "Personas").

### Ejemplo

```bash
curl -X POST https://paysim.vercel.app/v1/payments \
  -H "X-API-Key: psk_abc123..." \
  -H "Content-Type: application/json" \
  -d '{
    "amount": 100000,
    "currency": "COP",
    "customer": {
      "doc_type": "CC",
      "doc_number": "1010101010",
      "name": "Maria Perez",
      "email": "maria@ejemplo.com",
      "phone": "3001234567",
      "address": "Cra 7 # 12-34, Bogota"
    },
    "merchant": { "id": "COM-001", "name": "Tienda Ejemplo S.A.S" }
  }'
```

### Respuesta `201/200`

```json
{
  "transaction_id": "6f9d1c8e-...uuid",
  "reference": "K7QP2X9M4A",
  "payment_url": "https://paysim.vercel.app/pago/K7QP2X9M4A",
  "status": "PENDIENTE",
  "amount_cop": 100000,
  "currency": "COP",
  "amount_original": 100000.0,
  "trm": 1.0
}
```

Redirige a `payment_url` al pagador (pantalla de elección de banco).

### Errores

| Código | Causa |
|---|---|
| `400` | `amount` ausente o ≤ 0, `currency` inválida, datos mal formados. |
| `401` | APIKey ausente, inválida, revocada o vencida. |
| `502` | No fue posible consultar la TRM. |

## 3. Consultar una transacción

```
GET /v1/payments/{reference}
X-API-Key: psk_tu_clave
```

```json
{
  "reference": "K7QP2X9M4A",
  "status": "EXITOSO",
  "amount_cop": 100000,
  "currency": "COP",
  "original_amount": 100000.0,
  "original_currency": "COP",
  "trm": 1.0,
  "merchant_name": "Tienda Ejemplo S.A.S",
  "merchant_id": "COM-001",
  "bank": "bancolombia",
  "customer": { "doc_type": "CC", "doc_number": "1010101010", "name": "Maria Perez", "email": "maria@ejemplo.com", "phone": "3001234567", "address": "Cra 7 # 12-34, Bogota" },
  "created_at": "2026-12-05T20:51:00Z",
  "updated_at": "2026-12-05T20:53:12Z"
}
```

**Estados:** `PENDIENTE` · `EXITOSO` · `CANCELADA` · `FALLIDA`

## 4. Callback (URL de retorno)

Configúrala al crear la APIKey (o edítala después). Al terminar el pago —exitoso, cancelado o
fallido— PaySim redirige al pagador hacia tu URL con estos parámetros en el query string:

| Parámetro | Ejemplo |
|---|---|
| `transaction_id` | `6f9d1c8e-...` |
| `reference` | `K7QP2X9M4A` |
| `status` | `EXITOSO` \| `CANCELADA` \| `FALLIDA` |
| `amount_cop` | `100000` |
| `currency` | `COP` |
| `original_amount` | `100000.00` |
| `original_currency` | `USD` |
| `trm` | `4085.2300` |
| `merchant_id` / `merchant_name` | `COM-001` / `Tienda Ejemplo S.A.S` |
| `bank` | `bancolombia` |
| `doc_number`, `customer_name`, `customer_email` | datos del pagador |
| `timestamp` | `2026-12-05T20:53:12+00:00` |
| `signature` | HMAC-SHA256 hex |

### Verificación de la firma

```js
const crypto = require("crypto");
const { signature, ...params } = Object.fromEntries(new URL(req.url, "http://x").searchParams);
const q = Object.entries(params).sort(([a],[b]) => a.localeCompare(b))
  .map(([k,v]) => `${encodeURIComponent(k)}=${encodeURIComponent(v)}`).join("&");
const esperada = crypto.createHmac("sha256", process.env.CALLBACK_SECRET).update(q).digest("hex");
const ok = crypto.timingSafeEqual(Buffer.from(esperada), Buffer.from(signature));
```

> El secreto `CALLBACK_SECRET` debe ser idéntico en PaySim y en tu comercio.

## 5. Flujo completo

```
Tu comercio                     PaySim                         Pagador
    │  POST /v1/payments           │                              │
    │────────────────────────────►│                              │
    │  { payment_url }             │                              │
    │◄────────────────────────────│                              │
    │  redirige al pagador ─────────────────────────────────────►│
    │                              │   elige banco, ingresa cédula│
    │                              │   (usuario = clave = cédula) │
    │                              │◄────────────────────────────│
    │                              │   recibe OTP por email       │
    │                              │   (6 dígitos, enmascarado)   │
    │                              │◄────────────────────────────│
    │                              │   descarga recibo PDF        │
    │  callback + status + firma ◄─│   "Volver al comercio"       │
    │◄────────────────────────────│◄────────────────────────────│
```

## 6. Consola (sesión de usuario)

La consola estática (GitHub Pages) usa **Google OAuth2** y habla con la API mediante
`Authorization: Bearer <token-de-sesión>`:

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/auth/google?origin=https://tusitio.github.io` | Inicia el login de Google. |
| GET | `/auth/google/callback` | Callback de Google; devuelve a tu consola con `#session=...`. |
| POST | `/auth/logout` | Cierra la sesión. |
| GET | `/v1/me` | Usuario + APIKeys. |
| GET/POST | `/v1/apikeys` | Lista / crea APIKeys (`app_name`, `months` ∈ 1,2,3,6, `callback_url`, `merchant_name`, `merchant_id`). |
| PATCH/DELETE | `/v1/apikeys/{id}` | Edita / revoca. |

## 7. Administración (cliente Windows Tauri)

Todas usan `Authorization: Bearer $ADMIN_TOKEN`:

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/v1/admin/users` | Personas registradas + nº de APIKeys. |
| PATCH | `/v1/admin/users/{id}` | Edita nombre y correo. |
| DELETE | `/v1/admin/users/{id}` | Baja reversible: revoca APIKeys, cierra sesiones y conserva transacciones. |
| GET | `/v1/admin/apikeys` | Todas las APIKeys con su dueño. |
| PATCH | `/v1/admin/apikeys/{id}` | Edita callback/comercio/estado. |
| GET | `/v1/admin/transactions?limit=100` | Historial de transacciones. |

## 8. Flujo del pago (portales simulados)

1. `GET /pago/{ref}` — datos del pagador (editables) + elección de los 5 bancos.
2. `GET|POST /pago/{ref}/login` — usuario y clave = número de cédula.
3. `GET /pago/{ref}/cuenta` — cuenta con **saldo = 2 × monto**, nombre y datos de ambientación.
4. `POST /pago/{ref}/pagar` — envía el OTP por email (SMTP) o lo muestra (modo demo).
5. `GET|POST /pago/{ref}/otp` — validar el código de 6 dígitos (5 intentos, reenvío con espera).
6. `GET /pago/{ref}/exito` — recibo; `GET /pago/{ref}/recibo.pdf` lo descarga.
7. `GET /pago/{ref}/callback` — redirige a tu comercio firmado.
8. `POST /pago/{ref}/cancelar` — estado `CANCELADA` → callback.

## 9. Límites y reglas

- APIKey: duración exacta de 1, 2, 3 o 6 meses; al vencer o revocarse → `401`.
- Transacciones: expiran a los **30 minutos** → estado `FALLIDA` en el callback.
- OTP: 5 minutos de vigencia, 5 intentos, reenvío cada 60 segundos (máx. 5).
- Saldo simulado = **2 × monto** a debitar (siempre en COP).
- El recibo PDF solo está disponible cuando el estado es `EXITOSO`.
