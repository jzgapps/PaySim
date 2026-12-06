# Frontend de prueba

`paysim-frontend/index.html` crea pagos contra cualquier instancia PaySim, abre el flujo bancario y permite consultar estados. Es una demostración, no una consola para secretos.

## Uso

1. Escribe la URL de la API y una APIKey.
2. Completa el payload y pulsa **Crear pago**.
3. Pulsa **Abrir flujo de pago en nueva pestaña**.
4. Usa `retorno.html` como callback de la APIKey.

La URL de la API y la última APIKey se guardan en `localStorage` del navegador. No guardes allí un `ADMIN_TOKEN`.

## Publicar una copia

```bash
git clone https://github.com/jzgapps/paysim-frontend.git mi-frontend
cd mi-frontend
git remote set-url origin https://github.com/TU_ORG/TU_REPO.git
git push -u origin main
```

Publica la raíz en GitHub Pages, Cloudflare Pages, Netlify, Vercel u otro hosting estático. La API debe permitir CORS para el origen publicado.

## Integrar desde cualquier cliente

```javascript
const r = await fetch(`${API}/v1/payments`, {
  method: 'POST',
  headers: {'Content-Type': 'application/json', 'X-API-Key': API_KEY},
  body: JSON.stringify({
    amount: 100000,
    currency: 'COP',
    customer: {doc_number: '1010101010', name: 'Demo', email: 'demo@example.com'}
  })
});
const {payment_url} = await r.json();
window.location.href = payment_url;
```

El backend del comercio debe verificar la firma del callback y consultar el estado desde servidor. Nunca confíes solamente en parámetros enviados por el navegador.
