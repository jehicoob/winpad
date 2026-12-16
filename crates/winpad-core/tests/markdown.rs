use winpad_core::markdown::{
    Block, Edit, Inline, Prefix, SpanKind, clear_formatting, continue_list, insert_link,
    parse_line, spans, toggle_block, toggle_inline,
};

/// Aplica una edición (desplazamientos UTF-16) y devuelve el texto resultante.
fn apply(text: &str, edit: &Edit) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut out: Vec<u16> = units[..edit.start].to_vec();
    out.extend(edit.replacement.encode_utf16());
    out.extend(&units[edit.end..]);
    String::from_utf16(&out).unwrap()
}

fn selected(text: &str, edit: &Edit) -> String {
    let units: Vec<u16> = apply(text, edit).encode_utf16().collect();
    let (pos, len) = edit.selection;
    String::from_utf16(&units[pos..pos + len]).unwrap()
}

#[test]
fn bold_wraps_and_unwraps() {
    let text = "hola mundo";
    let on = toggle_inline(text, 5, 10, Inline::Bold);
    let bolded = apply(text, &on);
    assert_eq!(bolded, "hola **mundo**");
    assert_eq!(selected(text, &on), "mundo");
    // Con la misma palabra seleccionada (sin marcas), vuelve a quitarla.
    let off = toggle_inline(&bolded, 7, 12, Inline::Bold);
    assert_eq!(apply(&bolded, &off), "hola mundo");
    // Seleccionando también las marcas.
    let off2 = toggle_inline(&bolded, 5, 14, Inline::Bold);
    assert_eq!(apply(&bolded, &off2), "hola mundo");
}

#[test]
fn empty_selection_inserts_markers_and_toggles_back() {
    let on = toggle_inline("a", 1, 1, Inline::Italic);
    assert_eq!(apply("a", &on), "a**");
    assert_eq!(on.selection, (2, 0));
    let off = toggle_inline("a**", 2, 2, Inline::Italic);
    assert_eq!(apply("a**", &off), "a");
}

#[test]
fn italic_inside_bold_does_not_break_it() {
    let text = "**x**";
    let italic = toggle_inline(text, 2, 3, Inline::Italic);
    assert_eq!(apply(text, &italic), "***x***");
    let back = toggle_inline("***x***", 3, 4, Inline::Italic);
    assert_eq!(apply("***x***", &back), "**x**");
}

#[test]
fn strikethrough_and_emoji_offsets() {
    let text = "😀 sí";
    let edit = toggle_inline(text, 3, 5, Inline::Strikethrough);
    assert_eq!(apply(text, &edit), "😀 ~~sí~~");
    assert_eq!(selected(text, &edit), "sí");
}

#[test]
fn parses_prefixes() {
    assert_eq!(parse_line("## Título").prefix, Prefix::Heading(2));
    assert_eq!(parse_line("- uno").prefix, Prefix::Bullet('-'));
    assert_eq!(parse_line("  * dos").prefix, Prefix::Bullet('*'));
    assert_eq!(parse_line("12. doce").prefix, Prefix::Numbered(12));
    assert_eq!(parse_line("**negrita**").prefix, Prefix::None);
    assert_eq!(parse_line("#sin espacio").prefix, Prefix::None);
    assert_eq!(parse_line("2025.").prefix, Prefix::None);
}

#[test]
fn bullet_list_toggles_on_selected_lines_skipping_blank_ones() {
    let text = "uno\n\ndos\ntres";
    let on = toggle_block(text, 0, text.len(), Block::Bullet);
    let listed = apply(text, &on);
    assert_eq!(listed, "- uno\n\n- dos\n- tres");
    let off = toggle_block(&listed, 0, listed.len(), Block::Bullet);
    assert_eq!(apply(&listed, &off), text);
}

#[test]
fn numbered_list_renumbers_and_replaces_bullets() {
    let text = "- a\n- b\nc";
    let edit = toggle_block(text, 0, text.len(), Block::Numbered);
    assert_eq!(apply(text, &edit), "1. a\n2. b\n3. c");
}

