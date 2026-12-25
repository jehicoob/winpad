//! El documento: una subclase de `NSDocument` (abrir, guardar, cambios sin guardar,
//! deshacer y restauración de ventanas los da AppKit). Toda la conversión de bytes la
//! hace `winpad-core`.

use std::cell::{Cell, RefCell};

use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAlert, NSAlertStyle, NSDocument, NSDocumentChangeType, NSDocumentController, NSMenuItem,
    NSPrintOperation, NSSavePanel, NSTextDelegate, NSTextField, NSTextInputClient, NSTextStorage,
    NSTextStorageDelegate, NSTextStorageEditActions, NSTextView, NSTextViewDelegate, NSToolbar,
    NSToolbarDelegate, NSToolbarItem, NSWindowController,
};
use objc2_foundation::{
    NSArray, NSCocoaErrorDomain, NSData, NSDate, NSDateFormatter, NSDateFormatterStyle,
    NSDictionary, NSError, NSLocalizedDescriptionKey, NSLocalizedFailureReasonErrorKey,
    NSLocalizedRecoverySuggestionErrorKey, NSNotification, NSObject, NSObjectProtocol, NSPoint,
    NSRange, NSRect, NSSize, NSString, NSUUID, NSUserCancelledError,
};
use winpad_core::markdown::{self, Block, Edit, Inline};
use winpad_core::{Draft, Encoding, LineEnding, LineIndex};

use crate::editor::Editor;
use crate::highlight::{self, Mode};
use crate::{drafts, settings, strings, toolbar};

/// Final de línea de los documentos nuevos y de los archivos sin saltos de línea.
const DEFAULT_LINE_ENDING: LineEnding = LineEnding::Lf;
const ERROR_DOMAIN: &str = "io.github.jehicoob.winpad";
/// Nombre con el que AppKit guarda el tamaño y la posición de la ventana.
const WINDOW_FRAME_NAME: &str = "winpad.document";
/// A partir de aquí winpad pregunta antes de abrir.
const LARGE_FILE_BYTES: usize = 200 * 1024 * 1024;
/// Hasta aquí se aplica el formato Markdown; un archivo mayor se ve como texto sin más.
const MARKDOWN_MAX_BYTES: usize = 2 * 1024 * 1024;

pub struct State {
    /// Texto cargado, hasta que existe el editor (después, el texto vive en el editor).
    pending_text: String,
    encoding: Encoding,
    line_ending: LineEnding,
    /// Demasiado grande para el formato Markdown.
    plain: bool,
    /// Avisos de carga que se muestran al abrir la ventana.
    warnings: Vec<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pending_text: String::new(),
            encoding: Encoding::Utf8,
            line_ending: DEFAULT_LINE_ENDING,
            plain: false,
            warnings: Vec::new(),
        }
    }
}

#[derive(Default)]
pub struct Ivars {
    state: RefCell<State>,
    editor: RefCell<Option<Editor>>,
    /// Inicios de línea del texto del editor, al día con cada edición.
    lines: RefCell<LineIndex>,
    /// Codificación pedida en «Reabrir con codificación», para la próxima lectura.
    reopen_as: Cell<Option<Encoding>>,
    /// La ventana ya se mostró una vez (cursor al inicio y avisos solo la primera).
    shown: Cell<bool>,
    /// Párrafos (posición, longitud) que muestran sus marcas en la vista «Formateado».
    revealed: Cell<(usize, usize)>,
    /// Nombre de su copia de recuperación; se elige la primera vez que hace falta.
    draft_id: RefCell<Option<String>>,
    /// Sube con cada cambio, para saber si la copia está al día.
    revision: Cell<u64>,
    draft_revision: Cell<u64>,
    /// Hay un restyle explícito en curso (el delegado del almacenamiento no lo repite).
    restyling: Cell<bool>,
}

