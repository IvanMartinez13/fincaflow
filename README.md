<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Primer acceso a FincaFlow

Con PostgreSQL iniciado, las migraciones aplicadas y `APP_ENV=local` en tu entorno de desarrollo, crea una cuenta desde la raíz del proyecto:

```sh
cargo run -- user:create
```

El comando pide el nombre, el correo y una contraseña de al menos 12 caracteres. La contraseña se introduce de forma oculta y se guarda como hash. Después inicia el entorno con `laravel dev` y entra en `http://localhost:8000/login` o en la URL configurada en `APP_URL`.

### Recuperación de contraseña

En local, `MAIL_MAILER=log` escribe el enlace en la salida del trabajador de colas de `laravel dev`. Si arrancas los procesos por separado, ejecuta `cargo run -- queue:work` para procesar la cola de base de datos. El enlace caduca a los 60 minutos y solo se puede usar una vez.

Para enviar correos reales, configura un proveedor como Resend mediante `MAIL_MAILER=resend`, `RESEND_API_KEY` y `MAIL_FROM_ADDRESS` con un remitente verificado. En producción, utiliza HTTPS, configura la URL pública en `APP_URL`, conserva `SESSION_DRIVER=database` con `SESSION_ENCRYPT=true` y utiliza una caché compartida para los enlaces y los límites de intentos.

## Organizaciones

Aplica la migración con `cargo run -- migrate`. En el entorno local, crea una gestoría y asígnala a una cuenta existente:

```sh
cargo run -- organization:create
```

El comando pide el nombre, el identificador de URL (`slug`) y el correo de la persona titular. La organización y su primera membresía activa se crean en una sola transacción. Si todavía no hay una cuenta, créala primero con `cargo run -- user:create`.

Al entrar en el panel, se pide seleccionar una organización si hay alguna disponible. Desde el panel puedes cambiar de gestoría. Una cuenta puede tener un rol distinto en cada una.

| Rol | Acceso al panel | Ver miembros | Desactivar membresías |
| --- | --- | --- | --- |
| Titular (`owner`) | Sí | Sí | Sí |
| Administrador (`admin`) | Sí | Sí | |
| Gestor (`manager`) | Sí | | |
| Empleado (`employee`) | Sí | | |

El panel y las rutas de miembros vuelven a consultar la membresía y el estado de la organización en cada petición. La sesión conserva solo el ID seleccionado. Las rutas de miembros también comprueban que el identificador de la URL coincida con la organización activa. Un titular puede desactivar una membresía si queda al menos otro titular activo cuando la persona afectada es titular.

La base PostgreSQL es compartida. En los próximos recursos, usa el resolvedor de organización activa y filtra cada consulta por la organización autorizada. Para cambios de titularidad, usa la misma transacción y bloqueo sobre la fila de la organización. Las restricciones de PostgreSQL cubren claves, estados, roles y duplicados. La regla de conservar un titular se aplica en las operaciones de la aplicación.

### Pruebas

Ejecuta `cargo test` con `DATABASE_URL` apuntando a una base de pruebas independiente. También puedes definir esa conexión en `.env.testing`. Laravel crea copias numeradas con `refresh_database()` y revierte los cambios de cada prueba. El rol de PostgreSQL necesita permiso para crear esas copias.

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
