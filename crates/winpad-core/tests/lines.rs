use winpad_core::lines::LineIndex;

#[test]
fn converts_offsets_to_line_and_column() {
    let index = LineIndex::new("uno\ndos\n\ntres");
    assert_eq!(index.count(), 4);
    assert_eq!(index.line_col(0), (1, 1));
    assert_eq!(index.line_col(3), (1, 4));
    assert_eq!(index.line_col(4), (2, 1));
    assert_eq!(index.line_col(8), (3, 1));
    assert_eq!(index.line_col(13), (4, 5));
}

#[test]
fn counts_utf16_units() {
    let index = LineIndex::new("😀a\nb");
    assert_eq!(index.line_col(2), (1, 3));
    assert_eq!(index.start(2), Some(4));
}

#[test]
fn finds_line_starts() {
    let index = LineIndex::new("uno\ndos\n");
    assert_eq!(index.start(0), None);
    assert_eq!(index.start(1), Some(0));
    assert_eq!(index.start(3), Some(8));
    assert_eq!(index.start(4), None);
    assert_eq!(LineIndex::new("").count(), 1);
}

/// Miles de ediciones al azar (semilla fija): el índice actualizado debe ser idéntico al
/// que se calcula desde cero.
#[test]
fn incremental_updates_match_a_full_rebuild() {
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut random = |limit: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % (limit as u64 + 1)).unwrap()
    };
    let pieces = ["", "\n", "a", "\n\n", "x\ny", "hola", "\nfin\n", "ñ"];
    let mut text: Vec<char> = Vec::new();
    let mut index = LineIndex::default();
    for _ in 0..5_000 {
        let start = random(text.len());
        let len = random((text.len() - start).min(6));
        let new = pieces[random(pieces.len() - 1)];
        text.splice(start..start + len, new.chars());
        index.replace(start, len, new);
        let whole: String = text.iter().collect();
        assert_eq!(index, LineIndex::new(&whole));
    }
}