define_class!(
    // SAFETY: NSDocument admite subclases; no implementamos Drop y los ivars son RefCell.
    #[unsafe(super(NSDocument, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WinpadDocument"]
    #[ivars = Ivars]
    pub struct WinpadDocument;

    impl WinpadDocument {
        // SAFETY: inicializador designado de NSObject; NSDocument lo llama desde
        // `initWithType:error:` e `initWithContentsOfURL:ofType:error:`.
        #[unsafe(method_id(init))]
        fn init(this: Allocated<Self>) -> Option<Retained<Self>> {
            let this = this.set_ivars(Ivars::default());
            unsafe { msg_send![super(this), init] }
        }

        // Guardado clásico: al cerrar con cambios, pregunta.
        // SAFETY: firma de `+ (BOOL)autosavesInPlace`.
        #[unsafe(method(autosavesInPlace))]
        fn autosaves_in_place() -> bool {
            false
        }

        // SAFETY: firma de `- (BOOL)readFromData:ofType:error:`.
        #[unsafe(method(readFromData:ofType:error:))]
        fn read_from_data(
            &self,
            data: &NSData,
            _type_name: &NSString,
            out_error: *mut *mut NSError,
        ) -> bool {
            self.read(data, out_error)
        }

        // SAFETY: firma de `- (NSData *)dataOfType:error:` (devuelve autoliberado).
        #[unsafe(method(dataOfType:error:))]
        fn data_of_type(&self, _type_name: &NSString, out_error: *mut *mut NSError) -> *mut NSData {
            let text = self.current_text();
            let (encoding, line_ending) = {
                let state = self.ivars().state.borrow();
                (state.encoding, state.line_ending)
            };
            match winpad_core::save(&text, encoding, line_ending) {
                Ok(bytes) => Retained::autorelease_return(NSData::with_bytes(&bytes)),
                Err(err) => {
                    set_error(
                        out_error,
                        &err.message(strings::lang()),
                        strings::encode_suggestion(),
                    );
                    std::ptr::null_mut()
                }
            }
        }

        // SAFETY: firma de `- (void)makeWindowControllers`.
        #[unsafe(method(makeWindowControllers))]
        fn make_window_controllers(&self) {
            let mtm = self.mtm();
            let text = std::mem::take(&mut self.ivars().state.borrow_mut().pending_text);
            let editor = Editor::new(
                &text,
                ProtocolObject::from_ref(self),
                ProtocolObject::from_ref(self),
                ProtocolObject::from_ref(self),
                mtm,
            );
            let controller =
                NSWindowController::initWithWindow(NSWindowController::alloc(mtm), Some(&editor.window));
            self.addWindowController(&controller);
            // Recuerda tamaño y posición entre sesiones; las ventanas siguientes se escalonan.
            controller.setShouldCascadeWindows(true);
            controller.setWindowFrameAutosaveName(&NSString::from_str(WINDOW_FRAME_NAME));
            *self.ivars().editor.borrow_mut() = Some(editor);
            self.apply_settings();
            self.refresh_status();
        }

        // SAFETY: firma de `- (void)showWindows`. AppKit la llama al mostrar el documento.
        #[unsafe(method(showWindows))]
        fn show_windows(&self) {
            // SAFETY: implementación de NSDocument.
            let _: () = unsafe { msg_send![super(self), showWindows] };
            let first_time = !self.ivars().shown.replace(true);
            if first_time {
                if let Some(editor) = self.ivars().editor.borrow().as_ref() {
                    // El cursor empieza al principio del archivo.
                    let start = NSRange::new(0, 0);
                    editor.window.makeFirstResponder(Some(&editor.text_view));
                    editor.text_view.setSelectedRange(start);
                    editor.text_view.scrollRangeToVisible(start);
                }
                self.show_load_warnings();
            }
        }

        // SAFETY: firma de `- (BOOL)prepareSavePanel:`.
        #[unsafe(method(prepareSavePanel:))]
        fn prepare_save_panel(&self, panel: &NSSavePanel) -> bool {
            // Permite cualquier extensión (.md, .csv, .log…), no solo .txt.
            panel.setAllowsOtherFileTypes(true);
            panel.setExtensionHidden(false);
            true
        }

        // SAFETY: firma de `- (NSPrintOperation *)printOperationWithSettings:error:`.
        #[unsafe(method(printOperationWithSettings:error:))]
        fn print_operation(
            &self,
            _settings: &NSDictionary,
            out_error: *mut *mut NSError,
        ) -> *mut NSPrintOperation {
            let editor = self.ivars().editor.borrow();
            match editor.as_ref() {
                Some(editor) => {
                    let operation = NSPrintOperation::printOperationWithView_printInfo(
                        &editor.text_view,
                        &self.printInfo(),
                    );
                    Retained::autorelease_return(operation)
                }
                None => {
                    set_error(
                        out_error,
                        strings::nothing_to_print(),
                        strings::nothing_to_print_hint(),
                    );
                    std::ptr::null_mut()
                }
            }
        }

        // ── Acciones de menú (llegan por la cadena de respuesta) ─────────────────────

        // SAFETY: firma de acción estándar `- (void)action:(id)sender`. La etiqueta del
        // menú es el índice de `Encoding::ALL`.
        #[unsafe(method(setEncoding:))]
        fn set_encoding(&self, sender: Option<&NSMenuItem>) {
            let Some(encoding) = sender.and_then(|item| usize::try_from(item.tag()).ok())
                .and_then(Encoding::from_index)
            else {
                return;
            };
            let changed = {
                let mut state = self.ivars().state.borrow_mut();
                std::mem::replace(&mut state.encoding, encoding) != encoding
            };
            if changed {
                self.touch();
                self.updateChangeCount(NSDocumentChangeType::ChangeDone);
                self.refresh_status();
            }
        }

        // SAFETY: ver arriba. La etiqueta es el índice de `Encoding::ALL`.
        #[unsafe(method(reopenWithEncoding:))]
        fn reopen_with_encoding(&self, sender: Option<&NSMenuItem>) {
            if let Some(encoding) = sender.and_then(|item| usize::try_from(item.tag()).ok())
                .and_then(Encoding::from_index)
            {
                self.reopen(encoding);
            }
        }

        // SAFETY: ver arriba. La etiqueta es el índice de `LineEnding::ALL`.
        #[unsafe(method(setLineEnding:))]
        fn set_line_ending(&self, sender: Option<&NSMenuItem>) {
            let Some(ending) = sender.and_then(|item| usize::try_from(item.tag()).ok())
                .and_then(LineEnding::from_index)
            else {
                return;
            };
            let changed = {
                let mut state = self.ivars().state.borrow_mut();
                std::mem::replace(&mut state.line_ending, ending) != ending
            };
            if changed {
                self.touch();
                self.updateChangeCount(NSDocumentChangeType::ChangeDone);
                self.refresh_status();
            }
        }

        // SAFETY: ver arriba.
        #[unsafe(method(goToLine:))]
        fn go_to_line(&self, _sender: Option<&AnyObject>) {
            self.run_go_to_line();
        }

        // SAFETY: ver arriba.
        #[unsafe(method(insertDateTime:))]
        fn insert_date_time(&self, _sender: Option<&AnyObject>) {
            let editor = self.ivars().editor.borrow();
            let Some(editor) = editor.as_ref() else { return };
            let stamp = NSString::from_str(&date_time_stamp());
            let range = editor.text_view.selectedRange();
            // `insertText` pasa por deshacer y por los avisos de cambio, como al teclear.
            // SAFETY: NSString es un argumento válido para `insertText:replacementRange:`.
            unsafe { editor.text_view.insertText_replacementRange(&stamp, range) };
        }

        // SAFETY: ver arriba.
        #[unsafe(method(zoomIn:))]
        fn zoom_in(&self, _sender: Option<&AnyObject>) {
            self.change_zoom(Some(1));
        }

        // SAFETY: ver arriba.
        #[unsafe(method(zoomOut:))]
        fn zoom_out(&self, _sender: Option<&AnyObject>) {
            self.change_zoom(Some(-1));
        }

        // SAFETY: ver arriba.
        #[unsafe(method(resetZoom:))]
        fn reset_zoom(&self, _sender: Option<&AnyObject>) {
            self.change_zoom(None);
        }

        // SAFETY: ver arriba. Preferencia global: se aplica a todas las pestañas.
        #[unsafe(method(toggleWordWrap:))]
        fn toggle_word_wrap(&self, _sender: Option<&AnyObject>) {
            settings::set_word_wrap(!settings::word_wrap());
            apply_settings_to_all(self.mtm());
        }

        // SAFETY: ver arriba. Preferencia global.
        #[unsafe(method(toggleStatusBar:))]
        fn toggle_status_bar(&self, _sender: Option<&AnyObject>) {
            settings::set_status_bar(!settings::status_bar());
            apply_settings_to_all(self.mtm());
        }

        // Botón «+» de la barra de pestañas y ⌘T.
        // SAFETY: ver arriba.
        #[unsafe(method(newWindowForTab:))]
        fn new_window_for_tab(&self, _sender: Option<&AnyObject>) {
            // SAFETY: acción estándar de NSDocumentController sin emisor.
            unsafe { NSDocumentController::sharedDocumentController(self.mtm()).newDocument(None) };
        }

        // ── Formato (barra de formato y menú Formato) ───────────────────────────────

        // SAFETY: ver arriba.
        #[unsafe(method(toggleBold:))]
        fn toggle_bold(&self, _sender: Option<&AnyObject>) {
            self.format(|t, s, e| markdown::toggle_inline(t, s, e, Inline::Bold));
        }

        // SAFETY: ver arriba.
        #[unsafe(method(toggleItalic:))]
        fn toggle_italic(&self, _sender: Option<&AnyObject>) {
            self.format(|t, s, e| markdown::toggle_inline(t, s, e, Inline::Italic));
        }

        // SAFETY: ver arriba.
        #[unsafe(method(toggleStrikethrough:))]
        fn toggle_strikethrough(&self, _sender: Option<&AnyObject>) {
            self.format(|t, s, e| markdown::toggle_inline(t, s, e, Inline::Strikethrough));
        }

        // SAFETY: ver arriba.
        #[unsafe(method(toggleBulletList:))]
        fn toggle_bullet_list(&self, _sender: Option<&AnyObject>) {
            self.format(|t, s, e| markdown::toggle_block(t, s, e, Block::Bullet));
        }

        // SAFETY: ver arriba.
        #[unsafe(method(toggleNumberedList:))]
        fn toggle_numbered_list(&self, _sender: Option<&AnyObject>) {
            self.format(|t, s, e| markdown::toggle_block(t, s, e, Block::Numbered));
        }

        // SAFETY: ver arriba. Etiqueta: nivel de título (0 = texto normal).
        #[unsafe(method(setParagraphStyle:))]
        fn set_paragraph_style(&self, sender: Option<&NSMenuItem>) {
            let level = sender.map_or(0, |item| item.tag()).clamp(0, 6) as u8;
            let block = if level == 0 { Block::Paragraph } else { Block::Heading(level) };
            self.format(|t, s, e| markdown::toggle_block(t, s, e, block));
        }

        // SAFETY: ver arriba.
        #[unsafe(method(insertLink:))]
        fn insert_link(&self, _sender: Option<&AnyObject>) {
            self.format(markdown::insert_link);
        }

        // SAFETY: ver arriba.
        #[unsafe(method(clearFormatting:))]
        fn clear_formatting(&self, _sender: Option<&AnyObject>) {
            self.format(markdown::clear_formatting);
        }

        // SAFETY: ver arriba. Preferencia global: vista «Formateado» o con marcas.
        #[unsafe(method(toggleFormattingMarks:))]
        fn toggle_formatting_marks(&self, _sender: Option<&AnyObject>) {
            settings::set_show_marks(!settings::show_marks());
            for document in documents(self.mtm()) {
                document.restyle_all();
            }
        }

        // SAFETY: ver arriba. Preferencia global: barra de formato, resaltado y listas.
        #[unsafe(method(toggleMarkdown:))]
        fn toggle_markdown(&self, _sender: Option<&AnyObject>) {
            settings::set_markdown(!settings::markdown());
            apply_settings_to_all(self.mtm());
        }

        // SAFETY: firma de `- (BOOL)validateMenuItem:`.
        #[unsafe(method(validateMenuItem:))]
        fn validate_menu_item(&self, item: &NSMenuItem) -> bool {
            self.validate(item)
        }
    }

    unsafe impl NSObjectProtocol for WinpadDocument {}

    unsafe impl NSTextStorageDelegate for WinpadDocument {
        // Resaltado de los párrafos editados (solo presentación, no cambia el texto).
        // SAFETY: firma de `textStorage:didProcessEditing:range:changeInLength:`.
        #[unsafe(method(textStorage:didProcessEditing:range:changeInLength:))]
        fn did_process_editing(
            &self,
            storage: &NSTextStorage,
            mask: NSTextStorageEditActions,
            range: NSRange,
            delta: isize,
        ) {
            if mask.contains(NSTextStorageEditActions::EditedCharacters) {
                let old_length = range.length.saturating_add_signed(-delta);
                let new = storage.string().substringWithRange(range).to_string();
                self.ivars().lines.borrow_mut().replace(range.location, old_length, &new);
                self.touch();
            }
            // Durante un restyle explícito (zoom, preferencias, cursor) ya se aplica todo.
            if self.ivars().restyling.get() {
                return;
            }
            self.restyle_range(storage, range);
        }
    }

    unsafe impl NSToolbarDelegate for WinpadDocument {
        // SAFETY: firma de `toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:`.
        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn toolbar_item(
            &self,
            _toolbar: &NSToolbar,
            identifier: &NSString,
            _will_insert: bool,
        ) -> Option<Retained<NSToolbarItem>> {
            toolbar::make_item(identifier, self.mtm())
        }

        // SAFETY: firma de `toolbarDefaultItemIdentifiers:`.
        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn default_items(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            toolbar::identifiers()
        }

        // SAFETY: firma de `toolbarAllowedItemIdentifiers:`.
        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn allowed_items(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            toolbar::identifiers()
        }
    }

    unsafe impl NSTextDelegate for WinpadDocument {
        // SAFETY: firma de `- (void)textDidChange:`.
        #[unsafe(method(textDidChange:))]
        fn text_did_change(&self, _notification: &NSNotification) {
            self.refresh_status();
        }
    }

    unsafe impl NSTextViewDelegate for WinpadDocument {
        // SAFETY: firma de `- (void)textViewDidChangeSelection:`.
        #[unsafe(method(textViewDidChangeSelection:))]
        fn text_view_did_change_selection(&self, _notification: &NSNotification) {
            self.refresh_status();
            self.reveal_caret_lines();
        }

        // Return dentro de una lista: continúa la lista (o la termina si está vacía).
        // SAFETY: firma de `- (BOOL)textView:doCommandBySelector:`.
        #[unsafe(method(textView:doCommandBySelector:))]
        fn do_command(&self, text_view: &NSTextView, command: Sel) -> bool {
            self.handle_command(text_view, command)
        }
    }
);

