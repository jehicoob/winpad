use winpad_core::Lang;
use winpad_core::encoding::{Encoding, decode, encode};

#[test]
fn empty_file_is_utf8() {
    let d = decode(b"");
    assert_eq!(
        (d.text.as_str(), d.encoding, d.lossy),
        ("", Encoding::Utf8, false)
    );
}

#[test]
fn boms_are_detected_and_stripped() {
    assert_eq!(decode(b"\xEF\xBB\xBFhola").encoding, Encoding::Utf8Bom);
    assert_eq!(decode(b"\xEF\xBB\xBFhola").text, "hola");
    assert_eq!(decode(b"\xFF\xFEh\0i\0").encoding, Encoding::Utf16Le);
    assert_eq!(decode(b"\xFF\xFEh\0i\0").text, "hi");
    assert_eq!(decode(b"\xFE\xFF\0h\0i").encoding, Encoding::Utf16Be);
    assert_eq!(decode(b"\xFE\xFF\0h\0i").text, "hi");
}

#[test]
fn valid_utf8_without_bom() {
    let d = decode("año ñandú 😀".as_bytes());
    assert_eq!(
        (d.text.as_str(), d.encoding),
        ("año ñandú 😀", Encoding::Utf8)
    );
}

#[test]
fn invalid_utf8_falls_back_to_windows_1252() {
    // «año» en Windows-1252: 0xF1 no es UTF-8 válido.
    let d = decode(b"a\xF1o \x80");
    assert_eq!(d.encoding, Encoding::Windows1252);
    assert_eq!(d.text, "año €");
    assert!(!d.lossy);
}

#[test]
fn utf16_without_bom_is_sniffed() {
    let le: Vec<u8> = "hola mundo"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let be: Vec<u8> = "hola mundo"
        .encode_utf16()
        .flat_map(u16::to_be_bytes)
        .collect();
    assert_eq!(decode(&le).encoding, Encoding::Utf16Le);
    assert_eq!(decode(&le).text, "hola mundo");
    assert_eq!(decode(&be).encoding, Encoding::Utf16Be);
}

#[test]
fn every_windows_1252_byte_round_trips() {
    let all: Vec<u8> = (0u8..=255).filter(|b| *b != 0).collect();
    let d = decode(&all);
    assert_eq!(d.encoding, Encoding::Windows1252);
    assert_eq!(encode(&d.text, Encoding::Windows1252).unwrap(), all);
}

#[test]
fn every_encoding_round_trips_its_own_text() {
    let text = "línea 1\nlínea 2 — “comillas” € ñ";
    for encoding in Encoding::ALL {
        let bytes = encode(text, encoding).unwrap();
        let d = decode(&bytes);
        assert_eq!(d.text, text, "{encoding:?}");
        assert_eq!(d.encoding, encoding, "{encoding:?}");
        assert!(!d.lossy, "{encoding:?}");
    }
}

#[test]
fn utf16_handles_surrogate_pairs() {
    for encoding in [Encoding::Utf16Le, Encoding::Utf16Be] {
        let bytes = encode("😀 ok", encoding).unwrap();
        assert_eq!(decode(&bytes).text, "😀 ok");
    }
}

#[test]
fn unmappable_character_is_an_error_not_silent_loss() {
    let err = encode("uno\ndos 😀", Encoding::Windows1252).unwrap_err();
    assert_eq!(err.character, '😀');
    assert_eq!(err.line, 2);
    assert!(err.message(Lang::Es).contains("línea 2"));
}

#[test]
fn broken_input_is_flagged_lossy() {
    assert!(decode(b"\xEF\xBB\xBF\xFF\xFE\xFD").lossy);
    // Sustituto UTF-16 sin pareja y longitud impar.
    assert!(decode(b"\xFF\xFE\x00\xD8").lossy);
    assert!(decode(b"\xFF\xFEa\0b").lossy);
}

#[test]
fn index_round_trips() {
    for encoding in Encoding::ALL {
        assert_eq!(Encoding::from_index(encoding.index()), Some(encoding));
    }
    assert_eq!(Encoding::from_index(99), None);
}
