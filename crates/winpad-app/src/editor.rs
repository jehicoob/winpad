//! Ventana de un documento: el editor de texto plano y la barra de estado.

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSBackingStoreType, NSBox, NSBoxType, NSColor, NSFont,
    NSFontWeightRegular, NSLineBreakMode, NSScrollView, NSTextAlignment, NSTextField,
    NSTextStorageDelegate, NSTextView, NSTextViewDelegate, NSToolbar, NSToolbarDelegate,
    NSToolbarDisplayMode, NSView, NSWindow, NSWindowStyleMask, NSWindowTabbingMode,
    NSWindowToolbarStyle,
};
use objc2_foundation::{NSPoint, NSRange, NSRect, NSSize, NSString};

use crate::{settings, toolbar};

/// Tamaño de letra al 100 % de zoom (el Bloc de notas usa una monoespaciada de 11 pt en
/// Windows; en macOS 13 pt se lee igual).
pub const BASE_FONT_SIZE: f64 = 13.0;
pub const ZOOM_MIN: u32 = 10;
pub const ZOOM_MAX: u32 = 500;
const ZOOM_STEP: u32 = 10;
const STATUS_HEIGHT: f64 = 24.0;
const TABBING_ID: &str = "io.github.jehicoob.winpad.document";

pub struct Editor {
    pub window: Retained<NSWindow>,
    pub text_view: Retained<NSTextView>,
    scroll: Retained<NSScrollView>,
    status: Retained<NSView>,
    status_left: Retained<NSTextField>,
    status_right: Retained<NSTextField>,
    zoom: Cell<u32>,
}

impl Editor {
    pub fn new(
        text: &str,
        delegate: &ProtocolObject<dyn NSTextViewDelegate>,
        storage_delegate: &ProtocolObject<dyn NSTextStorageDelegate>,
        toolbar_delegate: &ProtocolObject<dyn NSToolbarDelegate>,
        mtm: MainThreadMarker,
    ) -> Self {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(820.0, 600.0));
        let style = NSWindowStyleMask::Titled
            | NSWindowStyleMask::Closable
            | NSWindowStyleMask::Miniaturizable
            | NSWindowStyleMask::Resizable;
        // SAFETY: inicializador designado; la ventana la retiene su NSWindowController.
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                frame,
                style,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        // SAFETY: la ventana pertenece a su controlador; no se libera al cerrarse.
        unsafe { window.setReleasedWhenClosed(false) };
        window.setMinSize(NSSize::new(320.0, 200.0));
        // Centrada la primera vez; después, donde la dejó el usuario (ver document.rs).
        window.center();
        // Pestañas nativas: un documento nuevo se abre como pestaña de la ventana activa.
        window.setTabbingMode(NSWindowTabbingMode::Preferred);
        window.setTabbingIdentifier(&NSString::from_str(TABBING_ID));

        // Barra de formato (como la del Bloc de notas de Windows 11).
        let bar = NSToolbar::initWithIdentifier(
            NSToolbar::alloc(mtm),
            &NSString::from_str(toolbar::IDENTIFIER),
        );
        bar.setDelegate(Some(toolbar_delegate));
        bar.setDisplayMode(NSToolbarDisplayMode::IconOnly);
        bar.setAllowsUserCustomization(true);
        window.setToolbar(Some(&bar));
        window.setToolbarStyle(NSWindowToolbarStyle::Unified);

        let content = window
            .contentView()
            .expect("la ventana tiene vista de contenido");
        let bounds = content.bounds();

        let scroll = NSTextView::scrollableTextView(mtm);
        scroll.setFrame(bounds);
        scroll.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        scroll.setBorderType(objc2_app_kit::NSBorderType::NoBorder);
        let text_view = scroll
            .documentView()
            .and_then(|view| view.downcast::<NSTextView>().ok())
            .expect("scrollableTextView contiene un NSTextView");
        configure_text_view(&text_view, delegate);
        // SAFETY: el almacenamiento pertenece al text view.
        if let Some(storage) = unsafe { text_view.textStorage() } {
            storage.setDelegate(Some(storage_delegate));
        }
        text_view.setString(&NSString::from_str(text));
        text_view.setSelectedRange(NSRange::new(0, 0));
        content.addSubview(&scroll);

        let (status, status_left, status_right) = make_status_bar(bounds.size.width, mtm);
        content.addSubview(&status);

