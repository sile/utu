//! Tests for the `edit_render` module: the canvas, the status line, the
//! message line and the cursor position over a screen size, without a
//! terminal.

use std::path::PathBuf;
use std::sync::Mutex;

/// `EditState::open` reads the document from the current directory; the
/// tests run one at a time with the directory switched, as in
/// `tests/edit_state.rs`.
static CURRENT_DIR: Mutex<()> = Mutex::new(());

fn scratch_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("edit_render");
    std::fs::create_dir_all(&dir).expect("create scratch directory");
    dir
}

fn write(name: &str, text: &str) -> utul::DocumentPath {
    let path = scratch_dir().join(name);
    std::fs::write(&path, text).expect("write scratch document");
    utul::DocumentPath::new(name).expect("the name is a path")
}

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

/// A two by two sprite whose top-left cell is `⬛` and the rest `⬜`.
const TWO_BY_TWO: &str = r#"[{"utul":"0.1"},
    {"type":"sprite","name":"dot","pixels":["⬛⬜","⬜⬜"]}]"#;

/// The character covering `row`, `col` in `frame`: a blank when nothing is
/// written there, and the glyph when `col` falls inside a wide character.
fn char_at(frame: &tuinix::Frame, row: usize, col: usize) -> char {
    frame
        .chars()
        .filter(|(p, _)| p.row == row && p.col <= col)
        .last()
        .map(|(p, c)| {
            if col < p.col + c.width() {
                c.value()
            } else {
                ' '
            }
        })
        .expect("the row is inside the frame")
}

/// The characters written on `frame`, as `(row, col, glyph)`.
fn written(frame: &tuinix::Frame) -> Vec<(usize, usize, char)> {
    frame
        .chars()
        .filter(|(_, c)| !c.is_blank())
        .map(|(p, c)| (p.row, p.col, c.value()))
        .collect()
}

/// The cells of a frame's row, one character per terminal column, with the
/// continuation columns of a wide character skipped: `(col, glyph)`.
fn row_cells(frame: &tuinix::Frame, row: usize) -> Vec<(usize, char)> {
    frame
        .chars()
        .filter(|(p, _)| p.row == row)
        .map(|(p, c)| (p.col, c.value()))
        .collect()
}

#[test]
fn the_sprite_is_centred_on_an_even_canvas() {
    in_scratch(|| {
        let path = write("even.json", TWO_BY_TWO);
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // The canvas is the 6 by 10 screen less the two lower bands: 4 rows.
        let screen = utu::EditScreen::new(&state, tuinix::Size { rows: 6, cols: 10 });
        let frame = screen.frame();

        // Sprite 2x2 cells is 4 columns by 2 rows: the origin is (1, 3).
        assert_eq!(char_at(&frame, 1, 3), '⬛');
        assert_eq!(char_at(&frame, 1, 5), '⬜');
        assert_eq!(char_at(&frame, 2, 3), '⬜');
        assert_eq!(char_at(&frame, 2, 5), '⬜');
    });
}

#[test]
fn the_sprite_is_centred_rounding_down_when_odd() {
    in_scratch(|| {
        let path = write("odd.json", TWO_BY_TWO);
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // 5 rows less the two bands is a 3-row canvas: 3 - 2 = 1 left over ->
        // 0; 9 - 4 = 5 columns -> 2.
        let screen = utu::EditScreen::new(&state, tuinix::Size { rows: 5, cols: 9 });
        let frame = screen.frame();

        assert_eq!(char_at(&frame, 0, 2), '⬛');
        assert_eq!(char_at(&frame, 0, 4), '⬜');
        assert_eq!(char_at(&frame, 1, 2), '⬜');
        assert_eq!(char_at(&frame, 1, 4), '⬜');
    });
}

#[test]
fn a_sprite_larger_than_the_canvas_is_clipped_at_the_top_left() {
    in_scratch(|| {
        let path = write(
            "big.json",
            r#"[{"utul":"0.1"},
                {"type":"sprite","name":"big","pixels":["⬛⬜⬛⬜⬛","⬜⬛⬜⬛⬜","⬛⬜⬛⬜⬛"]}]"#,
        );
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // 2 rows less the two bands leaves a 0-row canvas; make the screen
        // 4 rows so the canvas is 2 rows: five cells wide is 10 columns,
        // clipped to 6 (3 cells); three rows clipped to 2.
        let screen = utu::EditScreen::new(&state, tuinix::Size { rows: 4, cols: 6 });
        let frame = screen.frame();

        let mut got = Vec::new();
        for row in 0..2 {
            for col in 0..6 {
                got.push((row, col, char_at(&frame, row, col)));
            }
        }
        assert_eq!(
            got,
            vec![
                (0, 0, '⬛'),
                (0, 1, '⬛'),
                (0, 2, '⬜'),
                (0, 3, '⬜'),
                (0, 4, '⬛'),
                (0, 5, '⬛'),
                (1, 0, '⬜'),
                (1, 1, '⬜'),
                (1, 2, '⬛'),
                (1, 3, '⬛'),
                (1, 4, '⬜'),
                (1, 5, '⬜'),
            ]
        );
    });
}