impl WinpadDocument {
    /// Hay algo nuevo que copiar.
    fn touch(&self) {
        let revision = &self.ivars().revision;
        revision.set(revision.get() + 1);
    }

    pub fn draft_id(&self) -> String {
        self.ivars()
            .draft_id
            .borrow_mut()
            .get_or_insert_with(|| NSUUID::new().UUIDString().to_string())
            .clone()
    }

    pub fn draft_is_stale(&self) -> bool {
        self.ivars().revision.get() != self.ivars().draft_revision.get()
    }

    pub fn mark_draft_saved(&self) {
        self.ivars().draft_revision.set(self.ivars().revision.get());
    }

    /// Longitud del texto en unidades UTF-16.
    pub fn length(&self) -> usize {
        self.storage().map_or(0, |storage| storage.length())
    }

    pub fn draft(&self, order: usize) -> Draft {
        let path = self.fileURL().and_then(|url| url.path());
        let path = path.map(|path| path.to_string());
        let state = self.ivars().state.borrow();
        Draft {
            order,
            encoding: state.encoding,
            line_ending: state.line_ending,
            modified: path.as_deref().and_then(drafts::modified),
            path,
            text: self.current_text(),
        }
    }

    /// Pone en esta pestaña lo que quedó sin guardar en la sesión anterior.
    pub fn apply_draft(&self, id: String, draft: Draft) {
        let own_file = self.fileURL().is_some();
        let changed_outside =
            own_file && draft.path.as_deref().and_then(drafts::modified) != draft.modified;
        {
            let mut state = self.ivars().state.borrow_mut();
            state.encoding = draft.encoding;
            state.line_ending = draft.line_ending;
            state.plain = draft.text.len() > MARKDOWN_MAX_BYTES;
            state.warnings.clear();
            if changed_outside {
                state.warnings.push(strings::changed_outside().to_owned());
            }
        }
        *self.ivars().draft_id.borrow_mut() = Some(id);
        if let Some(editor) = self.ivars().editor.borrow().as_ref() {
            editor.text_view.setString(&NSString::from_str(&draft.text));
        }
        self.updateChangeCount(NSDocumentChangeType::ChangeDone);
        self.mark_draft_saved();
        self.refresh_status();
        self.show_load_warnings();
    }

