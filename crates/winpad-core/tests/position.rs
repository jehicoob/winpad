use winpad_core::position::{line_col, line_count, line_start};

#[test]
fn line_and_column_from_utf16_offset() {
    let text = "uno\ndos\ntres";
    assert_eq!(line_col(text, 0), (1, 1));
    assert_eq!(line_col(text, 3), (1, 4));
    assert_eq!(line_col(text, 4), (2, 1));
    assert_eq!(line_col(text, 9), (3, 2));
    assert_eq!(line_col(text, 999), (3, 5));
}

#[test]
fn columns_count_utf16_units_like_notepad() {
    // El emoji ocupa dos unidades UTF-16.
    assert_eq!(line_col("😀a", 2), (1, 3));
    assert_eq!(line_col("😀a", 3), (1, 4));
}

#[test]
fn counts_lines() {
    assert_eq!(line_count(""), 1);
    assert_eq!(line_count("a\nb\n"), 3);
}

#[test]
fn finds_line_starts() {
    let text = "uno\ndós\n😀\n";
    assert_eq!(line_start(text, 1), Some(0));
    assert_eq!(line_start(text, 2), Some(4));
    assert_eq!(line_start(text, 3), Some(8));
    assert_eq!(line_start(text, 4), Some(11));
    assert_eq!(line_start(text, 5), None);
    assert_eq!(line_start(text, 0), None);
}