#[test]
fn a_zero_by_zero_sprite_leaves_the_canvas_empty() {
    in_scratch(|| {
        let path = write(
            "empty.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":[]}]"#,
        );
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        let screen = utu::EditScreen::new(&state, tuinix::Size { rows: 4, cols: 8 });
        let frame = screen.frame();

        // Only the status line is written; the canvas has no cell.
        assert!(written(&frame).iter().all(|(row, _, _)| *row == 2));
        assert_eq!(screen.cursor(), None);
    });
}

#[test]
fn the_cursor_position_follows_the_cell_in_the_centred_sprite() {
    in_scratch(|| {
        let path = write("cursor.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        let size = tuinix::Size { rows: 6, cols: 10 };

        assert_eq!(
            utu::EditScreen::new(&state, size).cursor(),
            Some(tuinix::Position { row: 1, col: 3 })
        );

        state.move_right();
        state.move_down();

        assert_eq!(
            utu::EditScreen::new(&state, size).cursor(),
            Some(tuinix::Position { row: 2, col: 5 })
        );
    });
}

#[test]
fn the_cursor_position_is_none_when_the_cell_is_clipped_away() {
    in_scratch(|| {
        // Three cells wide is 6 columns; a 4-column screen shows two cells.
        // The sprite is one row, so the canvas is the 3 rows less the bands.
        let path = write(
            "clipped.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"wide","pixels":["⬛⬜⬛⬜"]}]"#,
        );
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        let size = tuinix::Size { rows: 3, cols: 4 };

        state.move_to(1, 0);
        assert_eq!(
            utu::EditScreen::new(&state, size).cursor(),
            Some(tuinix::Position { row: 0, col: 2 })
        );

        // The third cell starts at column 4, past the 4-column screen.
        state.move_to(2, 0);
        assert_eq!(utu::EditScreen::new(&state, size).cursor(), None);
    });
}

#[test]
fn the_status_line_shows_the_path_position_name_and_dirty_mark() {
    in_scratch(|| {
        let path = write("status.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Status row is the second row from the bottom: row 2 of 4.
        let size = tuinix::Size { rows: 4, cols: 24 };
        let frame = utu::EditScreen::new(&state, size).frame();
        let row = 2;
        let text: String = row_cells(&frame, row).into_iter().map(|(_, c)| c).collect();
        assert!(text.starts_with("[status.json:1:1] dot"), "{text:?}");
        // The reverse video runs to the right edge, so the rest is blanks.
        assert_eq!(text.chars().count(), 24);
        assert!(text.trim_end().chars().count() < 24 || text.chars().all(|c| c == ' '));
        let style = frame
            .chars()
            .find(|(p, _)| p.row == row && p.col == 0)
            .expect("the status row exists")
            .1
            .style();
        assert!(style.reverse);

        // Down first, then right, so row 2 and col 1 differ between the
        // steps and the order of the two in the text is checked.
        state.move_down();

        let frame = utu::EditScreen::new(&state, size).frame();
        let text: String = row_cells(&frame, row).into_iter().map(|(_, c)| c).collect();
        assert!(text.starts_with("[status.json:2:1] dot"), "{text:?}");

        state.move_right();
        state.toggle();

        let frame = utu::EditScreen::new(&state, size).frame();
        let text: String = row_cells(&frame, row).into_iter().map(|(_, c)| c).collect();
        assert!(text.starts_with("[status.json:2:2] dot*"), "{text:?}");
    });
}

#[test]
fn the_status_line_is_cut_at_the_right_edge() {
    in_scratch(|| {
        let path = write("short.json", TWO_BY_TWO);
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // A 6-column screen holds `[short` of the text and nothing more.
        let size = tuinix::Size { rows: 4, cols: 6 };
        let frame = utu::EditScreen::new(&state, size).frame();
        let text: String = row_cells(&frame, 2).into_iter().map(|(_, c)| c).collect();
        assert_eq!(text, "[short");
    });
}

#[test]
fn the_message_line_is_left_blank_with_nothing_to_say() {
    in_scratch(|| {
        let path = write("message.json", TWO_BY_TWO);
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        let size = tuinix::Size { rows: 4, cols: 12 };
        let frame = utu::EditScreen::new(&state, size).frame();
        assert!(row_cells(&frame, 3).iter().all(|(_, c)| *c == ' '));
    });
}
