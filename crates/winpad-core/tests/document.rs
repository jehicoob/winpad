use winpad_core::{Encoding, LineEnding, load, save};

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
