//! Prueba de la app real desde dentro, sin permisos de Accesibilidad: abre documentos,
//! escribe, sale y comprueba qué se recupera. La lanza `scripts/selftest.sh` sobre un
//! paquete con otro identificador; las releases no llevan este código.
//!
//! Los archivos de prueba y las capturas van a la carpeta temporal del contenedor.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSBitmapImageFileType, NSBitmapImageRep, NSDeviceRGBColorSpace, NSDocument,
    NSDocumentChangeType, NSDocumentController, NSMenu, NSMenuItem, NSTextInputClient, NSTextView,
    NSWindow,
};
use objc2_foundation::{
    NSDate, NSDictionary, NSRange, NSRunLoop, NSRunLoopCommonModes, NSSize, NSString, NSTimer,
    NSURL,
};

use crate::app_delegate::AppDelegate;
use crate::settings::{self, Theme};
use crate::{drafts, preferences, strings};
use winpad_core::lang::Lang;

const CRLF_FILE: &str = "lista.txt";
const CRLF_TEXT: &str = "uno\r\ndos\r\n";
const DRAFT: &str = "# Nota sin guardar\n\n- **pan**\n- cafe";

pub fn schedule(mtm: MainThreadMarker) {
    let phase = std::env::var("WINPAD_SELFTEST").unwrap_or_default();
    // Un fallo cuenta como error y sale con normalidad: si no, macOS lo toma por un cierre
    // inesperado y la pasada siguiente empieza preguntando si restaura las ventanas.
    std::panic::set_hook(Box::new(|info| {
        println!("FALLA {info}");
        std::process::exit(1);
    }));
    after(1.5, move || match phase.as_str() {
        // Con las ventanas anteriores ignoradas, salir deja la sesión vacía.
        "clean" => {
            for document in documents(mtm) {
                document.updateChangeCount(NSDocumentChangeType::ChangeCleared);
            }
            drafts::save_all(mtm);
            check("empieza sin copias anteriores", draft_count() == 0);
            NSApplication::sharedApplication(mtm).terminate(None);
        }
        "write" => write(mtm),
        // macOS no reabre nada: el texto no puede perderse.
        "orphan" => {
            let texts: Vec<String> = documents(mtm).iter().map(|d| text(d)).collect();
            check(
                "sin sus ventanas, las copias salen como notas nuevas",
                texts.iter().any(|t| t == DRAFT) && texts.iter().any(|t| t == "cero\nuno\ndos\n"),
            );
            std::process::exit(0);
        }
        "restore" => restore(mtm),
        "large" => large(mtm),
        "demo" => demo(mtm),
        _ => {}
    });
}

fn after(seconds: f64, run: impl Fn() + 'static) {
    let block = RcBlock::new(move |_: std::ptr::NonNull<NSTimer>| run());
    // SAFETY: el bloque se ejecuta en el hilo principal, el mismo que lo crea.
    unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(seconds, false, &block);
        // También durante una alerta modal.
        NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
    }
}

fn spin(seconds: f64) {
    NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(seconds));
}

fn check(name: &str, ok: bool) {
    println!("{} {name}", if ok { "OK  " } else { "FALLA" });
}

fn folder() -> PathBuf {
    std::env::temp_dir()
}

fn draft_count() -> usize {
    let folder =
        std::env::home_dir().map(|home| home.join("Library/Application Support/winpad/Drafts"));
    folder
        .and_then(|folder| std::fs::read_dir(folder).ok())
        .map_or(0, |entries| entries.count())
}

fn documents(mtm: MainThreadMarker) -> Vec<Retained<NSDocument>> {
    NSDocumentController::sharedDocumentController(mtm)
        .documents()
        .to_vec()
}

fn find(mtm: MainThreadMarker, name: Option<&str>) -> Option<Retained<NSDocument>> {
    documents(mtm).into_iter().find(|document| {
        let file = document.fileURL().and_then(|url| url.lastPathComponent());
        file.map(|f| f.to_string()).as_deref() == name
    })
}

fn window(document: &NSDocument) -> Retained<NSWindow> {
    document
        .windowControllers()
        .firstObject()
        .and_then(|controller| controller.window())
        .expect("el documento tiene ventana")
}

fn editor(document: &NSDocument) -> Retained<NSTextView> {
    window(document)
        .firstResponder()
        .and_then(|view| view.downcast::<NSTextView>().ok())
        .expect("el editor tiene el foco")
}

fn text(document: &NSDocument) -> String {
    editor(document).string().to_string()
}

fn type_text(document: &NSDocument, text: &str) {
    let view = editor(document);
    let range = view.selectedRange();
    // SAFETY: NSString es un argumento válido de `insertText:replacementRange:`.
    unsafe { view.insertText_replacementRange(&NSString::from_str(text), range) };
    // AppKit marca el cambio al acabar el evento de teclado; aquí no hay ninguno.
    document.updateChangeCount(NSDocumentChangeType::ChangeDone);
}

