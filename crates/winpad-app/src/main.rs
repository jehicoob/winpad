//! winpad: un bloc de notas al estilo del de Windows para macOS.
//!
//! Estructura: `winpad-core` hace toda la conversión de archivos (con tests); esta crate
//! solo es la interfaz de AppKit: documento ([`document`]), ventana ([`editor`]), menús
//! ([`menu`]), preferencias ([`settings`]) y ciclo de vida ([`app_delegate`]).

mod app_delegate;
mod document;
mod editor;
mod highlight;
mod menu;
mod settings;
mod toolbar;

use objc2::MainThreadMarker;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSDocumentController};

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
    let _documents = NSDocumentController::sharedDocumentController(mtm);
    settings::register_defaults();

    let delegate = app_delegate::AppDelegate::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    menu::install(&app, mtm);
    app.run();
}
