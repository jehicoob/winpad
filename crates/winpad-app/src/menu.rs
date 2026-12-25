//! Barra de menús.

use objc2::rc::Retained;
use objc2::runtime::{ProtocolObject, Sel};
use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::NSString;
use winpad_core::{Encoding, LineEnding};

use crate::app_delegate::AppDelegate;
use crate::{strings, toolbar};

/// Tecla de función F5 en los equivalentes de teclado de AppKit (`NSF5FunctionKey`).
const F5: char = '\u{F708}';

struct Builder {
    menu: Retained<NSMenu>,
    mtm: MainThreadMarker,
}

impl Builder {
    fn new(title: &str, mtm: MainThreadMarker) -> Self {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(title));
        Self { menu, mtm }
    }

    /// Añade una acción. `key` vacío: sin atajo. `modifiers`: además de ⌘ si `command`.
    fn item(
        &self,
        title: &str,
        action: Option<Sel>,
        key: &str,
        modifiers: NSEventModifierFlags,
    ) -> Retained<NSMenuItem> {
        // SAFETY: el selector se valida por la cadena de respuesta al usar el menú.
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm),
                &NSString::from_str(title),
                action,
                &NSString::from_str(key),
            )
        };
        item.setKeyEquivalentModifierMask(modifiers);
        self.menu.addItem(&item);
        item
    }

    fn cmd(&self, title: &str, action: Sel, key: &str) -> Retained<NSMenuItem> {
        self.item(title, Some(action), key, NSEventModifierFlags::Command)
    }

    fn separator(&self) {
        self.menu.addItem(&NSMenuItem::separatorItem(self.mtm));
    }

    fn submenu(&self, title: &str, submenu: &NSMenu) {
        let item = self.item(title, None, "", NSEventModifierFlags::empty());
        item.setSubmenu(Some(submenu));
    }
}

/// Submenú con todas las codificaciones; la etiqueta es el índice de `Encoding::ALL`.
fn encodings(title: &str, action: Sel, mtm: MainThreadMarker) -> Builder {
    let menu = Builder::new(title, mtm);
    for encoding in Encoding::ALL {
        menu.item(
            encoding.label(strings::lang()),
            Some(action),
            "",
            NSEventModifierFlags::empty(),
        )
        .setTag(encoding.index() as isize);
    }
    menu
}

