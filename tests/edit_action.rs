//! Tests for the `edit_action` module: reading keys into actions and
//! applying actions to the state.

use std::path::PathBuf;
use std::sync::Mutex;

use tuinix::{Input, KeyCode, KeyInput, MouseInput, MouseInputKind, Position};

use utu::{EditAction, NeutralAction, TransformAction};

/// `EditState::open` reads the document from the current directory; the
/// tests run one at a time with the directory switched, as in
/// `tests/edit_state.rs`.
static CURRENT_DIR: Mutex<()> = Mutex::new(());

fn scratch_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("edit_action");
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

fn key(code: KeyCode) -> Input {
    Input::Key(KeyInput {
        ctrl: false,
        alt: false,
        code,
    })
}

fn ctrl(c: char) -> Input {
    Input::Key(KeyInput {
        ctrl: true,
        alt: false,
        code: KeyCode::Char(c),
    })
}

#[test]
fn the_arrows_move_the_cursor() {
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Up)),
        Some(EditAction::Neutral(NeutralAction::MoveUp))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Down)),
        Some(EditAction::Neutral(NeutralAction::MoveDown))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Left)),
        Some(EditAction::Neutral(NeutralAction::MoveLeft))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Right)),
        Some(EditAction::Neutral(NeutralAction::MoveRight))
    );
}

#[test]
fn the_emacs_letters_move_the_cursor_without_ctrl() {
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('p'))),
        Some(EditAction::Neutral(NeutralAction::MoveUp))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('n'))),
        Some(EditAction::Neutral(NeutralAction::MoveDown))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('b'))),
        Some(EditAction::Neutral(NeutralAction::MoveLeft))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('f'))),
        Some(EditAction::Neutral(NeutralAction::MoveRight))
    );
}

#[test]
fn space_inks_backspace_blanks_s_saves_esc_toggles_the_legend_and_ctrl_c_quits() {
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char(' '))),
        Some(EditAction::Neutral(NeutralAction::Ink))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Backspace)),
        Some(EditAction::Neutral(NeutralAction::Blank))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('s'))),
        Some(EditAction::Neutral(NeutralAction::Save))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Escape)),
        Some(EditAction::Neutral(NeutralAction::ToggleLegend))
    );
    assert_eq!(
        utu::action_for_input(&ctrl('c')),
        Some(EditAction::Neutral(NeutralAction::CtrlC))
    );
}

#[test]
fn u_undoes_and_ctrl_u_redoes() {
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('u'))),
        Some(EditAction::Neutral(NeutralAction::Undo))
    );
    assert_eq!(
        utu::action_for_input(&ctrl('u')),
        Some(EditAction::Neutral(NeutralAction::Redo))
    );
}

#[test]
fn enter_marks_x_cuts_c_copies_y_pastes_and_ctrl_g_cancels() {
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Enter)),
        Some(EditAction::Neutral(NeutralAction::Press))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('x'))),
        Some(EditAction::Neutral(NeutralAction::Cut))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('c'))),
        Some(EditAction::Neutral(NeutralAction::Copy))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('y'))),
        Some(EditAction::Neutral(NeutralAction::Paste))
    );
    assert_eq!(
        utu::action_for_input(&ctrl('g')),
        Some(EditAction::Neutral(NeutralAction::Cancel))
    );
}

#[test]
fn tab_enters_the_transform_mode() {
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Tab)),
        Some(EditAction::Neutral(NeutralAction::TransformToggle))
    );
}

#[test]
fn a_plain_g_does_not_cancel() {
    assert_eq!(utu::action_for_input(&key(KeyCode::Char('g'))), None);
}

#[test]
fn q_no_longer_quits() {
    assert_eq!(utu::action_for_input(&key(KeyCode::Char('q'))), None);
}

#[test]
fn other_keys_and_modifiers_give_none() {
    assert_eq!(utu::action_for_input(&key(KeyCode::Char(';'))), None);
    assert_eq!(utu::action_for_input(&ctrl('x')), None);
    assert_eq!(utu::action_for_input(&ctrl('p')), None);
    assert_eq!(utu::action_for_input(&ctrl('q')), None);
    assert_eq!(
        utu::action_for_input(&Input::Key(KeyInput {
            ctrl: false,
            alt: true,
            code: KeyCode::Char('q'),
        })),
        None
    );
}

#[test]
fn mouse_input_gives_none() {
    let click = Input::Mouse(MouseInput {
        kind: MouseInputKind::LeftPress,
        position: Position { row: 0, col: 0 },
        ctrl: false,
        alt: false,
        shift: false,
    });

    assert_eq!(utu::action_for_input(&click), None);
}

