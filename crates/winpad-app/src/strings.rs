//! Textos de la interfaz en español e inglés, uno al lado del otro: al añadir uno, el
//! compilador obliga a escribir los dos.

use std::sync::OnceLock;

use objc2_foundation::NSBundle;
use winpad_core::Lang;

static LANG: OnceLock<Lang> = OnceLock::new();

/// Idioma de esta sesión. Lo elige macOS entre los de `Info.plist` según tus idiomas o el
/// que fijes en Ajustes: así los menús de winpad y los diálogos del sistema coinciden.
pub fn lang() -> Lang {
    *LANG.get_or_init(|| {
        let preferred = NSBundle::mainBundle().preferredLocalizations();
        Lang::from_code(
            &preferred
                .firstObject()
                .map(|code| code.to_string())
                .unwrap_or_default(),
        )
    })
}

macro_rules! strings {
    ($($name:ident: $es:literal, $en:literal;)*) => {
        $(pub fn $name() -> &'static str {
            match lang() {
                Lang::Es => $es,
                Lang::En => $en,
            }
        })*
    };
}

strings! {
    // Menú winpad
    about: "Acerca de winpad", "About winpad";
    settings: "Ajustes…", "Settings…";
    services: "Servicios", "Services";
    hide_app: "Ocultar winpad", "Hide winpad";
    hide_others: "Ocultar otros", "Hide Others";
    show_all: "Mostrar todo", "Show All";
    quit: "Salir de winpad", "Quit winpad";

    // Archivo
    file: "Archivo", "File";
    new_tab: "Nueva pestaña", "New Tab";
    new_window: "Nueva ventana", "New Window";
    open: "Abrir…", "Open…";
    open_recent: "Abrir reciente", "Open Recent";
    clear_menu: "Vaciar menú", "Clear Menu";
    reopen_with_encoding: "Reabrir con codificación", "Reopen with Encoding";
    close_tab: "Cerrar pestaña", "Close Tab";
    save: "Guardar", "Save";
    save_as: "Guardar como…", "Save As…";
    revert: "Revertir a lo guardado", "Revert to Saved";
    page_setup: "Configurar página…", "Page Setup…";
    print: "Imprimir…", "Print…";

    // Edición
    edit: "Edición", "Edit";
    undo: "Deshacer", "Undo";
    redo: "Rehacer", "Redo";
    cut: "Cortar", "Cut";
    copy: "Copiar", "Copy";
    paste: "Pegar", "Paste";
    delete: "Eliminar", "Delete";
    find: "Buscar…", "Find…";
    find_next: "Buscar siguiente", "Find Next";
    find_previous: "Buscar anterior", "Find Previous";
    use_selection_for_find: "Usar selección para buscar", "Use Selection for Find";
    replace: "Reemplazar…", "Replace…";
    go_to_line_menu: "Ir a la línea…", "Go to Line…";
    select_all: "Seleccionar todo", "Select All";
    time_and_date: "Hora y fecha", "Time and Date";

    // Formato
    format: "Formato", "Format";
    style: "Estilo", "Style";
    body_text: "Texto", "Body Text";
    heading_1: "Título 1", "Heading 1";
    heading_2: "Título 2", "Heading 2";
    heading_3: "Título 3", "Heading 3";
    bold: "Negrita", "Bold";
    italic: "Cursiva", "Italic";
    strikethrough: "Tachado", "Strikethrough";
    bulleted_list: "Lista con viñetas", "Bulleted List";
    numbered_list: "Lista numerada", "Numbered List";
    link: "Enlace", "Link";
    link_menu: "Enlace…", "Link…";
    clear_formatting: "Limpiar formato", "Clear Formatting";
    word_wrap: "Ajuste de línea", "Word Wrap";
    font_menu: "Fuente…", "Font…";
    encoding_on_save: "Codificación al guardar", "Encoding When Saving";
    line_ending_on_save: "Fin de línea al guardar", "Line Ending When Saving";

    // Ver
    view: "Ver", "View";
    zoom_in: "Acercar", "Zoom In";
    zoom_out: "Alejar", "Zoom Out";
    reset_zoom: "Restaurar zoom", "Reset Zoom";
    markdown_formatting: "Formato Markdown", "Markdown Formatting";
    show_marks: "Mostrar marcas de formato", "Show Formatting Marks";
    status_bar: "Barra de estado", "Status Bar";
    show_tab_bar: "Mostrar barra de pestañas", "Show Tab Bar";
    show_all_tabs: "Mostrar todas las pestañas", "Show All Tabs";
    full_screen: "Pantalla completa", "Full Screen";

    // Ventana
    window: "Ventana", "Window";
    minimize: "Minimizar", "Minimize";
    zoom_window: "Zoom", "Zoom";
    next_tab: "Pestaña siguiente", "Next Tab";
    previous_tab: "Pestaña anterior", "Previous Tab";
    move_tab: "Mover pestaña a una ventana nueva", "Move Tab to New Window";
    merge_windows: "Combinar todas las ventanas", "Merge All Windows";
    bring_all_to_front: "Traer todo al frente", "Bring All to Front";

    // Ayuda
    help: "Ayuda", "Help";
    transparency: "Qué hace winpad en tu Mac", "What winpad Does on Your Mac";
    github: "winpad en GitHub", "winpad on GitHub";

    // Ajustes
    settings_title: "Ajustes", "Settings";
    language: "Idioma:", "Language:";
    language_system: "El del sistema", "System default";
    language_note: "Se aplica al volver a abrir winpad.", "Takes effect the next time you open winpad.";
    appearance: "Apariencia:", "Appearance:";
    appearance_system: "Igual que el sistema", "Same as system";
    appearance_light: "Clara", "Light";
    appearance_dark: "Oscura", "Dark";
    font: "Fuente:", "Font:";
    font_system: "Monoespaciada del sistema", "System monospaced";
    change_font: "Cambiar…", "Change…";
    reset_font: "Restablecer", "Reset";
    initial_zoom: "Zoom inicial:", "Initial zoom:";
    editor: "Editor:", "Editor:";
    on_open: "Al abrir:", "On open:";
    restore_tabs: "Recuperar las pestañas de la última vez", "Restore the tabs from last time";
    restore_note: "También lo que no guardaste. Al salir, winpad no te preguntará.",
        "Unsaved notes too. winpad won’t ask when you quit.";

    // Mensajes
    cancel: "Cancelar", "Cancel";
    check_before_saving: "Revisa este archivo antes de guardarlo", "Check this file before saving it";
    changed_outside: "Son tus cambios sin guardar, pero el archivo ha cambiado después fuera de winpad. Guardar sustituirá esa otra versión.",
        "These are your unsaved changes, but the file has since been changed outside winpad. Saving will replace that other version.";
    looks_binary: "Parece un archivo binario, no de texto. Guardarlo desde winpad puede dañarlo.",
        "This looks like a binary file, not text. Saving it from winpad may damage it.";
    encode_suggestion: "El archivo no se ha modificado. Elige otra codificación en Formato › Codificación al guardar (por ejemplo, UTF-8) y vuelve a guardar.",
        "The file has not been changed. Choose another encoding in Format › Encoding When Saving (for example, UTF-8) and save again.";
    nothing_to_print: "No hay nada que imprimir.", "There is nothing to print.";
    nothing_to_print_hint: "Abre o escribe un documento.", "Open or write a document.";
    large_file_info: "Puede tardar en abrirse e ir más lento. Se mostrará sin formato Markdown.",
        "It may take a while to open and feel slower. It will be shown without Markdown formatting.";
    open_anyway: "Abrir", "Open";
    discard_changes: "¿Descartar los cambios sin guardar?", "Discard unsaved changes?";
    discard_changes_info: "Reabrir con otra codificación vuelve a leer el archivo del disco.",
        "Reopening with another encoding reads the file from disk again.";
    discard_and_reopen: "Descartar y reabrir", "Discard and Reopen";
    go_to_line: "Ir a la línea", "Go to Line";
    go: "Ir", "Go";
    no_such_line: "Esa línea no existe", "That line does not exist";
}

