//! Codificaciones de texto que entiende winpad. La detección prioriza no perder datos:
//! Windows-1252 decodifica cualquier
//! secuencia de bytes y vuelve a producir exactamente los mismos bytes al guardar.

use crate::lang::Lang;

const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];
const UTF16_LE_BOM: [u8; 2] = [0xFF, 0xFE];
const UTF16_BE_BOM: [u8; 2] = [0xFE, 0xFF];
/// Bytes que se miran para intuir UTF-16 sin BOM.
const UTF16_SNIFF_BYTES: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Encoding {
    Utf8,
    Utf8Bom,
    /// UTF-16 little endian; se guarda con BOM (lo más compatible).
    Utf16Le,
    /// UTF-16 big endian; se guarda con BOM.
    Utf16Be,
    Windows1252,
}

impl Encoding {
    pub const ALL: [Encoding; 5] = [
        Encoding::Utf8,
        Encoding::Utf8Bom,
        Encoding::Utf16Le,
        Encoding::Utf16Be,
        Encoding::Windows1252,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => match lang {
                Lang::Es => "UTF-8 con BOM",
                Lang::En => "UTF-8 with BOM",
            },
            Encoding::Utf16Le => "UTF-16 LE",
            Encoding::Utf16Be => "UTF-16 BE",
            Encoding::Windows1252 => "Windows-1252",
        }
    }

    /// Identificador estable (menús, estado guardado).
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|e| *e == self).unwrap_or(0)
    }

    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    pub text: String,
    pub encoding: Encoding,
    /// `true` si hubo bytes que no se pudieron representar (se sustituyeron por U+FFFD):
    /// guardar el archivo no reproduciría el original.
    pub lossy: bool,
}

/// Un carácter que no existe en la codificación elegida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeError {
    pub character: char,
    pub encoding: Encoding,
    /// Línea (desde 1) donde aparece por primera vez.
    pub line: usize,
}

impl EncodeError {
    /// Explicación para el usuario.
    pub fn message(&self, lang: Lang) -> String {
        let (character, line) = (self.character, self.line);
        let code = u32::from(character);
        let encoding = self.encoding.label(lang);
        match lang {
            Lang::Es => format!(
                "El carácter «{character}» (U+{code:04X}) de la línea {line} no existe en {encoding}."
            ),
            Lang::En => format!(
                "The character “{character}” (U+{code:04X}) on line {line} does not exist in {encoding}."
            ),
        }
    }
}

/// Detecta la codificación y decodifica. Nunca falla: en el peor caso, Windows-1252.
pub fn decode(bytes: &[u8]) -> Decoded {
    if let Some(rest) = bytes.strip_prefix(&UTF8_BOM) {
        return decode_utf8(rest, Encoding::Utf8Bom);
    }
    if let Some(rest) = bytes.strip_prefix(&UTF16_LE_BOM) {
        return decode_utf16(rest, Encoding::Utf16Le);
    }
    if let Some(rest) = bytes.strip_prefix(&UTF16_BE_BOM) {
        return decode_utf16(rest, Encoding::Utf16Be);
    }
    // Antes que UTF-8: el UTF-16 de texto ASCII («h\0o\0…») también es UTF-8 válido.
    if let Some(encoding) = sniff_utf16(bytes) {
        return decode_utf16(bytes, encoding);
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Decoded {
            text: text.to_owned(),
            encoding: Encoding::Utf8,
            lossy: false,
        };
    }
    decode_windows_1252(bytes)
}

/// Decodifica con la codificación que pide el usuario, sin detectar nada. Un BOM de esa
/// codificación no forma parte del texto.
pub fn decode_as(bytes: &[u8], encoding: Encoding) -> Decoded {
    let without = |bom: &[u8]| bytes.strip_prefix(bom).unwrap_or(bytes);
    match encoding {
        Encoding::Utf8 | Encoding::Utf8Bom => decode_utf8(without(&UTF8_BOM), encoding),
        Encoding::Utf16Le => decode_utf16(without(&UTF16_LE_BOM), encoding),
        Encoding::Utf16Be => decode_utf16(without(&UTF16_BE_BOM), encoding),
        Encoding::Windows1252 => decode_windows_1252(bytes),
    }
}