    /// Avisos de carga (binario, bytes no válidos, finales mezclados) en una hoja.
    fn show_load_warnings(&self) {
        let warnings = std::mem::take(&mut self.ivars().state.borrow_mut().warnings);
        if warnings.is_empty() {
            return;
        }
        let alert = NSAlert::new(self.mtm());
        alert.setAlertStyle(NSAlertStyle::Warning);
        alert.setMessageText(&NSString::from_str(strings::check_before_saving()));
        alert.setInformativeText(&NSString::from_str(&warnings.join("\n\n")));
        match self.windowForSheet() {
            Some(window) => alert.beginSheetModalForWindow_completionHandler(&window, None),
            None => {
                alert.runModal();
            }
        }
    }

    fn read(&self, data: &NSData, out_error: *mut *mut NSError) -> bool {
        // «Revertir» vuelve a leer un archivo que ya aceptaste.
        let first_time = self.ivars().editor.borrow().is_none();
        if first_time && data.len() > LARGE_FILE_BYTES && !self.confirm_large_file(data.len()) {
            set_cancelled(out_error);
            return false;
        }
        // SAFETY: `data` no cambia mientras se lee; así no se duplica un archivo grande.
        let bytes = unsafe { data.as_bytes_unchecked() };
        let loaded = match self.ivars().reopen_as.take() {
            Some(encoding) => winpad_core::load_as(bytes, encoding, DEFAULT_LINE_ENDING),
            None => winpad_core::load(bytes, DEFAULT_LINE_ENDING),
        };
        let mut warnings = Vec::new();
        if loaded.looks_binary {
            warnings.push(strings::looks_binary().to_owned());
        }
        if loaded.lossy {
            warnings.push(strings::lossy(loaded.encoding.label(strings::lang())));
        }
        if loaded.mixed_line_endings {
            warnings.push(strings::mixed_line_endings(loaded.line_ending.label()));
        }
        {
            let mut state = self.ivars().state.borrow_mut();
            state.encoding = loaded.encoding;
            state.line_ending = loaded.line_ending;
            state.plain = data.len() > MARKDOWN_MAX_BYTES;
            state.warnings = warnings;
            state.pending_text = loaded.text;
        }
        // «Revertir al guardado»: el editor ya existe y hay que sustituir su texto.
        if let Some(editor) = self.ivars().editor.borrow().as_ref() {
            let text = std::mem::take(&mut self.ivars().state.borrow_mut().pending_text);
            editor.text_view.setString(&NSString::from_str(&text));
            if let Some(undo) = self.undoManager() {
                undo.removeAllActions();
            }
        }
        self.refresh_status();
        true
    }

