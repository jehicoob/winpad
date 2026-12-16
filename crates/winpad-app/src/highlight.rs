//! Resaltado de Markdown: aplica atributos de presentación (tamaño, negrita, cursiva,
//! tachado, color) a los párrafos editados. Solo cambia cómo se ve: el archivo guardado es
//! el texto tal cual, con sus marcas.

use objc2::Message;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSColor, NSFont, NSFontAttributeName, NSFontDescriptorSymbolicTraits,
    NSForegroundColorAttributeName, NSStrikethroughStyleAttributeName, NSTextStorage,
    NSUnderlineStyleAttributeName,
};
use objc2_foundation::{NSDictionary, NSNumber, NSRange, NSString};
use winpad_core::markdown::{SpanKind, spans};

/// Escala de los títulos respecto al texto.
fn heading_scale(level: u8) -> f64 {
    match level {
        1 => 1.6,
        2 => 1.35,
        3 => 1.15,
        _ => 1.0,
    }
}

/// Cómo se presenta el texto.
#[derive(Debug, Clone, Copy)]
pub struct Mode {
    /// Formato Markdown activado (si no, texto plano sin resaltar).
    pub markdown: bool,
    /// Vista «Formateado»: las marcas no se ven…
    pub hide_marks: bool,
    /// …salvo en las líneas que toca la selección, para editar sin ir a ciegas.
    pub reveal: NSRange,
}

/// Tamaño de las marcas ocultas: prácticamente sin ancho (0 haría usar el tamaño por defecto).
const HIDDEN_SIZE: f64 = 0.01;

/// Restablece los párrafos que contienen `range` y los resalta según `mode`.
pub fn restyle(storage: &NSTextStorage, range: NSRange, base: &NSFont, mode: Mode) {
    let string = storage.string();
    let length = string.length();
    if length == 0 {
        return;
    }
    let location = range.location.min(length);
    let range = NSRange::new(location, range.length.min(length - location));
    let paragraphs = string.paragraphRangeForRange(range);

    let base_attrs = attributes(&[
        // SAFETY: constantes del sistema.
        (unsafe { NSFontAttributeName }, base.as_ref()),
        (
            unsafe { NSForegroundColorAttributeName },
            NSColor::labelColor().as_ref(),
        ),
    ]);
    // SAFETY: atributos de AppKit con sus tipos correctos; rango dentro del texto.
    unsafe { storage.setAttributes_range(Some(&base_attrs), paragraphs) };
    if !mode.markdown {
        return;
    }
    let reveal_end = mode.reveal.location + mode.reveal.length;

    let text = string.substringWithRange(paragraphs).to_string();
    let mut line_start = paragraphs.location;
    for line in text.split('\n') {
        let line_len = line.encode_utf16().count();
        let line_end = line_start + line_len;
        let hide =
            mode.hide_marks && !(mode.reveal.location <= line_end && reveal_end >= line_start);
        // Primero los títulos (cambian el tamaño) y después el resto encima.
        let mut found = spans(line);
        found.sort_by_key(|span| !matches!(span.kind, SpanKind::Heading(_)));
        for span in found.into_iter().filter(|span| span.end > span.start) {
            let r = NSRange::new(line_start + span.start, span.end - span.start);
            if hide && span.kind == SpanKind::Syntax {
                conceal(storage, r);
            } else {
                apply(storage, r, span.kind, base);
            }
        }
        line_start = line_end + 1;
    }
}

fn apply(storage: &NSTextStorage, range: NSRange, kind: SpanKind, base: &NSFont) {
    // SAFETY (todo el bloque): claves de atributos de AppKit con valores del tipo esperado
    // y rangos dentro del párrafo que se está resaltando.
    unsafe {
        match kind {
            SpanKind::Heading(level) => {
                let size = base.pointSize() * heading_scale(level);
                let font = with_traits(base, NSFontDescriptorSymbolicTraits::TraitBold, size);
                storage.addAttribute_value_range(NSFontAttributeName, &font, range);
            }
            SpanKind::Bold | SpanKind::Italic => {
                let trait_ = if kind == SpanKind::Bold {
                    NSFontDescriptorSymbolicTraits::TraitBold
                } else {
                    NSFontDescriptorSymbolicTraits::TraitItalic
                };
                // Combina con lo que ya tenga (título, negrita + cursiva).
                let current = font_at(storage, range.location).unwrap_or_else(|| base.retain());
                let size = current.pointSize();
                let font = with_traits(&current, trait_, size);
                storage.addAttribute_value_range(NSFontAttributeName, &font, range);
            }
            SpanKind::Strikethrough => {
                storage.addAttribute_value_range(
                    NSStrikethroughStyleAttributeName,
                    &NSNumber::new_isize(1),
                    range,
                );
            }
            SpanKind::Link => {
                storage.addAttribute_value_range(
                    NSForegroundColorAttributeName,
                    &NSColor::linkColor(),
                    range,
                );
                storage.addAttribute_value_range(
                    NSUnderlineStyleAttributeName,
                    &NSNumber::new_isize(1),
                    range,
                );
            }
            SpanKind::Syntax | SpanKind::ListMarker => {
                storage.addAttribute_value_range(
                    NSForegroundColorAttributeName,
                    &NSColor::tertiaryLabelColor(),
                    range,
                );
            }
        }
    }
}

/// Oculta una marca: sigue en el texto (y en el archivo), pero sin ancho ni color.
fn conceal(storage: &NSTextStorage, range: NSRange) {
    let tiny = NSFont::systemFontOfSize(HIDDEN_SIZE);
    // SAFETY: claves de atributos de AppKit con valores del tipo esperado; rango válido.
    unsafe {
        storage.addAttribute_value_range(NSFontAttributeName, &tiny, range);
        storage.addAttribute_value_range(
            NSForegroundColorAttributeName,
            &NSColor::clearColor(),
            range,
        );
    }
}

/// La misma fuente con los rasgos añadidos (si la familia no los tiene, la original).
fn with_traits(font: &NSFont, add: NSFontDescriptorSymbolicTraits, size: f64) -> Retained<NSFont> {
    let descriptor = font.fontDescriptor();
    let traits = descriptor.symbolicTraits() | add;
    let wanted = descriptor.fontDescriptorWithSymbolicTraits(traits);
    NSFont::fontWithDescriptor_size(&wanted, size)
        .or_else(|| NSFont::fontWithDescriptor_size(&descriptor, size))
        .unwrap_or_else(|| font.retain())
}

fn font_at(storage: &NSTextStorage, index: usize) -> Option<Retained<NSFont>> {
    // SAFETY: índice dentro del texto; el atributo de fuente es un NSFont.
    unsafe {
        storage
            .attribute_atIndex_effectiveRange(NSFontAttributeName, index, std::ptr::null_mut())
            .and_then(|font| font.downcast::<NSFont>().ok())
    }
}

fn attributes(pairs: &[(&NSString, &AnyObject)]) -> Retained<NSDictionary<NSString, AnyObject>> {
    let keys: Vec<&NSString> = pairs.iter().map(|(k, _)| *k).collect();
    let values: Vec<&AnyObject> = pairs.iter().map(|(_, v)| *v).collect();
    NSDictionary::from_slices(&keys, &values)
}
