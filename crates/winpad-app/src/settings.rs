//! Preferencias globales de la app (ajuste de línea y barra de
//! estado valen para todas las pestañas). Se guardan con `NSUserDefaults`, dentro del
//! contenedor del sandbox.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, NSUserDefaults};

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
/// línea del cursor: vista «Formateado»).
pub fn show_marks() -> bool {
    defaults().boolForKey(&NSString::from_str(SHOW_MARKS))
}

pub fn set_show_marks(on: bool) {
    defaults().setBool_forKey(on, &NSString::from_str(SHOW_MARKS));
}

const LANGUAGE: &str = "language";
/// Clave estándar de macOS: idiomas preferidos, aquí solo para winpad.
const APPLE_LANGUAGES: &str = "AppleLanguages";

/// Idioma elegido (`es`, `en`) o `None` para seguir al sistema.
pub fn language() -> Option<String> {
    let code = defaults().stringForKey(&NSString::from_str(LANGUAGE))?;
    Some(code.to_string())
}

/// Vale desde el próximo arranque: macOS elige el idioma de una app al abrirla.
pub fn set_language(code: Option<&str>) {
    let (own, system) = (
        NSString::from_str(LANGUAGE),
        NSString::from_str(APPLE_LANGUAGES),
    );
    let Some(code) = code else {
        defaults().removeObjectForKey(&own);
        defaults().removeObjectForKey(&system);
        return;
    };
    let code = NSString::from_str(code);
    let list = NSArray::from_slice(&[&*code]);
    // SAFETY: NSString y NSArray de NSString son valores admitidos por NSUserDefaults.
    unsafe {
        defaults().setObject_forKey(Some(&code), &own);
        defaults().setObject_forKey(Some(&list), &system);
    }
}

/// Apariencia de la app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    System,
    Light,
    Dark,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::System, Theme::Light, Theme::Dark];

    fn key(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

const THEME: &str = "theme";

pub fn theme() -> Theme {
    let saved = defaults()
        .stringForKey(&NSString::from_str(THEME))
        .map(|key| key.to_string());
    Theme::ALL
        .into_iter()
        .find(|theme| saved.as_deref() == Some(theme.key()))
        .unwrap_or(Theme::System)
}

pub fn set_theme(theme: Theme) {
    let value = NSString::from_str(theme.key());
    // SAFETY: NSString es un valor admitido por NSUserDefaults.
    unsafe { defaults().setObject_forKey(Some(&value), &NSString::from_str(THEME)) };
}

/// Vuelve a la monoespaciada del sistema.
pub fn reset_font() {
    defaults().removeObjectForKey(&NSString::from_str(FONT_NAME));
    defaults().removeObjectForKey(&NSString::from_str(FONT_SIZE));
}

const INITIAL_ZOOM: &str = "initialZoom";
pub const INITIAL_ZOOMS: [u32; 6] = [75, 100, 125, 150, 175, 200];

/// Zoom de las pestañas nuevas y de «Restaurar zoom».
pub fn initial_zoom() -> u32 {
    let saved = defaults().integerForKey(&NSString::from_str(INITIAL_ZOOM));
    INITIAL_ZOOMS
        .into_iter()
        .find(|zoom| isize::try_from(*zoom) == Ok(saved))
        .unwrap_or(100)
}

pub fn set_initial_zoom(zoom: u32) {
    if let Ok(zoom) = isize::try_from(zoom) {
        defaults().setInteger_forKey(zoom, &NSString::from_str(INITIAL_ZOOM));
    }
}

const ASK_ON_QUIT: &str = "askOnQuit";
/// Clave estándar de macOS: restaurar las ventanas de esta app al volver a abrirla, aunque
/// el ajuste general del sistema sea cerrarlas.
const KEEPS_WINDOWS: &str = "NSQuitAlwaysKeepsWindows";

/// Recuperar las pestañas de la última vez, incluido lo no guardado (por defecto, sí).
pub fn restore_session() -> bool {
    !defaults().boolForKey(&NSString::from_str(ASK_ON_QUIT))
}

pub fn set_restore_session(on: bool) {
    defaults().setBool_forKey(!on, &NSString::from_str(ASK_ON_QUIT));
    sync_window_restoration();
}

/// Traslada el ajuste a la clave de macOS; se llama también al arrancar.
pub fn sync_window_restoration() {
    defaults().setBool_forKey(restore_session(), &NSString::from_str(KEEPS_WINDOWS));
}
