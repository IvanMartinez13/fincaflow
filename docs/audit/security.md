# Auditoría de seguridad

## Alcance y método

Revisión estática de rutas, handlers, actions, policies, migraciones y pruebas de autenticación, invitaciones, administración, comunidades, incidencias, titularidades y documentos. Comprobé los puntos de autorización efectivos y ejecuté la suite PostgreSQL. No se realizaron pruebas de intrusión, fuzzing ni análisis de un despliegue expuesto a Internet. Las líneas se pueden localizar con `rg` sobre los archivos citados.

## Hallazgos

### Media — Cookies y proxy de producción requieren un perfil de despliegue explícito

`SESSION_ENCRYPT=true` está presente en `.env.example`, y `ActiveUsers` invalida accesos con cuentas inactivas. Sin embargo, la aplicación de ejemplo usa `APP_ENV=local`, `APP_DEBUG=true`, `APP_URL=http://localhost:8000` y no define una política de proxy, TLS/HTTPS, cookies seguras ni orígenes permitidos para CSRF. Son valores de desarrollo. Un despliegue que los copie podría exponer páginas de error e impedir las garantías de transporte y cookie esperadas. Cierre antes de producción: fijar HTTPS, desactivar debug, rotar APP_KEY, verificar flags de cookie, origen/host confiable, cabeceras proxy y secretos en el gestor de despliegue. No se cambiaron defaults que pueden romper desarrollo.

### Media — Limitación de login por IP depende de infraestructura compartida

`src/http/handlers/sessions.rs` usa un bucket por correo normalizado e IP con cinco intentos por minuto; `src/routes/web.rs` añade un throttle por ruta. La coordinación entre réplicas depende del backend configurado para rate limiting. La guía de despliegue debe exigir un almacén compartido para instancias múltiples y validar IP real del proxy sin confiar en cabeceras controladas por el cliente.

### Baja — Visibilidad de documentos operativos

`documents::visible` restringe por organización, membresía, rol y comunidad; empleados y managers excluyen documentos de propietario. `locate` y `DocumentPolicy` vuelven a comprobar la operación de descarga/vista previa. Nombres de almacenamiento aleatorios, disco privado, MIME/extension, tamaño, ZIP y macros se validan en `src/http/handlers/documents.rs`. No encontré exposición directa de la ruta física en props. Riesgo residual: los tipos de archivo Office se descargan y la inspección de ZIP no equivale a análisis antimalware. El README advierte que no hay antivirus.

### Baja — Filtros de dashboard y aislamiento

`src/http/handlers/dashboard.rs` obtiene opciones desde `communities::accessible`, rechaza identificadores ajenos y pasa IDs permitidos a CTE con `organization_id`. Los documentos generales y relaciones de propietario tienen filtros de rol. `tests/dashboard.rs` verifica organization, comunidades asignadas, administrador, superadministrador e ID adulterado.

## Controles comprobados

- Las rutas mutables usan `Authenticate`, validación de formularios y policies/alcances en backend. Las rutas `/admin` añaden `require_superadmin` y la política global no concede automáticamente acceso operativo.
- Login y recuperación tienen throttle. La respuesta de recuperar contraseña no revela si existe la cuenta.
- Las invitaciones almacenan digest SHA-256 de token aleatorio, caducan, y su aceptación vuelve a comprobar rol/cuenta dentro de transacción.
- Revocar acceso incrementa generación de sesión. Acciones de administración consultan actor actual.
- CSRF está habilitado por middleware web. El logout es POST. Métodos mutables no se exponen como GET.
- Claves externas compuestas de comunidad, organización, inmueble, trabajador, incidencia y documentos protegen consistencia multi-tenant en PostgreSQL.
- Subidas están limitadas por configuración y middleware previo a la lectura completa.
- No se imprimió ni copió contenido de `.env`. No se detectaron secretos en los archivos de entorno rastreados. `.env` está ignorado por Git.

## Dependencias

`cargo audit` y `cargo deny` no están instalados, y el sandbox restringe red. `npm audit` del cambio anterior de ApexCharts marcó cero vulnerabilidades en ese momento, lo que no sustituye un escaneo actualizado. Ejecutar Cargo/npm advisory scanners en CI con acceso al registro y fijar revisión periódica de lockfiles.

## No validado

No se obtuvo una auditoría DAST, un escaneo de secretos histórico de Git, análisis de amenazas independiente ni evaluación de configuración del proveedor SMTP/servidor productivo. Antes de SaaS público, verificar esos controles en infraestructura y ejecutar una revisión de seguridad independiente.