/// Codifica `text` tal cual (sin tocar finales de línea).
pub fn encode(text: &str, encoding: Encoding) -> Result<Vec<u8>, EncodeError> {
    Ok(match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => [&UTF8_BOM[..], text.as_bytes()].concat(),
        Encoding::Utf16Le => {
            let mut out = UTF16_LE_BOM.to_vec();
            out.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
            out
        }
        Encoding::Utf16Be => {
            let mut out = UTF16_BE_BOM.to_vec();
            out.extend(text.encode_utf16().flat_map(u16::to_be_bytes));
            out
        }
        Encoding::Windows1252 => {
            let mut out = Vec::with_capacity(text.len());
            let mut line = 1;
            for c in text.chars() {
                if c == '\n' {
                    line += 1;
                }
                match windows_1252_byte(c) {
                    Some(b) => out.push(b),
                    None => {
                        return Err(EncodeError {
                            character: c,
                            encoding,
                            line,
                        });
                    }
                }
            }
            out
        }
    })
}

fn decode_windows_1252(bytes: &[u8]) -> Decoded {
    Decoded {
        text: bytes.iter().map(|&b| windows_1252_char(b)).collect(),
        encoding: Encoding::Windows1252,
        lossy: false,
    }
}

fn decode_utf8(bytes: &[u8], encoding: Encoding) -> Decoded {
    match std::str::from_utf8(bytes) {
        Ok(text) => Decoded {
            text: text.to_owned(),
            encoding,
            lossy: false,
        },
        Err(_) => Decoded {
            text: String::from_utf8_lossy(bytes).into_owned(),
            encoding,
            lossy: true,
        },
    }
}

fn decode_utf16(bytes: &[u8], encoding: Encoding) -> Decoded {
    let units = bytes.as_chunks::<2>().0.iter().map(|&pair| {
        if encoding == Encoding::Utf16Be {
            u16::from_be_bytes(pair)
        } else {
            u16::from_le_bytes(pair)
        }
    });
    let mut lossy = !bytes.len().is_multiple_of(2);
    let text = char::decode_utf16(units)
        .map(|unit| {
            unit.unwrap_or_else(|_| {
                lossy = true;
                char::REPLACEMENT_CHARACTER
            })
        })
        .collect();
    Decoded {
        text,
        encoding,
        lossy,
    }
}

/// UTF-16 sin BOM: texto mayoritariamente ASCII deja un cero en cada par de bytes.
fn sniff_utf16(bytes: &[u8]) -> Option<Encoding> {
    let sample = &bytes[..bytes.len().min(UTF16_SNIFF_BYTES)];
    let pairs = sample.len() / 2;
    if pairs < 2 {
        return None;
    }
    let (mut zero_even, mut zero_odd) = (0, 0);
    for pair in sample.as_chunks::<2>().0 {
        zero_even += usize::from(pair[0] == 0);
        zero_odd += usize::from(pair[1] == 0);
    }
    let mostly = |n: usize| n * 10 >= pairs * 4;
    let rarely = |n: usize| n * 20 <= pairs;
    if mostly(zero_odd) && rarely(zero_even) {
        Some(Encoding::Utf16Le)
    } else if mostly(zero_even) && rarely(zero_odd) {
        Some(Encoding::Utf16Be)
    } else {
        None
    }
}

/// Bytes 0x80–0x9F de Windows-1252. Los cinco sin definir (0x81, 0x8D, 0x8F, 0x90, 0x9D)
/// se conservan como el control C1 del mismo valor (como hace el sistema de origen): así cualquier
/// archivo vuelve a guardarse byte a byte.
const WINDOWS_1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

fn windows_1252_char(byte: u8) -> char {
    match byte {
        0x80..=0x9F => WINDOWS_1252_HIGH[usize::from(byte - 0x80)],
        _ => char::from(byte),
    }
}

fn windows_1252_byte(c: char) -> Option<u8> {
    let code = u32::from(c);
    if code < 0x80 || (0xA0..=0xFF).contains(&code) {
        return u8::try_from(code).ok();
    }
    WINDOWS_1252_HIGH
        .iter()
        .position(|&h| h == c)
        .and_then(|i| u8::try_from(0x80 + i).ok())
}