#[test]
fn heading_replaces_list_and_toggles_off() {
    let text = "- Compras";
    let h1 = toggle_block(text, 3, 3, Block::Heading(1));
    let heading = apply(text, &h1);
    assert_eq!(heading, "# Compras");
    let h2 = toggle_block(&heading, 3, 3, Block::Heading(2));
    assert_eq!(apply(&heading, &h2), "## Compras");
    let off = toggle_block(&heading, 3, 3, Block::Heading(1));
    assert_eq!(apply(&heading, &off), "Compras");
    let plain = toggle_block("## X", 0, 0, Block::Paragraph);
    assert_eq!(apply("## X", &plain), "X");
}

#[test]
fn caret_follows_line_when_toggling_block() {
    let text = "abc";
    let edit = toggle_block(text, 2, 2, Block::Bullet);
    assert_eq!(apply(text, &edit), "- abc");
    assert_eq!(edit.selection, (4, 0));
}

#[test]
fn selection_ending_at_line_start_excludes_that_line() {
    let text = "uno\ndos\n";
    let edit = toggle_block(text, 0, 4, Block::Bullet);
    assert_eq!(apply(text, &edit), "- uno\ndos\n");
}

#[test]
fn link_selects_what_to_type_next() {
    let empty = insert_link("", 0, 0);
    assert_eq!(apply("", &empty), "[texto](https://)");
    assert_eq!(selected("", &empty), "texto");
    let text = "ver web";
    let link = insert_link(text, 4, 7);
    assert_eq!(apply(text, &link), "ver [web](https://)");
    assert_eq!(selected(text, &link), "https://");
}

#[test]
fn clear_formatting_removes_marks_but_keeps_text() {
    let text = "# **Hola** *mundo*\n- ~~a~~";
    let edit = clear_formatting(text, 0, text.len());
    assert_eq!(apply(text, &edit), "Hola mundo\na");
}

#[test]
fn return_continues_lists() {
    let text = "- leche";
    let edit = continue_list(text, 7).unwrap();
    assert_eq!(apply(text, &edit), "- leche\n- ");
    assert_eq!(edit.selection, (10, 0));
    let text = "  9. nueve";
    let edit = continue_list(text, 10).unwrap();
    assert_eq!(apply(text, &edit), "  9. nueve\n  10. ");
}

#[test]
fn return_on_empty_item_ends_the_list() {
    let text = "- a\n- ";
    let edit = continue_list(text, 6).unwrap();
    assert_eq!(apply(text, &edit), "- a\n");
    assert_eq!(edit.selection, (4, 0));
}

#[test]
fn return_outside_lists_is_normal() {
    assert_eq!(continue_list("hola", 4), None);
    assert_eq!(continue_list("- a", 1), None);
}

#[test]
fn highlight_spans() {
    let found = spans("# Hola **mundo**");
    assert!(found.contains(&winpad_core::markdown::Span {
        start: 0,
        end: 16,
        kind: SpanKind::Heading(1)
    }));
    assert!(
        found
            .iter()
            .any(|s| s.kind == SpanKind::Bold && (s.start, s.end) == (9, 14))
    );
    let italic = spans("a *b* c");
    assert!(
        italic
            .iter()
            .any(|s| s.kind == SpanKind::Italic && (s.start, s.end) == (3, 4))
    );
    let link = spans("[web](https://x)");
    assert!(
        link.iter()
            .any(|s| s.kind == SpanKind::Link && (s.start, s.end) == (1, 4))
    );
    // «2 * 3 * 4» no es cursiva.
    assert!(
        !spans("2 * 3 * 4")
            .iter()
            .any(|s| s.kind == SpanKind::Italic)
    );
    // Una viñeta no es cursiva, y su marca no se oculta.
    let bullet = spans("* item");
    assert!(!bullet.iter().any(|s| s.kind == SpanKind::Italic));
    assert!(
        bullet
            .iter()
            .any(|s| s.kind == SpanKind::ListMarker && (s.start, s.end) == (0, 2))
    );
    assert!(!bullet.iter().any(|s| s.kind == SpanKind::Syntax));
}
