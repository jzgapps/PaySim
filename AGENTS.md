# PaySim — Reglas del proyecto

1. **Leer `MEMORY.md` completo antes de actuar**; ahí está el estado, la estructura y las decisiones.
2. Responder **siempre en español**.
3. Tras cada cambio, actualizar `MEMORY.md` con una entrada fechada (YYYY-MM-DD).
4. No sobrescribir archivos de usuario (carpeta `recibos/` con las muestras originales se conserva).
5. Stack ya decidido (no volver a preguntar):
   - Backend/API: **Rust + Axum + SQLx + PostgreSQL**.
   - Banco de datos: **PostgreSQL** (elegido por el usuario).
   - 5 bancos simulados: **Bancolombia, BBVA, Davivienda, Banco de Bogotá, Banco Popular**.
   - Login: **OAuth2 Google real** (el usuario tiene Client ID/Secret).
   - Validación de pago: **OTP de 6 dígitos por email (SMTP) solamente** — sin SMS, sin WhatsApp, sin QR.
   - Consola de APIKeys: sitio **estático** (GH Pages) que habla con la API por `Authorization: Bearer <token>`.
   - Cliente Windows de administración: **Tauri**.
   - Org GitHub: `jzgapps`, repo principal `PaySim`.
6. Modo ponytail activo: el cambio más pequeño que resuelve todo; sin abstractions ni features pedidas de más.
