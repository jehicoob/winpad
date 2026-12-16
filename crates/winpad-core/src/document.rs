//! Cargar y guardar documentos: bytes ⇄ (texto con `\n`, codificación, final de línea).

use crate::encoding::{self, EncodeError, Encoding};
use crate::line_ending::{self, LineEnding};

/// Tamaño máximo que se abre (el editor no está pensado para archivos gigantes).
pub const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedText {
    /// Texto con finales `\n`, listo para el editor.
    pub text: String,
    pub encoding: Encoding,
    pub line_ending: LineEnding,
    /// Había bytes no válidos para la codificación detectada (se ven como �).
    pub lossy: bool,
    /// Había finales de línea mezclados (al guardar quedarán todos iguales).
    pub mixed_line_endings: bool,
    /// Parece un archivo binario (contiene bytes nulos): editarlo puede dañarlo.
    pub looks_binary: bool,
}

impl LoadedText {
    /// `true` si guardar sin cambios no reproduciría exactamente el archivo original.
    pub fn may_alter_file(&self) -> bool {
        self.lossy || self.mixed_line_endings || self.looks_binary
    }
}

/// Decodifica un archivo. `default_ending` se usa si el texto no tiene finales de línea.
pub fn load(bytes: &[u8], default_ending: LineEnding) -> LoadedText {
    let decoded = encoding::decode(bytes);
    let looks_binary = decoded.text.contains('\0');
    let normalized = line_ending::normalize(&decoded.text, default_ending);
    LoadedText {
        text: normalized.text,
        encoding: decoded.encoding,
        line_ending: normalized.ending,
        lossy: decoded.lossy,
        mixed_line_endings: normalized.mixed,
        looks_binary,
    }
}

/// Codifica el texto del editor con la codificación y el final de línea del documento.
pub fn save(text: &str, encoding: Encoding, ending: LineEnding) -> Result<Vec<u8>, EncodeError> {
    encoding::encode(&line_ending::apply(text, ending), encoding)
}
