# winpad — decisiones de diseño

**Estado:** dirección inicial decidida con el usuario el 2026-12-15 (bloc de notas de texto
plano con pestañas en la v0.1 y barra de formato). El 2026-12-16 el usuario decidió no
mencionar productos ni marcas de terceros en ningún texto: winpad se explica por lo que hace.

## Principios

- **Un bloc de notas clásico, con aspecto de macOS.** Pestañas, F5, barra de estado,
  codificaciones y barra de formato, con controles nativos de AppKit. Sin iconos, nombres
  ni marcas de terceros, ni menciones a otros productos.
- **Texto plano ante todo.** Lo que se ve es lo que se guarda. El formato es Markdown con
  marcas visibles (atenuadas), nunca atributos ocultos.
- **Interfaz en español e inglés** (2026-12-25): el idioma lo elige macOS o la ventana de
  ajustes, y vale desde el arranque para que menús y diálogos del sistema coincidan.
- **Nada sin guardar se pierde** (2026-12-25): al salir no pregunta, conserva. Los archivos solo
  cambian al guardar.

## Ventana

- Pestañas nativas (`NSWindow.tabbingMode = preferred`).
- Barra de formato (`NSToolbar`, estilo unificado, solo iconos SF Symbols): Estilo (menú:
  Texto, Título 1–3), Negrita, Cursiva, Tachado, Lista con viñetas, Lista numerada,
  Enlace, Limpiar formato. Se oculta con Ver › Formato Markdown.
- Editor: fuente monoespaciada del sistema a 13 pt (100 %), márgenes 6 × 8 pt, sin
  sustituciones automáticas ni corrector continuo.
- Barra de estado de 24 pt: a la izquierda «Lín. N, col. N · N caracteres»; a la derecha
  «zoom · final de línea · codificación».

## Ajustes (⌘,)

Una sola ventana con controles nativos, sin pestañas ni botón de guardar: idioma, apariencia,
fuente, zoom inicial, opciones del editor y qué se recupera al abrir. Los cambios se ven al
momento, salvo el idioma. No hay ajuste de tamaño máximo: por encima de 200 MB se pregunta.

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

Los habituales en Mac (⌘B, ⌘I, ⌘K, ⌘L…) y F5 para la hora. Para listas y estilos, la
convención de los editores de documentos en Mac: ⇧⌘8 / ⇧⌘7, ⌥⌘0–3.

## Icono

Hoja con la esquina doblada y renglones en bronce `#a08672` sobre fondo oscuro, de la misma
familia que winswitch. Fuente: `assets/icon/winpad.svg`.