/// Texto con datos: elige la variante del idioma activo.
fn pick(es: String, en: String) -> String {
    match lang() {
        Lang::Es => es,
        Lang::En => en,
    }
}

pub fn lossy(encoding: &str) -> String {
    pick(
        format!(
            "Contiene bytes que no son válidos en {encoding}: se muestran como «\u{FFFD}» y se perderán si lo guardas."
        ),
        format!(
            "It contains bytes that are not valid in {encoding}: they are shown as “\u{FFFD}” and will be lost if you save it."
        ),
    )
}

pub fn mixed_line_endings(ending: &str) -> String {
    pick(
        format!("Tiene finales de línea mezclados: al guardarlo, todos pasarán a {ending}."),
        format!("It has mixed line endings: when you save it, they will all become {ending}."),
    )
}

pub fn large_file(megabytes: usize) -> String {
    pick(
        format!("Este archivo ocupa {megabytes} MB. ¿Abrirlo?"),
        format!("This file is {megabytes} MB. Open it?"),
    )
}

pub fn status(line: usize, col: usize, characters: usize) -> String {
    pick(
        format!("Lín. {line}, col. {col}   ·   {characters} caracteres"),
        format!("Ln {line}, Col {col}   ·   {characters} characters"),
    )
}

pub fn line_number(lines: usize) -> String {
    pick(
        format!("Número de línea (1–{lines}):"),
        format!("Line number (1–{lines}):"),
    )
}

pub fn line_total(lines: usize) -> String {
    pick(
        format!("El documento tiene {lines} líneas."),
        format!("The document has {lines} lines."),
    )
}