    fn confirm_large_file(&self, bytes: usize) -> bool {
        self.confirm(
            &strings::large_file(bytes / (1024 * 1024)),
            strings::large_file_info(),
            strings::open_anyway(),
        )
    }

    /// Pregunta con un botón de acción y «Cancelar».
    fn confirm(&self, message: &str, info: &str, action: &str) -> bool {
        let alert = NSAlert::new(self.mtm());
        alert.setMessageText(&NSString::from_str(message));
        alert.setInformativeText(&NSString::from_str(info));
        alert.addButtonWithTitle(&NSString::from_str(action));
        alert.addButtonWithTitle(&NSString::from_str(strings::cancel()));
        alert.runModal() == objc2_app_kit::NSAlertFirstButtonReturn
    }

    /// Vuelve a leer el archivo del disco con otra codificación.
    fn reopen(&self, encoding: Encoding) {
        let (Some(url), Some(kind)) = (self.fileURL(), self.fileType()) else {
            return;
        };
        if self.isDocumentEdited()
            && !self.confirm(
                strings::discard_changes(),
                strings::discard_changes_info(),
                strings::discard_and_reopen(),
            )
        {
            return;
        }
        self.ivars().reopen_as.set(Some(encoding));
        match self.revertToContentsOfURL_ofType_error(&url, &kind) {
            Ok(()) => self.show_load_warnings(),
            Err(error) => {
                self.ivars().reopen_as.set(None);
                self.presentError(&error);
            }
        }
    }

