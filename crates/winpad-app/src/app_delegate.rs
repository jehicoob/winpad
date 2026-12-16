//! Delegado de la aplicación: ciclo de vida y acciones que no dependen de un documento.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSApplication, NSApplicationDelegate, NSDocumentController, NSWindowTabbingMode, NSWorkspace,
};
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol, NSString, NSURL};

const REPOSITORY: &str = "https://github.com/jehicoob/winpad";
const TRANSPARENCY: &str = "https://github.com/jehicoob/winpad#qu%C3%A9-hace-winpad-en-tu-mac";

define_class!(
    // SAFETY: NSObject no impone requisitos a sus subclases y no implementamos Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WinpadAppDelegate"]
    pub struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        // SAFETY: firma de `- (void)applicationDidFinishLaunching:`.
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            NSApplication::sharedApplication(self.mtm()).activate();
        }

        // Restauración de estado segura (obligatoria desde macOS 14 para no avisar).
        // SAFETY: firma de `- (BOOL)applicationSupportsSecureRestorableState:`.
        #[unsafe(method(applicationSupportsSecureRestorableState:))]
        fn supports_secure_restorable_state(&self, _app: &NSApplication) -> bool {
            true
        }
    }

    impl AppDelegate {
        // ⇧⌘N: documento nuevo en una ventana propia, no como pestaña.
        // SAFETY: firma de acción estándar `- (void)action:(id)sender`.
        #[unsafe(method(newWindow:))]
        fn new_window(&self, _sender: Option<&AnyObject>) {
            let controller = NSDocumentController::sharedDocumentController(self.mtm());
            let Ok(document) = controller.openUntitledDocumentAndDisplay_error(false) else {
                return;
            };
            document.makeWindowControllers();
            for window_controller in document.windowControllers().iter() {
                if let Some(window) = window_controller.window() {
                    window.setTabbingMode(NSWindowTabbingMode::Disallowed);
                    document.showWindows();
                    window.setTabbingMode(NSWindowTabbingMode::Preferred);
                }
            }
        }

        // SAFETY: ver arriba.
        #[unsafe(method(openRepository:))]
        fn open_repository(&self, _sender: Option<&AnyObject>) {
            open_url(REPOSITORY);
        }

        // SAFETY: ver arriba.
        #[unsafe(method(openTransparency:))]
        fn open_transparency(&self, _sender: Option<&AnyObject>) {
            open_url(TRANSPARENCY);
        }
    }
);

impl AppDelegate {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        // SAFETY: `init` de NSObject.
        unsafe { msg_send![Self::alloc(mtm), init] }
    }
}

/// Abre la página en el navegador (winpad no hace conexiones de red por sí mismo).
fn open_url(url: &str) {
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}
