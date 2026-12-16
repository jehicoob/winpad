# winpad — decisiones de diseño

**Estado:** dirección inicial decidida con el usuario el 2026-12-15 (bloc de notas estilo
Windows, con pestañas en la v0.1 y la barra de formato del Bloc de notas de Windows 11).

## Principios

- **Comportamiento de Windows, aspecto de macOS.** Se replica cómo funciona el Bloc de notas
  (pestañas, F5, barra de estado, codificaciones, barra de formato), con controles nativos
  de AppKit. No se copian iconos, nombre ni marca de Microsoft.
- **Texto plano ante todo.** Lo que se ve es lo que se guarda. El formato es Markdown con
  marcas visibles (atenuadas), nunca atributos ocultos.
- **Interfaz en español**; código e identificadores en inglés.

## Ventana

- Pestañas nativas (`NSWindow.tabbingMode = preferred`).
- Barra de formato (`NSToolbar`, estilo unificado, solo iconos SF Symbols): Estilo (menú:
  Texto, Título 1–3), Negrita, Cursiva, Tachado, Lista con viñetas, Lista numerada,
  Enlace, Limpiar formato. Se oculta con Ver › Formato Markdown.
- Editor: fuente monoespaciada del sistema a 13 pt (100 %), márgenes 6 × 8 pt, sin
  sustituciones automáticas ni corrector continuo.
- Barra de estado de 24 pt: a la izquierda «Lín. N, col. N · N caracteres»; a la derecha
  «zoom · final de línea · codificación».

## Resaltado de Markdown

| Elemento | Presentación |
|---|---|
| Título 1 / 2 / 3 | Negrita, × 1,6 / 1,35 / 1,15 |
| Negrita / Cursiva | Rasgo de la fuente |
| Tachado | Línea de tachado |
| Enlace | Color de enlace del sistema, subrayado |
| Marcas (`**`, `#`, `[`, `](…)`) | Ocultas (sin ancho) salvo en la línea del cursor; con «Mostrar marcas», color terciario |
| Viñetas y números de lista | Siempre visibles, color terciario |

## Atajos

Los del Bloc de notas con ⌘ en lugar de Ctrl (⌘B, ⌘I, ⌘K, ⌘L, F5…). Para listas y
estilos, la convención de los editores de documentos en Mac: ⇧⌘8 / ⇧⌘7, ⌥⌘0–3.

## Icono

Hoja con la esquina doblada y renglones en bronce `#a08672` sobre fondo oscuro, de la misma
familia que winswitch. Fuente: `assets/icon/winpad.svg`.
