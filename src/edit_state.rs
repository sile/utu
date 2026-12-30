//! The state of one editing session of a sprite.
//!
//! The state is a plain value with no terminal in it: the binary renders it
//! and turns input into changes of it, and the tests cover it without a
//! terminal.

use std::collections::VecDeque;

use crate::document::format;
use crate::load::{LoadError, load};

/// How many edits the undo history keeps; older ones are dropped from the
/// bottom of the undo stack as new edits arrive.
const HISTORY_LIMIT: usize = 1000;

/// One cell an edit changed: where it is in the sprite, and the pixel it
/// held before and after the edit.
#[derive(Clone, Copy, Debug)]
struct CellChange {
    /// The cell's x: how many cells right of the left edge.
    x: u32,
    /// The cell's y: how many cells down from the top edge.
    y: u32,
    /// The pixel the cell held before the edit.
    before: utul::SpritePixel,
    /// The pixel the cell held after the edit.
    after: utul::SpritePixel,
}

/// One entry of the undo history: what an edit changed, and how to put it
/// back or in again.
///
/// A record is a list of [`UndoStep`]s, each knowing how to revert or apply
/// one piece of what the edit changed. The cells are what an edit changes
/// today; a later edit that changes something other than cells adds its own
/// step rather than changing the history.
#[derive(Debug)]
struct Edit {
    /// The steps of the edit, in the order they are reverted; applying them
    /// runs the other way.
    steps: Vec<UndoStep>,
}

impl Edit {
    /// Puts back what the edit changed, to what it was before the edit.
    fn revert(&self, state: &mut UndoState) {
        for step in &self.steps {
            step.revert(state);
        }
    }

    /// Puts what the edit changed back in, to what it was after the edit.
    fn apply(&self, state: &mut UndoState) {
        for step in self.steps.iter().rev() {
            step.apply(state);
        }
    }
}

/// The parts of the session an [`UndoStep`] can put a value into. A step
/// takes only the parts it changed, so adding a part for a later edit does
/// not touch the steps that are already here.
struct UndoState<'a> {
    /// The cells being edited.
    cells: &'a mut utul::SpritePixels,
}

/// One thing an edit changed, with the value before and after the edit.
#[derive(Debug)]
enum UndoStep {
    /// Cells the edit changed.
    Cells(Vec<CellChange>),
}

impl UndoStep {
    /// Puts the step back to what it was before the edit.
    fn revert(&self, state: &mut UndoState) {
        match self {
            Self::Cells(changes) => {
                for change in changes {
                    set_pixel(state.cells, change.x, change.y, change.before);
                }
            }
        }
    }

    /// Puts the step back to what it was after the edit.
    fn apply(&self, state: &mut UndoState) {
        match self {
            Self::Cells(changes) => {
                for change in changes {
                    set_pixel(state.cells, change.x, change.y, change.after);
                }
            }
        }
    }
}

/// Writes `pixel` to the cell at `x`, `y` of `cells`, leaving the rest of
/// the grid alone. Does nothing when the cell is outside the sprite, which
/// a recorded change never is.
fn set_pixel(cells: &mut utul::SpritePixels, x: u32, y: u32, pixel: utul::SpritePixel) {
    let Some(line) = cells.lines().get(y as usize) else {
        return;
    };
    let mut pixels = line.pixels().to_vec();
    let Some(cell) = pixels.get_mut(x as usize) else {
        return;
    };
    *cell = pixel;
    let lines = cells
        .lines()
        .iter()
        .enumerate()
        .map(|(at, line)| {
            if at == y as usize {
                utul::SpriteLine::new(pixels.clone())
            } else {
                line.clone()
            }
        })
        .collect();
    *cells = utul::SpritePixels::new(lines).expect("every row keeps its length");
}

/// Why an editing session could not be opened.
#[derive(Debug)]
pub enum EditStateError {
    /// The document or one of the documents it names could not be loaded.
    Load(LoadError),
    /// The root document has no sprite to edit.
    NoSprite,
    /// The named item is not in the root document.
    NotFound {
        /// The name that was asked for.
        name: String,
    },
    /// The named item is not a sprite.
    WrongKind {
        /// The name that was asked for.
        name: String,
        /// The kind of the item it is.
        kind: utul::ItemKind,
    },
}

impl std::fmt::Display for EditStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Load(error) => write!(f, "{error}"),
            Self::NoSprite => write!(f, "the document has no sprite to edit"),
            Self::NotFound { name } => write!(f, "no item named `{name}`"),
            Self::WrongKind { name, kind } => {
                write!(f, "`{name}` is a {kind}, not a sprite")
            }
        }
    }
}

impl std::error::Error for EditStateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Load(error) => Some(error),
            Self::NotFound { .. } | Self::WrongKind { .. } | Self::NoSprite => None,
        }
    }
}

