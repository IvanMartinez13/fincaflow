<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Primer acceso a FincaFlow

Con PostgreSQL iniciado, las migraciones aplicadas y `APP_ENV=local` en tu entorno de desarrollo, crea una cuenta desde la raíz del proyecto:

```sh
cargo run -- user:create
```

El comando pide el nombre, el correo y una contraseña de al menos 12 caracteres. La contraseña se introduce de forma oculta y se guarda como hash. Después inicia el entorno con `laravel dev` y entra en `http://localhost:8000/login` o en la URL configurada en `APP_URL`.

### Recuperación de contraseña

En local, `MAIL_MAILER=log` escribe el enlace en la salida del trabajador de colas de `laravel dev`. Si arrancas los procesos por separado, ejecuta `cargo run -- queue:work` para procesar la cola de base de datos. El enlace caduca a los 60 minutos y solo se puede usar una vez.

Para enviar correos reales, configura un [proveedor SMTP](#correo-smtp-y-mailtrap) o usa Resend mediante `MAIL_MAILER=resend` y `RESEND_API_KEY`. Utiliza un remitente verificado en `MAIL_FROM_ADDRESS`. En producción, utiliza HTTPS, configura la URL pública en `APP_URL`, conserva `SESSION_DRIVER=database` con `SESSION_ENCRYPT=true` y utiliza una caché compartida para los enlaces y los límites de intentos.

## Administración global

Para preparar la primera cuenta de administración en local, configura `APP_ENV=local` y ejecuta desde la raíz:

```sh
cargo run -- migrate
cargo run -- user:create     # Solo si la cuenta todavía no existe
cargo run -- user:promote
```

El comando pide el correo de una cuenta activa y confirma la promoción. Inicia sesión con ella y abre `/admin`, o elige **Administración global** en el menú de usuario. Desde allí puedes crear y editar organizaciones, asignar titulares, gestionar cuentas e invitar a personas. Añadir un titular conserva a los titulares actuales. El privilegio global permite administrar cuentas y membresías de la plataforma, y el espacio operativo de una gestoría sigue requiriendo una membresía propia.

Desactivar una cuenta invalida sus sesiones y cookies persistentes. La migración convierte `sessions.user_id` a texto para que el driver de base de datos pueda guardar las identidades versionadas; conserva los identificadores numéricos de las sesiones existentes. Se conserva al menos un superadministrador activo y un titular activo por organización. Si la persona que quieres desactivar es el único titular, añade otro desde la ficha de su organización.

## Equipo de una gestoría

| Rol | Consultar y filtrar equipo | Invitar y gestionar invitaciones | Editar roles y estados |
| --- | --- | --- | --- |
| Titular (`owner`) | Sí | Cualquier rol | Sí |
| Administrador (`admin`) | Sí | Gestor y empleado | |
| Gestor (`manager`) | | | |
| Empleado (`employee`) | | | |

Cada ruta de Equipo comprueba la gestoría activa y la membresía en el servidor. Los cambios de cuenta, titularidad e invitaciones coordinan las escrituras mediante un bloqueo transaccional en PostgreSQL. Las operaciones que modifican la titularidad además bloquean la fila de la organización.

## Invitaciones por correo

Desde **Administración global → Invitaciones** puedes invitar a una persona a crear una cuenta. Desde **Equipo → Invitaciones** puedes invitar tanto a personas nuevas como a cuentas existentes. La cuenta existente debe iniciar sesión con el correo destinatario. Una persona nueva puede crear su cuenta únicamente con el enlace.

En local, configura `MAIL_MAILER=log`, verifica que `APP_URL` apunte al servidor local e inicia `laravel dev`. Envía una invitación a una dirección de prueba y copia el enlace de la salida del trabajador de colas. Ábrelo en una ventana privada para probar el alta o en la sesión de la cuenta destinataria para probar la incorporación. Si arrancas los procesos por separado, ejecuta `cargo run -- queue:work`.

Los enlaces caducan a las 48 horas, se consumen una sola vez y dejan de funcionar al cancelar o reenviar. El reenvío genera un enlace nuevo. Si el proveedor de correo falla, la invitación conserva su estado y se puede reenviar desde la interfaz. En producción, omite el parámetro `token` en los registros de acceso del proxy.

## Correo SMTP y Mailtrap

Laravel Rust 0.3.0 permite registrar transportes de correo y FincaFlow añade SMTP mediante `smtp-for-laravel` 0.2.0. El trabajador nativo entrega tanto las invitaciones como los mensajes de recuperación. Para trabajar sin servidor SMTP, deja `MAIL_MAILER=log` y consulta la salida del trabajador.

Abre un sandbox en **Email Testing** de Mailtrap y usa los datos de su pestaña **Integration** en tu `.env` local. Mantén las credenciales fuera del repositorio. [Documentación de Mailtrap Email Sandbox](https://docs.mailtrap.io/email-sandbox/setup/sandbox-smtp-integration)

```dotenv
APP_URL=http://localhost:8000
MAIL_MAILER=smtp
MAIL_HOST=sandbox.smtp.mailtrap.io
MAIL_PORT=587
MAIL_USERNAME=
MAIL_PASSWORD=
MAIL_ENCRYPTION=starttls
MAIL_TIMEOUT=30
MAIL_FROM_ADDRESS=hello@example.com
MAIL_FROM_NAME=FincaFlow
```

Completa `MAIL_USERNAME` y `MAIL_PASSWORD` con los datos del sandbox. Si tu servidor local usa otra URL, ajusta `APP_URL` para que los enlaces abran esa instancia. Reinicia `laravel dev` tras cambiar la configuración. Si arrancas los procesos por separado, reinicia también `cargo run -- queue:work`.

1. **Invitación.** Desde **Administración global → Invitaciones** o **Equipo → Invitaciones**, envía una invitación a una dirección de prueba. En el sandbox, abre «Te han invitado a FincaFlow», verifica el destinatario y prueba el enlace en una ventana privada o con la sesión de la cuenta invitada.
2. **Recuperación.** En una ventana privada, abre **¿Olvidaste la contraseña?** en el login y solicita un enlace para una cuenta local de prueba. En el sandbox, abre «Restablece tu contraseña de FincaFlow», sigue el enlace, cambia la contraseña e inicia sesión con la nueva.

Mailtrap Email Sandbox captura los mensajes en su bandeja de prueba. Si un mensaje no aparece, comprueba los errores del trabajador y que sus credenciales correspondan al sandbox que estás consultando.

Para otro proveedor SMTP, sustituye el host, puerto, credenciales y remitente por los que indique el proveedor. Usa `MAIL_ENCRYPTION=starttls` para STARTTLS obligatorio o `MAIL_ENCRYPTION=smtps` para TLS desde el inicio. Si se omite el ajuste, el puerto 465 usa TLS desde el inicio y los demás puertos exigen STARTTLS. El transporte verifica el certificado del servidor y rechaza `MAIL_ENCRYPTION=none`.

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

## Comunidades

En el espacio de una gestoría, **Comunidades** permite consultar las comunidades accesibles, filtrar por municipio y estado, y buscar por nombre, referencia, NIF o dirección. Titulares y administradores pueden crear comunidades, cambiar su estado y gestionar las asignaciones del equipo. Los gestores pueden editar las comunidades asignadas y los empleados pueden consultarlas. El acceso operativo requiere una membresía activa de la gestoría.

Para activar el módulo en una instalación existente, ejecuta `cargo run -- migrate`. Los cambios de estado conservan la comunidad y sus datos. La referencia es única dentro de cada gestoría.

## Inmuebles

El módulo de **Inmuebles** permite registrar unidades ligadas a una comunidad, con referencia única por comunidad, tipo, ubicación, referencia catastral, superficies y coeficiente de participación exactos. El acceso respeta la organización activa y las comunidades asignadas; su esquema se instala con `cargo run -- migrate`.

## Propietarios

El módulo de **Propietarios** gestiona personas físicas y jurídicas de forma independiente de las cuentas de usuario. Los identificadores fiscales se normalizan y son únicos por organización cuando se proporcionan; se aceptan documentos fiscales extranjeros. Solo titulares y administradores pueden consultar y gestionar estos registros. Los cambios de estado conservan los datos y permiten reactivar registros archivados.

## Titularidades de inmuebles

Las **Titularidades** relacionan inmuebles y propietarios, conservan sus periodos históricos y calculan el porcentaje vigente y el pendiente de asignar con decimales exactos. Los periodos siguen el intervalo `[inicio, fin)`: la fecha inicial se incluye y la fecha final no. Así se permiten cambios contiguos sin solapamiento.

Las operaciones de alta, edición, finalización, cambio de propietarios y contacto principal se ejecutan en una transacción que bloquea la fila del inmueble. Ese bloqueo serializa las comprobaciones de solapamiento y del límite del 100 %. PostgreSQL también valida porcentajes, fechas y claves compuestas que impiden enlazar inmuebles o propietarios de otra organización.

Titulares y administradores pueden gestionar todas las titularidades de la organización. Gestores pueden gestionarlas en comunidades asignadas y empleados solo consultarlas allí. Managers y employees solo ven propietarios con alguna titularidad asociada a un inmueble de una comunidad asignada. La creación, edición y archivado de propietarios sigue reservada a titulares y administradores.

## Incidencias

El módulo de incidencias permite registrar y consultar avisos por comunidad y, opcionalmente, inmueble. Cada registro recibe una referencia organizativa secuencial, conserva el historial cronológico de creación, estado, prioridad, asignaciones y comentarios, y no admite borrado físico. Owner y admin gestionan todas las incidencias de la organización; manager opera en comunidades asignadas; employee consulta, registra y comenta dentro de su ámbito. Los responsables deben ser miembros activos asignados a la comunidad. La asignación nueva o modificada notifica al trabajador mediante el sistema de colas, sin enviar un segundo correo cuando el responsable no cambia.

## Gestión documental

**Documentos** permite subir archivos generales de la organización o asociarlos a comunidades, inmuebles, incidencias y propietarios. Los archivos se guardan en el disco privado local `local` bajo nombres internos aleatorios; la aplicación solo expone descarga y vista previa a través de rutas que vuelven a comprobar la membresía, el rol y la comunidad. Se pueden editar metadatos, buscar, filtrar, paginar, archivar y restaurar. La interfaz no permite borrar físicamente archivos.

Se admiten PDF, JPG, PNG, WebP, DOCX y XLSX sin macros, con un máximo predeterminado de 20 MB. El límite se configura con `DOCUMENT_MAX_FILE_SIZE_MB`. PDF e imágenes compatibles tienen vista previa dentro de la ficha. Las extensiones y MIME se verifican en el servidor; Office se valida como paquete ZIP y se rechazan macros y objetos incrustados. Los metadatos y claves externas compuestas de PostgreSQL impiden asociaciones entre organizaciones o comunidades incompatibles.

El almacenamiento utiliza Laravel Rust 0.3.0 con el disco privado local y permite añadir discos configurados más adelante. Esta fase no incorpora antivirus ni análisis externo de malware; solo deben subirse documentos de confianza. Configura permisos de escritura restringidos sobre `storage/app/private` y copias de seguridad privadas para conservar los archivos.

## Panel operativo y administración global

El panel operativo consulta PostgreSQL con la organización activa y las comunidades autorizadas. El inventario, las distribuciones y los avisos muestran el estado actual. La evolución de incidencias y la actividad reciente se acotan al periodo elegido. El filtro por comunidad se aplica a ambos grupos. Los propietarios se cuentan de forma distinta según el ámbito: en toda la organización para titulares y administradores, o mediante sus vínculos con inmuebles en las comunidades incluidas. Los documentos generales y exclusivos de propietarios solo se incluyen cuando el rol y el filtro lo permiten.

La evolución usa días para las ventanas de 7 y 30 días, semanas para 90 días y meses para el año en curso. Cada comparación usa los mismos días naturales inmediatamente anteriores. Los informes, el vencimiento de incidencias y el formato de la actividad siguen `Europe/Madrid`. Las titularidades mantienen el criterio de vigencia del módulo, con fecha UTC e intervalo `[inicio, fin)`. Las resoluciones se reconstruyen con el historial: cerrar una incidencia ya resuelta conserva una sola resolución y resolverla después de reabrirla suma otra. La actividad distingue los cambios registrados del fin de vigencia determinado por la fecha de una titularidad, cuyo autor se desconoce.

La administración global en `/admin` usa sus propios recuentos, invitaciones globales y altas de los últimos 12 meses. El permiso de plataforma es independiente del espacio operativo. En ambos paneles, PostgreSQL calcula las agregaciones y acota la actividad reciente. Se aprovechan los índices y alcances autorizados existentes. Los filtros operativos actualizan únicamente las props `filters` y `overview` de Inertia y conservan la selección en la URL. La carga inicial incluye los datos y las alternativas textuales. ApexCharts se carga solo en el cliente, tras el montaje, para que la vista inicial sea compatible con SSR.

### Licencia de gráficos

El módulo incorpora `apexcharts` y `react-apexcharts`, compatible con React 19. El wrapper usa MIT y el motor de gráficos tiene su propia licencia. En este panel los usuarios consultan gráficos predefinidos y filtran datos. Para un SaaS alojado de solo consulta, ApexCharts indica que se aplica la licencia Community o Commercial según el tamaño de la organización desarrolladora y su grupo. Community exige ingresos, presupuesto o financiación anual agregada por debajo de 2 millones de dólares. A partir de ese umbral se requiere Commercial. La distribución del software a terceros o permitir que los usuarios creen o configuren gráficos puede requerir OEM. La organización debe confirmar la licencia aplicable antes de distribuir el producto. [Licencia de ApexCharts](https://apexcharts.com/license/) · [Condiciones](https://apexcharts.com/legal/terms/) · [Licencia OEM](https://apexcharts.com/license/oem/) · [Licencia del wrapper](https://github.com/apexcharts/react-apexcharts/blob/master/LICENSE.md).


## Auditoría técnica

La auditoría inicial de seguridad, arquitectura, rendimiento, despliegue y conclusiones está en [`docs/audit`](docs/audit/conclusions.md). Distingue controles observados, mediciones locales y pruebas pendientes.
