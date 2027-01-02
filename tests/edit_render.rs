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
        // The cells keep `⬛`/`⬜`; the cursor shows as an underline.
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
fn a_marked_cell_is_drawn_in_reverse_video() {
    in_scratch(|| {
        let path = write("mark.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        let size = tuinix::Size { rows: 6, cols: 10 };

        // The cursor moves to the bottom-right cell, off the marked cell.
        state.move_right();
        state.mark();
        state.move_down();
        let frame = utu::EditScreen::new(&state, size).frame();
        // Top-right cell at (1, 5): marked in reverse video, the glyph is
        // the cell's own `⬜`.
        let marked = frame
            .chars()
            .find(|(p, _)| p.row == 1 && p.col == 5)
            .expect("the marked cell is painted")
            .1;
        assert_eq!(marked.value(), '⬜');
        assert!(marked.style().reverse);
        // The unmarked cell keeps `⬜` plain.
        let plain = frame
            .chars()
            .find(|(p, _)| p.row == 2 && p.col == 3)
            .expect("the unmarked cell is painted")
            .1;
        assert_eq!(plain.value(), '⬜');
        assert!(!plain.style().reverse);

        // A marked ink cell is `🟥` in reverse video when the cursor is not
        // on it.
        state.move_to(utul::Position { x: 0, y: 0 });
        state.mark();
        state.move_down();
        let frame = utu::EditScreen::new(&state, size).frame();
        let marked = frame
            .chars()
            .find(|(p, _)| p.row == 1 && p.col == 3)
            .expect("the marked ink cell is painted")
            .1;
        assert_eq!(marked.value(), '🟥');
        assert!(marked.style().reverse);
    });
}

#[test]
fn the_cursor_cell_keeps_its_glyph_and_is_underlined() {
    in_scratch(|| {
        let path = write("cursor_glyph.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        let size = tuinix::Size { rows: 6, cols: 10 };

        // The cursor starts on the ink cell: `⬛` underlined, not reversed.
        let frame = utu::EditScreen::new(&state, size).frame();
        let cursor = frame
            .chars()
            .find(|(p, _)| p.row == 1 && p.col == 3)
            .expect("the cursor cell is painted")
            .1;
        assert_eq!(cursor.value(), '⬛');
        assert!(cursor.style().underline);
        assert!(!cursor.style().reverse);

        // On the blank cell: `⬜` underlined.
        state.move_right();
        let frame = utu::EditScreen::new(&state, size).frame();
        let cursor = frame
            .chars()
            .find(|(p, _)| p.row == 1 && p.col == 5)
            .expect("the cursor cell is painted")
            .1;
        assert_eq!(cursor.value(), '⬜');
        assert!(cursor.style().underline);
    });
}

#[test]
fn a_cursor_cell_that_is_marked_is_reversed_and_underlined() {
    in_scratch(|| {
        let path = write("both.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        let size = tuinix::Size { rows: 6, cols: 10 };

        state.mark();
        let frame = utu::EditScreen::new(&state, size).frame();
        let cell = frame
            .chars()
            .find(|(p, _)| p.row == 1 && p.col == 3)
            .expect("the cell is painted")
            .1;
        assert_eq!(cell.value(), '🟥');
        assert!(cell.style().reverse);
        assert!(cell.style().underline);

        // The terminal cursor still sits on the cell.
        assert_eq!(
            utu::EditScreen::new(&state, size).cursor(),
            Some(tuinix::Position { row: 1, col: 3 })
        );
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

        state.move_to(utul::Position { x: 1, y: 0 });
        assert_eq!(
            utu::EditScreen::new(&state, size).cursor(),
            Some(tuinix::Position { row: 0, col: 2 })
        );

        // The third cell starts at column 4, past the 4-column screen.
        state.move_to(utul::Position { x: 2, y: 0 });
        assert_eq!(utu::EditScreen::new(&state, size).cursor(), None);
    });
}

#[test]
fn the_status_line_shows_the_path_position_name_and_dirty_mark() {
    in_scratch(|| {
        let path = write("status.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // Status row is the second row from the bottom: row 2 of 4.
        let size = tuinix::Size { rows: 4, cols: 32 };
        let frame = utu::EditScreen::new(&state, size).frame();
        let row = 2;
        let text: String = row_cells(&frame, row).into_iter().map(|(_, c)| c).collect();
        assert_eq!(text.trim_end(), "[status.json:1:1] dot point");
        // The reverse video runs to the right edge, so the rest is blanks.
        assert_eq!(text.chars().count(), 32);
        assert!(text.trim_end().chars().count() < 32 || text.chars().all(|c| c == ' '));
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
        assert_eq!(text.trim_end(), "[status.json:2:1] dot point");

        state.move_right();
        state.ink();

        let frame = utu::EditScreen::new(&state, size).frame();
        let text: String = row_cells(&frame, row).into_iter().map(|(_, c)| c).collect();
        assert_eq!(text.trim_end(), "[status.json:2:2] dot* point");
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

/// The legend's rows: the bindings the editor has, the bottom border last.
/// Each row is the whole row as the user reads it, starting at column 0 of
/// the legend (its left border `│`, or the bottom corner `└`).
const LEGEND_ROWS: &[&str] = &[
    "│p ↑",
    "│n ↓",
    "│b ←",
    "│f →",
    "│␣ ink",
    "│⌫ blank",
    "│⏎ mark",
    "│0 point",
    "│1 line",
    "│2 rect",
    "│3 bucket",
    "│4 stroke",
    "│d mark-done",
    "│F fill",
    "│⇥ transform",
    "│x cut",
    "│c copy",
    "│y paste",
    "│^g cancel",
    "│u undo",
    "│^u redo",
    "│k click-mark",
    "│s save",
    "│^c quit",
    "└──── Esc ─────",
];

/// The columns the legend's widest row covers, in terminal columns: the
/// `│⇥ transform` row is 13, the bottom border's 15 is the widest.
const LEGEND_WIDTH: usize = 15;

/// How many rows the neutral editor's legend takes, the bottom border
/// included.
const LEGEND_ROWS_COUNT: usize = 25;

#[test]
fn the_legend_is_drawn_in_the_top_right_corner() {
    in_scratch(|| {
        let path = write("legend.json", TWO_BY_TWO);
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // A 32 by 40 screen: the canvas is 30 rows by 40 columns, and the
        // legend 23 rows by 15 columns sits at its top-right corner, so its
        // first row starts at column 40 - 15 = 25.
        let size = tuinix::Size {
            rows: LEGEND_ROWS_COUNT + 9,
            cols: 40,
        };
        let frame = utu::EditScreen::new(&state, size).frame();
        let left = size.cols - LEGEND_WIDTH;

        for (row, text) in LEGEND_ROWS.iter().enumerate() {
            let cells = row_cells(&frame, row);
            let row_legend: String = cells
                .into_iter()
                .filter(|(col, _)| *col >= left)
                .map(|(_, c)| c)
                .collect();
            assert_eq!(row_legend.trim_end(), text.trim_end(), "legend row {row}");
        }

        // The legend's rows leave the columns to their left untouched: the
        // canvas is still painted there.
        assert!(
            frame.chars().any(|(p, c)| p.col < left && !c.is_blank()),
            "the canvas is drawn to the left of the legend"
        );

        // The first legend row is `│p ↑` from column 25, then blanks.
        assert_eq!(char_at(&frame, 0, left), '│');
        assert_eq!(char_at(&frame, 0, left + 1), 'p');
        assert_eq!(char_at(&frame, 0, left + 2), ' ');
        assert_eq!(char_at(&frame, 0, left + 3), '↑');
    });
}

#[test]
fn the_transform_mode_has_its_own_legend() {
    in_scratch(|| {
        let path = write("transform_legend.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        state.mark();
        state.toggle_transform();

        let size = tuinix::Size { rows: 24, cols: 40 };
        let frame = utu::EditScreen::new(&state, size).frame();
        // The transform legend is 13 rows with the same 15-column bottom
        // border `└──── Esc ─────` as the neutral editor's, at column
        // 40 - 15 = 25. Its last binding row is `│⇥ leave`.
        let text: String = frame
            .chars()
            .filter(|(p, _)| p.row == 12 && p.col >= 25)
            .map(|(_, c)| c.value())
            .collect();
        assert_eq!(text.trim_end(), "└──── Esc ─────", "{text:?}");
        let row: String = frame
            .chars()
            .filter(|(p, _)| p.row == 11 && p.col >= 25)
            .map(|(_, c)| c.value())
            .collect();
        assert_eq!(row.trim_end(), "│⇥ leave", "{row:?}");
    });
}

#[test]
fn the_status_line_shows_the_mode_when_not_neutral() {
    in_scratch(|| {
        let path = write("transform_status.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        let size = tuinix::Size { rows: 4, cols: 48 };
        let status = |state: &utu::EditState| {
            let frame = utu::EditScreen::new(state, size).frame();
            row_cells(&frame, 2)
                .into_iter()
                .map(|(_, c)| c)
                .collect::<String>()
        };
        assert_eq!(
            status(&state).trim_end(),
            "[transform_status.json:1:1] dot point"
        );

        state.mark();
        state.toggle_transform();
        assert_eq!(
            status(&state).trim_end(),
            "[transform_status.json:1:1] dot transform"
        );
    });
}

#[test]
fn the_status_line_shows_click_mark_while_it_is_on() {
    in_scratch(|| {
        let path = write("click_mark_status.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        let size = tuinix::Size { rows: 4, cols: 64 };
        let status = |state: &utu::EditState| {
            let frame = utu::EditScreen::new(state, size).frame();
            row_cells(&frame, 2)
                .into_iter()
                .map(|(_, c)| c)
                .collect::<String>()
        };
        assert_eq!(
            status(&state).trim_end(),
            "[click_mark_status.json:1:1] dot point",
            "the default off state shows nothing"
        );

        state.toggle_click_mark();
        assert_eq!(
            status(&state).trim_end(),
            "[click_mark_status.json:1:1] dot point click-mark"
        );
    });
}

#[test]
fn the_legend_is_hidden_when_it_is_toggled_off_and_shown_again() {
    in_scratch(|| {
        let path = write("legend_toggle.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        let size = tuinix::Size {
            rows: LEGEND_ROWS_COUNT + 1,
            cols: 40,
        };
        let has_legend = |state: &utu::EditState| {
            utu::EditScreen::new(state, size)
                .frame()
                .chars()
                .any(|(_, c)| c.value() == '│' || c.value() == '└')
        };

        assert!(has_legend(&state));
        let toggle = utu::EditAction::Neutral(utu::NeutralAction::ToggleLegend);
        utu::apply_action(&mut state, toggle);
        assert!(!has_legend(&state), "Esc hides the legend");
        utu::apply_action(&mut state, toggle);
        assert!(has_legend(&state), "Esc shows the legend again");
    });
}

#[test]
fn the_legend_is_not_drawn_when_the_screen_cannot_hold_it_whole() {
    in_scratch(|| {
        let path = write("no_legend.json", TWO_BY_TWO);
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // The legend is 24 rows by 15 columns: a 23-row screen is too short.
        let size = tuinix::Size {
            rows: LEGEND_ROWS_COUNT - 1,
            cols: 20,
        };
        let frame = utu::EditScreen::new(&state, size).frame();
        assert!(
            !frame
                .chars()
                .any(|(_, c)| c.value() == '│' || c.value() == '└'),
            "no legend border is drawn on a short screen"
        );
        assert!(
            !frame
                .chars()
                .any(|(_, c)| c.value() == '↑' || c.value() == 'q'),
            "no legend glyph is drawn on a short screen"
        );

        // A 14-column screen is too narrow.
        let size = tuinix::Size { rows: 28, cols: 14 };
        let frame = utu::EditScreen::new(&state, size).frame();
        assert!(
            !frame
                .chars()
                .any(|(_, c)| c.value() == '│' || c.value() == '└'),
            "no legend border is drawn on a narrow screen"
        );
    });
}

#[test]
fn a_screen_position_maps_to_the_sprite_cell_under_it() {
    in_scratch(|| {
        let path = write("cell_at.json", TWO_BY_TWO);
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // A 6 by 10 screen: the canvas is the 4 rows above the lower bands,
        // the 4-column by 2-row sprite sits at origin (1, 3).
        let screen = utu::EditScreen::new(&state, tuinix::Size { rows: 6, cols: 10 });
        let at = |row, col| screen.cell_at(tuinix::Position { row, col });

        // Both columns of a cell give the same cell.
        assert_eq!(at(1, 3), Some(utul::Position { x: 0, y: 0 }));
        assert_eq!(at(1, 4), Some(utul::Position { x: 0, y: 0 }));
        assert_eq!(at(2, 5), Some(utul::Position { x: 1, y: 1 }));

        // On the canvas but outside the sprite, and outside the canvas.
        assert_eq!(at(0, 3), None);
        assert_eq!(at(1, 2), None);
        assert_eq!(at(1, 7), None);
        assert_eq!(at(4, 3), None);
    });
}

#[test]
fn the_legend_leaves_the_status_line_and_message_line_alone() {
    in_scratch(|| {
        let path = write("legend_lines.json", TWO_BY_TWO);
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // 28 rows hold the 24-row legend and the 2 lower bands: the legend
        // paints rows 0..24, the status line is row 26, the message line row
        // 27.
        let rows = LEGEND_ROWS_COUNT + 4;
        let size = tuinix::Size { rows, cols: 40 };
        let frame = utu::EditScreen::new(&state, size).frame();
        let status: String = row_cells(&frame, rows - 2)
            .into_iter()
            .map(|(_, c)| c)
            .collect();
        assert!(
            status.starts_with("[legend_lines.json:1:1] dot point"),
            "{status:?}"
        );
        assert!(row_cells(&frame, rows - 1).iter().all(|(_, c)| *c == ' '));
    });
}

#[test]
fn a_message_is_painted_on_the_bottom_row() {
    in_scratch(|| {
        let path = write("message.json", TWO_BY_TWO);
        let state = utu::EditState::open(&path, None).expect("the document has a sprite");

        let size = tuinix::Size { rows: 6, cols: 20 };
        let frame = utu::EditScreen::new(&state, size)
            .with_message(Some("cannot write `x.json`: denied"))
            .frame();
        let message: String = row_cells(&frame, 5).into_iter().map(|(_, c)| c).collect();
        assert_eq!(message, "cannot write `x.json");

        // With no message the line stays blank.
        let frame = utu::EditScreen::new(&state, size).frame();
        assert!(row_cells(&frame, 5).iter().all(|(_, c)| *c == ' '));
    });
}
