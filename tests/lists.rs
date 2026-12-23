use app::services::list_parser::parse;

#[test]
fn it_reads_a_grok_list() {
    let list = parse(include_str!("fixtures/grok-list.md"));

    assert_eq!(list.topic.as_deref(), Some("Video Editing & Production"));
    let terms: Vec<_> = list
        .terms
        .iter()
        .map(|t| (t.term.as_str(), t.category.as_deref().unwrap()))
        .collect();
    assert_eq!(
        terms,
        [
            ("Three-point edit", "Editorial & Rhythm"),
            ("Ducking", "Audio & Delivery"),
            ("Fast start", "Audio & Delivery")
        ]
    );

    let last = &list.terms[2];
    assert!(last.definition.contains("(the `moov` atom)"));
    assert_eq!(
        last.prompt.as_deref(),
        Some("Export the MP4 with `-movflags +faststart` so Shorts and web players can start playback immediately.")
    );
    assert_eq!(last.source_title.as_deref(), Some("FFmpeg Formats Documentation"));
    assert_eq!(
        last.source_url.as_deref(),
        Some("https://ffmpeg.org/ffmpeg-formats.html")
    );
}

#[test]
fn it_finds_nothing_in_ordinary_text() {
    assert!(parse("Just a note.\n\nWith two lines.").terms.is_empty());
}
