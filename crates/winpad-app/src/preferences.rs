//! Ventana de ajustes (⌘,). Cada control se aplica al momento, sin botón de guardar.

use std::cell::OnceCell;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication,
    NSBackingStoreType, NSButton, NSColor, NSControlStateValueOff, NSControlStateValueOn, NSFont,
    NSGridCellPlacement, NSGridRowAlignment, NSGridView, NSPopUpButton, NSStackView, NSTextField,
    NSView, NSWindow, NSWindowDelegate, NSWindowStyleMask,
};
use objc2_foundation::{
    NSArray, NSNotification, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString,
};

use crate::settings::{self, Theme};
use crate::{document, editor, strings};

/// Idiomas del menú; el primero sigue al sistema.
const LANGUAGES: [Option<&str>; 3] = [None, Some("es"), Some("en")];
const MARGIN: f64 = 24.0;

struct Controls {
    window: Retained<NSWindow>,
    language: Retained<NSPopUpButton>,
    theme: Retained<NSPopUpButton>,
    font: Retained<NSTextField>,
    zoom: Retained<NSPopUpButton>,
    word_wrap: Retained<NSButton>,
    status_bar: Retained<NSButton>,
    markdown: Retained<NSButton>,
    restore: Retained<NSButton>,
}

#[derive(Default)]
pub struct Ivars {
    controls: OnceCell<Controls>,
}

define_class!(
    // SAFETY: NSObject no impone requisitos a sus subclases y no implementamos Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WinpadPreferences"]
    #[ivars = Ivars]
    pub struct Preferences;

    unsafe impl NSObjectProtocol for Preferences {}

    unsafe impl NSWindowDelegate for Preferences {
        // Los menús cambian los mismos ajustes: al volver a la ventana, se ponen al día.
        // SAFETY: firma de `- (void)windowDidBecomeKey:`.
        #[unsafe(method(windowDidBecomeKey:))]
        fn did_become_key(&self, _notification: &NSNotification) {
            self.refresh();
        }
    }

    impl Preferences {
        // SAFETY (todas las acciones): firma estándar `- (void)action:(id)sender`.
        #[unsafe(method(languageChanged:))]
        fn language_changed(&self, sender: &NSPopUpButton) {
            if let Some(code) = selected(sender, &LANGUAGES) {
                settings::set_language(code);
            }
        }

        // SAFETY: ver arriba.
        #[unsafe(method(themeChanged:))]
        fn theme_changed(&self, sender: &NSPopUpButton) {
            if let Some(theme) = selected(sender, &Theme::ALL) {
                settings::set_theme(theme);
                apply_theme(self.mtm());
            }
        }

        // SAFETY: ver arriba.
        #[unsafe(method(zoomChanged:))]
        fn zoom_changed(&self, sender: &NSPopUpButton) {
            if let Some(zoom) = selected(sender, &settings::INITIAL_ZOOMS) {
                settings::set_initial_zoom(zoom);
            }
        }

        // SAFETY: ver arriba.
        #[unsafe(method(resetFont:))]
        fn reset_font(&self, _sender: Option<&AnyObject>) {
            settings::reset_font();
            document::apply_settings_to_all(self.mtm());
            self.refresh();
        }

        // SAFETY: ver arriba.
        #[unsafe(method(checkboxChanged:))]
        fn checkbox_changed(&self, _sender: Option<&AnyObject>) {
            let Some(controls) = self.ivars().controls.get() else { return };
            settings::set_word_wrap(is_on(&controls.word_wrap));
            settings::set_status_bar(is_on(&controls.status_bar));
            settings::set_markdown(is_on(&controls.markdown));
            settings::set_restore_session(is_on(&controls.restore));
            document::apply_settings_to_all(self.mtm());
        }
    }
);

