//! Copias de recuperación de lo que no has guardado.
//!
//! Cada pestaña con cambios tiene su copia en el contenedor de winpad, al día cada pocos
//! segundos y al salir. Tus archivos no se tocan. La copia se borra cuando guardas o
//! descartas los cambios, y al volver a abrir winpad cada una vuelve a su pestaña.

use std::cell::Cell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::time::UNIX_EPOCH;
use std::{fs, io};

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSDocumentController;
use objc2_foundation::NSTimer;
use winpad_core::Draft;

use crate::document::{WinpadDocument, documents};

/// Lo máximo que se pierde si el Mac se apaga de golpe.
const INTERVAL_SECONDS: f64 = 5.0;
/// Un texto mayor solo se copia al salir: hacerlo cada pocos segundos se notaría.
const PERIODIC_MAX_UNITS: usize = 4 * 1024 * 1024;
const EXTENSION: &str = "draft";

thread_local! {
    /// Las copias de la sesión anterior ya están en sus pestañas: hasta entonces no se
    /// borra ninguna.
    static RESTORED: Cell<bool> = const { Cell::new(false) };
}

fn folder() -> io::Result<PathBuf> {
    // En el sandbox, la carpeta personal es la del contenedor.
    let home = std::env::home_dir().ok_or(io::ErrorKind::NotFound)?;
    let folder = home.join("Library/Application Support/winpad/Drafts");
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// Milisegundos desde 1970 del último cambio del archivo.
pub fn modified(path: &str) -> Option<u64> {
    let time = fs::metadata(path).ok()?.modified().ok()?;
    let since = time.duration_since(UNIX_EPOCH).ok()?;
    u64::try_from(since.as_millis()).ok()
}

/// Empieza a mantener las copias al día.
pub fn start(mtm: MainThreadMarker) {
    let block = RcBlock::new(move |_: NonNull<NSTimer>| {
        sync(mtm, PERIODIC_MAX_UNITS);
    });
    // SAFETY: el bloque se ejecuta en el hilo principal, el mismo que lo crea.
    let timer = unsafe {
        NSTimer::scheduledTimerWithTimeInterval_repeats_block(INTERVAL_SECONDS, true, &block)
    };
    // Deja que macOS lo agrupe con otros despertares para gastar menos.
    timer.setTolerance(INTERVAL_SECONDS / 2.0);
}

/// Copia todas las pestañas con cambios. `false` si alguna no se pudo escribir.
pub fn save_all(mtm: MainThreadMarker) -> bool {
    sync(mtm, usize::MAX)
}

/// Borra todas las copias: el usuario ya ha decidido qué guardar y qué no.
pub fn discard_all() {
    if let Ok(folder) = folder() {
        remove_except(&folder, &HashSet::new());
    }
}

/// Deja en la carpeta una copia por pestaña con cambios y ninguna más.
fn sync(mtm: MainThreadMarker, max_units: usize) -> bool {
    let Ok(folder) = folder() else {
        return false;
    };
    let mut kept = HashSet::new();
    let mut complete = true;
    for (order, document) in documents(mtm).iter().enumerate() {
        if !document.isDocumentEdited() {
            continue;
        }
        let path = folder.join(format!("{}.{EXTENSION}", document.draft_id()));
        if document.draft_is_stale() && document.length() <= max_units {
            match write(&path, &document.draft(order)) {
                Ok(()) => document.mark_draft_saved(),
                Err(_) => complete = false,
            }
        }
        kept.insert(path);
    }
    if RESTORED.get() {
        remove_except(&folder, &kept);
    }
    complete
}

/// Escribe en un archivo aparte y lo pone en su sitio de golpe: un corte a medias deja la
/// copia anterior entera.
fn write(path: &Path, draft: &Draft) -> io::Result<()> {
    let partial = path.with_extension("partial");
    let mut file = fs::File::create(&partial)?;
    io::Write::write_all(&mut file, &draft.to_bytes())?;
    file.sync_all()?;
    fs::rename(&partial, path)
}

fn saved(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == EXTENSION))
        .collect()
}

fn remove_except(folder: &Path, kept: &HashSet<PathBuf>) {
    for path in saved(folder) {
        if !kept.contains(&path) {
            let _ = fs::remove_file(path);
        }
    }
}

/// Devuelve cada copia a su pestaña. Se llama cuando macOS ya ha restaurado las ventanas.
pub fn restore(mtm: MainThreadMarker) {
    if RESTORED.get() {
        return;
    }
    let Ok(folder) = folder() else { return };
    let mut found: Vec<(String, Draft)> = saved(&folder)
        .into_iter()
        .filter_map(|path| {
            let id = path.file_stem()?.to_str()?.to_owned();
            let draft = Draft::parse(&fs::read(&path).ok()?);
            if draft.is_none() {
                // Dañada o de otra versión: se aparta, no se borra.
                let _ = fs::rename(&path, path.with_extension("unreadable"));
            }
            Some((id, draft?))
        })
        .collect();
    found.sort_by_key(|(_, draft)| draft.order);
    let mut complete = true;
    for (id, draft) in found {
        match tab_for(&draft, mtm) {
            Some(document) => document.apply_draft(id, draft),
            None => complete = false,
        }
    }
    // Si alguna no encontró pestaña, se queda en el disco para la próxima vez.
    RESTORED.set(complete);
}

/// La pestaña de su archivo, si macOS la reabrió; si no, una nota sin título.
fn tab_for(draft: &Draft, mtm: MainThreadMarker) -> Option<Retained<WinpadDocument>> {
    let open = documents(mtm);
    let own = open.iter().find(|document| {
        let path = document.fileURL().and_then(|url| url.path());
        draft.path.is_some() && path.map(|p| p.to_string()) == draft.path
    });
    let empty = || {
        open.iter().find(|document| {
            document.fileURL().is_none() && !document.isDocumentEdited() && document.length() == 0
        })
    };
    if let Some(document) = own.or_else(empty) {
        return Some(document.clone());
    }
    NSDocumentController::sharedDocumentController(mtm)
        .openUntitledDocumentAndDisplay_error(true)
        .ok()?
        .downcast()
        .ok()
}
