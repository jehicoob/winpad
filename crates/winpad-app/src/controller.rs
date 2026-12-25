//! Controlador de documentos: al salir conserva lo que no has guardado en vez de preguntar
//! (ver [`crate::drafts`]). Con esa opción desactivada, pregunta documento a documento.

use std::ffi::c_void;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, MessageReceiver, Sel};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::NSDocumentController;
use objc2_foundation::{NSObject, NSString};

use crate::{drafts, settings};

define_class!(
    // SAFETY: NSDocumentController admite subclases; no implementamos Drop ni hay ivars.
    #[unsafe(super(NSDocumentController, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WinpadDocumentController"]
    pub struct DocumentController;

    impl DocumentController {
        // AppKit la llama al salir para preguntar por cada documento sin guardar.
        // SAFETY: firma de `reviewUnsavedDocumentsWithAlertTitle:cancellable:delegate:
        // didReviewAllSelector:contextInfo:`.
        #[unsafe(method(reviewUnsavedDocumentsWithAlertTitle:cancellable:delegate:didReviewAllSelector:contextInfo:))]
        fn review_unsaved(
            &self,
            title: Option<&NSString>,
            cancellable: bool,
            delegate: Option<&AnyObject>,
            selector: Option<Sel>,
            context: *mut c_void,
        ) {
            // Si una copia no se puede escribir (disco lleno), pregunta: nunca se sale
            // perdiendo texto.
            if settings::restore_session()
                && drafts::save_all(self.mtm())
                && let (Some(delegate), Some(selector)) = (delegate, selector)
            {
                let controller: &AnyObject = self;
                // SAFETY: firma documentada del selector:
                // `- (void)documentController:didReviewAll:contextInfo:`.
                unsafe { delegate.send_message::<_, ()>(selector, (controller, Bool::YES, context)) };
                return;
            }
            // SAFETY: se reenvían los mismos argumentos que pasó AppKit.
            unsafe {
                msg_send![
                    super(self),
                    reviewUnsavedDocumentsWithAlertTitle: title,
                    cancellable: cancellable,
                    delegate: delegate,
                    didReviewAllSelector: selector,
                    contextInfo: context
                ]
            }
        }
    }
);

/// Crea el controlador. El primero que se crea es el compartido de toda la app.
pub fn install(mtm: MainThreadMarker) -> Retained<DocumentController> {
    // SAFETY: `init` de NSDocumentController.
    unsafe { msg_send![DocumentController::alloc(mtm), init] }
}
