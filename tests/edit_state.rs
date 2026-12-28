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
fn a_zero_by_zero_sprite_does_not_move_or_toggle() {
    in_scratch(|| {
        let path = write(
            "empty.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":[]}]"#,
        );
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.move_right();
        state.move_down();
        state.move_to(3, 3);
        state.toggle();

        assert_eq!((state.x(), state.y()), (0, 0));
        assert!(!state.is_dirty());
    });
}

#[test]
fn toggling_changes_the_cell_under_the_cursor_and_marks_dirty() {
    in_scratch(|| {
        let path = write("toggle.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        state.toggle();

        assert!(state.is_dirty());
        assert_eq!(
            state.cells().lines()[0].pixels(),
            [utul::SpritePixel::Blank, utul::SpritePixel::Blank]
        );
        assert_eq!(
            state.cells().lines()[1].pixels(),
            [utul::SpritePixel::Blank, utul::SpritePixel::Blank]
        );

        state.toggle();
        assert_eq!(state.cells().lines()[0].pixels()[0], utul::SpritePixel::Ink);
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
