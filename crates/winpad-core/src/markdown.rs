//! Formato al estilo del Bloc de notas de Windows 11: el texto se guarda como Markdown
//! plano (`**negrita**`, `- lista`, `# Título`) y la barra de formato solo inserta o quita
//! esas marcas. Aquí está la lógica pura: ediciones (con desplazamientos UTF-16, como
//! AppKit) y los tramos que la interfaz resalta. Nada de esto cambia la codificación ni
//! añade nada oculto al archivo.

/// Una sustitución sobre el texto: el rango UTF-16 `[start, end)` pasa a ser `replacement`
/// y después queda seleccionado `selection` (posición, longitud), también en UTF-16.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
    pub selection: (usize, usize),
}

/// Formato dentro de una línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inline {
    Bold,
    Italic,
    Strikethrough,
}

impl Inline {
    fn marker(self) -> (char, usize) {
        match self {
            Inline::Bold => ('*', 2),
            Inline::Italic => ('*', 1),
            Inline::Strikethrough => ('~', 2),
        }
    }

    /// ¿Una racha de `run` marcas contiene este formato? (`***x***` es negrita y cursiva).
    fn in_run(self, run: usize) -> bool {
        match self {
            Inline::Bold => run == 2 || run >= 3,
            Inline::Italic => run == 1 || run >= 3,
            Inline::Strikethrough => run >= 2,
        }
    }
}

/// Formato de línea completa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    /// Texto normal: quita títulos y listas.
    Paragraph,
    Heading(u8),
    Bullet,
    Numbered,
}

/// Prefijo de línea reconocido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefix {
    None,
    Heading(u8),
    /// Viñeta con su carácter (`-`, `*` o `+`).
    Bullet(char),
    Numbered(u32),
}

/// Línea analizada: sangría (bytes), prefijo y longitud en bytes de sangría + prefijo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineInfo {
    pub indent: usize,
    pub prefix: Prefix,
    pub prefix_end: usize,
}

pub fn parse_line(line: &str) -> LineInfo {
    let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
    let rest = &line[indent..];
    let hashes = rest.chars().take_while(|&c| c == '#').count();
    if indent == 0 && (1..=6).contains(&hashes) && rest[hashes..].starts_with(' ') {
        return LineInfo {
            indent,
            prefix: Prefix::Heading(hashes as u8),
            prefix_end: hashes + 1,
        };
    }
    let mut chars = rest.chars();
    if let (Some(c @ ('-' | '*' | '+')), Some(' ')) = (chars.next(), chars.next()) {
        return LineInfo {
            indent,
            prefix: Prefix::Bullet(c),
            prefix_end: indent + 2,
        };
    }
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if (1..=9).contains(&digits)
        && rest[digits..].starts_with(". ")
        && let Ok(n) = rest[..digits].parse()
    {
        return LineInfo {
            indent,
            prefix: Prefix::Numbered(n),
            prefix_end: indent + digits + 2,
        };
    }
    LineInfo {
        indent,
        prefix: Prefix::None,
        prefix_end: indent,
    }
}

/// Negrita, cursiva o tachado: lo pone o lo quita sobre la selección `[start, end)`.
pub fn toggle_inline(text: &str, start: usize, end: usize, style: Inline) -> Edit {
    let (sb, eb) = (byte_index(text, start), byte_index(text, end));
    let (ch, n) = style.marker();
    let selected = &text[sb..eb];

    // Las marcas están dentro de la selección: «**hola**» seleccionado.
    let lead = selected.chars().take_while(|&c| c == ch).count();
    let trail = selected.chars().rev().take_while(|&c| c == ch).count();
    if selected.chars().count() > 2 * n && style.in_run(lead) && style.in_run(trail) {
        let inner = &selected[n..selected.len() - n];
        return Edit {
            start,
            end,
            replacement: inner.to_owned(),
            selection: (start, utf16_len(inner)),
        };
    }
    // Las marcas rodean la selección: «**|hola|**» o el cursor entre «**|**».
    let before = text[..sb].chars().rev().take_while(|&c| c == ch).count();
    let after = text[eb..].chars().take_while(|&c| c == ch).count();
    if style.in_run(before) && style.in_run(after) {
        return Edit {
            start: start - n,
            end: end + n,
            replacement: selected.to_owned(),
            selection: (start - n, end - start),
        };
    }
    let marker: String = std::iter::repeat_n(ch, n).collect();
    Edit {
        start,
        end,
        replacement: format!("{marker}{selected}{marker}"),
        selection: (start + n, end - start),
    }
}