impl From<LoadError> for EditStateError {
    fn from(error: LoadError) -> Self {
        Self::Load(error)
    }
}

/// A session editing one sprite of one document.
///
/// Only the root document is edited: the library is loaded and checked as
/// `check` does, but the document written back on save is the root alone.
/// The sprite's cells are copied out of the document, because utul gives no
/// mutable access to an item; a cell is written in the copy until it is put
/// back into the document on save.
#[derive(Debug)]
pub struct EditState {
    /// The library every document of the check was added to; its root
    /// document is the one edited and written back.
    library: utul::Library,
    /// The name of the sprite being edited, in the root document.
    sprite: utul::ItemName,
    /// The cells being edited; a copy of the sprite's pixels.
    cells: utul::SpritePixels,
    /// The cursor's x in the sprite: how many cells right of the left edge.
    x: u32,
    /// The cursor's y in the sprite: how many cells down from the top edge.
    y: u32,
    /// Whether the cells differ from the ones last saved.
    dirty: bool,
    /// Whether the legend is shown: `Esc` toggles it.
    legend_visible: bool,
    /// The edits made so far, oldest first; the newest is at the back.
    undo: VecDeque<Edit>,
    /// The edits undone and not yet redone, most recently undone at the
    /// back.
    redo: Vec<Edit>,
}

impl EditState {
    /// Opens the document at `path` and picks the sprite named `item`, or
    /// the first sprite of the root document when `item` is `None`.
    ///
    /// The document is loaded and checked through `load`; an `item` is
    /// resolved against the root document, with no aliases followed, since
    /// an alias in the root document may point into another document, which
    /// is not written back. An `item` must name a `sprite` of the root
    /// document.
    pub fn open(path: &utul::DocumentPath, item: Option<&str>) -> Result<Self, EditStateError> {
        let library = load(path)?;
        let document = library
            .get(path)
            .expect("`load` added the root document to the library");
        let sprite = match item {
            Some(name) => {
                let item_name =
                    utul::ItemName::new(document.path().clone(), name).ok_or_else(|| {
                        EditStateError::NotFound {
                            name: name.to_owned(),
                        }
                    })?;
                let found =
                    document
                        .get_item(&item_name)
                        .ok_or_else(|| EditStateError::NotFound {
                            name: name.to_owned(),
                        })?;
                found.as_sprite().ok_or_else(|| EditStateError::WrongKind {
                    name: name.to_owned(),
                    kind: found.kind(),
                })?
            }
            None => document
                .items()
                .iter()
                .find_map(|item| item.as_sprite())
                .ok_or(EditStateError::NoSprite)?,
        };
        let name = sprite.name.clone();
        let pixels = sprite.pixels.clone();
        Ok(Self {
            library,
            sprite: name,
            cells: pixels,
            x: 0,
            y: 0,
            dirty: false,
            legend_visible: true,
            undo: VecDeque::new(),
            redo: Vec::new(),
        })
    }

    /// The library the document was checked against.
    pub fn library(&self) -> &utul::Library {
        &self.library
    }

    /// The root document, as it was read.
    pub fn document(&self) -> &utul::Document {
        self.library
            .get(self.sprite.path())
            .expect("the root document is in the library")
    }

    /// The name of the sprite being edited.
    pub fn sprite(&self) -> &utul::ItemName {
        &self.sprite
    }

    /// The document with the edited cells put back into it, serialised the
    /// way `format` writes it: pretty-printed and ending in a newline.
    ///
    /// The sprite replaces the one of the same name through
    /// `Document::update_item`; its name and classes are the ones the
    /// document gave it, so only the cells can differ. A copy is built each
    /// time, so the state keeps its own untouched document for the next
    /// save.
    pub fn save_text(&self) -> String {
        let mut document = self.document().clone();
        let mut sprite = document
            .get_item(&self.sprite)
            .and_then(|item| item.as_sprite())
            .expect("the edited item is a sprite of the root document")
            .clone();
        sprite.pixels = self.cells.clone();
        let updated = document.update_item(utul::Item::Sprite(sprite));
        assert!(updated, "the sprite is in the root document");
        format(&document)
    }

    /// The cells being edited.
    pub fn cells(&self) -> &utul::SpritePixels {
        &self.cells
    }

    /// The size of the cells: how many cells across and down.
    pub fn size(&self) -> utul::Size {
        self.cells.size()
    }

    /// The cursor's x.
    pub fn x(&self) -> u32 {
        self.x
    }

    /// The cursor's y.
    pub fn y(&self) -> u32 {
        self.y
    }

