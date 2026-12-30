//! Tests for the `edit_state` module: opening a sprite and editing its cells
//! without a terminal.

use std::path::PathBuf;
use std::sync::Mutex;

/// `EditState::open` reads the document from the current directory, as the
/// other commands do. Every test in this file switches to the scratch
/// directory, so they run one at a time: the mutex is held for the whole
/// test, and the guard restores the directory when it drops.
static CURRENT_DIR: Mutex<()> = Mutex::new(());

fn scratch_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("edit_state");
    std::fs::create_dir_all(&dir).expect("create scratch directory");
    dir
}

fn write(name: &str, text: &str) -> utul::DocumentPath {
    let path = scratch_dir().join(name);
    std::fs::write(&path, text).expect("write scratch document");
    utul::DocumentPath::new(name).expect("the name is a path")
}

/// Runs `test` with the current directory set to the scratch directory, one
/// test at a time.
fn in_scratch<T>(test: impl FnOnce() -> T) -> T {
    let _guard = CURRENT_DIR
        .lock()
        .expect("no test panicked while holding it");
    let old = std::env::current_dir().expect("the current directory is known");
    std::env::set_current_dir(scratch_dir()).expect("switch to the scratch directory");
    let result = test();
    std::env::set_current_dir(old).expect("restore the previous directory");
    result
}

/// A two by two sprite named `dot`, whose top-left cell is `⬛` and the
/// rest `⬜`.
const TWO_BY_TWO: &str = r#"[{"utul":"0.1"},
    {"type":"sprite","name":"dot","pixels":["⬛⬜","⬜⬜"]}]"#;

#[test]
fn the_first_sprite_is_picked_when_no_name_is_given() {
    in_scratch(|| {
        let path = write("first.json", TWO_BY_TWO);

        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        assert_eq!(state.sprite().local_name(), "dot");
        assert_eq!(state.size(), utul::Size::new(2, 2));
        assert_eq!(state.x(), 0);
        assert_eq!(state.y(), 0);
        assert!(!state.is_dirty());
    });
}

#[test]
fn a_named_sprite_is_picked_by_name() {
    in_scratch(|| {
        let path = write(
            "named.json",
            r#"[{"utul":"0.1"},
                {"type":"sprite","name":"a","pixels":["⬛"]},
                {"type":"sprite","name":"b","pixels":["⬜⬜"]}]"#,
        );

        let state = utu::EditState::open(&path, Some("b")).expect("`b` is a sprite");

        assert_eq!(state.sprite().local_name(), "b");
        assert_eq!(state.size(), utul::Size::new(2, 1));
    });
}

#[test]
fn a_document_with_no_sprite_is_refused() {
    in_scratch(|| {
        let path = write(
            "no_sprite.json",
            r#"[{"utul":"0.1"},{"type":"palette","name":"p","colors":[]}]"#,
        );

        let error = utu::EditState::open(&path, None).expect_err("there is no sprite");

        assert!(error.to_string().contains("no sprite"), "error: {error}");
    });
}

#[test]
fn a_name_that_is_not_in_the_document_is_refused() {
    in_scratch(|| {
        let path = write("missing.json", TWO_BY_TWO);

        let error = utu::EditState::open(&path, Some("ghost")).expect_err("`ghost` is not there");

        assert!(error.to_string().contains("ghost"), "error: {error}");
    });
}

#[test]
fn a_name_that_is_not_a_sprite_is_refused() {
    in_scratch(|| {
        let path = write(
            "not_sprite.json",
            r#"[{"utul":"0.1"},{"type":"palette","name":"p","colors":[]}]"#,
        );

        let error = utu::EditState::open(&path, Some("p")).expect_err("`p` is a palette");

        assert!(error.to_string().contains("palette"), "error: {error}");
    });
}

