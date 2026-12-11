# Auditoría de arquitectura

## Observaciones del código

La separación por dominios es comprensible: `models` expresa esquema y policies, `http/handlers` compone peticiones, `actions` concentra cambios con transacción y la capa web enumera recursos. Handlers siguen rutas REST y serializan props de Inertia. Los tipos `Decimal`, enums y fechas civiles evitan parte de la coerción implícita.

Las reglas más sensibles tienen restricciones en base de datos. Organizaciones y comunidades forman límites de consulta, y los handlers reutilizan `accessible`/`visible`. Los cambios de titularidad bloquean la fila del inmueble. Los cambios globales de acceso y de membresía usan advisory lock más bloqueo de organización para serializar invariantes de último owner/superadmin. Referencias de incidencia usan secuencia PostgreSQL.

El punto de mayor mantenimiento está en handlers de documentos e incidencias, que combinan alcance, validación de relaciones, permisos y serialización. Conviene extraer solo si aparecen rutas adicionales que reutilicen esas mismas reglas. El dashboard agrega CTE PostgreSQL en `src/actions/dashboard.rs`. Es una consulta grande pero mantiene un solo snapshot y no carga tablas enteras para contar. Añadir comentarios solo cuando una sección SQL deje de ser evidente.

La UI está en páginas Inertia por recurso. ApexCharts se monta en cliente y tiene un módulo para tema/tipos. La versión instalable del wrapper y core está fijada en lockfile. SSR usa un proceso Node separado.

## Base de datos

Las migraciones son nuevas y forward-only. Claves compuestas preservan correspondencia de organización. Índices existentes cubren las rutas de filtrado habituales de incidencias, documentos, comunidades y titularidades. No propongo índices nuevos sin planes medidos con volumen productivo. La mayoría de escenarios existentes están cubiertos por pruebas funcionales.

## Deuda y límites

- La suite usa base aislada por prueba con transacción de test. Las pruebas etiquetadas como concurrentes comprueban solicitudes concurrentes, pero el framework puede aislar/serializar sus transacciones. No afirmar concurrencia real desde estas pruebas sin probarla con dos conexiones confirmadas e independientes.
- No existe perfil de benchmark versionado ni fixtures grandes de rendimiento. La configuración de un pool y saturación de conexiones debe fijarse mediante carga real.
- Errores SQL se convierten en respuesta de error del framework. Antes de publicar, probar páginas de error con `APP_DEBUG=false`.
- El despliegue de Node SSR y workers es operacional y requiere supervisión, reinicio y señales coordinados.
- No se realizó una reestructuración. No se detectó una justificación para refactor masivo durante esta revisión.

## Documentación consultada

Laravel Rust instalado 0.3.0, especialmente `docs/database.md`, `docs/testing.md`, `docs/authorization.md`, `docs/inertia.md`, `docs/queues.md` y `docs/filesystem.md`. Consultas desde `<cargo registry>/laravel-rust-0.3.0/docs`.
