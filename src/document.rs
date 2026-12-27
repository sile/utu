//! The document-writing operations.

/// Re-serialises a parsed document through `DisplayJson`, pretty-printed
/// with a two-space indent and a trailing newline.
///
/// This is the same write-back utul's `roundtrip` tests run: every item and
/// every member is written in the order utul writes them, and nothing is
/// added or dropped. Formatting the output again is unchanged.
pub fn format(document: &utul::Document) -> String {
    let mut text = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(document)
    })
    .to_string();
    text.push('\n');
    text
}
