//! Barra de menús, en español y con los atajos del Bloc de notas adaptados a macOS.

use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::NSString;
use winpad_core::{Encoding, LineEnding};

use crate::toolbar;

/// Tecla de función F5 en los equivalentes de teclado de AppKit (`NSF5FunctionKey`).
const F5: char = '\u{F708}';

struct Builder {
    menu: Retained<NSMenu>,
    mtm: MainThreadMarker,
}

impl Builder {
    fn new(title: &str, mtm: MainThreadMarker) -> Self {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(title));
        Self { menu, mtm }
    }

    /// Añade una acción. `key` vacío: sin atajo. `modifiers`: además de ⌘ si `command`.
    fn item(
        &self,
        title: &str,
        action: Option<Sel>,
        key: &str,
        modifiers: NSEventModifierFlags,
    ) -> Retained<NSMenuItem> {
        // SAFETY: el selector se valida por la cadena de respuesta al usar el menú.
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm),
                &NSString::from_str(title),
                action,
                &NSString::from_str(key),
            )
        };
        item.setKeyEquivalentModifierMask(modifiers);
        self.menu.addItem(&item);
        item
    }

    fn cmd(&self, title: &str, action: Sel, key: &str) -> Retained<NSMenuItem> {
        self.item(title, Some(action), key, NSEventModifierFlags::Command)
    }

    fn separator(&self) {
        self.menu.addItem(&NSMenuItem::separatorItem(self.mtm));
    }

    fn submenu(&self, title: &str, submenu: &NSMenu) {
        let item = self.item(title, None, "", NSEventModifierFlags::empty());
        item.setSubmenu(Some(submenu));
    }
}

