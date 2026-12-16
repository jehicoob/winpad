use winpad_core::line_ending::{LineEnding, apply, normalize};

#[test]
fn detects_each_kind() {
    assert_eq!(
        normalize("a\r\nb\r\n", LineEnding::Lf).ending,
        LineEnding::CrLf
    );
    assert_eq!(normalize("a\nb\n", LineEnding::CrLf).ending, LineEnding::Lf);
    assert_eq!(normalize("a\rb\r", LineEnding::Lf).ending, LineEnding::Cr);
}

#[test]
fn no_line_breaks_uses_default() {
    let n = normalize("sin saltos", LineEnding::CrLf);
    assert_eq!((n.ending, n.mixed), (LineEnding::CrLf, false));
}

#[test]
fn normalizes_to_lf_and_flags_mixed() {
    let n = normalize("a\r\nb\nc\rd", LineEnding::Lf);
    assert_eq!(n.text, "a\nb\nc\nd");
    assert!(n.mixed);
}

#[test]
fn majority_wins() {
    assert_eq!(
        normalize("a\r\nb\r\nc\nd", LineEnding::Lf).ending,
        LineEnding::CrLf
    );
    assert_eq!(
        normalize("a\nb\nc\r\nd", LineEnding::CrLf).ending,
        LineEnding::Lf
    );
}

#[test]
fn apply_converts_and_renormalizes_pasted_text() {
    assert_eq!(apply("a\nb", LineEnding::CrLf), "a\r\nb");
    assert_eq!(apply("a\nb", LineEnding::Cr), "a\rb");
    // Texto pegado con CRLF dentro de un documento LF no deja «\r\r\n».
    assert_eq!(apply("a\r\nb\nc", LineEnding::CrLf), "a\r\nb\r\nc");
    assert_eq!(apply("a\r\nb", LineEnding::Lf), "a\nb");
}

#[test]
fn index_round_trips() {
    for ending in LineEnding::ALL {
        assert_eq!(LineEnding::from_index(ending.index()), Some(ending));
    }
}
