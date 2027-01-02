//! What a key press asks the editor to do, and reading keys into it.
//!
//! The resolver is pure: it turns a `tuinix::Input` into an action or
//! `None`, so the key bindings are tested without a terminal. Mouse input
//! is not a key: the binary resolves its position against the screen and
//! builds a cursor move itself.
//!
//! The editor has one resolver per mode. The neutral editor resolves keys
//! into a [`NeutralAction`], and the transform mode resolves them into a
//! [`TransformAction`]; each mode's binding table is its own, so a key the
//! mode does not bind does nothing there.

use crate::edit_state::{EditState, Mode, PickOutcome, Tool};

/// One thing the user asked the neutral editor to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeutralAction {
    /// Move the cursor one cell to the left.
    MoveLeft,
    /// Move the cursor one cell to the right.
    MoveRight,
    /// Move the cursor one cell up.
    MoveUp,
    /// Move the cursor one cell down.
    MoveDown,
    /// Move the cursor to the cell at this position, or as near to it as the
    /// sprite allows.
    CursorTo(utul::Position),
    /// Write `⬛` to the cell under the cursor.
    Ink,
    /// Write `⬜` to the cell under the cursor.
    Blank,
    /// Toggle the cell under the cursor in the mark.
    Mark,
    /// Add to the mark the unmarked cells connected to the cursor's cell,
    /// bounded by the mark and the sprite's edge.
    Fill,
    /// Switch the neutral editor's active tool.
    SwitchTool(Tool),
    /// The active tool's press at the cell under the cursor: `Enter`, and
    /// the second half of a click while `click-mark` is on.
    Press,
    /// Finish the active tool's pick in progress: the stroke ends its
    /// stroke, leaving the points and lines in the mark.
    FinishPick,
    /// Turn a click pressing the active tool as `Enter` does on and off.
    ToggleClickMark,
    /// Blank every marked cell and leave the ink cells as the mark.
    Cut,
    /// Lift the ink cells into the mark without changing any cell.
    Copy,
    /// Write the mark's shape at the cursor, the written cells as the mark.
    Paste,
    /// Break off what is pending and return to a neutral state.
    Cancel,
    /// Enter the transform mode when the mark is not empty.
    TransformToggle,
    /// Take back the newest edit.
    Undo,
    /// Put the newest undone edit back.
    Redo,
    /// Save the document.
    Save,
    /// Show the legend when it is hidden, and hide it when it is shown.
    ToggleLegend,
    /// `Ctrl-C`: quit; unsaved changes are lost, as there is no prompt.
    ///
    /// It is the only key that quits: a plain-letter quitting key would be
    /// one mistyped key away from the editing keys, and a stray press would
    /// lose unsaved edits with no prompt.
    CtrlC,
}

/// One thing the user asked the transform mode to do.
///
/// The mode's binding table is its own: the move keys move the mark, `h`,
/// `v` and `r` flip and rotate it, and only `Undo`, `Redo`, `Cancel` and
/// `CtrlC` work in the mode as they do everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformAction {
    /// Move the mark one cell to the left.
    MoveLeft,
    /// Move the mark one cell to the right.
    MoveRight,
    /// Move the mark one cell up.
    MoveUp,
    /// Move the mark one cell down.
    MoveDown,
    /// Flip the mark left to right.
    FlipHorizontal,
    /// Flip the mark upside down.
    FlipVertical,
    /// Rotate the mark a quarter turn clockwise.
    Rotate,
    /// Leave the transform mode.
    TransformToggle,
    /// Break off what is pending and return to a neutral state.
    Cancel,
    /// Take back the newest edit.
    Undo,
    /// Put the newest undone edit back.
    Redo,
    /// `Ctrl-C`: quit; unsaved changes are lost, as there is no prompt.
    CtrlC,
}

/// What a key press resolves to, in whichever mode the editor is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditAction {
    /// An action of the neutral editor.
    Neutral(NeutralAction),
    /// An action of the transform mode.
    Transform(TransformAction),
}

/// Turns `input` into the action its key stands for in the neutral editor,
/// or `None` when the key does nothing.
///
/// The arrows and the plain letters `p` (up), `n` (down), `b` (left), `f`
/// (right) move the cursor; `Space` writes ink and `Backspace` writes a
/// blank cell; `Enter` is the active tool's press, `0` to `4` switch the
/// tool (`Point`, `Line`, `Rect`, `Bucket`, `Stroke`); `d` finishes the
/// stroke's pick; `F` fills the
/// unmarked area the cursor points at with mark; `x` cuts,
/// `c` copies and `y` pastes; `u` undoes and `Ctrl-u` redoes; `k` toggles
/// whether a click presses the tool; `Ctrl-g` cancels; `Tab` enters the
/// transform mode; `s` saves; `Esc` toggles the legend; `Ctrl-C` quits,
/// and no other key does. Mouse input does nothing
/// either, which `app.rs` resolves by position instead.
pub fn action_for_input(input: &tuinix::Input) -> Option<EditAction> {
    neutral_action_for_input(input).map(EditAction::Neutral)
}