    /// El formato Markdown está activado y el archivo no es demasiado grande para él.
    fn markdown(&self) -> bool {
        settings::markdown() && !self.ivars().state.borrow().plain
    }

    fn validate(&self, item: &NSMenuItem) -> bool {
        let action = item.action();
        let state = self.ivars().state.borrow();
        let checked = |on: bool| {
            item.setState(if on {
                objc2_app_kit::NSControlStateValueOn
            } else {
                objc2_app_kit::NSControlStateValueOff
            })
        };
        if action == Some(sel!(setEncoding:)) {
            checked(usize::try_from(item.tag()).ok() == Some(state.encoding.index()));
            return true;
        }
        if action == Some(sel!(reopenWithEncoding:)) {
            checked(usize::try_from(item.tag()).ok() == Some(state.encoding.index()));
            return self.fileURL().is_some();
        }
        if action == Some(sel!(setLineEnding:)) {
            checked(usize::try_from(item.tag()).ok() == Some(state.line_ending.index()));
            return true;
        }
        if action == Some(sel!(toggleWordWrap:)) {
            checked(settings::word_wrap());
            return true;
        }
        if action == Some(sel!(toggleStatusBar:)) {
            checked(settings::status_bar());
            return true;
        }
        drop(state);
        if action == Some(sel!(toggleMarkdown:)) {
            checked(settings::markdown());
            return true;
        }
        if action == Some(sel!(toggleFormattingMarks:)) {
            checked(settings::show_marks());
            return self.markdown();
        }
        if is_formatting_action(action) {
            return self.markdown() && self.ivars().editor.borrow().is_some();
        }
        if is_own_action(action) {
            return self.ivars().editor.borrow().is_some();
        }
        // SAFETY: NSDocument implementa `validateMenuItem:` para sus propias acciones.
        unsafe { msg_send![super(self), validateMenuItem: item] }
    }

    /// El texto que se guardaría ahora mismo.
    fn current_text(&self) -> String {
        match self.ivars().editor.borrow().as_ref() {
            Some(editor) => editor.text_view.string().to_string(),
            None => self.ivars().state.borrow().pending_text.clone(),
        }
    }

    /// Aplica las preferencias globales (ajuste, barras, fuente) y vuelve a resaltar.
    fn apply_settings(&self) {
        if let Some(editor) = self.ivars().editor.borrow().as_ref() {
            editor.set_word_wrap(settings::word_wrap());
            editor.set_status_visible(settings::status_bar());
            editor.set_toolbar_visible(self.markdown());
            editor.apply_zoom();
        }
        self.restyle_all();
    }

    fn change_zoom(&self, steps: Option<i32>) {
        if let Some(editor) = self.ivars().editor.borrow().as_ref() {
            editor.change_zoom(steps);
        }
        self.restyle_all();
        self.refresh_status();
    }

    fn restyle_all(&self) {
        if let Some(storage) = self.storage() {
            self.restyle_explicit(&storage, NSRange::new(0, storage.length()));
        }
    }

    fn storage(&self) -> Option<Retained<NSTextStorage>> {
        let editor = self.ivars().editor.borrow();
        // SAFETY: el almacenamiento pertenece al text view.
        editor
            .as_ref()
            .and_then(|editor| unsafe { editor.text_view.textStorage() })
    }

    /// Resalta `range` con el modo actual (los párrafos que toca la selección muestran
    /// sus marcas si están ocultas).
    fn restyle_range(&self, storage: &NSTextStorage, range: NSRange) {
        let Ok(editor) = self.ivars().editor.try_borrow() else {
            return;
        };
        let Some(editor) = editor.as_ref() else {
            return;
        };
        let reveal = self.caret_paragraphs(&editor.text_view);
        self.ivars().revealed.set((reveal.location, reveal.length));
        let mode = Mode {
            markdown: self.markdown(),
            hide_marks: !settings::show_marks(),
            reveal,
        };
        highlight::restyle(storage, range, &editor.base_font(), mode);
    }

