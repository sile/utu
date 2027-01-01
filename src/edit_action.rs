//! What a key press asks the editor to do, and reading keys into it.
//!
//! The resolver is pure: it turns a `tuinix::Input` into an [`EditAction`]
//! or `None`, so the key bindings are tested without a terminal. Mouse
//! input is not a key: the binary resolves its position against the screen
//! and builds `CursorTo` itself.

use crate::edit_state::EditState;

/// One thing the user asked the editor to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditAction {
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
    /// Blank every marked cell and leave the ink cells as the mark.
    Cut,
    /// Lift the ink cells into the mark without changing any cell.
    Copy,
    /// Write the mark's shape at the cursor, the written cells as the mark.
    Paste,
    /// Break off what is pending and return to a neutral state.
    Cancel,
    /// Enter the transform mode, or leave it when the editor is in it.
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

/// Turns `input` into the action its key stands for, or `None` when the
/// key does nothing.
///
/// The arrows and the plain letters `p` (up), `n` (down), `b` (left), `f`
/// (right) move the cursor; `Space` writes ink and `Backspace` writes a
/// blank cell; `Enter` marks the cell under the cursor, `x` cuts, `c`
/// copies and `y` pastes; `u` undoes and `Ctrl-u` redoes; `Ctrl-g` cancels;
/// `Tab` enters and leaves the transform mode; `s` saves; `Esc` toggles the
/// legend; `Ctrl-C` quits, and no other key does. Mouse input does nothing either, which `app.rs` resolves by
/// position instead.
pub fn action_for_input(input: &tuinix::Input) -> Option<EditAction> {
    let tuinix::Input::Key(key) = input else {
        return None;
    };
    if key.alt {
        return None;
    }
    if key.ctrl {
        return match key.code {
            tuinix::KeyCode::Char('c') => Some(EditAction::CtrlC),
            tuinix::KeyCode::Char('u') => Some(EditAction::Redo),
            tuinix::KeyCode::Char('g') => Some(EditAction::Cancel),
            _ => None,
        };
    }
    match key.code {
        tuinix::KeyCode::Up => Some(EditAction::MoveUp),
        tuinix::KeyCode::Down => Some(EditAction::MoveDown),
        tuinix::KeyCode::Left => Some(EditAction::MoveLeft),
        tuinix::KeyCode::Right => Some(EditAction::MoveRight),
        tuinix::KeyCode::Char('p') => Some(EditAction::MoveUp),
        tuinix::KeyCode::Char('n') => Some(EditAction::MoveDown),
        tuinix::KeyCode::Char('b') => Some(EditAction::MoveLeft),
        tuinix::KeyCode::Char('f') => Some(EditAction::MoveRight),
        tuinix::KeyCode::Char(' ') => Some(EditAction::Ink),
        tuinix::KeyCode::Backspace => Some(EditAction::Blank),
        tuinix::KeyCode::Enter => Some(EditAction::Mark),
        tuinix::KeyCode::Char('x') => Some(EditAction::Cut),
        tuinix::KeyCode::Char('c') => Some(EditAction::Copy),
        tuinix::KeyCode::Char('y') => Some(EditAction::Paste),
        tuinix::KeyCode::Char('u') => Some(EditAction::Undo),
        tuinix::KeyCode::Tab => Some(EditAction::TransformToggle),
        tuinix::KeyCode::Char('s') => Some(EditAction::Save),
        tuinix::KeyCode::Escape => Some(EditAction::ToggleLegend),
        _ => None,
    }
}

/// Applies `action` to `state`: the moves, the writes, the mark's actions
/// and undo and redo change the state, while `Save` and `CtrlC` need the
/// terminal or the file and are left to `app.rs`.
pub fn apply_action(state: &mut EditState, action: EditAction) {
    match action {
        EditAction::MoveLeft => state.move_left(),
        EditAction::MoveRight => state.move_right(),
        EditAction::MoveUp => state.move_up(),
        EditAction::MoveDown => state.move_down(),
        EditAction::CursorTo(position) => state.move_to(position),
        EditAction::Ink => state.ink(),
        EditAction::Blank => state.blank(),
        EditAction::Mark => state.mark(),
        EditAction::Cut => state.cut(),
        EditAction::Copy => state.copy(),
        EditAction::Paste => state.paste(),
        EditAction::Cancel => state.cancel(),
        EditAction::TransformToggle => state.toggle_transform(),
        EditAction::Undo => state.undo(),
        EditAction::Redo => state.redo(),
        EditAction::ToggleLegend => state.toggle_legend(),
        EditAction::Save | EditAction::CtrlC => {}
    }
}
