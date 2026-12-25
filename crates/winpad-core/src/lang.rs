//! Idioma de la interfaz. El núcleo no guarda cuál está activo: lo recibe la función que
//! escribe un texto para el usuario.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    Es,
    En,
}

impl Lang {
    /// Idioma para un código de macOS (`es`, `es-419`, `en-GB`…). Lo que no es español usa
    /// inglés.
    pub fn from_code(code: &str) -> Self {
        let language = code.split(['-', '_']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case("es") {
            Lang::Es
        } else {
            Lang::En
        }
    }
}