    /// Restyle fuera de una edición: agrupa los cambios y evita que el delegado lo repita.
    fn restyle_explicit(&self, storage: &NSTextStorage, range: NSRange) {
        self.ivars().restyling.set(true);
        storage.beginEditing();
        self.restyle_range(storage, range);
        storage.endEditing();
        self.ivars().restyling.set(false);
    }

    fn caret_paragraphs(&self, text_view: &NSTextView) -> NSRange {
        let string = text_view.string();
        let selection = text_view.selectedRange();
        let location = selection.location.min(string.length());
        let length = selection.length.min(string.length() - location);
        string.paragraphRangeForRange(NSRange::new(location, length))
    }

    /// Vista «Formateado»: al mover el cursor a otra línea, esa línea muestra sus marcas y
    /// la anterior vuelve a ocultarlas.
    fn reveal_caret_lines(&self) {
        if !self.markdown() || settings::show_marks() {
            return;
        }
        let Some(storage) = self.storage() else {
            return;
        };
        let new = {
            let editor = self.ivars().editor.borrow();
            let Some(editor) = editor.as_ref() else {
                return;
            };
            self.caret_paragraphs(&editor.text_view)
        };
        let (old_location, old_length) = self.ivars().revealed.get();
        if (old_location, old_length) == (new.location, new.length) {
            return;
        }
        let length = storage.length();
        if old_location < length {
            let old = NSRange::new(old_location, old_length.min(length - old_location));
            self.restyle_explicit(&storage, old);
        }
        self.restyle_explicit(&storage, new);
    }

    /// Aplica una edición de formato a la selección actual (con deshacer).
    fn format(&self, make: impl Fn(&str, usize, usize) -> Edit) {
        let editor = self.ivars().editor.borrow();
        let Some(editor) = editor.as_ref() else {
            return;
        };
        if !self.markdown() {
            return;
        }
        let text = editor.text_view.string().to_string();
        let selection = editor.text_view.selectedRange();
        let edit = make(
            &text,
            selection.location,
            selection.location + selection.length,
        );
        apply_edit(&editor.text_view, &edit);
    }

    /// Return en una lista (con el formato Markdown activado).
    fn handle_command(&self, text_view: &NSTextView, command: Sel) -> bool {
        if command != sel!(insertNewline:) || !self.markdown() {
            return false;
        }
        let selection = text_view.selectedRange();
        if selection.length != 0 {
            return false;
        }
        let text = text_view.string().to_string();
        match markdown::continue_list(&text, selection.location) {
            Some(edit) => {
                apply_edit(text_view, &edit);
                true
            }
            None => false,
        }
    }

    /// Barra de estado: «Lín. 3, col. 7 · 120 caracteres» | «100 % · Unix (LF) · UTF-8».
    fn refresh_status(&self) {
        let editor = self.ivars().editor.borrow();
        let Some(editor) = editor.as_ref() else {
            return;
        };
        let length = editor.text_view.string().length();
        let caret = editor.text_view.selectedRange().location.min(length);
        // Durante una edición el índice puede ir un paso por detrás; el aviso siguiente lo corrige.
        let Ok(lines) = self.ivars().lines.try_borrow() else {
            return;
        };
        let (line, col) = lines.line_col(caret);
        let state = self.ivars().state.borrow();
        let left = strings::status(line, col, length);
        let right = format!(
            "{} %   ·   {}   ·   {}",
            editor.zoom(),
            state.line_ending.label(),
            state.encoding.label(strings::lang())
        );
        editor.set_status(&left, &right);
    }

    fn run_go_to_line(&self) {
        let editor = self.ivars().editor.borrow();
        let Some(editor) = editor.as_ref() else {
            return;
        };
        let mtm = self.mtm();
        let caret = editor.text_view.selectedRange().location;
        let (lines, current) = {
            let index = self.ivars().lines.borrow();
            (index.count(), index.line_col(caret).0)
        };

        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str(strings::go_to_line()));
        alert.setInformativeText(&NSString::from_str(&strings::line_number(lines)));
        alert.addButtonWithTitle(&NSString::from_str(strings::go()));
        alert.addButtonWithTitle(&NSString::from_str(strings::cancel()));
        let field = NSTextField::initWithFrame(
            NSTextField::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(220.0, 24.0)),
        );
        field.setStringValue(&NSString::from_str(&current.to_string()));
        alert.setAccessoryView(Some(&field));
        alert.window().setInitialFirstResponder(Some(&field));
        if alert.runModal() != objc2_app_kit::NSAlertFirstButtonReturn {
            return;
        }
        let requested = field.stringValue().to_string().trim().parse::<usize>().ok();
        match requested.and_then(|line| self.ivars().lines.borrow().start(line)) {
            Some(offset) => {
                let range = NSRange::new(offset, 0);
                editor.text_view.setSelectedRange(range);
                editor.text_view.scrollRangeToVisible(range);
            }
            None => {
                let warning = NSAlert::new(mtm);
                warning.setMessageText(&NSString::from_str(strings::no_such_line()));
                warning.setInformativeText(&NSString::from_str(&strings::line_total(lines)));
                warning.runModal();
            }
        }
    }
}

