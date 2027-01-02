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

/// A six by six sprite named `grid`, all blank: big enough for a line and a
/// rectangle to walk across.
const SIX_BY_SIX: &str = r#"[{"utul":"0.1"},
    {"type":"sprite","name":"grid","pixels":["⬜⬜⬜⬜⬜⬜","⬜⬜⬜⬜⬜⬜","⬜⬜⬜⬜⬜⬜","⬜⬜⬜⬜⬜⬜","⬜⬜⬜⬜⬜⬜","⬜⬜⬜⬜⬜⬜"]}]"#;

#[test]
fn the_first_sprite_is_picked_when_no_name_is_given() {
    in_scratch(|| {
        let path = write("first.json", TWO_BY_TWO);

        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        assert_eq!(state.sprite().local_name(), "dot");
        assert_eq!(state.size(), utul::Size::new(2, 2));
        assert_eq!(state.cursor(), utul::Position::ORIGIN);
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
        assert_eq!(state.cursor(), position(0, 0));

        state.move_right();
        state.move_right();
        state.move_down();
        state.move_down();
        assert_eq!(state.cursor(), position(1, 1));

        state.move_left();
        state.move_up();
        assert_eq!(state.cursor(), position(0, 0));
    });
}

fn position(x: i32, y: i32) -> utul::Position {
    utul::Position { x, y }
}

