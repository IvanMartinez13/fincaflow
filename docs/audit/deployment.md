# Requisitos de despliegue

## Artefactos

`cargo build --release --locked` compila el servidor Rust respetando `Cargo.lock`. Desplegar el ejecutable `target/release/fincaflow`, migraciones SQL de `database/migrations`, esquema versionado, `public/build` y `storage/app/private` con permisos mínimos y copia de seguridad cifrada. Configurar PostgreSQL 18, `APP_ENV=production`, `APP_DEBUG=false`, `APP_URL=https`, `APP_KEY` aleatoria almacenada como secreto, `SESSION_ENCRYPT=true`, dominio/TLS, correo SMTP y discos privados. No incluir `.env` en imágenes, artefactos ni repositorio.

Si `INERTIA_SSR=true`, construir `npm run build:ssr` y ejecutar `node bootstrap/ssr/app.js` como proceso supervisado junto al servidor Laravel Rust. Si está desactivado, no se necesita ese proceso. Confirmar que el middleware/app apunta al endpoint SSR adecuado. Servir assets versionados del directorio `public/build` desde el origen web/CDN configurado y conservarlos al menos durante la vida de páginas ya emitidas.

Arrancar workers persistentes para la conexión de cola elegida. Supervisar profundidad de cola, fallos, reinicios y señales de parada. SMTP y colas deben compartir límites/secretos de producción, no valores de ejemplo.

## Antes de exponer al público

- Fijar TLS, cabeceras de seguridad, cookies seguras, trusted proxy/host y política CSRF para dominio real.
- Desactivar debug, verificar errores sin stack traces/secretos y rotar APP_KEY.
- Ejecutar backups y restauración probada de PostgreSQL y documentos privados.
- Definir límites de conexiones, pool por proceso × workers, escalado y monitorización.
- Escanear dependencias, imágenes y secretos en CI.
- Validar correos, SPF/DKIM/DMARC y colas de reintentos.
- Decidir modalidad de licencia de ApexCharts en función de ingresos/financiación y distribución.
- Ejecutar carga con configuración y datos parecidos a la operación real.

Los ejemplos `.env.example` son locales y no constituyen una plantilla de producción lista para desplegar.
