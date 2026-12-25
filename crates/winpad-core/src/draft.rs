//! Copia de recuperación de una nota sin guardar: una cabecera corta y el texto en UTF-8.
//!
//! ```text
//! winpad-draft 1
//! order 0
//! encoding 4
//! ending 0
//! modified 1766700000000
//! path /ruta/al/archivo.txt
//!
//! texto…
//! ```

use crate::encoding::Encoding;
use crate::line_ending::LineEnding;

const HEADER: &str = "winpad-draft 1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// Posición entre las pestañas abiertas.
    pub order: usize,
    pub encoding: Encoding,
    pub line_ending: LineEnding,
    /// Archivo al que pertenece; `None` si la nota nunca se guardó.
    pub path: Option<String>,
    /// Fecha del archivo (milisegundos) cuando se hizo la copia, para saber si otra app lo
    /// cambió después.
    pub modified: Option<u64>,
    /// El texto del editor, con finales `\n`.
    pub text: String,
}

impl Draft {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = format!(
            "{HEADER}\norder {}\nencoding {}\nending {}\n",
            self.order,
            self.encoding.index(),
            self.line_ending.index()
        );
        if let Some(modified) = self.modified {
            out.push_str(&format!("modified {modified}\n"));
        }
        if let Some(path) = &self.path {
            // Una ruta puede llevar saltos de línea; aquí ocuparían otra cabecera.
            let escaped = path.replace('\\', "\\\\").replace('\n', "\\n");
            out.push_str(&format!("path {escaped}\n"));
        }
        out.push('\n');
        out.push_str(&self.text);
        out.into_bytes()
    }

    /// `None` si no es una copia de winpad o está dañada.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let (header, text) = std::str::from_utf8(bytes).ok()?.split_once("\n\n")?;
        let mut lines = header.split('\n');
        if lines.next() != Some(HEADER) {
            return None;
        }
        let mut draft = Draft {
            order: 0,
            encoding: Encoding::Utf8,
            line_ending: LineEnding::Lf,
            path: None,
            modified: None,
            text: text.to_owned(),
        };
        for line in lines {
            let (key, value) = line.split_once(' ')?;
            match key {
                "order" => draft.order = value.parse().ok()?,
                "encoding" => draft.encoding = Encoding::from_index(value.parse().ok()?)?,
                "ending" => draft.line_ending = LineEnding::from_index(value.parse().ok()?)?,
                "modified" => draft.modified = Some(value.parse().ok()?),
                "path" => draft.path = Some(unescape(value)),
                _ => return None,
            }
        }
        Some(draft)
    }
}

fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            },
            _ => out.push(c),
        }
    }
    out
}