fn open(mtm: MainThreadMarker, path: &Path) -> Option<Retained<NSDocument>> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let done = RcBlock::new(|_, _, _| {});
    NSDocumentController::sharedDocumentController(mtm)
        .openDocumentWithContentsOfURL_display_completionHandler(&url, true, &done);
    let name = path.file_name().and_then(|name| name.to_str());
    let limit = Instant::now() + Duration::from_secs(20);
    while find(mtm, name).is_none() && Instant::now() < limit {
        spin(0.05);
    }
    find(mtm, name)
}

fn snapshot(window: &NSWindow, name: &str) {
    spin(0.4);
    // SAFETY: la vista que contiene a la del contenido dibuja también la barra de título.
    let frame = window
        .contentView()
        .and_then(|view| unsafe { view.superview() });
    let Some(frame) = frame else { return };
    let bounds = frame.bounds();
    // Al doble de su tamaño, para que se vea nítida en pantallas Retina.
    // SAFETY: sin memoria propia (nulo), AppKit reserva la del mapa de bits.
    let image = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            bounds.size.width as isize * 2,
            bounds.size.height as isize * 2,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    };
    let Some(image) = image else { return };
    image.setSize(bounds.size);
    frame.cacheDisplayInRect_toBitmapImageRep(bounds, &image);
    // SAFETY: diccionario de propiedades vacío.
    let png = unsafe {
        image.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    };
    if let Some(png) = png {
        let _ = std::fs::write(folder().join(format!("{name}.png")), png.to_vec());
    }
}

fn delegate(mtm: MainThreadMarker) -> Retained<AppDelegate> {
    let delegate = NSApplication::sharedApplication(mtm)
        .delegate()
        .expect("la app tiene delegado");
    let object: Retained<AnyObject> = delegate.into();
    object.downcast().expect("es el delegado de winpad")
}

/// Envía una acción a un documento como si viniera de un menú con esa etiqueta.
fn send(document: &NSDocument, action: objc2::runtime::Sel, tag: isize, mtm: MainThreadMarker) {
    let item = NSMenuItem::new(mtm);
    item.setTag(tag);
    // SAFETY: acciones de winpad con la firma estándar `- (void)action:(id)sender`.
    unsafe {
        let _: *mut AnyObject = msg_send![document, performSelector: action, withObject: &*item];
    }
}

/// Captura para el README: la app real con notas de ejemplo, en el idioma de la pasada.
fn demo(mtm: MainThreadMarker) {
    settings::set_theme(Theme::Dark);
    let (other, name, body) = match strings::lang() {
        Lang::Es => (
            "servidor.txt",
            "viaje.md",
            "# Fin de semana en la costa\n\nSalimos el **viernes** a las 18:00.\n\n## Llevar\n\n- Protector solar\n- ~~Paraguas~~\n- Libro *(el de siempre)*\n\n## Reservas\n\n1. Hotel, dos noches\n2. Mesa para cuatro\n",
        ),
        Lang::En => (
            "server.txt",
            "trip.md",
            "# Weekend at the coast\n\nWe leave on **Friday** at 6 PM.\n\n## To pack\n\n- Sunscreen\n- ~~Umbrella~~\n- A book *(the usual one)*\n\n## Bookings\n\n1. Hotel, two nights\n2. Table for four\n",
        ),
    };
    for (file, text) in [(other, "Host: 10.0.0.12\r\n"), (name, body)] {
        let path = folder().join(file);
        std::fs::write(&path, text).expect("se puede escribir en la carpeta temporal");
        open(mtm, &path).expect("abre la nota de ejemplo");
        spin(0.4);
    }
    let window = window(&find(mtm, Some(name)).expect("sigue abierta"));
    window.setContentSize(NSSize::new(760.0, 440.0));
    snapshot(
        &window,
        &format!(
            "readme-{}",
            if strings::lang() == Lang::Es {
                "es"
            } else {
                "en"
            }
        ),
    );
    check("captura para el README", true);
    std::process::exit(0);
}

