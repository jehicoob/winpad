use winpad_core::{Encoding, LineEnding, load, load_as, save};

#[test]
fn unchanged_file_saves_byte_for_byte() {
    let cases: [&[u8]; 6] = [
        b"uno\r\ndos\r\n",
        b"uno\ndos",
        b"\xEF\xBB\xBFcon BOM\r\n",
        b"\xFF\xFEh\0\r\0\n\0i\0",
        b"a\xF1o \x80\r\n",
        b"",
    ];
    for original in cases {
        let doc = load(original, LineEnding::Lf);
        assert!(!doc.may_alter_file(), "{original:?}");
        let saved = save(&doc.text, doc.encoding, doc.line_ending).unwrap();
        assert_eq!(saved, original, "{original:?}");
    }
}

#[test]
fn editor_text_uses_lf() {
    let doc = load(b"a\r\nb", LineEnding::Lf);
    assert_eq!(doc.text, "a\nb");
    assert_eq!(doc.line_ending, LineEnding::CrLf);
}

#[test]
fn flags_risky_files() {
    assert!(load(b"a\r\nb\nc", LineEnding::Lf).mixed_line_endings);
    assert!(load(b"\x7FELF\x00\x01\x02\xFF", LineEnding::Lf).looks_binary);
    assert!(load(b"\xEF\xBB\xBF\xFF", LineEnding::Lf).lossy);
}

#[test]
fn changing_encoding_and_line_ending_on_save() {
    let doc = load("ñ\n".as_bytes(), LineEnding::Lf);
    assert_eq!(
        save(&doc.text, Encoding::Windows1252, LineEnding::CrLf).unwrap(),
        b"\xF1\r\n"
    );
    assert_eq!(
        save(&doc.text, Encoding::Utf16Le, LineEnding::Lf).unwrap(),
        b"\xFF\xFE\xF1\0\n\0"
    );
}

#[test]
fn reopening_with_another_encoding_recovers_the_text() {
    // «ñ» en UTF-8 leído como Windows-1252 se ve mal; con UTF-8 se recupera.
    let bytes = "año".as_bytes();
    assert_eq!(
        load_as(bytes, Encoding::Windows1252, LineEnding::Lf).text,
        "aÃ±o"
    );
    let right = load_as(bytes, Encoding::Utf8, LineEnding::Lf);
    assert_eq!((right.text.as_str(), right.lossy), ("año", false));
}

#[test]
fn reopening_with_the_wrong_encoding_warns_about_lost_bytes() {
    assert!(load_as(b"a\xF1o", Encoding::Utf8, LineEnding::Lf).lossy);
}

#[test]
fn reopening_drops_the_byte_order_mark_and_saves_it_back() {
    for encoding in [Encoding::Utf8Bom, Encoding::Utf16Le, Encoding::Utf16Be] {
        let bytes = save("hola\n", encoding, LineEnding::Lf).unwrap();
        let loaded = load_as(&bytes, encoding, LineEnding::Lf);
        assert_eq!(loaded.text, "hola\n");
        assert_eq!(
            save(&loaded.text, encoding, loaded.line_ending).unwrap(),
            bytes
        );
    }
}