#[test]
fn the_transform_mode_resolves_its_own_keys() {
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Up)),
        Some(EditAction::Transform(TransformAction::MoveUp))
    );
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char('h'))),
        Some(EditAction::Transform(TransformAction::FlipHorizontal))
    );
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char('v'))),
        Some(EditAction::Transform(TransformAction::FlipVertical))
    );
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char('r'))),
        Some(EditAction::Transform(TransformAction::Rotate))
    );
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Tab)),
        Some(EditAction::Transform(TransformAction::TransformToggle))
    );
    assert_eq!(
        utu::transform_action_for_input(&ctrl('g')),
        Some(EditAction::Transform(TransformAction::Cancel))
    );
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char('u'))),
        Some(EditAction::Transform(TransformAction::Undo))
    );
    assert_eq!(
        utu::transform_action_for_input(&ctrl('u')),
        Some(EditAction::Transform(TransformAction::Redo))
    );
    assert_eq!(
        utu::transform_action_for_input(&ctrl('c')),
        Some(EditAction::Transform(TransformAction::CtrlC))
    );
}

#[test]
fn the_transform_mode_does_not_bind_the_neutral_editing_keys() {
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char(' '))),
        None
    );
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Backspace)),
        None
    );
    assert_eq!(utu::transform_action_for_input(&key(KeyCode::Enter)), None);
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char('x'))),
        None
    );
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char('c'))),
        None
    );
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char('y'))),
        None
    );
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char('s'))),
        None
    );
    assert_eq!(utu::transform_action_for_input(&key(KeyCode::Escape)), None);
}

#[test]
fn applying_actions_moves_and_writes_the_state() {
    in_scratch(|| {
        let path = write("apply.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::MoveRight));
        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::MoveDown));
        assert_eq!(state.cursor(), utul::Position { x: 1, y: 1 });

        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::CursorTo(utul::Position { x: 0, y: 9 })),
        );
        assert_eq!(state.cursor(), utul::Position { x: 0, y: 1 });

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Ink));
        assert!(state.is_dirty());
        assert_eq!(
            state.cells().lines()[1].pixels(),
            [utul::SpritePixel::Ink, utul::SpritePixel::Blank]
        );

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Blank));
        assert_eq!(
            state.cells().lines()[1].pixels(),
            [utul::SpritePixel::Blank, utul::SpritePixel::Blank]
        );
    });
}

#[test]
fn applying_undo_and_redo_walks_the_history() {
    in_scratch(|| {
        let path = write("undo.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Blank));
        assert_eq!(
            state.cells().lines()[0].pixels()[0],
            utul::SpritePixel::Blank
        );

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Undo));
        assert_eq!(state.cells().lines()[0].pixels()[0], utul::SpritePixel::Ink);

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Redo));
        assert_eq!(
            state.cells().lines()[0].pixels()[0],
            utul::SpritePixel::Blank
        );
    });
}

#[test]
fn applying_mark_cut_copy_paste_and_cancel_acts_on_the_mark() {
    in_scratch(|| {
        let path = write("mark_actions.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Mark));
        assert_eq!(state.marked(), [utul::Position::ORIGIN]);

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Cancel));
        assert!(state.marked().is_empty());

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Mark));
        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Copy));
        assert_eq!(state.marked(), [utul::Position::ORIGIN]);

        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::CursorTo(utul::Position { x: 1, y: 1 })),
        );
        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Paste));
        assert_eq!(state.marked(), [utul::Position { x: 1, y: 1 }]);
        assert_eq!(state.cells().lines()[1].pixels()[1], utul::SpritePixel::Ink);

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Cut));
        assert_eq!(state.marked(), [utul::Position { x: 1, y: 1 }]);
        assert_eq!(
            state.cells().lines()[1].pixels()[1],
            utul::SpritePixel::Blank
        );

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Copy));
        assert!(state.marked().is_empty());
    });
}

#[test]
fn applying_transform_toggle_enters_and_leaves_the_mode() {
    in_scratch(|| {
        let path = write("transform_toggle.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::TransformToggle),
        );
        assert_eq!(state.mode(), utu::Mode::Neutral);

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Mark));
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::TransformToggle),
        );
        assert_eq!(state.mode(), utu::Mode::Transform);

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Cancel));
        assert_eq!(state.mode(), utu::Mode::Neutral);
    });
}

#[test]
fn applying_a_transform_move_moves_the_mark() {
    in_scratch(|| {
        let path = write("transform_move.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Mark));
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::TransformToggle),
        );

        utu::apply_action(
            &mut state,
            EditAction::Transform(TransformAction::MoveRight),
        );

        assert_eq!(state.cursor(), utul::Position::ORIGIN);
        assert_eq!(state.marked(), [utul::Position { x: 1, y: 0 }]);
    });
}

