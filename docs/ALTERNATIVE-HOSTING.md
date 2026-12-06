# Otros servicios de despliegue

La API es un contenedor HTTP estándar y PostgreSQL. Puede ejecutarse en cualquier PaaS que soporte Docker y una base PostgreSQL. Los planes gratuitos y sus límites cambian: confirma disponibilidad, horas, suspensión, almacenamiento y SMTP en el proveedor antes de elegir.

## Railway, Koyeb, Northflank u otro PaaS Docker

1. Crea PostgreSQL administrado.
2. Crea un servicio desde GitHub y selecciona `api/Dockerfile` con contexto raíz del repositorio.
3. Configura `DATABASE_URL`, `BASE_URL`, `PORT`, `CONSOLE_URL`, `ADMIN_TOKEN` y `CALLBACK_SECRET`.
4. Usa el puerto entregado por la plataforma; el proceso lee `$PORT`.
5. Configura HTTPS y actualiza OAuth Google y callbacks.
6. Verifica `/health` y los logs de migración.

Normalmente estos PaaS crean PostgreSQL y el web service por separado; no uses `docker-compose.yml` salvo que el proveedor lo documente.

## VPS o servidor propio

```bash
git clone https://github.com/jzgapps/PaySim.git
cd PaySim
cp api/.env.example api/.env
# edita api/.env
docker compose up -d --build
docker compose logs -f api
```

Reemplaza las credenciales de ejemplo, limita PostgreSQL a red privada, configura copias de seguridad y coloca Nginx, Caddy o Traefik con HTTPS delante de `api:3000`.

## Sitios estáticos

El frontend y la consola funcionan en GitHub Pages, Cloudflare Pages, Netlify o Vercel como directorios estáticos. Configura CORS en la API y conserva `retorno.html`.

## Limitaciones

- Un servicio gratuito puede dormir y producir un primer request lento.
- PostgreSQL gratuito puede tener límites de almacenamiento o caducidad.
- Muchos PaaS bloquean SMTP saliente; `SMTP_URL` vacío deja OTP en modo demo.
- No borres volúmenes o bases durante un redeploy.
