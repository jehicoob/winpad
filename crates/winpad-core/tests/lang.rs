use winpad_core::{Encoding, Lang, encoding};

#[test]
fn spanish_variants_use_spanish_and_the_rest_english() {
    for code in ["es", "es-419", "es_ES", "ES"] {
        assert_eq!(Lang::from_code(code), Lang::Es, "{code}");
    }
    for code in ["en", "en-GB", "fr", "est", ""] {
        assert_eq!(Lang::from_code(code), Lang::En, "{code}");
    }
}

#[test]
fn encoding_error_names_the_character_and_line_in_both_languages() {
    let err = encoding::encode("a\n☕", Encoding::Windows1252).unwrap_err();
    assert_eq!(
        err.message(Lang::Es),
        "El carácter «☕» (U+2615) de la línea 2 no existe en Windows-1252."
    );
    assert_eq!(
        err.message(Lang::En),
        "The character “☕” (U+2615) on line 2 does not exist in Windows-1252."
    );
}