#[test]
fn move_to_clamps_to_the_sprite() {
    in_scratch(|| {
        let path = write("clamp.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.move_to(position(99, 99));
        assert_eq!(state.cursor(), position(1, 1));

        state.move_to(position(0, 1));
        assert_eq!(state.cursor(), position(0, 1));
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
        state.move_to(position(3, 3));
        state.ink();
        state.blank();

        assert_eq!(state.cursor(), position(0, 0));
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
fn a_mark_is_a_scatter_and_marking_the_same_cell_twice_unmarks_it() {
    in_scratch(|| {
        let path = write("mark_scatter.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        assert!(state.marked().is_empty());

        state.mark();
        state.move_right();
        state.mark();
        assert_eq!(state.marked(), vec![position(0, 0), position(1, 0)]);
        assert!(!state.is_dirty(), "a mark changes no cell");

        state.mark();
        assert_eq!(state.marked(), vec![position(0, 0)]);
    });
}

#[test]
fn inking_over_a_mark_fills_every_marked_cell_and_clears_the_mark() {
    in_scratch(|| {
        let path = write("ink_mark.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Mark the top-right cell and the bottom-left cell, then ink.
        state.move_right();
        state.mark();
        state.move_to(position(0, 1));
        state.mark();
        state.ink();

        assert!(state.marked().is_empty());
        assert_eq!(
            state.cells().lines()[0].pixels(),
            [utul::SpritePixel::Ink, utul::SpritePixel::Ink]
        );
        assert_eq!(
            state.cells().lines()[1].pixels(),
            [utul::SpritePixel::Ink, utul::SpritePixel::Blank]
        );
    });
}

#[test]
fn blanking_over_a_mark_fills_every_marked_cell_and_clears_the_mark() {
    in_scratch(|| {
        let path = write("blank_mark.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.move_to(position(1, 1));
        state.mark();
        state.blank();

        assert!(state.marked().is_empty());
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
fn inking_a_mark_of_cells_that_all_hold_ink_still_records_the_cleared_mark() {
    in_scratch(|| {
        let path = write("ink_mark_noop.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // The top-left cell is already `⬛`: the ink changes no cell but
        // clears the mark, so it is recorded and undo brings the mark back.
        state.mark();
        state.ink();

        assert!(state.marked().is_empty());
        assert!(!state.is_dirty(), "no cell changed");
        assert_eq!(state.undo_len(), 2);

        state.undo();
        assert_eq!(state.marked(), vec![position(0, 0)]);
    });
}

#[test]
fn cut_blanks_the_marked_cells_and_lifts_the_ink_cells_into_the_mark() {
    in_scratch(|| {
        let path = write("cut.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Mark the top-left (ink) and top-right (blank) cells, then cut.
        state.mark();
        state.move_right();
        state.mark();
        state.cut();

        assert_eq!(state.marked(), vec![position(0, 0)]);
        assert_eq!(
            state.cells().lines()[0].pixels(),
            [utul::SpritePixel::Blank, utul::SpritePixel::Blank]
        );
    });
}

#[test]
fn cutting_a_blank_mark_empties_it_and_is_recorded_though_no_cell_changes() {
    in_scratch(|| {
        let path = write("cut_blank.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.move_right();
        state.mark();
        state.cut();

        assert!(state.marked().is_empty());
        assert_eq!(
            state.cells().lines()[0].pixels(),
            [utul::SpritePixel::Ink, utul::SpritePixel::Blank]
        );
        assert!(!state.is_dirty(), "no cell changed");
        // One record for the mark and one for the cut.
        assert_eq!(state.undo_len(), 2);

        state.undo();
        assert_eq!(state.marked(), vec![position(1, 0)]);
    });
}

#[test]
fn copy_lifts_the_ink_cells_into_the_mark_without_blanking_them() {
    in_scratch(|| {
        let path = write("copy.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.move_right();
        state.mark();
        state.copy();

        assert_eq!(state.marked(), vec![position(0, 0)]);
        assert_eq!(
            state.cells().lines()[0].pixels(),
            [utul::SpritePixel::Ink, utul::SpritePixel::Blank]
        );
    });
}

#[test]
fn copy_that_lifts_the_cells_the_mark_already_holds_changes_nothing() {
    in_scratch(|| {
        let path = write("copy_noop.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        let records = state.undo_len();
        state.copy();

        assert_eq!(state.marked(), vec![position(0, 0)]);
        assert_eq!(state.undo_len(), records);
    });
}

#[test]
fn paste_writes_the_shape_at_the_cursor_and_makes_the_written_cells_the_mark() {
    in_scratch(|| {
        let path = write("paste.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Copy the top-left ink cell, move to the bottom-right and paste: the
        // top-left corner of the shape lands on the cursor.
        state.mark();
        state.copy();
        state.move_to(position(1, 1));
        state.paste();

        assert_eq!(
            state.cells().lines()[1].pixels(),
            [utul::SpritePixel::Blank, utul::SpritePixel::Ink]
        );
        assert_eq!(state.marked(), vec![position(1, 1)]);
        assert_eq!(state.cursor(), position(1, 1), "the cursor does not move");
    });
}

#[test]
fn paste_at_the_bottom_right_drops_what_does_not_fit() {
    in_scratch(|| {
        let path = write("paste_overflow.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Mark a two-cell shape (0,0) and (1,0), copy it as a shape, then
        // paste with its top-left on the bottom row: the second cell of the
        // shape falls outside the sprite.
        state.mark();
        state.move_right();
        state.mark();
        state.copy();
        state.move_to(position(0, 1));
        state.paste();

        assert_eq!(
            state.cells().lines()[1].pixels(),
            [utul::SpritePixel::Ink, utul::SpritePixel::Blank]
        );
        assert_eq!(state.marked(), vec![position(0, 1)]);
    });
}

#[test]
fn a_second_paste_writes_the_same_shape_from_the_mark_it_wrote() {
    in_scratch(|| {
        let path = write("paste_twice.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Mark the two-cell top row as the shape (it is already ink, so it
        // is the mark as it is), then paste it on the bottom row: the paste
        // leaves the shape as the mark, so pasting again on the same cells
        // changes nothing.
        state.mark();
        state.move_right();
        state.mark();
        state.move_to(position(0, 1));
        state.paste();
        assert_eq!(state.marked(), vec![position(0, 1), position(1, 1)]);
        let records = state.undo_len();

        state.paste();

        assert_eq!(state.marked(), vec![position(0, 1), position(1, 1)]);
        assert_eq!(
            state.undo_len(),
            records,
            "the same shape over the same cells records nothing"
        );
    });
}

#[test]
fn a_paste_with_no_mark_does_nothing() {
    in_scratch(|| {
        let path = write("paste_no_mark.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.paste();

        assert!(!state.is_dirty());
        assert_eq!(state.undo_len(), 0);
    });
}

#[test]
fn a_paste_over_ink_cells_changes_only_the_mark_and_leaves_the_state_clean() {
    in_scratch(|| {
        let path = write("paste_over_ink.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Ink the top row and mark its two cells, then move the cursor to the
        // right cell and paste: the shape is the two-cell top row, which is
        // placed with its top-left on the cursor. That writes ink over the
        // right cell (already ink) and drops the second cell, so no cell
        // changes; the mark becomes the one cell at the cursor.
        state.ink();
        state.move_right();
        state.ink();
        state.move_to(position(0, 0));
        state.mark();
        state.move_right();
        state.mark();
        assert_eq!(state.marked(), vec![position(0, 0), position(1, 0)]);
        state.mark_saved();

        state.paste();

        assert_eq!(state.marked(), vec![position(1, 0)]);
        assert_eq!(
            state.cells().lines()[0].pixels(),
            [utul::SpritePixel::Ink, utul::SpritePixel::Ink]
        );
        assert!(!state.is_dirty(), "the paste wrote over ink cells only");
    });
}

#[test]
fn cancel_clears_the_mark_and_is_recorded() {
    in_scratch(|| {
        let path = write("cancel.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.cancel();

        assert!(state.marked().is_empty());
        assert!(!state.is_dirty(), "no cell changed");
        assert_eq!(state.undo_len(), 2);
    });
}

#[test]
fn cancel_with_no_mark_does_nothing() {
    in_scratch(|| {
        let path = write("cancel_empty.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.cancel();

        assert!(!state.is_dirty());
        assert_eq!(state.undo_len(), 0);
    });
}

#[test]
fn undo_of_a_mark_change_puts_the_mark_back() {
    in_scratch(|| {
        let path = write("undo_mark.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.undo();
        assert!(state.marked().is_empty());

        state.redo();
        assert_eq!(state.marked(), vec![position(0, 0)]);
    });
}

#[test]
fn undo_of_cut_puts_the_cells_and_the_mark_back_together() {
    in_scratch(|| {
        let path = write("undo_cut.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.move_right();
        state.mark();
        state.cut();
        assert_eq!(state.marked(), vec![position(0, 0)]);
        assert_eq!(
            state.cells().lines()[0].pixels()[0],
            utul::SpritePixel::Blank
        );

        state.undo();
        assert_eq!(state.marked(), vec![position(0, 0), position(1, 0)]);
        assert_eq!(state.cells().lines()[0].pixels()[0], utul::SpritePixel::Ink);
    });
}

#[test]
fn undo_of_paste_puts_the_mark_and_the_cells_back() {
    in_scratch(|| {
        let path = write("undo_paste.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.copy();
        state.move_to(position(1, 1));
        state.paste();

        state.undo();

        assert_eq!(state.marked(), vec![position(0, 0)]);
        assert_eq!(
            state.cells().lines()[1].pixels()[1],
            utul::SpritePixel::Blank
        );
    });
}

#[test]
fn undo_of_cancel_puts_the_mark_back() {
    in_scratch(|| {
        let path = write("undo_cancel.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.cancel();
        assert!(state.marked().is_empty());

        state.undo();
        assert_eq!(state.marked(), vec![position(0, 0)]);
    });
}

#[test]
fn undo_of_a_mark_only_record_leaves_the_state_clean() {
    in_scratch(|| {
        let path = write("undo_mark_dirty.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.mark_saved();
        assert!(!state.is_dirty());

        state.undo();
        assert!(!state.is_dirty(), "the mark changed, no cell did");
    });
}

#[test]
fn the_editor_starts_neutral_and_the_transform_mode_needs_a_mark() {
    in_scratch(|| {
        let path = write("mode_needs_mark.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        assert_eq!(state.mode(), utu::Mode::Neutral);

        // No mark: the press does nothing.
        state.toggle_transform();
        assert_eq!(state.mode(), utu::Mode::Neutral);

        state.mark();
        state.toggle_transform();
        assert_eq!(state.mode(), utu::Mode::Transform);

        // The same press leaves the mode again.
        state.toggle_transform();
        assert_eq!(state.mode(), utu::Mode::Neutral);
    });
}

#[test]
fn click_mark_is_toggled_in_the_neutral_editor_and_does_nothing_in_the_transform_mode() {
    in_scratch(|| {
        let path = write("click_mark_mode.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        assert!(!state.is_click_mark(), "click-mark starts off");

        state.toggle_click_mark();
        assert!(state.is_click_mark());

        state.mark();
        state.toggle_transform();
        state.toggle_click_mark();
        assert!(
            state.is_click_mark(),
            "the transform mode has no click press"
        );

        state.toggle_transform();
        state.toggle_click_mark();
        assert!(!state.is_click_mark());
    });
}

#[test]
fn cancel_leaves_the_transform_mode_and_clears_the_mark() {
    in_scratch(|| {
        let path = write("mode_cancel.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.toggle_transform();
        assert_eq!(state.mode(), utu::Mode::Transform);

        state.cancel();

        assert_eq!(state.mode(), utu::Mode::Neutral);
        assert!(state.marked().is_empty());
        assert!(!state.is_dirty());
    });
}

#[test]
fn entering_and_leaving_the_transform_mode_records_nothing() {
    in_scratch(|| {
        let path = write("mode_history.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        let after_mark = state.undo_len();
        state.toggle_transform();
        state.toggle_transform();

        assert_eq!(state.undo_len(), after_mark);
        assert!(!state.is_dirty());
    });
}

#[test]
fn move_by_moves_a_scatter_and_the_mark_follows_the_cells() {
    in_scratch(|| {
        let path = write(
            "move_by_scatter.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛⬜⬛⬜","⬜⬛⬜⬜"]}]"#,
        );
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Mark (0, 0), (2, 0) and (1, 1).
        state.mark();
        state.move_right();
        state.move_right();
        state.mark();
        state.move_down();
        state.move_left();
        state.mark();
        assert_eq!(
            state.marked(),
            vec![position(0, 0), position(2, 0), position(1, 1)]
        );
        state.mark_saved();
        let records = state.undo_len();

        state.move_by(position(1, 0));

        assert_eq!(
            state.marked(),
            vec![position(1, 0), position(3, 0), position(2, 1)]
        );
        assert!(!state.is_dirty(), "a transform changes no cell");
        assert_eq!(state.undo_len(), records + 1);

        state.undo();

        assert_eq!(
            state.marked(),
            vec![position(0, 0), position(2, 0), position(1, 1)]
        );
        assert!(!state.is_dirty());
    });
}

#[test]
fn move_by_drops_the_part_that_does_not_fit() {
    in_scratch(|| {
        let path = write("move_by_overflow.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.move_right();
        state.move_down();
        state.mark();
        assert_eq!(state.marked(), vec![position(0, 0), position(1, 1)]);

        state.move_by(position(1, 1));

        assert_eq!(state.marked(), vec![position(1, 1)]);
    });
}

#[test]
fn a_move_that_changes_no_mark_records_nothing() {
    in_scratch(|| {
        let path = write("move_by_noop.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // No mark: nothing to move.
        state.move_by(position(1, 0));
        assert_eq!(state.undo_len(), 0);

        // A move of zero records nothing.
        state.mark();
        let records = state.undo_len();
        state.move_by(utul::Position::ORIGIN);
        assert_eq!(state.undo_len(), records);

        // A mark at the right edge, moved further right: its one cell is
        // dropped, so the mark changes and is recorded.
        state.move_right();
        state.mark();
        state.move_right();
        state.mark();
        state.cancel();
        state.move_right();
        state.mark();
        let records = state.undo_len();
        state.move_by(position(1, 0));
        assert!(state.marked().is_empty());
        assert_eq!(state.undo_len(), records + 1);
    });
}

#[test]
fn the_transform_mode_moves_the_mark_and_leaves_the_cursor() {
    in_scratch(|| {
        let path = write("mode_move.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.toggle_transform();
        assert_eq!(state.mode(), utu::Mode::Transform);

        state.move_by(position(1, 0));

        assert_eq!(state.cursor(), position(0, 0), "the cursor stays put");
        assert_eq!(state.marked(), vec![position(1, 0)]);
        assert_eq!(
            state.mode(),
            utu::Mode::Transform,
            "the move stays in the mode"
        );
        assert!(!state.is_dirty());
    });
}

#[test]
fn a_click_in_the_transform_mode_moves_the_cursor_and_the_mark() {
    in_scratch(|| {
        let path = write("mode_click.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.toggle_transform();

        state.move_to(position(1, 1));

        assert_eq!(state.cursor(), position(1, 1));
        assert_eq!(state.marked(), vec![position(1, 1)]);

        // A click on the cursor's own cell moves nothing.
        let records = state.undo_len();
        state.move_to(position(1, 1));
        assert_eq!(state.undo_len(), records);
    });
}

#[test]
fn undo_and_redo_of_a_move_take_the_mark_back_and_in() {
    in_scratch(|| {
        let path = write("mode_move_undo.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.toggle_transform();
        state.move_by(position(0, 1));
        assert_eq!(state.marked(), vec![position(0, 1)]);

        state.undo();
        assert_eq!(state.marked(), vec![position(0, 0)]);

        state.redo();
        assert_eq!(state.marked(), vec![position(0, 1)]);
    });
}

#[test]
fn flip_mirrors_a_scatter_left_to_right_and_upside_down() {
    in_scratch(|| {
        let path = write(
            "flip_scatter.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛⬜⬛⬜","⬜⬛⬜⬜"]}]"#,
        );
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Mark (0, 0), (2, 0) and (1, 1): a scatter whose x-span is 0..2 and
        // whose y-span is 0..1.
        state.mark();
        state.move_right();
        state.move_right();
        state.mark();
        state.move_down();
        state.move_left();
        state.mark();
        assert_eq!(
            state.marked(),
            vec![position(0, 0), position(2, 0), position(1, 1)]
        );
        state.mark_saved();
        let records = state.undo_len();

        // The x-span is 0..2, so (0, 0) and (2, 0) trade places and the
        // mark is its own mirror; only the upside-down flip changes it.
        state.flip(true);

        assert_eq!(
            state.marked(),
            vec![position(0, 0), position(2, 0), position(1, 1)]
        );
        assert_eq!(
            state.undo_len(),
            records,
            "a symmetric flip records nothing"
        );
        assert!(!state.is_dirty(), "a transform changes no cell");

        state.flip(false);

        assert_eq!(
            state.marked(),
            vec![position(1, 0), position(0, 1), position(2, 1)]
        );
        assert_eq!(state.undo_len(), records + 1);
        assert!(!state.is_dirty());

        state.undo();
        assert_eq!(
            state.marked(),
            vec![position(0, 0), position(2, 0), position(1, 1)]
        );
        assert!(!state.is_dirty());
    });
}

#[test]
fn a_flip_of_a_symmetric_mark_records_nothing() {
    in_scratch(|| {
        let path = write("flip_symmetric.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Mark the whole 2x2 sprite: symmetric left to right and upside down.
        state.mark();
        state.move_right();
        state.mark();
        state.move_down();
        state.mark();
        state.move_left();
        state.mark();
        state.mark_saved();
        let records = state.undo_len();

        state.flip(true);
        state.flip(false);

        assert_eq!(state.undo_len(), records);
        assert!(!state.is_dirty());

        // A flip with no mark records nothing either.
        state.cancel();
        let records = state.undo_len();
        state.flip(true);
        assert_eq!(state.undo_len(), records);
    });
}

#[test]
fn a_flip_uses_the_bounding_box_of_the_mark_and_drops_the_overflow() {
    in_scratch(|| {
        let path = write(
            "flip_bound.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛⬜⬜","⬜⬛⬜","⬜⬜⬛"]}]"#,
        );
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Mark (0, 0) and (1, 2): the box is x 0..1, y 0..2, so the mirror
        // left to right maps (0, 0) to (1, 0) and (1, 2) to (0, 2).
        state.mark();
        state.move_down();
        state.move_down();
        state.move_right();
        state.mark();
        assert_eq!(state.marked(), vec![position(0, 0), position(1, 2)]);

        state.flip(true);
        assert_eq!(state.marked(), vec![position(1, 0), position(0, 2)]);

        // Upside down maps (1, 0) to (1, 2) and (0, 2) to (0, 0).
        state.flip(false);
        assert_eq!(state.marked(), vec![position(0, 0), position(1, 2)]);
    });
}

#[test]
fn rotate_turns_a_scatter_a_quarter_turn_clockwise() {
    in_scratch(|| {
        let path = write(
            "rotate_scatter.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛⬜⬛⬜","⬜⬛⬜⬜","⬜⬜⬜⬜"]}]"#,
        );
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Mark (0, 0), (2, 0) and (1, 1): a scatter whose box is x 0..2 and
        // y 0..1, so 3 wide and 2 tall.
        state.mark();
        state.move_right();
        state.move_right();
        state.mark();
        state.move_down();
        state.move_left();
        state.mark();
        assert_eq!(
            state.marked(),
            vec![position(0, 0), position(2, 0), position(1, 1)]
        );
        state.mark_saved();
        let records = state.undo_len();

        // A cell at (dx, dy) goes to (1 - dy, dx) in a box 2 wide and 3 tall,
        // which spans x 0..1 and y 0..2, inside the 4 wide, 3 tall sprite.
        state.rotate();

        assert_eq!(
            state.marked(),
            vec![position(1, 0), position(0, 1), position(1, 2)]
        );
        assert_eq!(state.undo_len(), records + 1);
        assert!(!state.is_dirty(), "a transform changes no cell");

        state.undo();
        assert_eq!(
            state.marked(),
            vec![position(0, 0), position(2, 0), position(1, 1)]
        );
        assert!(!state.is_dirty());

        state.redo();
        assert_eq!(
            state.marked(),
            vec![position(1, 0), position(0, 1), position(1, 2)]
        );
    });
}

#[test]
fn a_rotate_with_no_mark_records_nothing() {
    in_scratch(|| {
        let path = write("rotate_empty.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        state.mark_saved();
        let records = state.undo_len();

        state.rotate();

        assert_eq!(state.undo_len(), records);
        assert!(!state.is_dirty());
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

#[test]
fn the_default_tool_is_point_and_switching_changes_the_tool() {
    in_scratch(|| {
        let path = write("tool_switch.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        assert_eq!(state.tool(), utu::Tool::Point);
        assert!(state.pick().is_empty());

        assert!(!state.switch_tool(utu::Tool::Line));
        assert_eq!(state.tool(), utu::Tool::Line);

        for tool in [utu::Tool::Point, utu::Tool::Rect, utu::Tool::Bucket] {
            state.switch_tool(tool);
            assert_eq!(state.tool(), tool);
        }
    });
}

#[test]
fn switching_the_tool_mid_pick_drops_the_pick_and_records_nothing() {
    in_scratch(|| {
        let path = write("tool_mid_pick.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        assert!(!state.switch_tool(utu::Tool::Line));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert_eq!(state.pick(), &[position(0, 0)]);
        assert_eq!(state.marked(), [position(0, 0)]);
        let records = state.undo_len();

        // Switching to the tool that is already active keeps the pick.
        assert!(!state.switch_tool(utu::Tool::Line));
        assert_eq!(state.pick(), &[position(0, 0)]);

        assert!(state.switch_tool(utu::Tool::Rect));
        assert!(state.pick().is_empty());
        assert_eq!(state.undo_len(), records);
        assert_eq!(
            state.marked(),
            [position(0, 0)],
            "the first press stays marked"
        );
        assert!(!state.is_dirty());
    });
}

#[test]
fn cancelling_a_pick_drops_it_and_clears_the_mark() {
    in_scratch(|| {
        let path = write("pick_cancel.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.switch_tool(utu::Tool::Line);
        state.press();
        assert_eq!(state.pick(), &[position(0, 0)]);
        let records = state.undo_len();

        assert!(state.cancel());
        assert!(state.pick().is_empty());
        assert!(state.marked().is_empty(), "cancel drops the mark too");
        assert_eq!(
            state.undo_len(),
            records + 1,
            "the dropped mark is recorded"
        );
    });
}

#[test]
fn a_line_marks_the_cells_between_its_two_points() {
    in_scratch(|| {
        let path = write("line.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(1, 1));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert_eq!(
            state.marked(),
            [position(1, 1)],
            "the first press marks the end cell"
        );
        state.move_to(position(4, 1));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert_eq!(
            state.marked(),
            [
                position(1, 1),
                position(2, 1),
                position(3, 1),
                position(4, 1)
            ]
        );
        assert!(state.pick().is_empty());
    });
}

#[test]
fn undo_takes_a_line_back_one_press_at_a_time() {
    in_scratch(|| {
        let path = write("line_undo.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(1, 1));
        state.press();
        state.move_to(position(4, 1));
        state.press();
        assert_eq!(state.marked().len(), 4);

        state.undo();
        assert_eq!(
            state.marked(),
            [position(1, 1)],
            "one undo takes the line back and leaves the end cell"
        );
        assert_eq!(
            state.pick(),
            [position(1, 1)],
            "the end cell is the pick's first point again"
        );

        state.undo();
        assert!(state.marked().is_empty(), "another takes the end cell too");
        assert!(state.pick().is_empty(), "and the pick with it");

        state.redo();
        assert_eq!(state.marked(), [position(1, 1)]);
        assert_eq!(state.pick(), [position(1, 1)]);
        state.redo();
        assert_eq!(state.marked().len(), 4);
        assert!(state.pick().is_empty());
    });
}

#[test]
fn undo_after_a_line_gives_back_its_first_point_as_the_pick() {
    in_scratch(|| {
        let path = write("line_undo_pick.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(1, 1));
        state.press();
        state.move_to(position(4, 1));
        state.press();
        state.undo();

        state.move_to(position(2, 1));
        assert_eq!(
            state.press(),
            utu::PickOutcome::Picked,
            "the next press finishes the line from the first point"
        );
        assert_eq!(
            state.marked(),
            [position(1, 1), position(2, 1)],
            "the line runs from the first point to the new one"
        );
    });
}

#[test]
fn a_line_marks_a_column_and_a_diagonal() {
    in_scratch(|| {
        let path = write("line_column.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(2, 0));
        state.press();
        state.move_to(position(2, 3));
        state.press();
        assert_eq!(
            state.marked(),
            [
                position(2, 0),
                position(2, 1),
                position(2, 2),
                position(2, 3)
            ]
        );

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(0, 0));
        state.press();
        state.move_to(position(3, 3));
        state.press();
        for cell in [
            position(0, 0),
            position(1, 1),
            position(2, 2),
            position(3, 3),
        ] {
            assert!(
                state.marked().contains(&cell),
                "{cell:?} is on the diagonal"
            );
        }
    });
}

#[test]
fn a_line_between_the_same_cell_marks_that_cell() {
    in_scratch(|| {
        let path = write("line_one.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(3, 3));
        state.press();
        state.press();
        assert_eq!(state.marked(), [position(3, 3)]);
    });
}

#[test]
fn a_rect_marks_its_outline() {
    in_scratch(|| {
        let path = write("rect.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Rect);
        state.move_to(position(1, 1));
        state.press();
        state.move_to(position(3, 3));
        state.press();
        let outline = state.marked();
        assert_eq!(outline.len(), 8);
        assert!(
            !outline.contains(&position(2, 2)),
            "the middle is not outlined"
        );
    });
}

#[test]
fn tools_add_to_the_mark_rather_than_replacing_it() {
    in_scratch(|| {
        let path = write("rect_add.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(0, 0));
        state.press();
        state.move_to(position(0, 2));
        state.press();
        let before = state.undo_len();

        state.switch_tool(utu::Tool::Rect);
        state.move_to(position(3, 3));
        state.press();
        state.move_to(position(4, 4));
        state.press();
        assert_eq!(
            state.undo_len(),
            before + 2,
            "one record for the first corner and one for the rectangle"
        );
        assert!(state.marked().contains(&position(0, 0)));
        assert!(state.marked().contains(&position(3, 3)));
    });
}

#[test]
fn a_pick_of_cells_already_marked_records_nothing() {
    in_scratch(|| {
        let path = write("line_already.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(0, 0));
        state.press();
        state.move_to(position(2, 0));
        state.press();
        let before = state.undo_len();

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(0, 0));
        state.press();
        state.move_to(position(2, 0));
        assert_eq!(state.press(), utu::PickOutcome::Nothing);
        assert_eq!(state.undo_len(), before);
    });
}

/// A seven by seven sprite named `box`: a closed 5 by 5 ink ring around a
/// blank 3 by 3 middle, with a blank border around the ring.
const SEVEN_BY_SEVEN_BOX: &str = r#"[{"utul":"0.1"},
    {"type":"sprite","name":"box","pixels":["⬜⬜⬜⬜⬜⬜⬜","⬜⬛⬛⬛⬛⬛⬜","⬜⬛⬜⬜⬜⬛⬜","⬜⬛⬜⬜⬜⬛⬜","⬜⬛⬜⬜⬜⬛⬜","⬜⬛⬛⬛⬛⬛⬜","⬜⬜⬜⬜⬜⬜⬜"]}]"#;

#[test]
fn a_bucket_inside_an_outline_marks_the_region() {
    in_scratch(|| {
        let path = write("bucket_inside.json", SEVEN_BY_SEVEN_BOX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Bucket);
        state.move_to(position(2, 2));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        let marked = state.marked();
        assert_eq!(marked.len(), 9, "the 3 by 3 inside of the outline");
        for y in 2..=4 {
            for x in 2..=4 {
                assert!(marked.contains(&position(x, y)));
            }
        }
    });
}

#[test]
fn a_bucket_on_the_background_marks_around_the_sprite() {
    in_scratch(|| {
        let path = write("bucket_background.json", SEVEN_BY_SEVEN_BOX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Bucket);
        state.move_to(position(0, 0));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        let marked = state.marked();
        assert!(marked.contains(&position(0, 0)));
        assert!(marked.contains(&position(6, 6)));
        assert!(
            !marked.contains(&position(3, 3)),
            "the inside does not leak"
        );
    });
}

#[test]
fn a_bucket_over_an_already_marked_region_records_nothing() {
    in_scratch(|| {
        let path = write("bucket_already.json", SEVEN_BY_SEVEN_BOX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Bucket);
        state.move_to(position(3, 3));
        state.press();
        let before = state.undo_len();

        assert_eq!(state.press(), utu::PickOutcome::Nothing);
        assert_eq!(state.undo_len(), before);
    });
}

#[test]
fn a_bucket_does_not_cross_a_diagonal_join() {
    in_scratch(|| {
        // Two ink cells touching only at a corner: a bucket on one must not
        // reach the other.
        let diagonal = r#"[{"utul":"0.1"},
    {"type":"sprite","name":"diag","pixels":["⬛⬜","⬜⬛"]}]"#;
        let path = write("bucket_diagonal.json", diagonal);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Bucket);
        state.move_to(position(0, 0));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert!(state.marked().contains(&position(0, 0)));
        assert!(!state.marked().contains(&position(1, 1)));
    });
}

#[test]
fn a_fill_marks_the_unmarked_region_around_the_cursor() {
    in_scratch(|| {
        let path = write("fill_region.json", SEVEN_BY_SEVEN_BOX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // The mark is a ring; `Fill` inside it marks the blank 3 by 3 middle.
        state.move_to(position(2, 2));
        let ring = rect_ring(position(1, 1), position(5, 5));
        for position in &ring {
            state.move_to(*position);
            state.mark();
        }
        state.move_to(position(3, 3));
        state.fill();
        assert_eq!(state.marked().len(), ring.len() + 9);
        assert!(state.marked().contains(&position(3, 3)));
    });
}

#[test]
fn a_fill_on_a_marked_cell_records_nothing() {
    in_scratch(|| {
        let path = write("fill_marked.json", SEVEN_BY_SEVEN_BOX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        let records = state.undo_len();
        state.fill();
        assert_eq!(state.undo_len(), records);
        assert_eq!(state.marked(), [position(0, 0)]);
    });
}

#[test]
fn a_fill_leaves_the_dirty_flag_alone_and_undo_takes_it_back() {
    in_scratch(|| {
        let path = write("fill_undo.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.mark();
        state.move_to(position(3, 3));
        state.fill();
        assert!(!state.is_dirty(), "a fill changes no cell");
        let filled = state.marked();
        assert_eq!(filled.len(), 36, "the mark bounded the space");

        state.undo();
        assert_eq!(state.marked(), [position(0, 0)]);
        state.redo();
        assert_eq!(state.marked(), filled);
    });
}

/// The cells of the outline of the rectangle between `a` and `b` (opposite
/// corners), both corners included.
fn rect_ring(a: utul::Position, b: utul::Position) -> Vec<utul::Position> {
    let mut cells = Vec::new();
    for y in a.y.min(b.y)..=a.y.max(b.y) {
        for x in a.x.min(b.x)..=a.x.max(b.x) {
            if x == a.x.min(b.x) || x == a.x.max(b.x) || y == a.y.min(b.y) || y == a.y.max(b.y) {
                cells.push(position(x, y));
            }
        }
    }
    cells
}

#[test]
fn a_point_press_marks_and_unmarks_the_cursor_cell() {
    in_scratch(|| {
        let path = write("point_press.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert_eq!(state.marked(), [position(0, 0)]);
        assert!(state.pick().is_empty(), "a point pick finishes at once");

        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert!(state.marked().is_empty());
    });
}

#[test]
fn a_stroke_marks_each_line_in_turn() {
    in_scratch(|| {
        let path = write("stroke.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Stroke);
        state.move_to(position(1, 1));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert_eq!(state.pick(), [position(1, 1)]);
        state.move_to(position(3, 1));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert_eq!(state.pick(), [position(1, 1), position(3, 1)]);
        state.move_to(position(3, 3));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert_eq!(
            state.pick(),
            [position(1, 1), position(3, 1), position(3, 3)],
            "the stroke stays open until it is finished"
        );
        assert_eq!(
            state.marked(),
            [
                position(1, 1),
                position(2, 1),
                position(3, 1),
                position(3, 2),
                position(3, 3)
            ]
        );
        assert!(!state.is_dirty(), "a stroke changes no cell");
    });
}

#[test]
fn a_stroke_of_one_point_is_one_marked_cell() {
    in_scratch(|| {
        let path = write("stroke_one.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Stroke);
        state.move_to(position(2, 2));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert!(state.finish_stroke());
        assert_eq!(state.marked(), [position(2, 2)]);
        assert!(state.pick().is_empty());
    });
}

#[test]
fn finishing_a_stroke_records_nothing_and_the_next_press_starts_a_new_stroke() {
    in_scratch(|| {
        let path = write("stroke_finish.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Stroke);
        state.move_to(position(1, 1));
        state.press();
        state.move_to(position(3, 1));
        state.press();
        let records = state.undo_len();

        assert!(state.finish_stroke());
        assert!(state.pick().is_empty());
        assert_eq!(state.undo_len(), records, "finishing records nothing");
        assert!(!state.finish_stroke(), "nothing to finish now");

        state.move_to(position(0, 4));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert_eq!(state.pick(), [position(0, 4)], "a new stroke starts");
        assert_eq!(state.undo_len(), records + 1);
    });
}

#[test]
fn undo_after_finishing_a_stroke_takes_back_its_last_line() {
    in_scratch(|| {
        let path = write("stroke_undo.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Stroke);
        state.move_to(position(1, 1));
        state.press();
        state.move_to(position(3, 1));
        state.press();
        state.move_to(position(3, 3));
        state.press();
        state.finish_stroke();

        state.undo();
        assert_eq!(
            state.marked(),
            [position(1, 1), position(2, 1), position(3, 1)],
            "the last line is taken back"
        );
        assert_eq!(
            state.pick(),
            [position(1, 1), position(3, 1)],
            "its point is back in the pick"
        );

        state.move_to(position(1, 3));
        assert_eq!(state.press(), utu::PickOutcome::Picked);
        assert_eq!(
            state.marked(),
            [
                position(1, 1),
                position(2, 1),
                position(3, 1),
                position(2, 2),
                position(1, 3)
            ],
            "the next press continues the stroke from the last point in the pick"
        );
    });
}

#[test]
fn the_stroke_finish_key_does_nothing_with_another_tool_or_no_pick() {
    in_scratch(|| {
        let path = write("stroke_finish_none.json", SIX_BY_SIX);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.switch_tool(utu::Tool::Stroke);
        assert!(!state.finish_stroke(), "no pick is open");

        state.switch_tool(utu::Tool::Line);
        state.move_to(position(1, 1));
        state.press();
        assert!(!state.finish_stroke(), "the line's pick is not a stroke's");
        assert_eq!(state.pick(), [position(1, 1)]);
    });
}
