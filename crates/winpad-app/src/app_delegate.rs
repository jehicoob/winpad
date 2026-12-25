//! Delegado de la aplicación: ciclo de vida y acciones que no dependen de un documento.

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationDelegate, NSApplicationDidFinishRestoringWindowsNotification,
    NSDocument, NSDocumentController, NSFontManager, NSImage, NSMenu, NSMenuDelegate, NSMenuItem,
    NSWindowTabbingMode, NSWorkspace,
};
use objc2_foundation::{
    NSError, NSFileManager, NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol,
    NSSize, NSString, NSURL,
};

use crate::preferences::Preferences;
use crate::{document, drafts, editor, settings, strings};

const REPOSITORY: &str = "https://github.com/jehicoob/winpad";
const TRANSPARENCY: &str = "https://github.com/jehicoob/winpad#qu%C3%A9-hace-winpad-en-tu-mac";

define_class!(
    // SAFETY: NSObject no impone requisitos a sus subclases y no implementamos Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WinpadAppDelegate"]
    #[ivars = Retained<Preferences>]
    pub struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        // SAFETY: firma de `- (void)applicationDidFinishLaunching:`.
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            let mtm = self.mtm();
            NSApplication::sharedApplication(mtm).activate();
            drafts::start(mtm);
            #[cfg(feature = "selftest")]
            crate::selftest::schedule(self.mtm());
        }

        // SAFETY: firma de `- (void)applicationWillTerminate:`.
        #[unsafe(method(applicationWillTerminate:))]
        fn will_terminate(&self, _notification: &NSNotification) {
            // Sin recuperación, ya has contestado qué hacer con cada pestaña.
            if !settings::restore_session() {
                drafts::discard_all();
            }
        }

        // Restauración de estado segura (obligatoria desde macOS 14 para no avisar).
        // SAFETY: firma de `- (BOOL)applicationSupportsSecureRestorableState:`.
        #[unsafe(method(applicationSupportsSecureRestorableState:))]
        fn supports_secure_restorable_state(&self, _app: &NSApplication) -> bool {
            true
        }
    }

    impl AppDelegate {
        // Las ventanas de la última vez ya están abiertas: les toca lo que no se guardó.
        // SAFETY: firma de observador `- (void)method:(NSNotification *)`.
        #[unsafe(method(didFinishRestoringWindows:))]
        fn did_finish_restoring_windows(&self, _notification: &NSNotification) {
            drafts::restore(self.mtm());
        }
    }

    unsafe impl NSMenuDelegate for AppDelegate {
        // Rellena Archivo › Abrir reciente con lo que recuerda macOS.
        // SAFETY: firma de `- (void)menuNeedsUpdate:`.
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, menu: &NSMenu) {
            self.fill_recent(menu);
        }
    }

    impl AppDelegate {
        // SAFETY: firma de acción estándar `- (void)action:(id)sender`.
        #[unsafe(method(showSettings:))]
        fn show_settings(&self, _sender: Option<&AnyObject>) {
            self.ivars().show();
        }

        // SAFETY: ver arriba. `representedObject` es la NSURL del archivo.
        #[unsafe(method(openRecent:))]
        fn open_recent(&self, sender: &NSMenuItem) {
            let url = sender.representedObject().and_then(|o| o.downcast::<NSURL>().ok());
            if let Some(url) = url {
                open_document(&url, self.mtm());
            }
        }

        // Fuente…: abre el panel con la fuente actual seleccionada (al 100 % de zoom).
        // SAFETY: ver arriba.
        #[unsafe(method(showFonts:))]
        fn show_fonts(&self, _sender: Option<&AnyObject>) {
            let manager = NSFontManager::sharedFontManager(self.mtm());
            // SAFETY: el delegado vive lo mismo que la app y atiende `changeFont:`.
            unsafe { manager.setTarget(Some(self)) };
            manager.setSelectedFont_isMultiple(&editor::base_font(100), false);
            // SAFETY: acción estándar de NSFontManager sin emisor.
            unsafe { manager.orderFrontFontPanel(None) };
        }

        // La fuente elegida en el panel vale para toda la app.
        // SAFETY: firma de `- (void)changeFont:(NSFontManager *)sender`.
        #[unsafe(method(changeFont:))]
        fn change_font(&self, sender: Option<&NSFontManager>) {
            let Some(manager) = sender else { return };
            let chosen = manager.convertFont(&editor::base_font(100));
            settings::set_font(&chosen.fontName().to_string(), chosen.pointSize());
            document::apply_settings_to_all(self.mtm());
            self.ivars().refresh();
        }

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
        let this = Self::alloc(mtm).set_ivars(Preferences::new(mtm));
        // SAFETY: `init` de NSObject.
        unsafe { msg_send![super(this), init] }
    }

    #[cfg(feature = "selftest")]
    pub fn preferences(&self) -> &Preferences {
        self.ivars()
    }

    /// macOS avisa cuando termina de restaurar, también si no había nada que restaurar.
    pub fn observe_window_restoration(&self) {
        // SAFETY: el selector tiene la firma de un observador y el delegado vive lo mismo
        // que la app.
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                self,
                sel!(didFinishRestoringWindows:),
                Some(NSApplicationDidFinishRestoringWindowsNotification),
                None,
            );
        }
    }

    fn fill_recent(&self, menu: &NSMenu) {
        let mtm = self.mtm();
        menu.removeAllItems();
        let add = |title: &NSString, action| {
            // SAFETY: las acciones las atienden este delegado y NSDocumentController.
            let item = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm),
                    title,
                    Some(action),
                    &NSString::new(),
                )
            };
            menu.addItem(&item);
            item
        };
        let recent = NSDocumentController::sharedDocumentController(mtm).recentDocumentURLs();
        for url in recent.iter() {
            let Some(path) = url.path() else { continue };
            let name = NSFileManager::defaultManager().displayNameAtPath(&path);
            let item = add(&name, sel!(openRecent:));
            item.setToolTip(Some(&path));
            let icon: Retained<NSImage> = NSWorkspace::sharedWorkspace().iconForFile(&path);
            icon.setSize(NSSize::new(16.0, 16.0));
            item.setImage(Some(&icon));
            // SAFETY: cualquier objeto vale como `representedObject`.
            unsafe { item.setRepresentedObject(Some(&url)) };
        }
        if !recent.is_empty() {
            menu.addItem(&NSMenuItem::separatorItem(mtm));
        }
        add(
            &NSString::from_str(strings::clear_menu()),
            sel!(clearRecentDocuments:),
        );
    }
}

/// Abre un archivo como lo haría Archivo › Abrir; si falla, enseña el motivo.
fn open_document(url: &NSURL, mtm: MainThreadMarker) {
    let done = RcBlock::new(
        move |document: *mut NSDocument, _: Bool, error: *mut NSError| {
            // SAFETY: AppKit pasa un error válido o nulo.
            if let (true, Some(error)) = (document.is_null(), unsafe { error.as_ref() }) {
                NSDocumentController::sharedDocumentController(mtm).presentError(error);
            }
        },
    );
    NSDocumentController::sharedDocumentController(mtm)
        .openDocumentWithContentsOfURL_display_completionHandler(url, true, &done);
}

/// Abre la página en el navegador (winpad no hace conexiones de red por sí mismo).
fn open_url(url: &str) {
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}