fn write(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    println!("idioma {:?}", strings::lang());
    let menu = app.mainMenu().expect("hay barra de menús");
    let titles: Vec<String> = menu
        .itemArray()
        .iter()
        .map(|item| item.title().to_string())
        .collect();
    println!("menús {titles:?}");

    // Lo que macOS reabra de la pasada anterior.
    for document in documents(mtm) {
        document.close();
    }

    // Nota nueva con formato.
    if find(mtm, None).is_none() {
        // SAFETY: acción estándar sin emisor.
        unsafe { NSDocumentController::sharedDocumentController(mtm).newDocument(None) };
        spin(0.5);
    }
    let note = find(mtm, None).expect("hay una nota nueva");
    type_text(&note, DRAFT);
    snapshot(&window(&note), "nota");

    // Archivo Windows-1252 leído con otra codificación y vuelta atrás.
    let latin = folder().join("latin.txt");
    std::fs::write(&latin, b"a\xF1o\n").expect("se puede escribir en la carpeta temporal");
    let document = open(mtm, &latin).expect("abre latin.txt");
    check("detecta Windows-1252", text(&document) == "año\n");
    std::fs::write(&latin, "año\n".as_bytes()).expect("se puede reescribir");
    send(&document, sel!(reopenWithEncoding:), 4, mtm);
    check("reabre como Windows-1252", text(&document) == "aÃ±o\n");
    send(&document, sel!(reopenWithEncoding:), 0, mtm);
    check("reabre como UTF-8", text(&document) == "año\n");
    check("reabrir no marca cambios", !document.isDocumentEdited());

    // Archivo con cambios sin guardar.
    let list = folder().join(CRLF_FILE);
    std::fs::write(&list, CRLF_TEXT).expect("se puede escribir");
    let document = open(mtm, &list).expect("abre lista.txt");
    type_text(&document, "cero\n");
    check(
        "escribir actualiza el texto",
        text(&document) == "cero\nuno\ndos\n",
    );

    // Abrir reciente.
    let recent = NSMenu::new(mtm);
    // SAFETY: método del delegado del menú.
    let _: () = unsafe { msg_send![&*delegate(mtm), menuNeedsUpdate: &*recent] };
    let names: Vec<String> = recent
        .itemArray()
        .iter()
        .map(|item| item.title().to_string())
        .collect();
    println!("recientes {names:?}");
    check(
        "Abrir reciente recuerda el archivo",
        names.iter().any(|name| name.starts_with("lista")),
    );

    // Ajustes, en claro y en oscuro.
    let app_delegate = delegate(mtm);
    for (theme, name) in [
        (Theme::Light, "ajustes-claro"),
        (Theme::Dark, "ajustes-oscuro"),
    ] {
        settings::set_theme(theme);
        preferences::apply_theme(mtm);
        snapshot(app_delegate.preferences().show(), name);
    }
    app_delegate.preferences().show().close();

    println!("saliendo sin guardar");
    app.terminate(None);
    // `terminate:` no vuelve si se sale; si vuelve, espera a las copias.
    after(5.0, || {
        check("sale sin preguntar", false);
        std::process::exit(1);
    });
}

fn restore(mtm: MainThreadMarker) {
    for document in documents(mtm) {
        println!(
            "recuperado {:?} con cambios={} texto={:?}",
            document.displayName().to_string(),
            document.isDocumentEdited(),
            text(&document)
        );
    }
    let note = documents(mtm)
        .into_iter()
        .find(|document| text(document) == DRAFT);
    check("recupera la nota sin guardar", note.is_some());
    check(
        "la nota sigue sin guardar",
        note.is_some_and(|note| note.isDocumentEdited() && note.fileURL().is_none()),
    );
    let list = find(mtm, Some(CRLF_FILE));
    check(
        "recupera los cambios del archivo",
        list.as_ref()
            .is_some_and(|d| text(d) == "cero\nuno\ndos\n" && d.isDocumentEdited()),
    );
    let on_disk = std::fs::read_to_string(folder().join(CRLF_FILE)).unwrap_or_default();
    check("el archivo del disco no se ha tocado", on_disk == CRLF_TEXT);
    if let Some(list) = list {
        // SAFETY: acción estándar sin emisor.
        unsafe { list.saveDocument(None) };
        spin(1.0);
        let on_disk = std::fs::read_to_string(folder().join(CRLF_FILE)).unwrap_or_default();
        check(
            "se puede guardar tras recuperarlo",
            on_disk == "cero\r\nuno\r\ndos\r\n",
        );
        drafts::save_all(mtm);
        check(
            "al guardar se borra su copia y queda la otra",
            draft_count() == 1,
        );
        snapshot(&window(&list), "recuperado");
    }
    std::process::exit(0);
}

/// Cuánto tarda un archivo grande en abrirse y en responder al teclado.
fn large(mtm: MainThreadMarker) {
    let megabytes: usize = std::env::var("WINPAD_SELFTEST_MB")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(100);
    let path = folder().join("grande.log");
    let line = "2026-12-25 10:00:00 INFO  una línea de registro cualquiera, ni corta ni larga\n";
    std::fs::write(&path, line.repeat(megabytes * 1024 * 1024 / line.len()))
        .expect("se puede escribir");
    // Acepta el aviso de archivo grande.
    after(1.0, move || {
        NSApplication::sharedApplication(mtm)
            .stopModalWithCode(objc2_app_kit::NSAlertFirstButtonReturn);
    });
    let started = Instant::now();
    let document = open(mtm, &path);
    let opened = started.elapsed();
    let _ = std::fs::remove_file(&path);
    let Some(document) = document else {
        check("abre el archivo grande", false);
        std::process::exit(1);
    };
    let view = editor(&document);
    let end = view.string().length();
    let mut slowest = Duration::ZERO;
    for position in [0, end / 2, end] {
        view.setSelectedRange(NSRange::new(position, 0));
        view.scrollRangeToVisible(NSRange::new(position, 0));
        for _ in 0..5 {
            let key = Instant::now();
            type_text(&document, "x");
            window(&document).displayIfNeeded();
            slowest = slowest.max(key.elapsed());
        }
    }
    println!(
        "{megabytes} MB: abrir {opened:.1?} (incluye 1 s hasta aceptar el aviso), tecla más lenta {slowest:.1?}"
    );
    std::process::exit(0);
}
