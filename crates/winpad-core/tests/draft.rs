use winpad_core::{Draft, Encoding, LineEnding};

fn draft() -> Draft {
    Draft {
        order: 3,
        encoding: Encoding::Windows1252,
        line_ending: LineEnding::CrLf,
        path: Some("/Users/ana/nota.txt".to_owned()),
        modified: Some(1_766_700_000_123),
        text: "uno\n\ndos ☕".to_owned(),
    }
}

#[test]
fn round_trips_every_field() {
    let original = draft();
    assert_eq!(Draft::parse(&original.to_bytes()), Some(original));
}

#[test]
fn round_trips_a_note_never_saved() {
    for text in [
        "",
        "\n",
        "\n\nempieza con líneas vacías",
        "path /falso\n\nx",
    ] {
        let original = Draft {
            path: None,
            modified: None,
            text: text.to_owned(),
            ..draft()
        };
        assert_eq!(Draft::parse(&original.to_bytes()), Some(original));
    }
}

#[test]
fn round_trips_paths_with_newlines_and_backslashes() {
    for path in ["/a\nb", "/a\\nb", "/a\\", "/a\n\nencoding 9"] {
        let original = Draft {
            path: Some(path.to_owned()),
            ..draft()
        };
        assert_eq!(Draft::parse(&original.to_bytes()), Some(original));
    }
}

#[test]
fn rejects_anything_that_is_not_a_draft() {
    let cases: [&[u8]; 5] = [
        b"",
        b"hola\n\nmundo",
        b"winpad-draft 2\n\nx",
        b"winpad-draft 1\nencoding 99\n\nx",
        b"winpad-draft 1\n\n\xFF",
    ];
    for bytes in cases {
        assert_eq!(Draft::parse(bytes), None, "{bytes:?}");
    }
}
