# Configuración de la API

## Inicio

```bash
cd api
cp .env.example .env
cargo run
```

Edita PostgreSQL, URL pública y secretos antes de arrancar. La API ejecuta sus migraciones al iniciar.

## OAuth Google

En Google Cloud crea un cliente OAuth web y agrega como redirect URI:

```text
https://TU_API/auth/google/callback
```

`CONSOLE_URL` debe ser la URL de la consola estática, por ejemplo `https://jzgapps.github.io/PaySim`.

## Crear un pago

```bash
curl -X POST "$BASE_URL/v1/payments" \
  -H "X-API-Key: psk_TU_CLAVE" \
  -H "Content-Type: application/json" \
  -d '{"amount":100000,"currency":"COP","customer":{"doc_number":"1010101010","name":"Persona Demo","email":"demo@example.com"}}'
```

La respuesta contiene `payment_url`. El comercio debe recibir el callback, verificar su firma HMAC con `CALLBACK_SECRET` y consultar `GET /v1/payments/{reference}` antes de entregar un pedido.

## OTP

`SMTP_URL` vacío activa el modo demo. Para SMTP real configura también `SMTP_USER`, `SMTP_PASSWORD`, `SMTP_FROM` y `SMTP_FROM_NAME`. En proveedores que bloqueen SMTP, deja el modo demo o integra un proveedor HTTP separado.

## Administración

Todos los `/v1/admin/*` requieren `Authorization: Bearer ADMIN_TOKEN`.

```bash
curl "$BASE_URL/v1/admin/users" -H "Authorization: Bearer $ADMIN_TOKEN"
curl -X DELETE "$BASE_URL/v1/admin/users/UUID" -H "Authorization: Bearer $ADMIN_TOKEN"
```

La baja es soft delete: marca `users.deleted_at`, revoca sus APIKeys y cierra sesiones. No borra APIKeys ni transacciones, por lo que el historial queda disponible. Si el mismo Google vuelve a autenticarse, la cuenta se reactiva, pero sus APIKeys anteriores permanecen revocadas.

## Comprobación

```bash
curl -f "$BASE_URL/health"
curl -f "$BASE_URL/"
curl -I "$BASE_URL/favicon.svg"
```