    /// Whether the cells differ from the ones last saved.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// How many edits can be undone: the records on the undo stack.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// How many undone edits can be redone: the records on the redo stack.
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// Where the session stands in its history, as `(undo_len,
    /// redo_len)`.
    ///
    /// Undo moves one record from the undo stack to the redo stack and redo
    /// moves it back, so the pair runs from `(0, 0)` at the start through
    /// `(n, 0)` after `n` edits and down to `(0, n)` after undoing them all.
    pub fn history(&self) -> (usize, usize) {
        (self.undo_len(), self.redo_len())
    }

    /// Where the cursor points, as a `utul::Position` over the sprite.
    pub fn cursor(&self) -> utul::Position {
        utul::Position {
            x: self.x as i32,
            y: self.y as i32,
        }
    }

    /// Marks the session as saved: the cells are now what the file holds.
    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }

    /// Whether the legend is shown. It starts shown, and `Esc` toggles it.
    pub fn is_legend_visible(&self) -> bool {
        self.legend_visible
    }

    /// Shows the legend when it is hidden, and hides it when it is shown.
    pub fn toggle_legend(&mut self) {
        self.legend_visible = !self.legend_visible;
    }

    /// Moves the cursor left by one cell, stopping at the left edge. Does
    /// nothing when the sprite has no cell.
    pub fn move_left(&mut self) {
        if self.x > 0 {
            self.x -= 1;
        }
    }

    /// Moves the cursor right by one cell, stopping at the right edge. Does
    /// nothing when the sprite has no cell.
    pub fn move_right(&mut self) {
        if self.x + 1 < self.size().width() {
            self.x += 1;
        }
    }

    /// Moves the cursor up by one cell, stopping at the top edge. Does
    /// nothing when the sprite has no cell.
    pub fn move_up(&mut self) {
        if self.y > 0 {
            self.y -= 1;
        }
    }

    /// Moves the cursor down by one cell, stopping at the bottom edge. Does
    /// nothing when the sprite has no cell.
    pub fn move_down(&mut self) {
        if self.y + 1 < self.size().height() {
            self.y += 1;
        }
    }

    /// Moves the cursor to the cell at `x`, `y`, or as near to it as the
    /// sprite allows. Does nothing when the sprite has no cell.
    pub fn move_to(&mut self, x: u32, y: u32) {
        let size = self.size();
        if size.width() == 0 || size.height() == 0 {
            return;
        }
        self.x = x.min(size.width() - 1);
        self.y = y.min(size.height() - 1);
    }

    /// Writes `⬛` to the cell under the cursor and marks the session dirty.
    /// Does nothing when the sprite has no cell, or when the cell already
    /// holds `⬛`: the state stays clean then.
    pub fn ink(&mut self) {
        self.write(utul::SpritePixel::Ink);
    }

    /// Writes `⬜` to the cell under the cursor and marks the session dirty.
    /// Does nothing when the sprite has no cell, or when the cell already
    /// holds `⬜`: the state stays clean then.
    pub fn blank(&mut self) {
        self.write(utul::SpritePixel::Blank);
    }

    /// Undoes the newest edit: puts the cells it changed back to what they
    /// held before it, and moves the record to the redo stack. Marks the
    /// session dirty, so that undoing past a save brings the `*` back. Does
    /// nothing when there is no edit to undo.
    pub fn undo(&mut self) {
        let Some(edit) = self.undo.pop_back() else {
            return;
        };
        edit.revert(&mut UndoState {
            cells: &mut self.cells,
        });
        self.redo.push(edit);
        self.dirty = true;
    }

    /// Redoes the newest undone edit: puts the cells it changed back to what
    /// they held after it, and moves the record back to the undo stack. Does
    /// nothing when there is nothing to redo.
    pub fn redo(&mut self) {
        let Some(edit) = self.redo.pop() else {
            return;
        };
        edit.apply(&mut UndoState {
            cells: &mut self.cells,
        });
        self.undo.push_back(edit);
        self.dirty = true;
    }

    /// Writes `pixel` to the cell under the cursor. A cell already holding
    /// `pixel` is left as it is and the session is not marked dirty. A cell
    /// that changes is recorded as one edit on the undo stack, and the redo
    /// stack is cleared.
    fn write(&mut self, pixel: utul::SpritePixel) {
        let Some(line) = self.cells.lines().get(self.y as usize) else {
            return;
        };
        let Some(&before) = line.pixels().get(self.x as usize) else {
            return;
        };
        if before == pixel {
            return;
        }
        let change = CellChange {
            x: self.x,
            y: self.y,
            before,
            after: pixel,
        };
        self.record(Edit {
            steps: vec![UndoStep::Cells(vec![change])],
        });
        set_pixel(&mut self.cells, self.x, self.y, pixel);
        self.dirty = true;
    }

    /// Records `edit` on the undo stack and clears the redo stack, since a
    /// new edit cannot be redone past. The oldest records are dropped to
    /// keep the history within `HISTORY_LIMIT`.
    fn record(&mut self, edit: Edit) {
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(edit);
        self.redo.clear();
    }
}
