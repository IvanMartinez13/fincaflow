# Auditoría de rendimiento

## Compilaciones medidas

Equipo observado en esta sesión: Mac mini Apple Silicon, macOS 27.2, Rust/Cargo 1.100.1, Node 24.24.0, npm 11.21.3. En esta sesión `sysctl hw.ncpu hw.memsize` fue rechazado por permisos; no se atribuyen aquí CPU/RAM exactos.

| Comando | Resultado | Tiempo observado |
| --- | --- | --- |
| `npm run build` | Correcto | 1,19 s, compilación incremental/cache caliente |
| `npm run build:ssr` | Correcto, incluye build cliente | 2,65 s SSR después de cliente/cache caliente |
| `cargo build --release --locked` | Correcto, compilación inicial | 77 s |

Los tiempos son locales, con artefactos y caché del desarrollador. No representan build limpio. El ejecutable release mide 58 MiB y el binario dev 162 MiB. Los recursos versionados principales incluyen `app` JS 156 KiB, CSS 48 KiB, y chunk ApexCharts 684 KiB (205 KiB gzip), carga diferida. El bundle SSR informado por el build es `bootstrap/ssr/app.js`, 33,50 kB (7,67 kB gzip), además de chunks SSR. La compilación SSR produce aviso `SOURCEMAP_BROKEN` de plugin Inertia; el build finaliza correctamente. Vite también avisa sobre el límite de chunks.

## Benchmark HTTP

No se publica una cifra de rendimiento. `k6`, `wrk`, `vegeta`, `hyperfine` y `siege` no están instalados. `/usr/bin/ab` sí está presente, aunque no cubre cómodamente las métricas pedidas y la mezcla de sesiones/cargas. Docker está disponible mediante aprobación, pero solo está activa la instancia de PostgreSQL de desarrollo; no se ha creado ni poblado una instancia de benchmark en esta medición. La aplicación habitual en `localhost:8000` no se detuvo ni sustituyó.

Quedan sin medir throughput, p50/p95/p99, tasa de errores, RAM/CPU bajo carga, consumo separado de PostgreSQL, rutas autenticadas y descarga. Las pruebas HTTP deben apuntar a un servicio release en puerto separado, base Postgres `fincaflow_bench` no compartida, usuario ficticio y dataset sintético. No inferir métricas a partir de compilación o de referencias externas.

## EXPLAIN ANALYZE

No se ejecutó sobre muestras representativas: no se creó un dataset amplio en una base benchmark. Ejecutar `EXPLAIN (ANALYZE, BUFFERS, FORMAT JSON)` de consultas de listados y CTE del dashboard después de sembrar cardinalidades documentadas. En una tabla pequeña el plan secuencial puede ser correcto y no debe motivar índices especulativos.

## Reproducibilidad

Registrar commit local revisado (sin crear commit), versión de PostgreSQL, configuración de pool, arquitectura, memoria disponible, comando de generación de datos y herramienta/versión. Calentar cada ruta antes de las corridas y guardar resultados crudos fuera de producción. Separar carga HTTP y coste de consulta DB cuando se analice.