        let editor = Self {
            window,
            text_view,
            scroll,
            status,
            status_left,
            status_right,
            zoom: Cell::new(100),
        };
        editor.apply_zoom();
        editor
    }

    /// Ajuste de línea: el texto se adapta al ancho de la ventana o se desplaza en horizontal.
    pub fn set_word_wrap(&self, wrap: bool) {
        // SAFETY: el contenedor pertenece al text view y vive mientras él.
        let Some(container) = (unsafe { self.text_view.textContainer() }) else {
            return;
        };
        let huge = NSSize::new(f64::MAX, f64::MAX);
        if wrap {
            let width = self.scroll.contentSize().width;
            container.setWidthTracksTextView(true);
            container.setContainerSize(NSSize::new(width, f64::MAX));
            self.text_view.setHorizontallyResizable(false);
            self.text_view
                .setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
            let mut frame = self.text_view.frame();
            frame.size.width = width;
            self.text_view.setFrame(frame);
        } else {
            container.setWidthTracksTextView(false);
            container.setContainerSize(huge);
            self.text_view.setHorizontallyResizable(true);
            self.text_view
                .setAutoresizingMask(NSAutoresizingMaskOptions::ViewNotSizable);
        }
        self.text_view.setMaxSize(huge);
        self.scroll.setHasHorizontalScroller(!wrap);
    }

    pub fn set_status_visible(&self, visible: bool) {
        self.status.setHidden(!visible);
        let Some(content) = self.window.contentView() else {
            return;
        };
        let mut frame = content.bounds();
        if visible {
            frame.origin.y = STATUS_HEIGHT;
            frame.size.height -= STATUS_HEIGHT;
        }
        self.scroll.setFrame(frame);
    }

    pub fn zoom(&self) -> u32 {
        self.zoom.get()
    }

    /// Cambia el zoom en pasos de 10 % (`steps` puede ser negativo); `None` lo restaura.
    pub fn change_zoom(&self, steps: Option<i32>) {
        let next = match steps {
            None => 100,
            Some(steps) => {
                let value = i64::from(self.zoom.get()) + i64::from(steps) * i64::from(ZOOM_STEP);
                u32::try_from(value.clamp(i64::from(ZOOM_MIN), i64::from(ZOOM_MAX))).unwrap_or(100)
            }
        };
        self.zoom.set(next);
        self.apply_zoom();
    }

    /// Fuente del texto con el zoom actual: la elegida en Formato › Fuente o, si no, la
    /// monoespaciada del sistema.
    pub fn base_font(&self) -> Retained<NSFont> {
        let (name, size) = settings::font().unwrap_or_default();
        let size = if size > 0.0 { size } else { BASE_FONT_SIZE };
        let size = size * f64::from(self.zoom.get()) / 100.0;
        NSFont::fontWithName_size(&NSString::from_str(&name), size).unwrap_or_else(|| {
            // SAFETY: constante del sistema.
            NSFont::monospacedSystemFontOfSize_weight(size, unsafe { NSFontWeightRegular })
        })
    }

    /// Aplica la fuente base; el documento vuelve a resaltar el texto después.
    pub fn apply_zoom(&self) {
        self.text_view.setFont(Some(&self.base_font()));
    }

    pub fn set_toolbar_visible(&self, visible: bool) {
        if let Some(bar) = self.window.toolbar() {
            bar.setVisible(visible);
        }
    }

    pub fn set_status(&self, left: &str, right: &str) {
        self.status_left.setStringValue(&NSString::from_str(left));
        self.status_right.setStringValue(&NSString::from_str(right));
    }
}

/// Texto plano, sin sustituciones automáticas: lo que escribes es lo que se guarda.
fn configure_text_view(text_view: &NSTextView, delegate: &ProtocolObject<dyn NSTextViewDelegate>) {
    text_view.setRichText(false);
    text_view.setImportsGraphics(false);
    // El panel de fuentes cambia la fuente de toda la app, como en el Bloc de notas: lo
    // atiende el documento con `changeFont:`.
    text_view.setUsesFontPanel(false);
    text_view.setAllowsUndo(true);
    text_view.setUsesFindBar(true);
    text_view.setIncrementalSearchingEnabled(true);
    text_view.setAutomaticQuoteSubstitutionEnabled(false);
    text_view.setAutomaticDashSubstitutionEnabled(false);
    text_view.setAutomaticTextReplacementEnabled(false);
    text_view.setAutomaticSpellingCorrectionEnabled(false);
    text_view.setAutomaticLinkDetectionEnabled(false);
    text_view.setAutomaticDataDetectionEnabled(false);
    text_view.setContinuousSpellCheckingEnabled(false);
    text_view.setSmartInsertDeleteEnabled(false);
    text_view.setTextContainerInset(NSSize::new(6.0, 8.0));
    // SAFETY: constante del sistema.
    let font =
        NSFont::monospacedSystemFontOfSize_weight(BASE_FONT_SIZE, unsafe { NSFontWeightRegular });
    text_view.setFont(Some(&font));
    text_view.setDelegate(Some(delegate));
}

fn make_status_bar(
    width: f64,
    mtm: MainThreadMarker,
) -> (
    Retained<NSView>,
    Retained<NSTextField>,
    Retained<NSTextField>,
) {
    let bar = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, STATUS_HEIGHT)),
    );
    bar.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewMaxYMargin,
    );

    let separator = NSBox::initWithFrame(
        NSBox::alloc(mtm),
        NSRect::new(
            NSPoint::new(0.0, STATUS_HEIGHT - 1.0),
            NSSize::new(width, 1.0),
        ),
    );
    separator.setBoxType(NSBoxType::Separator);
    separator.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
    bar.addSubview(&separator);

    let label = |x: f64, w: f64, alignment: NSTextAlignment, mask: NSAutoresizingMaskOptions| {
        let field = NSTextField::labelWithString(&NSString::new(), mtm);
        field.setFont(Some(&NSFont::systemFontOfSize(11.0)));
        field.setTextColor(Some(&NSColor::secondaryLabelColor()));
        field.setAlignment(alignment);
        field.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
        field.setFrame(NSRect::new(NSPoint::new(x, 4.0), NSSize::new(w, 16.0)));
        field.setAutoresizingMask(mask);
        bar.addSubview(&field);
        field
    };
    let half = (width - 24.0) / 2.0;
    let left = label(
        12.0,
        half,
        NSTextAlignment::Left,
        NSAutoresizingMaskOptions::ViewWidthSizable,
    );
    let right = label(
        12.0 + half,
        half,
        NSTextAlignment::Right,
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewMinXMargin,
    );
    (bar, left, right)
}
