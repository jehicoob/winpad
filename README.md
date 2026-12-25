# winpad

[English](README.en.md)

Bloc de notas de texto plano para macOS, escrito en Rust. Pestañas, cualquier codificación
y final de línea, barra de estado y una barra de formato con Markdown.

![winpad con tres pestañas y una nota con títulos, negrita y listas](docs/img/winpad-es.png)

> **Antes de instalar**, lee [qué hace winpad en tu Mac](#qué-hace-winpad-en-tu-mac). Va
> en el sandbox de macOS, sin red ni telemetría, y no está firmado ni notarizado por Apple.
> Todo está explicado abajo, sin letra pequeña.

## Qué hace winpad en tu Mac

Esta sección describe todo lo que winpad hace en tu equipo. Cada punto se puede comprobar
en el código, que es público.

### Sandbox de macOS

winpad se ejecuta dentro del sandbox de macOS con solo dos permisos
([`assets/winpad.entitlements`](assets/winpad.entitlements)):

- **Archivos que eliges tú**: los que abres o guardas con los diálogos, arrastras a la
  ventana o abres desde el Dock o el Finder. No puede ver el resto del disco.
- **Imprimir.**

No tiene permiso de red, cámara, micrófono, contactos ni ningún otro. No pide
Accesibilidad ni Grabación de pantalla.

### Red: ninguna

winpad no hace ninguna conexión: no tiene telemetría, analítica ni actualizaciones
automáticas, y el sandbox se lo impediría aunque lo intentara. Los dos enlaces del menú
Ayuda abren esta página en tu navegador.

### Qué guarda

- **Preferencias**: las de la ventana de ajustes (⌘,). Se guardan
  con las preferencias estándar de macOS dentro de su contenedor
  (`~/Library/Containers/io.github.jehicoob.winpad/`).
- **Copias de recuperación** de lo que no has guardado, en ese mismo contenedor, para
  devolvértelo al volver a abrir winpad o si el Mac se apaga. Cada una se borra cuando
  guardas o descartas esos cambios. Con «Recuperar las pestañas» desactivado, winpad pregunta
  al salir y borra las que queden.
- **Estado de las ventanas**: macOS puede reabrir los documentos que tenías abiertos al
  volver a abrir winpad (restauración de ventanas del sistema), también en ese contenedor.
- **Documentos recientes**: macOS los recuerda para Archivo › Abrir reciente y el menú del Dock.

Nada más: winpad no tiene base de datos, caché ni registros propios. Tus archivos solo
cambian cuando guardas.

### Cómo trata tus archivos

- **Codificación**: detecta UTF-8, UTF-8 con BOM, UTF-16 (LE/BE) y Windows-1252, y
  al guardar usa la misma. Puedes cambiarla en Formato › Codificación al guardar.
- **Finales de línea**: detecta CRLF, LF o CR, y al guardar usa el mismo.
- **Sin cambios ocultos**: un archivo que abres y guardas sin tocar queda byte a byte igual
  (hay tests para cada codificación). Excepciones, siempre avisadas al abrir: finales de
  línea mezclados (se unifican), bytes no válidos (se ven como `�`) y archivos que parecen
  binarios.
- **Nunca pierde caracteres en silencio**: si el texto tiene un carácter que la
  codificación elegida no puede guardar (por ejemplo, un emoji en Windows-1252), winpad se niega a
  guardar, dice cuál y en qué línea, y el archivo queda intacto.
- **Formato Markdown**: la barra de formato solo escribe marcas de texto visibles
  (`**negrita**`, `- lista`, `# Título`). El archivo sigue siendo texto plano: no se añade
  nada oculto. Puedes desactivarlo en Ver › Formato Markdown.
- **UTF-16 sin BOM**: se guarda con BOM, la forma más compatible.
- **Archivos grandes**: antes de abrir uno de más de 200 MB, pregunta. Los de más de 2 MB se
  muestran sin formato Markdown, para que escribir siga siendo inmediato.
- **Reabrir con codificación**: si la detección no acierta, Archivo › Reabrir con codificación
  vuelve a leer el archivo con la que elijas.

### APIs de Apple

Solo usa APIs públicas de macOS (AppKit y Foundation). Ninguna API privada.

### Por qué macOS avisa al abrirla

- Las releases llevan **firma ad-hoc**: no están firmadas con un certificado de desarrollador
  de Apple ni notarizadas. Por eso macOS la bloquea la primera vez y tienes que permitirla en
  Ajustes del Sistema › Privacidad y seguridad › «Abrir igualmente». Al hacerlo, confías en
  esta descarga: **verifícala antes** (ver [Desde una release de GitHub](#desde-una-release-de-github)).
- La firma ad-hoc no identifica al autor. Lo que prueba el origen es la atestación de
  procedencia de GitHub: comprueba que el `.dmg` lo construyó el workflow público de este
  repositorio a partir del código de esa versión.
- Nunca hace falta desactivar Gatekeeper ni quitar la cuarentena. Si macOS dice que la app
  «está dañada», no la abras: descárgala de nuevo y verifícala.

### Sin garantía

winpad es un proyecto personal en su primera versión, distribuido «tal cual», sin garantías,
según sus licencias ([MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE)). Aquí
tienes cómo [desinstalarlo](#desinstalar-por-completo).

## Funciones

- Pestañas nativas de macOS (⌘N o el botón «+»), ventanas nuevas (⇧⌘N) y combinar ventanas.
- Abrir, abrir reciente, guardar, guardar como (con cualquier extensión), revertir, imprimir.
- Al salir conserva las pestañas y lo que no has guardado; al cerrar una pestaña con cambios,
  pregunta.
- En español e inglés, según tu Mac o el idioma que elijas.
- Ajustes: idioma, apariencia clara u oscura, fuente, zoom inicial y qué se recupera al abrir.
- Buscar y reemplazar (barra de búsqueda de macOS), ir a la línea, hora y fecha (F5).
- Ajuste de línea, zoom (10–500 %), fuente para toda la app.
- Barra de estado: línea y columna, caracteres, zoom, final de línea y codificación.
- Barra de formato: estilo (texto o títulos), negrita, cursiva, tachado, listas con viñetas
  y numeradas, enlace y limpiar formato. Las listas continúan solas al pulsar Return.
- Vista «Formateado» (por defecto): oculta las marcas de Markdown y deja solo el texto con
  estilo; en la línea del cursor se ven para editar sin ir a ciegas. Ver › Mostrar marcas
  de formato (⇧⌘M) las muestra en todo el documento.
- Sin sustituciones automáticas: ni comillas tipográficas, ni guiones, ni autocorrección.

## Atajos

| Atajo | Acción |
|---|---|
| ⌘, | Ajustes |
| ⌘N / ⌘T | Pestaña nueva |
| ⇧⌘N | Ventana nueva |
| ⌘O / ⌘S / ⇧⌘S | Abrir / Guardar / Guardar como |
| ⌘W | Cerrar pestaña |
| ⌘F / ⌥⌘F | Buscar / Reemplazar |
| ⌘G / ⇧⌘G | Buscar siguiente / anterior |
| ⌘L | Ir a la línea |
| F5 | Insertar hora y fecha |
| ⌘+ / ⌘- / ⌘0 | Acercar / Alejar / Restaurar zoom |
| ⌘B / ⌘I / ⇧⌘X | Negrita / Cursiva / Tachado |
| ⇧⌘8 / ⇧⌘7 | Lista con viñetas / numerada |
| ⌥⌘0 … ⌥⌘3 | Texto / Título 1 … Título 3 |
| ⌘K | Enlace |
| ⌘\ | Limpiar formato |
| ⇧⌘M | Mostrar u ocultar las marcas de formato |
| ⌃⇥ / ⌃⇧⇥ | Pestaña siguiente / anterior |

## Requisitos

- macOS 14 o posterior, con Apple Silicon o Intel.
- Para compilar: Rust (la versión fijada en `rust-toolchain.toml`).

## Instalar

```bash
./scripts/install.sh       # compila e instala /Applications/winpad.app, y la abre
./scripts/uninstall.sh     # la cierra y borra la app y su contenedor (no tus documentos)
./scripts/dmg.sh           # genera target/winpad-<versión>.dmg (+ .sha256)
```

Con el `.dmg`: ábrelo y arrastra winpad a Aplicaciones. Como no está firmado por Apple
(firma ad-hoc, sin notarizar), macOS lo bloquea la primera vez: ve a Ajustes del Sistema ›
Privacidad y seguridad y pulsa «Abrir igualmente». No desactives Gatekeeper ni quites la
cuarentena.

### Desde una release de GitHub

Descarga el `.dmg` desde Releases y compruébalo antes de abrirlo (con `gh` autenticado):

```bash
VERSION=0.1.0
gh release download "v$VERSION" --repo jehicoob/winpad --pattern 'winpad-*.dmg*' --dir ~/Downloads
cd ~/Downloads
shasum -a 256 -c "winpad-$VERSION.dmg.sha256"
gh attestation verify "winpad-$VERSION.dmg" --repo jehicoob/winpad \
  --signer-workflow jehicoob/winpad/.github/workflows/release.yml \
  --source-ref "refs/tags/v$VERSION"
```

El `.sha256` detecta un archivo dañado; la atestación prueba el origen. Si alguna falla, o
si macOS dice que la app «está dañada», **no la abras ni quites la cuarentena**: vuelve a
descargarla.

### Desinstalar por completo

1. Sal de winpad (⌘Q).
2. Borra `winpad.app` de Aplicaciones.
3. Borra su contenedor: `~/Library/Containers/io.github.jehicoob.winpad/` (preferencias y
   estado de ventanas).

Con el código, `./scripts/uninstall.sh` hace los tres pasos. Tus documentos no se tocan.

## Desarrollo

```bash
cargo test                 # tests del núcleo (codificaciones, finales de línea, Markdown…)
cargo clippy --all-targets -- -D warnings
./scripts/selftest.sh      # prueba la app real en un paquete aparte (abre ventanas)
./scripts/bundle.sh        # empaqueta target/winpad.app (sandbox + hardened runtime)
open target/winpad.app
```

Firma: ad-hoc por defecto; `WINPAD_SIGN_IDENTITY=<identidad>` usa una de tus llaveros.

## Estructura

```text
crates/
├── winpad-core/          # Lógica pura, sin macOS, con tests
│   └── src/
│       ├── encoding.rs   # Detectar y convertir codificaciones (sin pérdidas)
│       ├── line_ending.rs# CRLF / LF / CR
│       ├── document.rs   # Bytes ⇄ texto del editor
│       ├── draft.rs      # Copias de recuperación
│       ├── markdown.rs   # Barra de formato, listas y resaltado
│       ├── lang.rs       # Idioma
│       └── lines.rs      # Líneas y columnas (UTF-16, como AppKit), al día con cada edición
└── winpad-app/           # Interfaz de AppKit
    └── src/
        ├── main.rs        # Arranque
        ├── app_delegate.rs# Ciclo de vida, ventana nueva, enlaces de ayuda
        ├── controller.rs  # Salir sin perder lo no guardado
        ├── drafts.rs      # Escribir y devolver las copias de recuperación
        ├── document.rs    # NSDocument: abrir, guardar, acciones de menú
        ├── editor.rs      # Ventana, editor de texto y barra de estado
        ├── toolbar.rs     # Barra de formato
        ├── highlight.rs   # Resaltado de Markdown (solo presentación)
        ├── menu.rs        # Barra de menús
        ├── preferences.rs # Ventana de ajustes
        ├── settings.rs    # Ajustes guardados
        ├── strings.rs     # Textos en español e inglés
        └── selftest.rs    # Prueba desde dentro (solo con la feature `selftest`)
assets/                   # Info.plist, permisos del sandbox, icono
scripts/                  # Empaquetar, instalar, desinstalar, .dmg
.github/workflows/        # CI y publicación
```

## Seguridad

Sandbox de macOS sin red, hardened runtime, solo APIs públicas, sin telemetría, acciones
de GitHub fijadas por SHA, `cargo audit` en cada cambio, releases inmutables con
atestación de procedencia. Detalles y cómo informar de una vulnerabilidad:
[SECURITY.md](SECURITY.md).

## Licencia

Doble licencia, a tu elección: [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE).