/// Título, lista o texto normal en las líneas que toca la selección. Si todas tienen ya
/// ese formato, lo quita (como un interruptor).
pub fn toggle_block(text: &str, start: usize, end: usize, block: Block) -> Edit {
    let (bs, be) = line_block(text, start, end);
    let original = &text[bs..be];
    let lines: Vec<&str> = original.split('\n').collect();
    let single = lines.len() == 1;
    let applies = |line: &str| single || !line.trim().is_empty();
    let has = |info: LineInfo| match (block, info.prefix) {
        (Block::Heading(h), Prefix::Heading(x)) => h == x,
        (Block::Bullet, Prefix::Bullet(_)) | (Block::Numbered, Prefix::Numbered(_)) => true,
        _ => false,
    };
    let remove = block == Block::Paragraph
        || lines
            .iter()
            .filter(|l| applies(l))
            .all(|l| has(parse_line(l)));

    let mut number = 0;
    let new_lines: Vec<String> = lines
        .iter()
        .map(|line| {
            if !applies(line) {
                return (*line).to_owned();
            }
            let info = parse_line(line);
            let indent = &line[..info.indent];
            let content = &line[info.prefix_end..];
            if remove {
                return format!("{indent}{content}");
            }
            match block {
                Block::Heading(h) => {
                    let hashes = "#".repeat(usize::from(h.clamp(1, 6)));
                    format!("{hashes} {}", format!("{indent}{content}").trim_start())
                }
                Block::Bullet => format!("{indent}- {content}"),
                Block::Numbered => {
                    number += 1;
                    format!("{indent}{number}. {content}")
                }
                Block::Paragraph => format!("{indent}{content}"),
            }
        })
        .collect();
    let replacement = new_lines.join("\n");

    let (bs16, be16) = (utf16_len(&text[..bs]), utf16_len(&text[..be]));
    let selection = if single && start == end {
        // El cursor se mueve con el texto de la línea.
        let delta = utf16_len(&replacement) as isize - (be16 - bs16) as isize;
        let caret = (start as isize + delta).max(bs16 as isize) as usize;
        (caret.min(bs16 + utf16_len(&replacement)), 0)
    } else {
        (bs16, utf16_len(&replacement))
    };
    Edit {
        start: bs16,
        end: be16,
        replacement,
        selection,
    }
}

/// Enlace: `[texto](https://)`, con la dirección seleccionada para escribirla.
pub fn insert_link(text: &str, start: usize, end: usize) -> Edit {
    let (sb, eb) = (byte_index(text, start), byte_index(text, end));
    let label = if sb == eb { "texto" } else { &text[sb..eb] };
    let replacement = format!("[{label}](https://)");
    let selection = if sb == eb {
        (start + 1, utf16_len(label))
    } else {
        (start + 1 + utf16_len(label) + 2, "https://".len())
    };
    Edit {
        start,
        end,
        replacement,
        selection,
    }
}

/// «Limpiar formato»: quita títulos, listas y marcas de negrita, cursiva y tachado de las
/// líneas que toca la selección (los enlaces se conservan).
pub fn clear_formatting(text: &str, start: usize, end: usize) -> Edit {
    let (bs, be) = line_block(text, start, end);
    let replacement = text[bs..be]
        .split('\n')
        .map(|line| {
            let info = parse_line(line);
            let content = format!("{}{}", &line[..info.indent], &line[info.prefix_end..]);
            content.replace("**", "").replace("~~", "").replace('*', "")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let bs16 = utf16_len(&text[..bs]);
    Edit {
        start: bs16,
        end: utf16_len(&text[..be]),
        selection: (bs16, utf16_len(&replacement)),
        replacement,
    }
}

/// Return dentro de una lista: continúa con la siguiente viñeta o número. En un elemento
/// vacío, termina la lista (quita la viñeta). `None`: Return normal.
pub fn continue_list(text: &str, caret: usize) -> Option<Edit> {
    let cb = byte_index(text, caret);
    let ls = text[..cb].rfind('\n').map_or(0, |i| i + 1);
    let le = text[cb..].find('\n').map_or(text.len(), |i| cb + i);
    let line = &text[ls..le];
    let info = parse_line(line);
    let next = match info.prefix {
        Prefix::Bullet(c) => format!("{}{c} ", &line[..info.indent]),
        Prefix::Numbered(n) => format!("{}{}. ", &line[..info.indent], n.saturating_add(1)),
        _ => return None,
    };
    if cb < ls + info.prefix_end {
        return None;
    }
    let ls16 = utf16_len(&text[..ls]);
    if line[info.prefix_end..].trim().is_empty() && cb == le {
        return Some(Edit {
            start: ls16,
            end: utf16_len(&text[..le]),
            replacement: String::new(),
            selection: (ls16, 0),
        });
    }
    let replacement = format!("\n{next}");
    Some(Edit {
        start: caret,
        end: caret,
        selection: (caret + utf16_len(&replacement), 0),
        replacement,
    })
}

/// Qué resaltar dentro de una línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanKind {
    Heading(u8),
    Bold,
    Italic,
    Strikethrough,
    Link,
    /// Marcas que la vista «Formateado» oculta (`**`, `~~`, `# `, `[`, `](…)`).
    Syntax,
    /// Viñeta o número de lista: siempre visible (hace de viñeta), atenuado.
    ListMarker,
}

/// Tramo de una línea, en unidades UTF-16 desde el inicio de la línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: SpanKind,
}

