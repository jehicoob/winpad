//! winpad: un bloc de notas de texto plano para macOS.
//!
//! Estructura: `winpad-core` hace toda la conversión de archivos (con tests); esta crate
//! solo es la interfaz de AppKit: documento ([`document`]), ventana ([`editor`]), menús
//! ([`menu`]), ajustes ([`settings`], [`preferences`]), textos en cada idioma ([`strings`]),
//! copias de recuperación ([`drafts`], [`controller`]) y ciclo de vida ([`app_delegate`]).

mod app_delegate;
mod controller;
mod document;
mod drafts;
mod editor;
mod highlight;
mod menu;
mod preferences;
#[cfg(feature = "selftest")]
mod selftest;
mod settings;
mod strings;
mod toolbar;

use objc2::MainThreadMarker;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("winpad {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    let mtm = MainThreadMarker::new().expect("winpad debe arrancar en el hilo principal");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);

    // La clase debe existir antes de que NSDocumentController la busque por su nombre
    // (Info.plist › NSDocumentClass).
    document::register_class();
    let _documents = controller::install(mtm);
    settings::register_defaults();
    settings::sync_window_restoration();
    preferences::apply_theme(mtm);

    let delegate = app_delegate::AppDelegate::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    delegate.observe_window_restoration();
    menu::install(&app, &delegate, mtm);
    app.run();
}
