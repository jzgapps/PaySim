# Despliegue de PaySim

PaySim es un simulador educativo: no procesa dinero real y no debe recibir datos reales de terceros.

## Componentes

- `api/`: Rust/Axum, API REST, portales bancarios, OTP y PDF.
- PostgreSQL: usuarios, APIKeys, transacciones y auditoría.
- `paysim-frontend`: sitio estático de prueba.
- `client-windows`: consola Tauri del administrador.

## Requisitos

Git, Rust estable/Cargo, PostgreSQL 14+ o Docker Desktop, y Node.js/npm para compilar Tauri.

## Local con Docker

Desde la raíz:

```bash
docker compose up -d --build
docker compose logs -f api
curl http://localhost:3000/health
```

La API queda en `http://localhost:3000`. Detén sin borrar datos con `docker compose down`; no uses `docker compose down -v` salvo que quieras eliminar el volumen de PostgreSQL.

## Local sin Docker

```bash
cd api
cp .env.example .env
cargo build
cargo test
cargo run
```

En PowerShell, usa `Copy-Item .env.example .env`. Las migraciones SQLx se aplican al iniciar. No edites una migración aplicada: agrega otra con el siguiente número.

## Variables

Configura `DATABASE_URL`, `BASE_URL`, `PORT`, `CONSOLE_URL`, `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `ADMIN_TOKEN`, `CALLBACK_SECRET`, `ADMIN_EMAIL` y SMTP (`SMTP_URL`, `SMTP_USER`, `SMTP_PASSWORD`, `SMTP_FROM`, `SMTP_FROM_NAME`).

No subas `.env`, contraseñas, tokens ni secretos OAuth. Si `SMTP_URL` está vacío, el OTP queda en modo demo y se muestra en pantalla.

## Render

El repositorio incluye `render.yaml` y `api/Dockerfile`.

1. En Render selecciona **New > Blueprint**.
2. Conecta `jzgapps/PaySim` y confirma `main`.
3. Revisa el web service y PostgreSQL creados.
4. Completa las variables `sync: false`: Google, `ADMIN_TOKEN`, `CALLBACK_SECRET` y SMTP si aplica.
5. Copia la URL pública real y actualiza `BASE_URL`.
6. En Google Cloud agrega `https://TU_API/auth/google/callback` como redirect URI.
7. Verifica `/health`, `/`, `/docs/API.md` y un pago de prueba.

Los planes gratuitos, suspensión, red y SMTP dependen del proveedor y pueden cambiar.

## Docker manual

```bash
git clone https://github.com/jzgapps/PaySim.git
cd PaySim
docker build -f api/Dockerfile -t paysim-api .
docker run -d --name paysim-api --restart unless-stopped -p 3000:3000 \
  -e DATABASE_URL='postgres://usuario:clave@host:5432/paysim' \
  -e BASE_URL='https://api.ejemplo.com' -e PORT=3000 \
  -e CONSOLE_URL='https://jzgapps.github.io/PaySim' \
  -e ADMIN_TOKEN='cambia-este-token' -e CALLBACK_SECRET='cambia-este-secreto' \
  paysim-api
```

Usa HTTPS delante del contenedor y no publiques PostgreSQL en Internet.

## GitHub Pages

Para el frontend, sube `paysim-frontend` y configura GitHub en **Settings > Pages > Deploy from a branch > main > root**. El sitio es estático y no necesita Node para ejecutarse.

## Tauri

```powershell
cd client-windows
Copy-Item index.html dist/index.html -Force
Get-Process paysim-admin -ErrorAction SilentlyContinue | Stop-Process -Force
npx tauri build
```

Los instaladores quedan en `client-windows/src-tauri/target/release/bundle/`. Cierra el `.exe` antes de compilar.
