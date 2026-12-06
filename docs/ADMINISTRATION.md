# Panel de administración

## Ejecutar y compilar

```powershell
cd client-windows
Copy-Item index.html dist/index.html -Force
npx tauri dev
```

Para generar instaladores, cierra el `.exe` y ejecuta `npx tauri build`.

## Usuarios

La vista **Usuarios** permite editar y eliminar. La eliminación:

1. marca `users.deleted_at`;
2. revoca todas las APIKeys;
3. cierra sesiones activas;
4. conserva APIKeys, transacciones y auditoría.

El usuario eliminado no puede iniciar sesión ni usar claves. Si vuelve con el mismo Google, se reactiva la cuenta, pero debe recibir APIKeys nuevas.

## APIKeys y transacciones

La vista APIKeys permite revisar y revocar claves. Transacciones permite consultar hasta 500 registros y exportar el PDF. Las transacciones no se borran al eliminar usuarios.

## Seguridad

No publiques `ADMIN_TOKEN`, cámbialo ante sospecha de exposición y reinicia la API. Usa HTTPS y revisa los logs del proveedor ante fallos de migraciones, SMTP o PostgreSQL.