/// Turns `input` into the action its key stands for in the transform mode,
/// or `None` when the key does nothing there.
///
/// The mode's table is its own: the arrows and `p`/`n`/`b`/`f` move the
/// mark, `h` and `v` flip it, `r` rotates it, `Ctrl-g` cancels, `Tab` leaves
/// the mode, `u` undoes and `Ctrl-u` redoes, and `Ctrl-C` quits. Every
/// other key, including the neutral editor's editing keys, does nothing.
pub fn transform_action_for_input(input: &tuinix::Input) -> Option<EditAction> {
    transform_action(input).map(EditAction::Transform)
}

/// Turns `input` into the neutral editor's action, or `None`.
fn neutral_action_for_input(input: &tuinix::Input) -> Option<NeutralAction> {
    let tuinix::Input::Key(key) = input else {
        return None;
    };
    if key.alt {
        return None;
    }
    if key.ctrl {
        return match key.code {
            tuinix::KeyCode::Char('c') => Some(NeutralAction::CtrlC),
            tuinix::KeyCode::Char('u') => Some(NeutralAction::Redo),
            tuinix::KeyCode::Char('g') => Some(NeutralAction::Cancel),
            _ => None,
        };
    }
    match key.code {
        tuinix::KeyCode::Up => Some(NeutralAction::MoveUp),
        tuinix::KeyCode::Down => Some(NeutralAction::MoveDown),
        tuinix::KeyCode::Left => Some(NeutralAction::MoveLeft),
        tuinix::KeyCode::Right => Some(NeutralAction::MoveRight),
        tuinix::KeyCode::Char('p') => Some(NeutralAction::MoveUp),
        tuinix::KeyCode::Char('n') => Some(NeutralAction::MoveDown),
        tuinix::KeyCode::Char('b') => Some(NeutralAction::MoveLeft),
        tuinix::KeyCode::Char('f') => Some(NeutralAction::MoveRight),
        tuinix::KeyCode::Char(' ') => Some(NeutralAction::Ink),
        tuinix::KeyCode::Backspace => Some(NeutralAction::Blank),
        tuinix::KeyCode::Enter => Some(NeutralAction::Press),
        tuinix::KeyCode::Char('0') => Some(NeutralAction::SwitchTool(Tool::Point)),
        tuinix::KeyCode::Char('1') => Some(NeutralAction::SwitchTool(Tool::Line)),
        tuinix::KeyCode::Char('2') => Some(NeutralAction::SwitchTool(Tool::Rect)),
        tuinix::KeyCode::Char('3') => Some(NeutralAction::SwitchTool(Tool::Bucket)),
        tuinix::KeyCode::Char('4') => Some(NeutralAction::SwitchTool(Tool::Stroke)),
        tuinix::KeyCode::Char('d') => Some(NeutralAction::FinishPick),
        tuinix::KeyCode::Char('F') => Some(NeutralAction::Fill),
        tuinix::KeyCode::Char('x') => Some(NeutralAction::Cut),
        tuinix::KeyCode::Char('c') => Some(NeutralAction::Copy),
        tuinix::KeyCode::Char('y') => Some(NeutralAction::Paste),
        tuinix::KeyCode::Char('u') => Some(NeutralAction::Undo),
        tuinix::KeyCode::Char('k') => Some(NeutralAction::ToggleClickMark),
        tuinix::KeyCode::Tab => Some(NeutralAction::TransformToggle),
        tuinix::KeyCode::Char('s') => Some(NeutralAction::Save),
        tuinix::KeyCode::Escape => Some(NeutralAction::ToggleLegend),
        _ => None,
    }
}

/// Turns `input` into the transform mode's action, or `None`.
fn transform_action(input: &tuinix::Input) -> Option<TransformAction> {
    let tuinix::Input::Key(key) = input else {
        return None;
    };
    if key.alt {
        return None;
    }
    if key.ctrl {
        return match key.code {
            tuinix::KeyCode::Char('c') => Some(TransformAction::CtrlC),
            tuinix::KeyCode::Char('u') => Some(TransformAction::Redo),
            tuinix::KeyCode::Char('g') => Some(TransformAction::Cancel),
            _ => None,
        };
    }
    match key.code {
        tuinix::KeyCode::Up => Some(TransformAction::MoveUp),
        tuinix::KeyCode::Down => Some(TransformAction::MoveDown),
        tuinix::KeyCode::Left => Some(TransformAction::MoveLeft),
        tuinix::KeyCode::Right => Some(TransformAction::MoveRight),
        tuinix::KeyCode::Char('p') => Some(TransformAction::MoveUp),
        tuinix::KeyCode::Char('n') => Some(TransformAction::MoveDown),
        tuinix::KeyCode::Char('b') => Some(TransformAction::MoveLeft),
        tuinix::KeyCode::Char('f') => Some(TransformAction::MoveRight),
        tuinix::KeyCode::Char('h') => Some(TransformAction::FlipHorizontal),
        tuinix::KeyCode::Char('v') => Some(TransformAction::FlipVertical),
        tuinix::KeyCode::Char('r') => Some(TransformAction::Rotate),
        tuinix::KeyCode::Char('u') => Some(TransformAction::Undo),
        tuinix::KeyCode::Tab => Some(TransformAction::TransformToggle),
        _ => None,
    }
}