pub fn install(app: &NSApplication, delegate: &AppDelegate, mtm: MainThreadMarker) {
    let bar = Builder::new("", mtm);
    let none = NSEventModifierFlags::empty();
    let cmd = NSEventModifierFlags::Command;
    let shift_cmd = cmd | NSEventModifierFlags::Shift;
    let opt_cmd = cmd | NSEventModifierFlags::Option;
    let ctrl_cmd = cmd | NSEventModifierFlags::Control;
    let ctrl = NSEventModifierFlags::Control;

    // winpad
    let app_menu = Builder::new("winpad", mtm);
    app_menu.item(
        strings::about(),
        Some(sel!(orderFrontStandardAboutPanel:)),
        "",
        none,
    );
    app_menu.separator();
    app_menu.cmd(strings::settings(), sel!(showSettings:), ",");
    app_menu.separator();
    let services = Builder::new(strings::services(), mtm);
    app_menu.submenu(strings::services(), &services.menu);
    app.setServicesMenu(Some(&services.menu));
    app_menu.separator();
    app_menu.cmd(strings::hide_app(), sel!(hide:), "h");
    app_menu.item(
        strings::hide_others(),
        Some(sel!(hideOtherApplications:)),
        "h",
        opt_cmd,
    );
    app_menu.item(
        strings::show_all(),
        Some(sel!(unhideAllApplications:)),
        "",
        none,
    );
    app_menu.separator();
    app_menu.cmd(strings::quit(), sel!(terminate:), "q");
    bar.submenu("winpad", &app_menu.menu);

    // Archivo
    let file = Builder::new(strings::file(), mtm);
    file.cmd(strings::new_tab(), sel!(newDocument:), "n");
    file.cmd(strings::new_tab(), sel!(newWindowForTab:), "t")
        .setHidden(true);
    file.item(
        strings::new_window(),
        Some(sel!(newWindow:)),
        "n",
        shift_cmd,
    );
    file.cmd(strings::open(), sel!(openDocument:), "o");
    // El contenido lo pone el delegado cada vez que se despliega.
    let recent = Builder::new(strings::open_recent(), mtm);
    recent
        .menu
        .setDelegate(Some(ProtocolObject::from_ref(delegate)));
    file.submenu(strings::open_recent(), &recent.menu);
    file.separator();
    file.cmd(strings::close_tab(), sel!(performClose:), "w");
    file.cmd(strings::save(), sel!(saveDocument:), "s");
    file.item(
        strings::save_as(),
        Some(sel!(saveDocumentAs:)),
        "s",
        shift_cmd,
    );
    file.item(
        strings::revert(),
        Some(sel!(revertDocumentToSaved:)),
        "",
        none,
    );
    let reopen = encodings(
        strings::reopen_with_encoding(),
        sel!(reopenWithEncoding:),
        mtm,
    );
    file.submenu(strings::reopen_with_encoding(), &reopen.menu);
    file.separator();
    file.item(
        strings::page_setup(),
        Some(sel!(runPageLayout:)),
        "p",
        shift_cmd,
    );
    file.cmd(strings::print(), sel!(printDocument:), "p");
    bar.submenu(strings::file(), &file.menu);

    // Edición
    let edit = Builder::new(strings::edit(), mtm);
    edit.cmd(strings::undo(), sel!(undo:), "z");
    edit.item(strings::redo(), Some(sel!(redo:)), "z", shift_cmd);
    edit.separator();
    edit.cmd(strings::cut(), sel!(cut:), "x");
    edit.cmd(strings::copy(), sel!(copy:), "c");
    edit.cmd(strings::paste(), sel!(paste:), "v");
    edit.item(strings::delete(), Some(sel!(delete:)), "", none);
    edit.separator();
    // Etiquetas de `performFindPanelAction:` (NSFindPanelAction).
    edit.cmd(strings::find(), sel!(performFindPanelAction:), "f")
        .setTag(1);
    edit.cmd(strings::find_next(), sel!(performFindPanelAction:), "g")
        .setTag(2);
    edit.item(
        strings::find_previous(),
        Some(sel!(performFindPanelAction:)),
        "g",
        shift_cmd,
    )
    .setTag(3);
    edit.cmd(
        strings::use_selection_for_find(),
        sel!(performFindPanelAction:),
        "e",
    )
    .setTag(7);
    edit.item(
        strings::replace(),
        Some(sel!(performFindPanelAction:)),
        "f",
        opt_cmd,
    )
    .setTag(12);
    edit.cmd(strings::go_to_line_menu(), sel!(goToLine:), "l");
    edit.separator();
    edit.cmd(strings::select_all(), sel!(selectAll:), "a");
    edit.item(
        strings::time_and_date(),
        Some(sel!(insertDateTime:)),
        &F5.to_string(),
        none,
    );
    bar.submenu(strings::edit(), &edit.menu);

    // Formato
    let format = Builder::new(strings::format(), mtm);
    // Formato Markdown (lo mismo que la barra de formato).
    let styles = Builder::new(strings::style(), mtm);
    for (title, level) in toolbar::PARAGRAPH_STYLES {
        let key = level.to_string();
        styles
            .item(title(), Some(sel!(setParagraphStyle:)), &key, opt_cmd)
            .setTag(level);
    }
    format.submenu(strings::style(), &styles.menu);
    format.cmd(strings::bold(), sel!(toggleBold:), "b");
    format.cmd(strings::italic(), sel!(toggleItalic:), "i");
    format.item(
        strings::strikethrough(),
        Some(sel!(toggleStrikethrough:)),
        "x",
        shift_cmd,
    );
    format.item(
        strings::bulleted_list(),
        Some(sel!(toggleBulletList:)),
        "8",
        shift_cmd,
    );
    format.item(
        strings::numbered_list(),
        Some(sel!(toggleNumberedList:)),
        "7",
        shift_cmd,
    );
    format.cmd(strings::link_menu(), sel!(insertLink:), "k");
    format.cmd(strings::clear_formatting(), sel!(clearFormatting:), "\\");
    format.separator();
    format.item(strings::word_wrap(), Some(sel!(toggleWordWrap:)), "", none);
    format.item(strings::font_menu(), Some(sel!(showFonts:)), "", none);
    format.separator();
    let on_save = encodings(strings::encoding_on_save(), sel!(setEncoding:), mtm);
    format.submenu(strings::encoding_on_save(), &on_save.menu);
    let endings = Builder::new(strings::line_ending_on_save(), mtm);
    for ending in LineEnding::ALL {
        let item = endings.item(ending.label(), Some(sel!(setLineEnding:)), "", none);
        item.setTag(ending.index() as isize);
    }
    format.submenu(strings::line_ending_on_save(), &endings.menu);
    bar.submenu(strings::format(), &format.menu);

    // Ver
    let view = Builder::new(strings::view(), mtm);
    view.cmd(strings::zoom_in(), sel!(zoomIn:), "+");
    view.cmd(strings::zoom_in(), sel!(zoomIn:), "=")
        .setHidden(true);
    view.cmd(strings::zoom_out(), sel!(zoomOut:), "-");
    view.cmd(strings::reset_zoom(), sel!(resetZoom:), "0");
    view.separator();
    view.item(
        strings::markdown_formatting(),
        Some(sel!(toggleMarkdown:)),
        "",
        none,
    );
    view.item(
        strings::show_marks(),
        Some(sel!(toggleFormattingMarks:)),
        "m",
        shift_cmd,
    );
    view.item(
        strings::status_bar(),
        Some(sel!(toggleStatusBar:)),
        "",
        none,
    );
    view.item(strings::show_tab_bar(), Some(sel!(toggleTabBar:)), "", none);
    view.item(
        strings::show_all_tabs(),
        Some(sel!(toggleTabOverview:)),
        "\\",
        shift_cmd,
    );
    view.separator();
    view.item(
        strings::full_screen(),
        Some(sel!(toggleFullScreen:)),
        "f",
        ctrl_cmd,
    );
    bar.submenu(strings::view(), &view.menu);

    // Ventana
    let window = Builder::new(strings::window(), mtm);
    window.cmd(strings::minimize(), sel!(performMiniaturize:), "m");
    window.item(strings::zoom_window(), Some(sel!(performZoom:)), "", none);
    window.separator();
    window.item(strings::next_tab(), Some(sel!(selectNextTab:)), "\t", ctrl);
    window.item(
        strings::previous_tab(),
        Some(sel!(selectPreviousTab:)),
        "\t",
        ctrl | NSEventModifierFlags::Shift,
    );
    window.item(
        strings::move_tab(),
        Some(sel!(moveTabToNewWindow:)),
        "",
        none,
    );
    window.item(
        strings::merge_windows(),
        Some(sel!(mergeAllWindows:)),
        "",
        none,
    );
    window.separator();
    window.item(
        strings::bring_all_to_front(),
        Some(sel!(arrangeInFront:)),
        "",
        none,
    );
    app.setWindowsMenu(Some(&window.menu));
    bar.submenu(strings::window(), &window.menu);

    // Ayuda
    let help = Builder::new(strings::help(), mtm);
    help.item(
        strings::transparency(),
        Some(sel!(openTransparency:)),
        "",
        none,
    );
    help.item(strings::github(), Some(sel!(openRepository:)), "", none);
    app.setHelpMenu(Some(&help.menu));
    bar.submenu(strings::help(), &help.menu);

    app.setMainMenu(Some(&bar.menu));
}
