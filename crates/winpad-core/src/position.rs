//! Posiciones del editor. AppKit cuenta en unidades UTF-16; la barra de estado y «Ir a
//! la línea» hablan de líneas y columnas desde 1, como el Bloc de notas.

/// Línea y columna (desde 1) del desplazamiento `utf16_offset` en un texto con `\n`.
/// La columna cuenta unidades UTF-16, igual que el Bloc de notas de Windows.
pub fn line_col(text: &str, utf16_offset: usize) -> (usize, usize) {
    let (mut line, mut col, mut seen) = (1, 1, 0);
    for c in text.chars() {
        if seen >= utf16_offset {
            break;
        }
        seen += c.len_utf16();
        if c == '\n' {
            line += 1;
            col = 1;
        } else {
            col += c.len_utf16();
        }
    }
    (line, col)
}

/// Número de líneas (un texto vacío tiene una).
pub fn line_count(text: &str) -> usize {
    text.matches('\n').count() + 1
}

/// Desplazamiento UTF-16 del inicio de la línea `line` (desde 1), o `None` si no existe.
pub fn line_start(text: &str, line: usize) -> Option<usize> {
    if line == 0 {
        return None;
    }
    if line == 1 {
        return Some(0);
    }
    let mut current = 1;
    let mut offset = 0;
    for c in text.chars() {
        offset += c.len_utf16();
        if c == '\n' {
            current += 1;
            if current == line {
                return Some(offset);
            }
        }
    }
    None
}
