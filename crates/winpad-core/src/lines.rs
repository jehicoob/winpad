//! Índice de los inicios de línea. Se actualiza con cada edición, así que saber en qué
//! línea está el cursor no obliga a recorrer el texto: en un archivo de cientos de MB,
//! recorrerlo en cada tecla se notaría.

/// Inicios de línea en unidades UTF-16 (como cuenta AppKit), en orden. Siempre hay al
/// menos uno: el del principio del texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineIndex {
    starts: Vec<usize>,
}

impl Default for LineIndex {
    fn default() -> Self {
        Self { starts: vec![0] }
    }
}

impl LineIndex {
    pub fn new(text: &str) -> Self {
        let mut index = Self::default();
        index.replace(0, 0, text);
        index
    }

    /// Refleja que `old_len` unidades a partir de `start` se han sustituido por `new`.
    pub fn replace(&mut self, start: usize, old_len: usize, new: &str) {
        let mut added = Vec::new();
        let mut end = start;
        for c in new.chars() {
            end += c.len_utf16();
            if c == '\n' {
                added.push(end);
            }
        }
        // Un salto dentro del tramo sustituido abría línea justo después de él.
        let old_end = start + old_len;
        let from = self.starts.partition_point(|&s| s <= start);
        let to = self.starts.partition_point(|&s| s <= old_end);
        let shifted = from + added.len();
        self.starts.splice(from..to, added);
        for s in &mut self.starts[shifted..] {
            *s = *s - old_end + end;
        }
    }

    /// Número de líneas (un texto vacío tiene una).
    pub fn count(&self) -> usize {
        self.starts.len()
    }

    /// Línea y columna, desde 1, del desplazamiento `offset`.
    pub fn line_col(&self, offset: usize) -> (usize, usize) {
        let line = self.starts.partition_point(|&s| s <= offset);
        (line, offset - self.starts[line - 1] + 1)
    }

    /// Desplazamiento del inicio de la línea `line` (desde 1), o `None` si no existe.
    pub fn start(&self, line: usize) -> Option<usize> {
        self.starts.get(line.checked_sub(1)?).copied()
    }
}