pub fn install(app: &NSApplication, mtm: MainThreadMarker) {
    let bar = Builder::new("", mtm);
    let none = NSEventModifierFlags::empty();
    let cmd = NSEventModifierFlags::Command;
    let shift_cmd = cmd | NSEventModifierFlags::Shift;
    let opt_cmd = cmd | NSEventModifierFlags::Option;
    let ctrl_cmd = cmd | NSEventModifierFlags::Control;
    let ctrl = NSEventModifierFlags::Control;

    // winpad
    let app_menu = Builder::new("winpad", mtm);
    app_menu.item(
        "Acerca de winpad",
        Some(sel!(orderFrontStandardAboutPanel:)),
        "",
        none,
    );
    app_menu.separator();
    let services = Builder::new("Servicios", mtm);
    app_menu.submenu("Servicios", &services.menu);
    app.setServicesMenu(Some(&services.menu));
    app_menu.separator();
    app_menu.cmd("Ocultar winpad", sel!(hide:), "h");
    app_menu.item(
        "Ocultar otros",
        Some(sel!(hideOtherApplications:)),
        "h",
        opt_cmd,
    );
    app_menu.item("Mostrar todo", Some(sel!(unhideAllApplications:)), "", none);
    app_menu.separator();
    app_menu.cmd("Salir de winpad", sel!(terminate:), "q");
    bar.submenu("winpad", &app_menu.menu);

    // Archivo
    let file = Builder::new("Archivo", mtm);
    file.cmd("Nueva pestaña", sel!(newDocument:), "n");
    file.cmd("Nueva pestaña", sel!(newWindowForTab:), "t")
        .setHidden(true);
    file.item("Nueva ventana", Some(sel!(newWindow:)), "n", shift_cmd);
    file.cmd("Abrir…", sel!(openDocument:), "o");
    file.separator();
    file.cmd("Cerrar pestaña", sel!(performClose:), "w");
    file.cmd("Guardar", sel!(saveDocument:), "s");
    file.item("Guardar como…", Some(sel!(saveDocumentAs:)), "s", shift_cmd);
    file.item(
        "Revertir a lo guardado",
        Some(sel!(revertDocumentToSaved:)),
        "",
        none,
    );
    file.separator();
    file.item(
        "Configurar página…",
        Some(sel!(runPageLayout:)),
        "p",
        shift_cmd,
    );
    file.cmd("Imprimir…", sel!(printDocument:), "p");
    bar.submenu("Archivo", &file.menu);

    // Edición
    let edit = Builder::new("Edición", mtm);
    edit.cmd("Deshacer", sel!(undo:), "z");
    edit.item("Rehacer", Some(sel!(redo:)), "z", shift_cmd);
    edit.separator();
    edit.cmd("Cortar", sel!(cut:), "x");
    edit.cmd("Copiar", sel!(copy:), "c");
    edit.cmd("Pegar", sel!(paste:), "v");
    edit.item("Eliminar", Some(sel!(delete:)), "", none);
    edit.separator();
    // Etiquetas de `performFindPanelAction:` (NSFindPanelAction).
    edit.cmd("Buscar…", sel!(performFindPanelAction:), "f")
        .setTag(1);
    edit.cmd("Buscar siguiente", sel!(performFindPanelAction:), "g")
        .setTag(2);
    edit.item(
        "Buscar anterior",
        Some(sel!(performFindPanelAction:)),
        "g",
        shift_cmd,
    )
    .setTag(3);
    edit.cmd(
        "Usar selección para buscar",
        sel!(performFindPanelAction:),
        "e",
    )
    .setTag(7);
    edit.item(
        "Reemplazar…",
        Some(sel!(performFindPanelAction:)),
        "f",
        opt_cmd,
    )
    .setTag(12);
    edit.cmd("Ir a la línea…", sel!(goToLine:), "l");
    edit.separator();
    edit.cmd("Seleccionar todo", sel!(selectAll:), "a");
    edit.item(
        "Hora y fecha",
        Some(sel!(insertDateTime:)),
        &F5.to_string(),
        none,
    );
    bar.submenu("Edición", &edit.menu);

    // Formato
    let format = Builder::new("Formato", mtm);
    // Formato Markdown, como la barra de formato del Bloc de notas de Windows 11.
    let styles = Builder::new("Estilo", mtm);
    for (title, level) in toolbar::PARAGRAPH_STYLES {
        let key = level.to_string();
        styles
            .item(title, Some(sel!(setParagraphStyle:)), &key, opt_cmd)
            .setTag(level);
    }
    format.submenu("Estilo", &styles.menu);
    format.cmd("Negrita", sel!(toggleBold:), "b");
    format.cmd("Cursiva", sel!(toggleItalic:), "i");
    format.item("Tachado", Some(sel!(toggleStrikethrough:)), "x", shift_cmd);
    format.item(
        "Lista con viñetas",
        Some(sel!(toggleBulletList:)),
        "8",
        shift_cmd,
    );
    format.item(
        "Lista numerada",
        Some(sel!(toggleNumberedList:)),
        "7",
        shift_cmd,
    );
    format.cmd("Enlace…", sel!(insertLink:), "k");
    format.cmd("Limpiar formato", sel!(clearFormatting:), "\\");
    format.separator();
    format.item("Ajuste de línea", Some(sel!(toggleWordWrap:)), "", none);
    format.item("Fuente…", Some(sel!(showFonts:)), "", none);
    format.separator();
    let encodings = Builder::new("Codificación", mtm);
    for encoding in Encoding::ALL {
        let item = encodings.item(encoding.label(), Some(sel!(setEncoding:)), "", none);
        item.setTag(encoding.index() as isize);
    }
    format.submenu("Codificación al guardar", &encodings.menu);
    let endings = Builder::new("Fin de línea", mtm);
    for ending in LineEnding::ALL {
        let item = endings.item(ending.label(), Some(sel!(setLineEnding:)), "", none);
        item.setTag(ending.index() as isize);
    }
    format.submenu("Fin de línea al guardar", &endings.menu);
    bar.submenu("Formato", &format.menu);

    // Ver
    let view = Builder::new("Ver", mtm);
    view.cmd("Acercar", sel!(zoomIn:), "+");
    view.cmd("Acercar", sel!(zoomIn:), "=").setHidden(true);
    view.cmd("Alejar", sel!(zoomOut:), "-");
    view.cmd("Restaurar zoom", sel!(resetZoom:), "0");
    view.separator();
    view.item("Formato Markdown", Some(sel!(toggleMarkdown:)), "", none);
    view.item(
        "Mostrar marcas de formato",
        Some(sel!(toggleFormattingMarks:)),
        "m",
        shift_cmd,
    );
    view.item("Barra de estado", Some(sel!(toggleStatusBar:)), "", none);
    view.item(
        "Mostrar barra de pestañas",
        Some(sel!(toggleTabBar:)),
        "",
        none,
    );
    view.item(
        "Mostrar todas las pestañas",
        Some(sel!(toggleTabOverview:)),
        "\\",
        shift_cmd,
    );
    view.separator();
    view.item(
        "Pantalla completa",
        Some(sel!(toggleFullScreen:)),
        "f",
        ctrl_cmd,
    );
    bar.submenu("Ver", &view.menu);

    // Ventana
    let window = Builder::new("Ventana", mtm);
    window.cmd("Minimizar", sel!(performMiniaturize:), "m");
    window.item("Zoom", Some(sel!(performZoom:)), "", none);
    window.separator();
    window.item("Pestaña siguiente", Some(sel!(selectNextTab:)), "\t", ctrl);
    window.item(
        "Pestaña anterior",
        Some(sel!(selectPreviousTab:)),
        "\t",
        ctrl | NSEventModifierFlags::Shift,
    );
    window.item(
        "Mover pestaña a una ventana nueva",
        Some(sel!(moveTabToNewWindow:)),
        "",
        none,
    );
    window.item(
        "Combinar todas las ventanas",
        Some(sel!(mergeAllWindows:)),
        "",
        none,
    );
    window.separator();
    window.item(
        "Traer todo al frente",
        Some(sel!(arrangeInFront:)),
        "",
        none,
    );
    app.setWindowsMenu(Some(&window.menu));
    bar.submenu("Ventana", &window.menu);

    // Ayuda
    let help = Builder::new("Ayuda", mtm);
    help.item(
        "Qué hace winpad en tu Mac",
        Some(sel!(openTransparency:)),
        "",
        none,
    );
    help.item("winpad en GitHub", Some(sel!(openRepository:)), "", none);
    app.setHelpMenu(Some(&help.menu));
    bar.submenu("Ayuda", &help.menu);

    app.setMainMenu(Some(&bar.menu));
}
