//! Finales de línea. El editor trabaja siempre con `\n`; al guardar se aplica el final del
//! documento (el que tenía el archivo, o el que elija el usuario).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineEnding {
    CrLf,
    Lf,
    Cr,
}

impl LineEnding {
    pub const ALL: [LineEnding; 3] = [LineEnding::CrLf, LineEnding::Lf, LineEnding::Cr];

    pub fn label(self) -> &'static str {
        match self {
            LineEnding::CrLf => "Windows (CRLF)",
            LineEnding::Lf => "Unix (LF)",
            LineEnding::Cr => "Mac clásico (CR)",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            LineEnding::CrLf => "\r\n",
            LineEnding::Lf => "\n",
            LineEnding::Cr => "\r",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|e| *e == self).unwrap_or(0)
    }

    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalized {
    /// El texto con todos los finales convertidos a `\n`.
    pub text: String,
    /// El final más frecuente, o `default` si el texto no tiene ninguno.
    pub ending: LineEnding,
    /// `true` si había más de un tipo de final: al guardar quedarán todos iguales.
    pub mixed: bool,
}

/// Convierte cualquier final (`\r\n`, `\n`, `\r`) a `\n` y detecta el predominante.
pub fn normalize(text: &str, default: LineEnding) -> Normalized {
    let mut out = String::with_capacity(text.len());
    let (mut crlf, mut lf, mut cr) = (0usize, 0usize, 0usize);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' if chars.peek() == Some(&'\n') => {
                chars.next();
                crlf += 1;
                out.push('\n');
            }
            '\r' => {
                cr += 1;
                out.push('\n');
            }
            '\n' => {
                lf += 1;
                out.push('\n');
            }
            other => out.push(other),
        }
    }
    let kinds = [crlf, lf, cr].iter().filter(|&&n| n > 0).count();
    // En empate gana el primero: CRLF, después LF, después CR.
    let ending = if crlf == 0 && lf == 0 && cr == 0 {
        default
    } else if crlf >= lf && crlf >= cr {
        LineEnding::CrLf
    } else if lf >= cr {
        LineEnding::Lf
    } else {
        LineEnding::Cr
    };
    Normalized {
        text: out,
        ending,
        mixed: kinds > 1,
    }
}

/// Aplica `ending` a un texto cualquiera (primero normaliza, por si llegó texto pegado
/// con otros finales).
pub fn apply(text: &str, ending: LineEnding) -> String {
    let normalized = normalize(text, ending).text;
    if ending == LineEnding::Lf {
        normalized
    } else {
        normalized.replace('\n', ending.as_str())
    }
}