#[test]
fn moving_stops_at_each_edge() {
    in_scratch(|| {
        let path = write("edges.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.move_left();
        state.move_up();
        assert_eq!((state.x(), state.y()), (0, 0));

        state.move_right();
        state.move_right();
        state.move_down();
        state.move_down();
        assert_eq!((state.x(), state.y()), (1, 1));

        state.move_left();
        state.move_up();
        assert_eq!((state.x(), state.y()), (0, 0));
    });
}

#[test]
fn move_to_clamps_to_the_sprite() {
    in_scratch(|| {
        let path = write("clamp.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.move_to(99, 99);
        assert_eq!((state.x(), state.y()), (1, 1));

        state.move_to(0, 1);
        assert_eq!((state.x(), state.y()), (0, 1));
    });
}

#[test]
fn a_zero_by_zero_sprite_does_not_move_or_write() {
    in_scratch(|| {
        let path = write(
            "empty.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":[]}]"#,
        );
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.move_right();
        state.move_down();
        state.move_to(3, 3);
        state.ink();
        state.blank();

        assert_eq!((state.x(), state.y()), (0, 0));
        assert!(!state.is_dirty());
    });
}

#[test]
fn blanking_changes_the_cell_under_the_cursor_and_marks_dirty() {
    in_scratch(|| {
        let path = write("blank.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.blank();

        assert!(state.is_dirty());
        assert_eq!(
            state.cells().lines()[0].pixels(),
            [utul::SpritePixel::Blank, utul::SpritePixel::Blank]
        );
        assert_eq!(
            state.cells().lines()[1].pixels(),
            [utul::SpritePixel::Blank, utul::SpritePixel::Blank]
        );
    });
}

#[test]
fn inking_changes_the_cell_under_the_cursor_and_marks_dirty() {
    in_scratch(|| {
        let path = write("ink.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.move_right();
        state.ink();

        assert!(state.is_dirty());
        assert_eq!(
            state.cells().lines()[0].pixels(),
            [utul::SpritePixel::Ink, utul::SpritePixel::Ink]
        );
    });
}

#[test]
fn writing_the_pixel_a_cell_already_holds_leaves_it_clean() {
    in_scratch(|| {
        let path = write("same.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // The top-left cell is already `⬛`.
        state.ink();

        assert!(!state.is_dirty());
        assert_eq!(state.cells().lines()[0].pixels()[0], utul::SpritePixel::Ink);
    });
}

#[test]
fn undo_puts_the_cell_back_and_redo_puts_it_in_again() {
    in_scratch(|| {
        let path = write("undo.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.blank();
        assert_eq!(
            state.cells().lines()[0].pixels()[0],
            utul::SpritePixel::Blank
        );

        state.undo();
        assert_eq!(state.cells().lines()[0].pixels()[0], utul::SpritePixel::Ink);

        state.redo();
        assert_eq!(
            state.cells().lines()[0].pixels()[0],
            utul::SpritePixel::Blank
        );
    });
}

#[test]
fn undo_and_redo_walk_through_several_edits() {
    in_scratch(|| {
        let path = write("undo_many.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.move_right();
        state.ink();
        state.move_down();
        state.ink();

        state.undo();
        assert_eq!(
            state.cells().lines()[1].pixels()[1],
            utul::SpritePixel::Blank
        );
        assert_eq!(state.cells().lines()[0].pixels()[1], utul::SpritePixel::Ink);

        state.undo();
        assert_eq!(
            state.cells().lines()[0].pixels()[1],
            utul::SpritePixel::Blank
        );

        state.redo();
        assert_eq!(state.cells().lines()[0].pixels()[1], utul::SpritePixel::Ink);
        state.redo();
        assert_eq!(state.cells().lines()[1].pixels()[1], utul::SpritePixel::Ink);
    });
}

#[test]
fn a_new_edit_clears_the_redo_stack() {
    in_scratch(|| {
        let path = write("redo_clear.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.blank();
        state.undo();
        state.move_right();
        state.ink();

        state.redo();
        assert_eq!(state.cells().lines()[0].pixels()[0], utul::SpritePixel::Ink);
    });
}

#[test]
fn an_edit_that_changes_no_cell_records_nothing() {
    in_scratch(|| {
        let path = write("no_record.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // The top-left cell is already `⬛`: this changes nothing and
        // records nothing, so there is nothing to undo.
        state.ink();
        state.undo();

        assert_eq!(state.cells().lines()[0].pixels()[0], utul::SpritePixel::Ink);
        assert!(!state.is_dirty());
    });
}

#[test]
fn undo_after_a_save_makes_the_state_dirty_again() {
    in_scratch(|| {
        let path = write("undo_save.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.blank();
        state.mark_saved();
        assert!(!state.is_dirty());

        state.undo();
        assert!(state.is_dirty());
        assert_eq!(state.cells().lines()[0].pixels()[0], utul::SpritePixel::Ink);
    });
}

#[test]
fn undo_and_redo_with_nothing_to_do_do_nothing() {
    in_scratch(|| {
        let path = write("empty_history.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.undo();
        state.redo();

        assert!(!state.is_dirty());
        assert_eq!(state.cells().lines()[0].pixels()[0], utul::SpritePixel::Ink);
    });
}

#[test]
fn the_history_counts_undoable_and_redoable_edits() {
    in_scratch(|| {
        let path = write("history.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        assert_eq!(state.undo_len(), 0);
        assert_eq!(state.redo_len(), 0);
        assert_eq!(state.history(), (0, 0));

        state.blank();
        state.move_right();
        state.ink();
        assert_eq!(state.undo_len(), 2);
        assert_eq!(state.redo_len(), 0);
        assert_eq!(state.history(), (2, 0));

        state.undo();
        assert_eq!(state.history(), (1, 1));

        state.undo();
        assert_eq!(state.history(), (0, 2));

        state.redo();
        assert_eq!(state.history(), (1, 1));
    });
}

#[test]
fn a_new_edit_clears_the_redo_stack_and_the_history_counts_show_it() {
    in_scratch(|| {
        let path = write("history_clear.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.blank();
        state.undo();
        assert_eq!(state.history(), (0, 1));

        // The undone blank left the top-left cell `⬛`, so blanking it is a
        // change: the new edit clears the redo stack.
        state.blank();
        assert_eq!(state.history(), (1, 0));
    });
}

#[test]
fn the_cursor_is_a_position_over_the_sprite() {
    in_scratch(|| {
        let path = write("cursor.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.move_right();
        state.move_down();

        assert_eq!(state.cursor(), utul::Position { x: 1, y: 1 });
    });
}

#[test]
fn save_text_writes_the_edited_cells_and_keeps_the_rest_of_the_document() {
    in_scratch(|| {
        let path = write(
            "save.json",
            r#"[{"utul":"0.1"},
                {"type":"sprite","name":"dot","pixels":["⬛⬜","⬜⬜"]},
                {"type":"palette","name":"p","colors":[]}]"#,
        );
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        state.blank();
        state.mark_saved();
        state.move_right();
        state.move_down();
        state.ink();

        let text = state.save_text();

        // The header and the palette are still there, the sprite's cells are
        // the edited ones, and the text is what `format` writes.
        assert!(text.contains("\"utul\": \"0.1\""), "{text}");
        assert!(text.contains("\"name\": \"p\""), "{text}");
        assert!(text.contains("      \"⬜⬜\","), "{text}");
        assert!(text.contains("      \"⬜⬛\"\n"), "{text}");
        assert!(text.ends_with("\n"), "{text}");

        let reparsed = utul::Document::parse(path.clone(), &text).expect("the saved text parses");
        let sprite = reparsed
            .items()
            .iter()
            .find_map(|item| item.as_sprite())
            .expect("the sprite is saved");
        assert_eq!(
            sprite.pixels.lines()[0].pixels(),
            [utul::SpritePixel::Blank, utul::SpritePixel::Blank]
        );
        assert_eq!(
            sprite.pixels.lines()[1].pixels(),
            [utul::SpritePixel::Blank, utul::SpritePixel::Ink]
        );
    });
}

#[test]
fn save_text_keeps_the_sprite_classes_and_leaves_the_state_dirty_until_marked() {
    in_scratch(|| {
        let path = write(
            "classes.json",
            r#"[{"utul":"0.1"},
                {"type":"sprite","name":"dot","classes":["ink"],"pixels":["⬛"]}]"#,
        );
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        state.blank();

        let text = state.save_text();

        assert!(text.contains("\"classes\": [\"ink\"]"), "{text}");
        assert!(text.contains("\"⬜\""), "{text}");
        assert!(state.is_dirty(), "saving the text does not clear the flag");
    });
}

#[test]
fn opening_a_document_that_does_not_check_fails_before_editing() {
    in_scratch(|| {
        let path = write(
            "dangling.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛"]},
                {"type":"rendering","name":"main","item":"ghost"}]"#,
        );

        let error = utu::EditState::open(&path, None).expect_err("the document does not check");

        assert!(error.to_string().contains("ghost"), "error: {error}");
    });
}