impl Preferences {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        // SAFETY: `init` de NSObject.
        unsafe { msg_send![super(this), init] }
    }

    pub fn show(&self) -> &NSWindow {
        let controls = self.ivars().controls.get_or_init(|| self.build());
        self.refresh();
        controls.window.makeKeyAndOrderFront(None);
        &controls.window
    }

    /// Pone los controles al día con los ajustes guardados.
    pub fn refresh(&self) {
        let Some(controls) = self.ivars().controls.get() else {
            return;
        };
        let language = settings::language();
        select(&controls.language, &LANGUAGES, &language.as_deref());
        select(&controls.theme, &Theme::ALL, &settings::theme());
        select(
            &controls.zoom,
            &settings::INITIAL_ZOOMS,
            &settings::initial_zoom(),
        );
        controls.font.setStringValue(&font_description());
        set_on(&controls.word_wrap, settings::word_wrap());
        set_on(&controls.status_bar, settings::status_bar());
        set_on(&controls.markdown, settings::markdown());
        set_on(&controls.restore, settings::restore_session());
    }

    fn build(&self) -> Controls {
        let mtm = self.mtm();
        let popup = |titles: &[&str], action: Sel| {
            let button = NSPopUpButton::initWithFrame_pullsDown(
                NSPopUpButton::alloc(mtm),
                NSRect::ZERO,
                false,
            );
            for title in titles {
                button.addItemWithTitle(&NSString::from_str(title));
            }
            // SAFETY: `self` vive lo mismo que la app y atiende la acción.
            unsafe {
                button.setTarget(Some(self));
                button.setAction(Some(action));
            }
            button
        };
        let checkbox = |title: &str| {
            // SAFETY: ver arriba.
            unsafe {
                NSButton::checkboxWithTitle_target_action(
                    &NSString::from_str(title),
                    Some(self),
                    Some(sel!(checkboxChanged:)),
                    mtm,
                )
            }
        };
        let label = |text: &str| NSTextField::labelWithString(&NSString::from_str(text), mtm);
        let note = |text: &str| {
            let field = label(text);
            field.setFont(Some(&NSFont::systemFontOfSize(
                NSFont::smallSystemFontSize(),
            )));
            field.setTextColor(Some(&NSColor::secondaryLabelColor()));
            field
        };

        let language = popup(
            &[strings::language_system(), "Español", "English"],
            sel!(languageChanged:),
        );
        let theme = popup(
            &[
                strings::appearance_system(),
                strings::appearance_light(),
                strings::appearance_dark(),
            ],
            sel!(themeChanged:),
        );
        let zooms = settings::INITIAL_ZOOMS.map(|zoom| format!("{zoom} %"));
        let zoom = popup(&zooms.each_ref().map(String::as_str), sel!(zoomChanged:));
        let font = label("");
        // SAFETY: `showFonts:` la atiende el delegado de la app por la cadena de respuesta.
        let change_font = unsafe {
            NSButton::buttonWithTitle_target_action(
                &NSString::from_str(strings::change_font()),
                None,
                Some(sel!(showFonts:)),
                mtm,
            )
        };
        // SAFETY: ver arriba.
        let reset_font = unsafe {
            NSButton::buttonWithTitle_target_action(
                &NSString::from_str(strings::reset_font()),
                Some(self),
                Some(sel!(resetFont:)),
                mtm,
            )
        };
        let font_buttons = NSStackView::stackViewWithViews(
            &NSArray::<NSView>::from_slice(&[&change_font, &reset_font]),
            mtm,
        );
        let word_wrap = checkbox(strings::word_wrap());
        let status_bar = checkbox(strings::status_bar());
        let markdown = checkbox(strings::markdown_formatting());
        let restore = checkbox(strings::restore_tabs());

        let grid = NSGridView::gridViewWithNumberOfColumns_rows(2, 0, mtm);
        let row = |title: &str, view: &NSView| {
            let title = label(title);
            grid.addRowWithViews(&NSArray::<NSView>::from_slice(&[&title, view]))
        };
        // El primero de cada grupo deja aire encima; los siguientes van pegados a él.
        let group = |title: &str, view: &NSView| {
            let row = row(title, view);
            if grid.numberOfRows() > 1 {
                row.setTopPadding(10.0);
            }
        };
        group(strings::language(), &language);
        row("", &note(strings::language_note()));
        group(strings::appearance(), &theme);
        group(strings::font(), &font);
        row("", &font_buttons);
        group(strings::initial_zoom(), &zoom);
        group(strings::editor(), &word_wrap);
        row("", &status_bar);
        row("", &markdown);
        group(strings::on_open(), &restore);
        row("", &note(strings::restore_note()));
        grid.setRowSpacing(6.0);
        grid.setColumnSpacing(10.0);
        grid.setRowAlignment(NSGridRowAlignment::FirstBaseline);
        grid.columnAtIndex(0)
            .setXPlacement(NSGridCellPlacement::Trailing);

        let size = grid.fittingSize();
        let content = NSSize::new(size.width + 2.0 * MARGIN, size.height + 2.0 * MARGIN);
        // SAFETY: inicializador designado; la ventana la retiene `Controls`.
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::ZERO, content),
                NSWindowStyleMask::Titled | NSWindowStyleMask::Closable,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        // SAFETY: la ventana pertenece a `Controls`; no se libera al cerrarse.
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str(strings::settings_title()));
        window.setRestorable(false);
        window.setTabbingMode(objc2_app_kit::NSWindowTabbingMode::Disallowed);
        window.setDelegate(Some(ProtocolObject::from_ref(self)));
        grid.setFrame(NSRect::new(NSPoint::new(MARGIN, MARGIN), size));
        if let Some(view) = window.contentView() {
            view.addSubview(&grid);
        }
        window.center();
        Controls {
            window,
            language,
            theme,
            font,
            zoom,
            word_wrap,
            status_bar,
            markdown,
            restore,
        }
    }
}

/// Aplica la apariencia elegida a toda la app.
pub fn apply_theme(mtm: MainThreadMarker) {
    // SAFETY: constantes del sistema.
    let name = unsafe {
        match settings::theme() {
            Theme::System => None,
            Theme::Light => Some(NSAppearanceNameAqua),
            Theme::Dark => Some(NSAppearanceNameDarkAqua),
        }
    };
    let appearance = name.and_then(NSAppearance::appearanceNamed);
    NSApplication::sharedApplication(mtm).setAppearance(appearance.as_deref());
}

fn font_description() -> Retained<NSString> {
    let font = editor::base_font(100);
    let name = match settings::font() {
        Some(_) => font
            .displayName()
            .map(|name| name.to_string())
            .unwrap_or_default(),
        None => strings::font_system().to_owned(),
    };
    NSString::from_str(&format!("{name}, {} pt", font.pointSize().round()))
}

fn selected<T: Copy>(popup: &NSPopUpButton, values: &[T]) -> Option<T> {
    let index = usize::try_from(popup.indexOfSelectedItem()).ok()?;
    values.get(index).copied()
}

fn select<T: PartialEq>(popup: &NSPopUpButton, values: &[T], value: &T) {
    let index = values.iter().position(|v| v == value).unwrap_or(0);
    popup.selectItemAtIndex(index as isize);
}

fn is_on(button: &NSButton) -> bool {
    button.state() == NSControlStateValueOn
}

fn set_on(button: &NSButton, on: bool) {
    button.setState(if on {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    });
}
