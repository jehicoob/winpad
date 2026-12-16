//! Preferencias globales de la app (como en el Bloc de notas: ajuste de línea y barra de
//! estado valen para todas las pestañas). Se guardan con `NSUserDefaults`, dentro del
//! contenedor del sandbox.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSUserDefaults};

const WORD_WRAP: &str = "wordWrap";
const STATUS_BAR: &str = "showStatusBar";

fn defaults() -> Retained<NSUserDefaults> {
    NSUserDefaults::standardUserDefaults()
}

/// Valores por defecto: ajuste de línea y barra de estado activados.
pub fn register_defaults() {
    let keys = [
        NSString::from_str(WORD_WRAP),
        NSString::from_str(STATUS_BAR),
    ];
    let yes = NSNumber::new_bool(true);
    let values: [&AnyObject; 2] = [yes.as_ref(), yes.as_ref()];
    let key_refs: [&NSString; 2] = [&keys[0], &keys[1]];
    let dict = NSDictionary::from_slices(&key_refs, &values);
    // SAFETY: claves NSString y valores NSNumber, tipos admitidos por NSUserDefaults.
    unsafe { defaults().registerDefaults(&dict) };
}

pub fn word_wrap() -> bool {
    defaults().boolForKey(&NSString::from_str(WORD_WRAP))
}

pub fn set_word_wrap(on: bool) {
    defaults().setBool_forKey(on, &NSString::from_str(WORD_WRAP));
}

pub fn status_bar() -> bool {
    defaults().boolForKey(&NSString::from_str(STATUS_BAR))
}

pub fn set_status_bar(on: bool) {
    defaults().setBool_forKey(on, &NSString::from_str(STATUS_BAR));
}

const MARKDOWN: &str = "markdownFormatting";
const FONT_NAME: &str = "fontName";
const FONT_SIZE: &str = "fontSize";

/// Formato Markdown: barra de formato, resaltado y continuación de listas.
pub fn markdown() -> bool {
    // Por defecto activado (si la clave no existe, `objectForKey` es nil).
    let key = NSString::from_str(MARKDOWN);
    defaults().objectForKey(&key).is_none() || defaults().boolForKey(&key)
}

pub fn set_markdown(on: bool) {
    defaults().setBool_forKey(on, &NSString::from_str(MARKDOWN));
}

/// Fuente elegida en el panel de fuentes (nombre PostScript y tamaño al 100 %).
pub fn font() -> Option<(String, f64)> {
    let name = defaults().stringForKey(&NSString::from_str(FONT_NAME))?;
    let size = defaults().doubleForKey(&NSString::from_str(FONT_SIZE));
    (size > 0.0).then(|| (name.to_string(), size))
}

pub fn set_font(name: &str, size: f64) {
    let name = NSString::from_str(name);
    // SAFETY: NSString es un valor admitido por NSUserDefaults.
    unsafe { defaults().setObject_forKey(Some(&name), &NSString::from_str(FONT_NAME)) };
    defaults().setDouble_forKey(size, &NSString::from_str(FONT_SIZE));
}

const SHOW_MARKS: &str = "showFormattingMarks";

/// Mostrar las marcas de Markdown en todo el documento (por defecto, ocultas salvo en la
/// línea del cursor, como la vista «Formateado» del Bloc de notas de Windows).
pub fn show_marks() -> bool {
    defaults().boolForKey(&NSString::from_str(SHOW_MARKS))
}

pub fn set_show_marks(on: bool) {
    defaults().setBool_forKey(on, &NSString::from_str(SHOW_MARKS));
}
