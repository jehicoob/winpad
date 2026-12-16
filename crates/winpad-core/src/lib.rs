//! Núcleo de winpad, sin dependencias de macOS.
//!
//! Todo lo que puede estropear un archivo vive aquí, con tests: detectar y convertir
//! codificaciones ([`encoding`]), detectar y aplicar finales de línea ([`line_ending`]),
//! cargar y guardar documentos sin pérdidas ([`document`]) y traducir posiciones del
//! editor a líneas y columnas ([`position`]).

pub mod document;
pub mod encoding;
pub mod line_ending;
pub mod markdown;
pub mod position;

pub use document::{LoadedText, load, save};
pub use encoding::{EncodeError, Encoding};
pub use line_ending::LineEnding;