/// Sustituye un rango como si lo hubiera escrito el usuario: pasa por deshacer, por los
/// avisos de cambio del documento y por el resaltado.
fn apply_edit(text_view: &NSTextView, edit: &Edit) {
    let range = NSRange::new(edit.start, edit.end - edit.start);
    let replacement = NSString::from_str(&edit.replacement);
    if text_view.shouldChangeTextInRange_replacementString(range, Some(&replacement)) {
        // SAFETY: el almacenamiento pertenece al text view; el rango viene de su texto.
        if let Some(storage) = unsafe { text_view.textStorage() } {
            storage.replaceCharactersInRange_withString(range, &replacement);
        }
        text_view.didChangeText();
    }
    let (location, length) = edit.selection;
    let range = NSRange::new(location, length);
    text_view.setSelectedRange(range);
    text_view.scrollRangeToVisible(range);
}

fn is_formatting_action(action: Option<Sel>) -> bool {
    [
        sel!(toggleBold:),
        sel!(toggleItalic:),
        sel!(toggleStrikethrough:),
        sel!(toggleBulletList:),
        sel!(toggleNumberedList:),
        sel!(setParagraphStyle:),
        sel!(insertLink:),
        sel!(clearFormatting:),
    ]
    .iter()
    .any(|own| Some(*own) == action)
}

fn is_own_action(action: Option<Sel>) -> bool {
    [
        sel!(goToLine:),
        sel!(insertDateTime:),
        sel!(zoomIn:),
        sel!(zoomOut:),
        sel!(resetZoom:),
    ]
    .iter()
    .any(|own| Some(*own) == action)
}

/// Los documentos abiertos, en orden.
pub fn documents(mtm: MainThreadMarker) -> Vec<Retained<WinpadDocument>> {
    NSDocumentController::sharedDocumentController(mtm)
        .documents()
        .iter()
        .filter_map(|document| document.downcast().ok())
        .collect()
}

/// Aplica los ajustes a todas las pestañas abiertas.
pub fn apply_settings_to_all(mtm: MainThreadMarker) {
    for document in documents(mtm) {
        document.apply_settings();
    }
}

/// Hora y fecha cortas en el formato del sistema (F5).
fn date_time_stamp() -> String {
    let now = NSDate::now();
    let time = NSDateFormatter::new();
    time.setTimeStyle(NSDateFormatterStyle::ShortStyle);
    time.setDateStyle(NSDateFormatterStyle::NoStyle);
    let date = NSDateFormatter::new();
    date.setDateStyle(NSDateFormatterStyle::ShortStyle);
    date.setTimeStyle(NSDateFormatterStyle::NoStyle);
    format!(
        "{} {}",
        time.stringFromDate(&now),
        date.stringFromDate(&now)
    )
}

/// El usuario canceló: AppKit no muestra ningún mensaje con este error.
fn set_cancelled(out_error: *mut *mut NSError) {
    if out_error.is_null() {
        return;
    }
    // SAFETY: dominio del sistema sin userInfo; puntero válido que pasa AppKit.
    unsafe {
        let error =
            NSError::errorWithDomain_code_userInfo(NSCocoaErrorDomain, NSUserCancelledError, None);
        *out_error = Retained::autorelease_ptr(error);
    }
}

/// Rellena el parámetro `error:` de AppKit con un mensaje para el usuario.
/// `reason` es el motivo; `suggestion`, qué puede hacer el usuario. AppKit sustituye la
/// descripción por su propio mensaje («no se ha podido guardar»), así que el motivo va
/// también como `NSLocalizedFailureReason` y la sugerencia como `RecoverySuggestion`.
fn set_error(out_error: *mut *mut NSError, reason: &str, suggestion: &str) {
    if out_error.is_null() {
        return;
    }
    // SAFETY: constantes del sistema.
    let keys: [&NSString; 3] = unsafe {
        [
            NSLocalizedDescriptionKey,
            NSLocalizedFailureReasonErrorKey,
            NSLocalizedRecoverySuggestionErrorKey,
        ]
    };
    let reason = NSString::from_str(reason);
    let suggestion = NSString::from_str(suggestion);
    let values: [&AnyObject; 3] = [reason.as_ref(), reason.as_ref(), suggestion.as_ref()];
    let user_info = NSDictionary::from_slices(&keys, &values);
    // SAFETY: diccionario NSString → objeto, el tipo que espera userInfo.
    let error = unsafe {
        NSError::errorWithDomain_code_userInfo(
            &NSString::from_str(ERROR_DOMAIN),
            1,
            Some(&user_info),
        )
    };
    // SAFETY: AppKit pasa un puntero válido a un `NSError *`; se entrega autoliberado.
    unsafe { *out_error = Retained::autorelease_ptr(error) };
}

pub fn register_class() {
    let _ = <WinpadDocument as objc2::ClassType>::class();
}
