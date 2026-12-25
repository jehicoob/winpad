# Seguridad

winpad abre y guarda tus archivos, así que su prioridad es no hacer nada más:

- **Sandbox de macOS** con solo dos permisos: los archivos que eliges tú e imprimir
  ([`assets/winpad.entitlements`](assets/winpad.entitlements)). Sin red.
- **Copias de recuperación** de lo no guardado, sin cifrar, solo dentro del contenedor de
  winpad y hasta que guardas o descartas. Se pueden desactivar en Ajustes; aun así, mientras
  winpad está abierto hay una copia por si el Mac se apaga.
- **Sin telemetría**, analítica ni actualizaciones automáticas.
- **Solo APIs públicas** de Apple.
- **Hardened runtime** en todas las firmas (la CI lo comprueba, junto con el sandbox y la
  ausencia de permisos de red).
- **Sin pérdidas silenciosas**: winpad no guarda un archivo si la codificación elegida no
  puede representar todo el texto.
- **Cadena de suministro**: acciones de GitHub fijadas por SHA, `cargo audit` en cada
  cambio, toolchain fijada, build de la release sin caché, el job que publica no ejecuta
  código del proyecto, releases inmutables y certificado de procedencia de cada `.dmg`.

## Verificar una descarga

```bash
shasum -a 256 -c winpad-<versión>.dmg.sha256
gh attestation verify winpad-<versión>.dmg --repo jehicoob/winpad \
  --signer-workflow jehicoob/winpad/.github/workflows/release.yml \
  --source-ref refs/tags/v<versión>
```

El `.sha256` solo detecta un archivo dañado; la atestación prueba el origen. Si alguna
falla, no abras el archivo. Si macOS dice que la app «está dañada», tampoco: no quites la
cuarentena; vuelve a descargarla y verifícala.

## Versiones con soporte

Solo la última release publicada recibe correcciones de seguridad.

## Informar de una vulnerabilidad

No abras un issue público. Usa **Report a vulnerability** en la pestaña Security del
repositorio (aviso privado de GitHub) con los pasos para reproducirla y la versión de
macOS.