#[test]
fn applying_a_transform_flip_flips_the_mark() {
    in_scratch(|| {
        let path = write("transform_flip.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Mark));
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::TransformToggle),
        );
        utu::apply_action(
            &mut state,
            EditAction::Transform(TransformAction::MoveRight),
        );
        assert_eq!(state.marked(), [utul::Position { x: 1, y: 0 }]);

        // A one-cell mark is its own mirror in both directions.
        let records = state.undo_len();
        utu::apply_action(
            &mut state,
            EditAction::Transform(TransformAction::FlipHorizontal),
        );
        utu::apply_action(
            &mut state,
            EditAction::Transform(TransformAction::FlipVertical),
        );
        assert_eq!(state.marked(), [utul::Position { x: 1, y: 0 }]);
        assert_eq!(state.undo_len(), records);

        // Marking (0, 0) too and flipping left to right swaps the two.
        utu::apply_action(
            &mut state,
            EditAction::Transform(TransformAction::TransformToggle),
        );
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::CursorTo(utul::Position::ORIGIN)),
        );
        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Mark));
        assert_eq!(
            state.marked(),
            [utul::Position::ORIGIN, utul::Position { x: 1, y: 0 }]
        );
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::TransformToggle),
        );
        utu::apply_action(
            &mut state,
            EditAction::Transform(TransformAction::FlipHorizontal),
        );
        assert_eq!(
            state.marked(),
            [utul::Position::ORIGIN, utul::Position { x: 1, y: 0 }]
        );
    });
}

#[test]
fn applying_a_transform_rotate_rotates_the_mark() {
    in_scratch(|| {
        let path = write("transform_rotate.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Mark));
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::TransformToggle),
        );
        utu::apply_action(
            &mut state,
            EditAction::Transform(TransformAction::MoveRight),
        );
        assert_eq!(state.marked(), [utul::Position { x: 1, y: 0 }]);

        // Rotating one cell in its own box leaves it where it is.
        let records = state.undo_len();
        utu::apply_action(&mut state, EditAction::Transform(TransformAction::Rotate));
        assert_eq!(state.marked(), [utul::Position { x: 1, y: 0 }]);
        assert_eq!(state.undo_len(), records);

        // Marking (0, 0) too gives a row of two, which rotates to a column
        // of two: the box is x 0..1, y 0..0, so (x, 0) goes to (0, x).
        utu::apply_action(
            &mut state,
            EditAction::Transform(TransformAction::TransformToggle),
        );
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::CursorTo(utul::Position::ORIGIN)),
        );
        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Mark));
        assert_eq!(
            state.marked(),
            [utul::Position::ORIGIN, utul::Position { x: 1, y: 0 }]
        );
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::TransformToggle),
        );
        utu::apply_action(&mut state, EditAction::Transform(TransformAction::Rotate));
        assert_eq!(
            state.marked(),
            [utul::Position::ORIGIN, utul::Position { x: 0, y: 1 }]
        );
    });
}

#[test]
fn applying_a_save_or_ctrl_c_leaves_the_state_alone() {
    in_scratch(|| {
        let path = write("leave.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Save));
        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::CtrlC));
        utu::apply_action(&mut state, EditAction::Transform(TransformAction::CtrlC));

        assert_eq!(state.cursor(), utul::Position::ORIGIN);
        assert!(!state.is_dirty());
    });
}

#[test]
fn k_toggles_click_mark() {
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('k'))),
        Some(EditAction::Neutral(NeutralAction::ToggleClickMark))
    );
}

#[test]
fn applying_toggle_click_mark_flips_it_back_and_forth_and_records_nothing() {
    in_scratch(|| {
        let path = write("click_mark.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        assert!(!state.is_click_mark(), "click-mark starts off");

        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::ToggleClickMark),
        );
        assert!(state.is_click_mark());
        assert_eq!(state.undo_len(), 0, "the toggle records nothing");
        assert!(!state.is_dirty(), "the toggle changes no cell");

        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::ToggleClickMark),
        );
        assert!(!state.is_click_mark());
    });
}

