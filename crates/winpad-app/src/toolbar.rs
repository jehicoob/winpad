//! Barra de formato, como la del Bloc de notas de Windows 11: estilo de párrafo, negrita,
//! cursiva, tachado, listas, enlace y limpiar formato. Cada botón envía una acción por la
//! cadena de respuesta; las atiende el documento.

use objc2::rc::Retained;
use std::ffi::CStr;

use objc2::runtime::Sel;
use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{NSImage, NSMenu, NSMenuItem, NSMenuToolbarItem, NSToolbarItem};
use objc2_foundation::{NSArray, NSString};

/// (identificador, etiqueta, símbolo SF, acción). El estilo de párrafo va aparte (menú).
const BUTTONS: [(&str, &str, &str, &CStr); 7] = [
    ("bold", "Negrita", "bold", c"toggleBold:"),
    ("italic", "Cursiva", "italic", c"toggleItalic:"),
    (
        "strikethrough",
        "Tachado",
        "strikethrough",
        c"toggleStrikethrough:",
    ),
    (
        "bullets",
        "Lista con viñetas",
        "list.bullet",
        c"toggleBulletList:",
    ),
    (
        "numbers",
        "Lista numerada",
        "list.number",
        c"toggleNumberedList:",
    ),
    ("link", "Enlace", "link", c"insertLink:"),
    ("clear", "Limpiar formato", "eraser", c"clearFormatting:"),
];
const STYLE: &str = "style";
pub const IDENTIFIER: &str = "io.github.jehicoob.winpad.formatting";

/// Estilos de párrafo: (etiqueta, etiqueta del menú = nivel de título; 0 = texto normal).
pub const PARAGRAPH_STYLES: [(&str, isize); 4] = [
    ("Texto", 0),
    ("Título 1", 1),
    ("Título 2", 2),
    ("Título 3", 3),
];

pub fn identifiers() -> Retained<NSArray<NSString>> {
    let mut ids = vec![NSString::from_str(STYLE)];
    ids.extend(BUTTONS.iter().map(|(id, ..)| NSString::from_str(id)));
    NSArray::from_retained_slice(&ids)
}

pub fn make_item(identifier: &NSString, mtm: MainThreadMarker) -> Option<Retained<NSToolbarItem>> {
    let id = identifier.to_string();
    if id == STYLE {
        let item =
            NSMenuToolbarItem::initWithItemIdentifier(NSMenuToolbarItem::alloc(mtm), identifier);
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str("Estilo"));
        for (title, level) in PARAGRAPH_STYLES {
            // SAFETY: la acción la atiende el documento por la cadena de respuesta.
            let entry = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm),
                    &NSString::from_str(title),
                    Some(sel!(setParagraphStyle:)),
                    &NSString::new(),
                )
            };
            entry.setTag(level);
            menu.addItem(&entry);
        }
        item.setMenu(&menu);
        item.setShowsIndicator(true);
        configure(&item, "Estilo", "textformat.size");
        return Some(Retained::into_super(item));
    }
    let (_, label, symbol, action) = BUTTONS.iter().find(|(button, ..)| *button == id)?;
    let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(mtm), identifier);
    configure(&item, label, symbol);
    // SAFETY: acción por la cadena de respuesta (destino nil).
    unsafe { item.setAction(Some(Sel::register(action))) };
    Some(item)
}

fn configure(item: &NSToolbarItem, label: &str, symbol: &str) {
    let label = NSString::from_str(label);
    item.setLabel(&label);
    item.setPaletteLabel(&label);
    item.setToolTip(Some(&label));
    item.setImage(
        NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(symbol),
            Some(&label),
        )
        .as_deref(),
    );
}
