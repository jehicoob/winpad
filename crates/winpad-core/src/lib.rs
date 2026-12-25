//! Núcleo de winpad, sin dependencias de macOS.
//!
//! Todo lo que puede estropear un archivo vive aquí, con tests: detectar y convertir
//! codificaciones ([`encoding`]), detectar y aplicar finales de línea ([`line_ending`]),
//! cargar y guardar documentos sin pérdidas ([`document`]) y traducir posiciones del
//! editor a líneas y columnas ([`lines`]). Los textos para el usuario salen en su idioma
//! ([`lang`]).

pub mod document;
pub mod draft;
pub mod encoding;
pub mod lang;
pub mod line_ending;
pub mod lines;
pub mod markdown;

pub use document::{LoadedText, load, load_as, save};
pub use draft::Draft;
pub use encoding::{EncodeError, Encoding};
pub use lang::Lang;
pub use line_ending::LineEnding;
pub use lines::LineIndex;