#[test]
fn a_click_moves_the_cursor_and_presses_only_with_click_mark_on() {
    in_scratch(|| {
        let path = write("click_mark_click.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        let cell = utul::Position { x: 1, y: 1 };

        // The default off state: the click is the cursor move alone.
        utu::apply_click(&mut state, cell);
        assert_eq!(state.cursor(), cell);
        assert!(state.marked().is_empty(), "the click marked nothing");

        // With click-mark on, the click presses the active tool, `Point`.
        state.toggle_click_mark();
        utu::apply_click(&mut state, cell);
        assert_eq!(state.cursor(), cell);
        assert_eq!(state.marked(), [cell], "the click toggled the cell");

        // The transform mode has no click press even when click-mark is on:
        // the click moves the cursor and the mark together, the mark
        // keeping its shape, and marks nothing by pressing the tool.
        state.move_to(utul::Position::ORIGIN);
        state.mark();
        state.toggle_transform();
        assert_eq!(state.mode(), utu::Mode::Transform);
        utu::apply_click(&mut state, cell);
        assert_eq!(state.cursor(), cell);
        assert_eq!(
            state.marked(),
            [cell],
            "the click moved the mark with the cursor and pressed nothing"
        );
    });
}

#[test]
fn k_does_nothing_in_the_transform_mode() {
    assert_eq!(
        utu::transform_action_for_input(&key(KeyCode::Char('k'))),
        None
    );
}

#[test]
fn applying_toggle_legend_flips_the_legend_back_and_forth() {
    in_scratch(|| {
        let path = write("legend.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");
        assert!(state.is_legend_visible());

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::ToggleLegend));
        assert!(!state.is_legend_visible());

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::ToggleLegend));
        assert!(state.is_legend_visible());
    });
}

#[test]
fn the_digit_keys_switch_the_tool() {
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('0'))),
        Some(EditAction::Neutral(NeutralAction::SwitchTool(
            utu::Tool::Point
        )))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('1'))),
        Some(EditAction::Neutral(NeutralAction::SwitchTool(
            utu::Tool::Line
        )))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('2'))),
        Some(EditAction::Neutral(NeutralAction::SwitchTool(
            utu::Tool::Rect
        )))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('3'))),
        Some(EditAction::Neutral(NeutralAction::SwitchTool(
            utu::Tool::Bucket
        )))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('4'))),
        Some(EditAction::Neutral(NeutralAction::SwitchTool(
            utu::Tool::Stroke
        )))
    );
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('5'))),
        None,
        "the key past the last tool does nothing"
    );
}

#[test]
fn the_shift_f_key_fills() {
    assert_eq!(
        utu::action_for_input(&key(KeyCode::Char('F'))),
        Some(EditAction::Neutral(NeutralAction::Fill))
    );
}

#[test]
fn the_transform_mode_does_not_bind_the_tool_keys() {
    for c in ['0', '1', '2', '3'] {
        assert_eq!(
            utu::transform_action_for_input(&key(KeyCode::Char(c))),
            None,
            "the transform mode does not bind `{c}`"
        );
    }
}

#[test]
fn applying_switch_tool_switches_the_tool_and_reports_a_dropped_pick() {
    in_scratch(|| {
        let path = write("switch_tool.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        let report = utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::SwitchTool(utu::Tool::Line)),
        );
        assert_eq!(report, None);
        assert_eq!(state.tool(), utu::Tool::Line);

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Press));
        assert_eq!(state.pick(), &[utul::Position::ORIGIN]);

        let report = utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::SwitchTool(utu::Tool::Rect)),
        );
        assert_eq!(report, Some(utu::EditReport::PickDropped));
        assert!(state.pick().is_empty());
        assert_eq!(state.tool(), utu::Tool::Rect);
    });
}

#[test]
fn the_first_press_of_a_two_point_tool_marks_its_cell_and_says_nothing() {
    in_scratch(|| {
        let path = write("press_first.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::SwitchTool(utu::Tool::Line)),
        );
        let report = utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Press));
        assert_eq!(report, None, "marking the first cell says nothing");
        assert_eq!(state.pick(), &[utul::Position::ORIGIN]);
        assert_eq!(state.marked(), [utul::Position::ORIGIN]);
    });
}

#[test]
fn cancelling_a_pick_reports_the_drop_and_clears_the_mark() {
    in_scratch(|| {
        let path = write("cancel_pick.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Mark));
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::SwitchTool(utu::Tool::Line)),
        );
        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Press));

        let report = utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Cancel));
        assert_eq!(report, Some(utu::EditReport::PickDropped));
        assert!(state.pick().is_empty());
        assert!(state.marked().is_empty());
    });
}

#[test]
fn a_click_moves_the_cursor_and_presses_the_tool_there() {
    in_scratch(|| {
        let path = write("click_press.json", TWO_BY_TWO);
        let mut state = utu::EditState::open(&path, None).expect("the document has a sprite");

        // A click is the cursor move to the cell and the tool's press there.
        let cell = utul::Position { x: 1, y: 1 };
        utu::apply_action(
            &mut state,
            EditAction::Neutral(NeutralAction::CursorTo(cell)),
        );
        utu::apply_action(&mut state, EditAction::Neutral(NeutralAction::Press));

        assert_eq!(state.cursor(), cell);
        assert_eq!(state.marked(), [cell]);
    });
}