/// What an action did that the message line reports.
///
/// Most actions leave no report: the message line keeps whatever it showed.
/// A report is something the user's key did that may need saying, such as a
/// pick that added no cell; `app.rs` turns it into the message line's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditReport {
    /// A tool's press marked no cell.
    NothingPicked,
    /// A tool switch or a cancel dropped the pick in progress.
    PickDropped,
}

/// Applies `action` to `state` and says what the action did that the message
/// line should report, or `None` when it has nothing to say. The moves, the
/// writes, the mark's actions and undo and redo change the state, while
/// `Save` and `CtrlC` need the terminal or the file and are left to
/// `app.rs`.
pub fn apply_action(state: &mut EditState, action: EditAction) -> Option<EditReport> {
    match action {
        EditAction::Neutral(action) => apply_neutral_action(state, action),
        EditAction::Transform(action) => apply_transform_action(state, action),
    }
}

/// Applies a left click on the sprite's cell `cell`: the cursor moves there,
/// and in the neutral editor with `click-mark` on the click also presses the
/// active tool there, as `Enter` does. Says what the press did for the
/// message line, or `None` when there was none or it had nothing to say.
///
/// The click is resolved here rather than in `app.rs` so that the rule
/// `click-mark` settles is tested with the other actions: the transform
/// mode has no click press, and with `click-mark` off the click is the
/// cursor move alone.
pub fn apply_click(state: &mut EditState, cell: utul::Position) -> Option<EditReport> {
    state.move_to(cell);
    if state.mode() == Mode::Neutral && state.is_click_mark() {
        return report_pick(state.press());
    }
    None
}

/// Applies a neutral editor's action to `state`. `Save` and `CtrlC` are left
/// to `app.rs`, so they change nothing here.
fn apply_neutral_action(state: &mut EditState, action: NeutralAction) -> Option<EditReport> {
    match action {
        NeutralAction::MoveLeft => state.move_left(),
        NeutralAction::MoveRight => state.move_right(),
        NeutralAction::MoveUp => state.move_up(),
        NeutralAction::MoveDown => state.move_down(),
        NeutralAction::CursorTo(position) => state.move_to(position),
        NeutralAction::Ink => state.ink(),
        NeutralAction::Blank => state.blank(),
        NeutralAction::Mark => return report_pick(state.press()),
        NeutralAction::Fill => state.fill(),
        NeutralAction::SwitchTool(tool) => {
            if state.switch_tool(tool) {
                return Some(EditReport::PickDropped);
            }
        }
        NeutralAction::Press => return report_pick(state.press()),
        NeutralAction::FinishPick => {
            state.finish_stroke();
        }
        NeutralAction::Cut => state.cut(),
        NeutralAction::Copy => state.copy(),
        NeutralAction::Paste => state.paste(),
        NeutralAction::Cancel => {
            if state.cancel() {
                return Some(EditReport::PickDropped);
            }
        }
        NeutralAction::ToggleClickMark => state.toggle_click_mark(),
        NeutralAction::TransformToggle => state.toggle_transform(),
        NeutralAction::Undo => state.undo(),
        NeutralAction::Redo => state.redo(),
        NeutralAction::ToggleLegend => state.toggle_legend(),
        NeutralAction::Save | NeutralAction::CtrlC => {}
    }
    None
}

/// Turns a tool's pick outcome into the report the message line shows, or
/// `None` when the press has nothing to say.
fn report_pick(outcome: PickOutcome) -> Option<EditReport> {
    match outcome {
        PickOutcome::Nothing => Some(EditReport::NothingPicked),
        PickOutcome::Picked | PickOutcome::Missed => None,
    }
}

/// Applies a transform mode's action to `state`. `CtrlC` is left to `app.rs`,
/// so it changes nothing here.
fn apply_transform_action(state: &mut EditState, action: TransformAction) -> Option<EditReport> {
    match action {
        TransformAction::MoveLeft => state.move_by(utul::Position { x: -1, y: 0 }),
        TransformAction::MoveRight => state.move_by(utul::Position { x: 1, y: 0 }),
        TransformAction::MoveUp => state.move_by(utul::Position { x: 0, y: -1 }),
        TransformAction::MoveDown => state.move_by(utul::Position { x: 0, y: 1 }),
        TransformAction::FlipHorizontal => state.flip(true),
        TransformAction::FlipVertical => state.flip(false),
        TransformAction::Rotate => state.rotate(),
        TransformAction::TransformToggle => state.toggle_transform(),
        TransformAction::Cancel => {
            if state.cancel() {
                return Some(EditReport::PickDropped);
            }
        }
        TransformAction::Undo => state.undo(),
        TransformAction::Redo => state.redo(),
        TransformAction::CtrlC => {}
    }
    None
}