/// Tramos a resaltar en una línea (sin el `\n`).
pub fn spans(line: &str) -> Vec<Span> {
    let chars: Vec<char> = line.chars().collect();
    // pos[i] = desplazamiento UTF-16 del carácter i.
    let mut pos = Vec::with_capacity(chars.len() + 1);
    let mut acc = 0;
    for c in &chars {
        pos.push(acc);
        acc += c.len_utf16();
    }
    pos.push(acc);

    let mut out = Vec::new();
    let info = parse_line(line);
    let prefix_chars = line[..info.prefix_end].chars().count();
    let indent_chars = line[..info.indent].chars().count();
    match info.prefix {
        Prefix::Heading(h) => {
            out.push(Span {
                start: 0,
                end: acc,
                kind: SpanKind::Heading(h),
            });
            out.push(Span {
                start: 0,
                end: pos[prefix_chars],
                kind: SpanKind::Syntax,
            });
        }
        Prefix::Bullet(_) | Prefix::Numbered(_) => {
            out.push(Span {
                start: pos[indent_chars],
                end: pos[prefix_chars],
                kind: SpanKind::ListMarker,
            });
        }
        Prefix::None => {}
    }

    let mut i = prefix_chars;
    while i < chars.len() {
        let rest = &chars[i..];
        let pair = |a: char, b: char| rest.len() >= 2 && rest[0] == a && rest[1] == b;
        if pair('*', '*') || pair('~', '~') {
            let m = rest[0];
            let kind = if m == '*' {
                SpanKind::Bold
            } else {
                SpanKind::Strikethrough
            };
            if let Some(close) = find_pair(&chars, i + 2, m) {
                out.push(Span {
                    start: pos[i],
                    end: pos[i + 2],
                    kind: SpanKind::Syntax,
                });
                out.push(Span {
                    start: pos[i + 2],
                    end: pos[close],
                    kind,
                });
                out.push(Span {
                    start: pos[close],
                    end: pos[close + 2],
                    kind: SpanKind::Syntax,
                });
                i = close + 2;
                continue;
            }
        } else if rest[0] == '*' && rest.get(1).is_some_and(|c| !c.is_whitespace()) {
            if let Some(close) = (i + 1..chars.len()).find(|&j| {
                chars[j] == '*'
                    && !chars[j - 1].is_whitespace()
                    && chars.get(j + 1) != Some(&'*')
                    && j > i + 1
            }) {
                out.push(Span {
                    start: pos[i],
                    end: pos[i + 1],
                    kind: SpanKind::Syntax,
                });
                out.push(Span {
                    start: pos[i + 1],
                    end: pos[close],
                    kind: SpanKind::Italic,
                });
                out.push(Span {
                    start: pos[close],
                    end: pos[close + 1],
                    kind: SpanKind::Syntax,
                });
                i = close + 1;
                continue;
            }
        } else if rest[0] == '[' {
            let close_bracket = (i + 1..chars.len()).find(|&j| chars[j] == ']');
            if let Some(cb) = close_bracket.filter(|&cb| chars.get(cb + 1) == Some(&'('))
                && let Some(cp) = (cb + 2..chars.len()).find(|&j| chars[j] == ')')
            {
                out.push(Span {
                    start: pos[i],
                    end: pos[i + 1],
                    kind: SpanKind::Syntax,
                });
                out.push(Span {
                    start: pos[i + 1],
                    end: pos[cb],
                    kind: SpanKind::Link,
                });
                out.push(Span {
                    start: pos[cb],
                    end: pos[cp + 1],
                    kind: SpanKind::Syntax,
                });
                i = cp + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Siguiente pareja `mm` (sin texto vacío entre medias) a partir de `from`.
fn find_pair(chars: &[char], from: usize, m: char) -> Option<usize> {
    (from + 1..chars.len().saturating_sub(1)).find(|&j| chars[j] == m && chars[j + 1] == m)
}

/// Líneas completas que toca la selección, en bytes `[inicio, fin)` sin el `\n` final.
fn line_block(text: &str, start: usize, end: usize) -> (usize, usize) {
    let (sb, eb) = (byte_index(text, start), byte_index(text, end));
    let bs = text[..sb].rfind('\n').map_or(0, |i| i + 1);
    // Una selección que acaba justo al principio de una línea no incluye esa línea.
    let last = if eb > sb && text[..eb].ends_with('\n') {
        eb - 1
    } else {
        eb
    };
    let be = text[last..].find('\n').map_or(text.len(), |i| last + i);
    (bs, be.max(bs))
}

fn byte_index(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (i, c) in text.char_indices() {
        if units >= utf16 {
            return i;
        }
        units += c.len_utf16();
    }
    text.len()
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}
