//! The state of one editing session of a sprite.
//!
//! The state is a plain value with no terminal in it: the binary renders it
//! and turns input into changes of it, and the tests cover it without a
//! terminal.

use std::collections::{BTreeSet, VecDeque};

use crate::document::format;
use crate::load::{LoadError, load};

/// How many edits the undo history keeps; older ones are dropped from the
/// bottom of the undo stack as new edits arrive.
const HISTORY_LIMIT: usize = 1000;

/// A marked cell of the sprite: its position in the sprite's cells.
///
/// A mark is a set of these cells in no particular order, and the set is
/// ordered so that the history can compare two marks and a test can read
/// one back as a list. The set orders the cells the way `utul::Position`
/// does: row-major, the order the sprite's `pixels` are written in.
type Mark = BTreeSet<utul::Position>;

/// One cell an edit changed: where it is in the sprite, and the pixel it
/// held before and after the edit.
#[derive(Clone, Copy, Debug)]
struct CellChange {
    /// The cell's position in the sprite.
    position: utul::Position,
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

    /// Whether the edit changed any cell. The file holds the cells and not
    /// the mark, so an edit that changed only the mark leaves the session
    /// as the file holds it.
    fn changes_cells(&self) -> bool {
        self.steps
            .iter()
            .any(|step| matches!(step, UndoStep::Cells(_)))
    }
}

/// The parts of the session an [`UndoStep`] can put a value into. A step
/// takes only the parts it changed, so adding a part for a later edit does
/// not touch the steps that are already here.
struct UndoState<'a> {
    /// The cells being edited.
    cells: &'a mut utul::SpritePixels,
    /// The mark, the set of cells the edits that work on many cells act on.
    mark: &'a mut Mark,
    /// The points the active tool has taken for the pick in progress.
    pick: &'a mut Vec<utul::Position>,
}

/// One thing an edit changed, with the value before and after the edit.
#[derive(Debug)]
enum UndoStep {
    /// Cells the edit changed.
    Cells(Vec<CellChange>),
    /// The mark the edit changed, as the whole mark before and after it.
    Mark {
        /// The mark before the edit.
        before: Mark,
        /// The mark after the edit.
        after: Mark,
    },
    /// The pick the edit changed, as the points before and after it.
    Pick {
        /// The pick's points before the edit.
        before: Vec<utul::Position>,
        /// The pick's points after the edit.
        after: Vec<utul::Position>,
    },
}

impl UndoStep {
    /// Puts the step back to what it was before the edit.
    fn revert(&self, state: &mut UndoState) {
        match self {
            Self::Cells(changes) => {
                for change in changes {
                    set_pixel(state.cells, change.position, change.before);
                }
            }
            Self::Mark { before, .. } => *state.mark = before.clone(),
            Self::Pick { before, .. } => *state.pick = before.clone(),
        }
    }

    /// Puts the step back to what it was after the edit.
    fn apply(&self, state: &mut UndoState) {
        match self {
            Self::Cells(changes) => {
                for change in changes {
                    set_pixel(state.cells, change.position, change.after);
                }
            }
            Self::Mark { after, .. } => *state.mark = after.clone(),
            Self::Pick { after, .. } => *state.pick = after.clone(),
        }
    }
}

/// Writes `pixel` to the cell at `position` of `cells`, leaving the rest of
/// the grid alone. Does nothing when the cell is outside the sprite, which
/// a recorded change never is.
fn set_pixel(cells: &mut utul::SpritePixels, position: utul::Position, pixel: utul::SpritePixel) {
    let (Ok(x), Ok(y)) = (usize::try_from(position.x), usize::try_from(position.y)) else {
        return;
    };
    let Some(line) = cells.lines().get(y) else {
        return;
    };
    let mut pixels = line.pixels().to_vec();
    let Some(cell) = pixels.get_mut(x) else {
        return;
    };
    *cell = pixel;
    let lines = cells
        .lines()
        .iter()
        .enumerate()
        .map(|(at, line)| {
            if at == y {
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

/// The mode the editor is in.
///
/// The editor starts in [`Mode::Neutral`], where the keys write pixels and
/// act on the mark. [`Mode::Transform`] is entered to move, flip and turn
/// the marked cells; it requires a mark to enter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The neutral editor: the ordinary keys act on cells and the mark.
    Neutral,
    /// The transform mode: the keys move, flip and turn the mark.
    Transform,
}

/// The tool the neutral editor picks cells with.
///
/// A tool is the means of picking the cells of a mark that the neutral
/// editor's `Enter` and click use. One tool is active at all times: the
/// editor starts in [`Tool::Point`], and the keys `0` to `4` switch to
/// `Point`, `Line`, `Rect`, `Lasso` and `Bucket` in that order.
/// A tool exists only in the neutral editor; the transform mode has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// The cell under the cursor, toggled in the mark.
    Point,
    /// A line between two points.
    Line,
    /// The outline of a rectangle between two corners.
    Rect,
    /// The cells inside a path walked along by the cursor.
    Lasso,
    /// The connected region of the cursor cell's colour.
    Bucket,
}

/// What a tool's press did to the pick and the mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickOutcome {
    /// The press marked no cell: the pick added nothing to the mark (an
    /// empty pick, a pick of cells already marked, or a lasso of one point).
    Nothing,
    /// The press finished the pick and added its cells to the mark.
    Picked,
    /// The press did nothing because the sprite has no cell under the cursor.
    Missed,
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
    /// The cursor's position in the sprite: the cell the cursor points at.
    cursor: utul::Position,
    /// Whether the cells differ from the ones last saved.
    dirty: bool,
    /// Whether the legend is shown: `Esc` toggles it.
    legend_visible: bool,
    /// Whether a left click is also the active tool's press, as `Enter`
    /// is: `k` toggles it. Starts off, kept in memory only, and belongs to
    /// the neutral editor alone.
    click_mark: bool,
    /// The marked cells: the edits that work on many cells at once act on
    /// them. Starts empty.
    mark: Mark,
    /// The mode the editor is in; starts neutral.
    mode: Mode,
    /// The tool the neutral editor picks cells with; starts `Point`.
    tool: Tool,
    /// The points the active tool has taken for the pick in progress, in the
    /// order they were taken. Empty when no pick is in progress.
    pick: Vec<utul::Position>,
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
            cursor: utul::Position::ORIGIN,
            dirty: false,
            legend_visible: true,
            click_mark: false,
            mark: Mark::new(),
            mode: Mode::Neutral,
            tool: Tool::Point,
            pick: Vec::new(),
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

    /// Where the cursor points, as a `utul::Position` over the sprite.
    pub fn cursor(&self) -> utul::Position {
        self.cursor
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

    /// The marked cells, as a row-major list of positions.
    pub fn marked(&self) -> Vec<utul::Position> {
        self.mark.iter().copied().collect()
    }

    /// The mode the editor is in.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The tool the neutral editor picks cells with.
    pub fn tool(&self) -> Tool {
        self.tool
    }

    /// The points the active tool has taken for the pick in progress, in
    /// the order they were taken; empty when no pick is in progress.
    pub fn pick(&self) -> &[utul::Position] {
        &self.pick
    }

    /// Moves the mark by `offset`, as one edit in the undo history.
    ///
    /// Every marked cell becomes the cell `offset.x` across and `offset.y`
    /// down from it; what falls outside the sprite is dropped. The mark
    /// becomes the cells at their new place, in the same edit as the cells,
    /// and no cell of the sprite changes. A move that changes no marked
    /// cell (no mark at all, or a mark that lands where it already was)
    /// records nothing. The mode does not change.
    pub fn move_by(&mut self, offset: utul::Position) {
        if self.mark.is_empty() {
            return;
        }
        let before = self.mark.clone();
        let moved: Mark = self
            .mark
            .iter()
            .copied()
            .map(|position| utul::Position {
                x: position.x.saturating_add(offset.x),
                y: position.y.saturating_add(offset.y),
            })
            .filter(|&position| self.position_is_in_sprite(position))
            .collect();
        if moved == before {
            return;
        }
        self.mark = moved.clone();
        self.record(Edit {
            steps: vec![UndoStep::Mark {
                before,
                after: moved,
            }],
        });
    }

    /// Mirrors the marked cells about the middle of their bounding box,
    /// left to right when `horizontal` is true and upside down when it is
    /// false, as one mark-only edit in the undo history.
    ///
    /// A marked cell's column swaps with the other end of the mark's x-span
    /// (the first with the last, the second with the second-last, and so on)
    /// on a left-to-right flip, and its row does the same on an upside-down
    /// flip; no centre is computed, so an even span is no special case. No
    /// cell of the sprite changes. A flip that changes no marked cell (no
    /// mark at all, or a symmetric mark) records nothing. The mode does not
    /// change.
    pub fn flip(&mut self, horizontal: bool) {
        if self.mark.is_empty() {
            return;
        }
        let Some((min_x, max_x)) = self.span(|position| position.x) else {
            return;
        };
        let Some((min_y, max_y)) = self.span(|position| position.y) else {
            return;
        };
        let before = self.mark.clone();
        let flipped: Mark = self
            .mark
            .iter()
            .copied()
            .map(|position| {
                if horizontal {
                    utul::Position {
                        x: min_x + max_x - position.x,
                        y: position.y,
                    }
                } else {
                    utul::Position {
                        x: position.x,
                        y: min_y + max_y - position.y,
                    }
                }
            })
            .filter(|&position| self.position_is_in_sprite(position))
            .collect();
        if flipped == before {
            return;
        }
        self.mark = flipped.clone();
        self.record(Edit {
            steps: vec![UndoStep::Mark {
                before,
                after: flipped,
            }],
        });
    }

    /// Rotates the marked cells a quarter turn clockwise within their
    /// bounding box, as one mark-only edit in the undo history.
    ///
    /// A cell at `(dx, dy)` from the box's top-left goes to
    /// `(box_height - 1 - dy, dx)` in the rotated box, whose width is the old
    /// height and whose height is the old width; the box's span is used as
    /// indices, so a cell lands on a cell whatever the parity of the sides.
    /// No cell of the sprite changes. A rotation that changes no marked cell
    /// (no mark at all) records nothing; a mark that fits in the sprite
    /// stays in it, since the box does. The mode does not change.
    pub fn rotate(&mut self) {
        if self.mark.is_empty() {
            return;
        }
        let Some((min_x, _max_x)) = self.span(|position| position.x) else {
            return;
        };
        let Some((min_y, max_y)) = self.span(|position| position.y) else {
            return;
        };
        let height = max_y - min_y + 1;
        let before = self.mark.clone();
        let rotated: Mark = self
            .mark
            .iter()
            .copied()
            .map(|position| {
                let dx = position.x - min_x;
                let dy = position.y - min_y;
                utul::Position {
                    x: min_x + height - 1 - dy,
                    y: min_y + dx,
                }
            })
            .filter(|&position| self.position_is_in_sprite(position))
            .collect();
        if rotated == before {
            return;
        }
        self.mark = rotated.clone();
        self.record(Edit {
            steps: vec![UndoStep::Mark {
                before,
                after: rotated,
            }],
        });
    }

    /// The smallest and largest `coordinate` among the marked cells, or
    /// `None` when there is no mark.
    fn span(&self, coordinate: impl Fn(utul::Position) -> i32) -> Option<(i32, i32)> {
        let mut values = self.mark.iter().copied().map(coordinate);
        let first = values.next()?;
        let (min, max) = values.fold((first, first), |(min, max), value| {
            (min.min(value), max.max(value))
        });
        Some((min, max))
    }

    /// Enters the transform mode when the editor is neutral, and returns to
    /// the neutral state when it is in the transform mode. Entering requires
    /// a mark: with no mark the press does nothing. Leaving does not undo
    /// the mark or the transforms; it is a pending state, as `cancel` drops
    /// it.
    pub fn toggle_transform(&mut self) {
        match self.mode {
            Mode::Neutral => {
                if !self.mark.is_empty() {
                    self.mode = Mode::Transform;
                }
            }
            Mode::Transform => self.mode = Mode::Neutral,
        }
    }

    /// Switches the neutral editor's active tool to `tool`, and returns
    /// whether a pick in progress was dropped.
    ///
    /// A pick's points belong to the tool that took them, so switching while
    /// one is in progress drops them and leaves the mark as the presses
    /// already taken left it; the switch records nothing. Switching to the
    /// tool that is already active keeps the pick in progress.
    pub fn switch_tool(&mut self, tool: Tool) -> bool {
        if tool == self.tool {
            return false;
        }
        self.tool = tool;
        !std::mem::take(&mut self.pick).is_empty()
    }

    /// Takes the tool's press at the cell under the cursor, and returns
    /// what it did to the pick and the mark.
    ///
    /// The press is the neutral editor's `Enter` and the second half of a
    /// click. With the `Point` tool it toggles the cursor's cell in the mark,
    /// as `mark` does, and the pick finishes at once. With `Line` and `Rect`
    /// the first press sets one point of the pick and marks that cell, and
    /// the second finishes the pick, marking the rest of the shape; each
    /// press that adds a cell is a mark change of its own in the undo
    /// history. With `Lasso` and `Bucket` the pick finishes when the later
    /// steps fill them in. A press on a sprite with no cell does nothing.
    pub fn press(&mut self) -> PickOutcome {
        if !self.cursor_is_in_sprite() {
            return PickOutcome::Missed;
        }
        match self.tool {
            Tool::Point => {
                self.mark();
                PickOutcome::Picked
            }
            Tool::Line | Tool::Rect => {
                let pick_before = self.pick.clone();
                if self.pick.is_empty() {
                    self.pick.push(self.cursor);
                    return self.add_to_mark(vec![self.cursor], pick_before);
                }
                let first = self.pick.remove(0);
                let cells = match self.tool {
                    Tool::Line => line_cells(first, self.cursor),
                    Tool::Rect => rect_cells(first, self.cursor),
                    _ => Vec::new(),
                };
                self.add_to_mark(cells, pick_before)
            }
            Tool::Lasso => {
                let pick_before = self.pick.clone();
                if self.pick.is_empty() {
                    self.pick.push(self.cursor);
                    return self.add_to_mark(vec![self.cursor], pick_before);
                }
                let path = std::mem::take(&mut self.pick);
                let cells = lasso_cells(&path);
                self.add_to_mark(cells, pick_before)
            }
            Tool::Bucket => {
                let cells = self.bucket_cells(self.cursor);
                let pick_before = self.pick.clone();
                self.add_to_mark(cells, pick_before)
            }
        }
    }

    /// Adds to the mark every unmarked cell connected to the cursor's cell
    /// by unmarked cells, sharing an edge and bounded by the sprite's edge
    /// or by a marked cell, as one mark change.
    ///
    /// The mark is the boundary: the fill grows over the unmarked cells as
    /// the bucket tool grows over cells of one colour. Does nothing, and
    /// records nothing, when the cell under the cursor is marked or the
    /// sprite has no cell there. It leaves the session's dirty flag alone,
    /// since it changes no cell.
    pub fn fill(&mut self) {
        if !self.cursor_is_in_sprite() || self.mark.contains(&self.cursor) {
            return;
        }
        let before = self.mark.clone();
        let cells = self.flood_cells(self.cursor, |position| !self.mark.contains(&position));
        for position in cells {
            self.mark.insert(position);
        }
        if self.mark == before {
            return;
        }
        self.record(Edit {
            steps: vec![UndoStep::Mark {
                before,
                after: self.mark.clone(),
            }],
        });
    }

    /// The cells connected to `seed` by cells of the same pixel colour,
    /// sharing an edge and bounded by the sprite's edge.
    fn bucket_cells(&self, seed: utul::Position) -> Vec<utul::Position> {
        let Some(colour) = self.pixel_at(seed) else {
            return Vec::new();
        };
        self.flood_cells(seed, |position| self.pixel_at(position) == Some(colour))
    }

    /// The cells connected to `seed` by cells that satisfy `belongs`,
    /// sharing an edge and bounded by the sprite's edge; `seed` is the
    /// first of them.
    fn flood_cells(
        &self,
        seed: utul::Position,
        belongs: impl Fn(utul::Position) -> bool,
    ) -> Vec<utul::Position> {
        let mut seen = Mark::new();
        let mut queue = std::collections::VecDeque::new();
        seen.insert(seed);
        queue.push_back(seed);
        let mut cells = Vec::new();
        while let Some(position) = queue.pop_front() {
            cells.push(position);
            for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                let neighbour = utul::Position {
                    x: position.x + dx,
                    y: position.y + dy,
                };
                if !seen.contains(&neighbour)
                    && self.position_is_in_sprite(neighbour)
                    && belongs(neighbour)
                {
                    seen.insert(neighbour);
                    queue.push_back(neighbour);
                }
            }
        }
        cells
    }

    /// Adds `cells` to the mark in one change, recorded as one mark change
    /// with the mark before and after, and with the pick as `pick_before`
    /// before and as it now stands after when the press changed it. Returns
    /// `Nothing` when the mark was left as it was and `Picked` when the mark
    /// grew; a press that leaves the mark as it was records nothing, pick or
    /// no pick.
    fn add_to_mark(
        &mut self,
        cells: Vec<utul::Position>,
        pick_before: Vec<utul::Position>,
    ) -> PickOutcome {
        let before = self.mark.clone();
        for position in cells {
            if self.position_is_in_sprite(position) {
                self.mark.insert(position);
            }
        }
        if self.mark == before {
            return PickOutcome::Nothing;
        }
        let mut steps = vec![UndoStep::Mark {
            before,
            after: self.mark.clone(),
        }];
        let pick_after = self.pick.clone();
        if pick_before != pick_after {
            steps.push(UndoStep::Pick {
                before: pick_before,
                after: pick_after,
            });
        }
        self.record(Edit { steps });
        PickOutcome::Picked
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

    /// Whether a left click is also the active tool's press, as `Enter` is.
    /// It starts off, and `k` toggles it in the neutral editor.
    pub fn is_click_mark(&self) -> bool {
        self.click_mark
    }

    /// Turns a click pressing the active tool as `Enter` does on and off.
    /// The transform mode has no click press, so it does nothing there.
    /// Changes no cell, no mark and no pick, and records nothing.
    pub fn toggle_click_mark(&mut self) {
        if self.mode == Mode::Neutral {
            self.click_mark = !self.click_mark;
        }
    }

    /// Moves the cursor left by one cell, stopping at the left edge. Does
    /// nothing when the sprite has no cell.
    pub fn move_left(&mut self) {
        if self.cursor.x > 0 {
            self.cursor.x -= 1;
            self.cursor_moved();
        }
    }

    /// Moves the cursor right by one cell, stopping at the right edge. Does
    /// nothing when the sprite has no cell.
    pub fn move_right(&mut self) {
        if let Some(width) = self.size().width().checked_sub(1)
            && self.cursor.x < width as i32
        {
            self.cursor.x += 1;
            self.cursor_moved();
        }
    }

    /// Moves the cursor up by one cell, stopping at the top edge. Does
    /// nothing when the sprite has no cell.
    pub fn move_up(&mut self) {
        if self.cursor.y > 0 {
            self.cursor.y -= 1;
            self.cursor_moved();
        }
    }

    /// Moves the cursor down by one cell, stopping at the bottom edge. Does
    /// nothing when the sprite has no cell.
    pub fn move_down(&mut self) {
        if let Some(height) = self.size().height().checked_sub(1)
            && self.cursor.y < height as i32
        {
            self.cursor.y += 1;
            self.cursor_moved();
        }
    }

    /// Called after the cursor moved. With the `Lasso` tool and a pick in
    /// progress, the cursor's new cell is added to the path; before the
    /// first point of the pick, a move starts nothing.
    fn cursor_moved(&mut self) {
        if self.tool == Tool::Lasso && !self.pick.is_empty() && self.cursor_is_in_sprite() {
            self.pick.push(self.cursor);
        }
    }

    /// Moves the cursor to `position`, or as near to it as the sprite
    /// allows. Does nothing when the sprite has no cell.
    ///
    /// In the transform mode a click still moves the cursor there, and the
    /// mark moves by the same distance; a click that does not move the
    /// cursor does not move the mark either.
    pub fn move_to(&mut self, position: utul::Position) {
        let size = self.size();
        let (Some(width), Some(height)) =
            (size.width().checked_sub(1), size.height().checked_sub(1))
        else {
            return;
        };
        let x = i32::try_from(width).unwrap_or(i32::MAX);
        let y = i32::try_from(height).unwrap_or(i32::MAX);
        let target = utul::Position {
            x: position.x.clamp(0, x),
            y: position.y.clamp(0, y),
        };
        let offset = utul::Position {
            x: target.x - self.cursor.x,
            y: target.y - self.cursor.y,
        };
        if target != self.cursor {
            self.cursor = target;
            self.cursor_moved();
        }
        if self.mode == Mode::Transform && offset != utul::Position::ORIGIN {
            self.move_by(offset);
        }
    }

    /// Adds the cell under the cursor to the mark when it is not marked,
    /// and removes it when it is. A press that changes the mark records it
    /// on the undo history; it leaves the session's dirty flag alone, since
    /// the file holds the cells and the mark changed no cell. A press on a
    /// sprite with no cell does nothing and records nothing.
    pub fn mark(&mut self) {
        if !self.cursor_is_in_sprite() {
            return;
        }
        let before = self.mark.clone();
        if !self.mark.remove(&self.cursor) {
            self.mark.insert(self.cursor);
        }
        self.record(Edit {
            steps: vec![UndoStep::Mark {
                before,
                after: self.mark.clone(),
            }],
        });
    }

    /// Fills every marked cell with `⬛` and ends the mark, as one edit;
    /// with no mark it writes `⬛` to the cell under the cursor. Does nothing
    /// when the mark is empty and the cell already holds `⬛`, or when the
    /// sprite has no cell: the state stays clean then.
    pub fn ink(&mut self) {
        self.write_marked(utul::SpritePixel::Ink);
    }

    /// Fills every marked cell with `⬜` and ends the mark, as one edit;
    /// with no mark it writes `⬜` to the cell under the cursor. Does nothing
    /// when the mark is empty and the cell already holds `⬜`, or when the
    /// sprite has no cell: the state stays clean then.
    pub fn blank(&mut self) {
        self.write_marked(utul::SpritePixel::Blank);
    }

    /// Blanks every marked cell and makes the cells that held `⬛` the new
    /// mark, as one edit. A mark whose cells are all blank lifts nothing
    /// and the mark becomes empty; that changes the mark, so it is recorded
    /// though no cell changes. Does nothing, and records nothing, when there
    /// is no mark.
    pub fn cut(&mut self) {
        if self.mark.is_empty() {
            return;
        }
        let before = self.mark.clone();
        let mut changes = Vec::new();
        let mut lifted = Mark::new();
        for &position in &self.mark {
            if let Some(before_pixel) = self.pixel_at(position)
                && before_pixel == utul::SpritePixel::Ink
            {
                changes.push(CellChange {
                    position,
                    before: before_pixel,
                    after: utul::SpritePixel::Blank,
                });
                lifted.insert(position);
            }
        }
        for change in &changes {
            set_pixel(&mut self.cells, change.position, change.after);
        }
        let changed_cells = !changes.is_empty();
        self.mark = lifted.clone();
        let mut steps = Vec::new();
        if changed_cells {
            steps.push(UndoStep::Cells(changes));
        }
        steps.push(UndoStep::Mark {
            before,
            after: lifted,
        });
        self.record(Edit { steps });
        if changed_cells {
            self.dirty = true;
        }
    }

    /// Makes the marked cells that hold `⬛` the mark, without changing any
    /// cell. On a mark whose cells are all blank the mark becomes empty and
    /// that is recorded; a copy that lifts the cells the mark already holds
    /// changes neither cell nor mark, and records nothing. Does nothing
    /// when there is no mark. A copy leaves the session's dirty flag alone,
    /// since it changes no cell.
    pub fn copy(&mut self) {
        if self.mark.is_empty() {
            return;
        }
        let before = self.mark.clone();
        let lifted: Mark = self
            .mark
            .iter()
            .copied()
            .filter(|&position| self.pixel_at(position) == Some(utul::SpritePixel::Ink))
            .collect();
        if lifted == before {
            return;
        }
        self.mark = lifted.clone();
        self.record(Edit {
            steps: vec![UndoStep::Mark {
                before,
                after: lifted,
            }],
        });
    }

    /// Writes the shape of the mark at the cursor, with the mark's top-left
    /// corner on the cursor's cell, and makes the cells it wrote the new
    /// mark; what does not fit in the sprite is dropped. The cursor does not
    /// move. Does nothing, and records nothing, when there is no mark.
    ///
    /// The shape is the mark's cells taken at their offsets from the mark's
    /// top-left corner, one ink cell at each offset: a mark has no pixel of
    /// its own, so a mark of blank cells is pasted as ink.
    pub fn paste(&mut self) {
        if self.mark.is_empty() {
            return;
        }
        let Some(top_left) = self.mark.iter().copied().min() else {
            return;
        };
        let mut changes = Vec::new();
        let mut written = Mark::new();
        for &position in &self.mark {
            let position = utul::Position {
                x: self.cursor.x + (position.x - top_left.x),
                y: self.cursor.y + (position.y - top_left.y),
            };
            if !self.position_is_in_sprite(position) {
                continue;
            }
            let before = self
                .pixel_at(position)
                .expect("a cell inside the sprite has a pixel");
            if before != utul::SpritePixel::Ink {
                changes.push(CellChange {
                    position,
                    before,
                    after: utul::SpritePixel::Ink,
                });
            }
            written.insert(position);
        }
        let before_mark = self.mark.clone();
        for change in &changes {
            set_pixel(&mut self.cells, change.position, change.after);
        }
        self.mark = written.clone();
        let changed_cells = !changes.is_empty();
        let mut steps = Vec::new();
        if changed_cells {
            steps.push(UndoStep::Cells(changes));
        }
        if before_mark != written {
            steps.push(UndoStep::Mark {
                before: before_mark,
                after: written,
            });
        }
        if steps.is_empty() {
            return;
        }
        self.record(Edit { steps });
        if changed_cells {
            self.dirty = true;
        }
    }

    /// Drops what is pending: the pick in progress, the mark and the
    /// transform mode, and returns whether it dropped the pick in progress.
    /// The dropped mark is recorded, so `undo` puts it back. Does nothing,
    /// and records nothing, when nothing is pending. Leaves the session's
    /// dirty flag alone, since it changes no cell.
    pub fn cancel(&mut self) -> bool {
        self.mode = Mode::Neutral;
        let dropped = !std::mem::take(&mut self.pick).is_empty();
        if self.mark.is_empty() {
            return dropped;
        }
        let before = self.mark.clone();
        self.mark.clear();
        self.record(Edit {
            steps: vec![UndoStep::Mark {
                before,
                after: Mark::new(),
            }],
        });
        dropped
    }

    /// Undoes the newest edit: puts the cells, the mark and the pick it
    /// changed back to what they held before it, and moves the record to
    /// the redo stack. Marks the session dirty when the edit changed a cell,
    /// so that undoing past a save brings the `*` back; a record that
    /// changed only the mark or the pick leaves it as it was. Does nothing
    /// when there is no edit to undo.
    pub fn undo(&mut self) {
        let Some(edit) = self.undo.pop_back() else {
            return;
        };
        edit.revert(&mut UndoState {
            cells: &mut self.cells,
            mark: &mut self.mark,
            pick: &mut self.pick,
        });
        if edit.changes_cells() {
            self.dirty = true;
        }
        self.redo.push(edit);
    }

    /// Redoes the newest undone edit: puts the cells, the mark and the pick
    /// it changed back to what they held after it, and moves the record
    /// back to the undo stack. Marks the session dirty when the edit changed
    /// a cell. Does nothing when there is nothing to redo.
    pub fn redo(&mut self) {
        let Some(edit) = self.redo.pop() else {
            return;
        };
        edit.apply(&mut UndoState {
            cells: &mut self.cells,
            mark: &mut self.mark,
            pick: &mut self.pick,
        });
        if edit.changes_cells() {
            self.dirty = true;
        }
        self.undo.push_back(edit);
    }

    /// Whether the cursor points at a cell inside the sprite.
    fn cursor_is_in_sprite(&self) -> bool {
        self.position_is_in_sprite(self.cursor)
    }

    /// Whether `position` is a cell inside the sprite.
    fn position_is_in_sprite(&self, position: utul::Position) -> bool {
        let size = self.size();
        let Some(width) = i32::try_from(size.width()).ok() else {
            return false;
        };
        let Some(height) = i32::try_from(size.height()).ok() else {
            return false;
        };
        (0..width).contains(&position.x) && (0..height).contains(&position.y)
    }

    /// The pixel the cell at `position` holds, or `None` when the cell is
    /// outside the sprite.
    fn pixel_at(&self, position: utul::Position) -> Option<utul::SpritePixel> {
        let x = usize::try_from(position.x).ok()?;
        let y = usize::try_from(position.y).ok()?;
        self.cells.lines().get(y)?.pixels().get(x).copied()
    }

    /// Fills every marked cell with `pixel` and ends the mark, as one edit;
    /// with no mark it writes `pixel` to the cell under the cursor. A cell
    /// already holding `pixel` is left as it is. Does nothing, and records
    /// nothing, when no cell changes and the mark is not cleared.
    ///
    /// The record carries the cells that changed and the mark before and
    /// after; an edit that changes no cell but clears the mark (an `Ink` on
    /// a mark of cells that all hold `⬛`) is still recorded, since the mark
    /// changed.
    fn write_marked(&mut self, pixel: utul::SpritePixel) {
        let before_mark = self.mark.clone();
        let targets: Vec<utul::Position> = if self.mark.is_empty() {
            vec![self.cursor]
        } else {
            self.mark.iter().copied().collect()
        };
        let mut changes = Vec::new();
        for position in targets {
            if let Some(before) = self.pixel_at(position)
                && before != pixel
            {
                changes.push(CellChange {
                    position,
                    before,
                    after: pixel,
                });
            }
        }
        for change in &changes {
            set_pixel(&mut self.cells, change.position, change.after);
        }
        let changed_cells = !changes.is_empty();
        self.mark.clear();
        let mut steps = Vec::new();
        if changed_cells {
            steps.push(UndoStep::Cells(changes));
        }
        if before_mark != self.mark {
            steps.push(UndoStep::Mark {
                before: before_mark,
                after: Mark::new(),
            });
        }
        if steps.is_empty() {
            return;
        }
        self.record(Edit { steps });
        if changed_cells {
            self.dirty = true;
        }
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

/// The cells of a line between `from` and `to`, both ends included.
///
/// A line marks the cells its path passes through: one cell per step across
/// the longer span, a step of the shorter span taken where the error grows
/// past half a cell. The cells are in no particular order; the mark is a
/// set.
fn line_cells(from: utul::Position, to: utul::Position) -> Vec<utul::Position> {
    let dx = (to.x - from.x).abs();
    let dy = (to.y - from.y).abs();
    let step_x = i32::signum(to.x - from.x);
    let step_y = i32::signum(to.y - from.y);
    let mut cells = Vec::new();
    let mut x = from.x;
    let mut y = from.y;
    if dx >= dy {
        let mut error = dx / 2;
        for _ in 0..=dx {
            cells.push(utul::Position { x, y });
            error -= dy;
            if error < 0 {
                y += step_y;
                error += dx;
            }
            x += step_x;
        }
    } else {
        let mut error = dy / 2;
        for _ in 0..=dy {
            cells.push(utul::Position { x, y });
            error -= dx;
            if error < 0 {
                x += step_x;
                error += dy;
            }
            y += step_y;
        }
    }
    cells
}

/// The cells a lasso's path picks: every cell the closed path passes
/// through and every cell inside it.
///
/// The path is walked cell by cell: the points the cursor took are joined
/// by `line_cells`, and the path closes from its last point back to its
/// first. A cell is inside the closed path when a ray cast to the right
/// crosses the path an odd number of times; a ray that touches a vertex is
/// counted by the half-open rule, so a cell beside a corner is inside or
/// outside without counting the corner twice. The cells the path passes
/// through are added whatever the ray says.
fn lasso_cells(path: &[utul::Position]) -> Vec<utul::Position> {
    if path.len() < 2 {
        return Vec::new();
    }
    let mut cells = Mark::new();
    let mut edges = Vec::new();
    for (i, &from) in path.iter().enumerate() {
        let to = path[(i + 1) % path.len()];
        for cell in line_cells(from, to) {
            cells.insert(cell);
        }
        if from != to {
            edges.push((from, to));
        }
    }
    let Some(min_x) = path.iter().map(|p| p.x).min() else {
        return cells.into_iter().collect();
    };
    let Some(max_x) = path.iter().map(|p| p.x).max() else {
        return cells.into_iter().collect();
    };
    let Some(min_y) = path.iter().map(|p| p.y).min() else {
        return cells.into_iter().collect();
    };
    let Some(max_y) = path.iter().map(|p| p.y).max() else {
        return cells.into_iter().collect();
    };
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let cell = utul::Position { x, y };
            if cells.contains(&cell) {
                continue;
            }
            if inside_path(&edges, x, y) {
                cells.insert(cell);
            }
        }
    }
    cells.into_iter().collect()
}

/// Whether the cell at `x`, `y` is inside the closed path made of `edges`:
/// a ray cast to the right crosses the path an odd number of times.
fn inside_path(edges: &[(utul::Position, utul::Position)], x: i32, y: i32) -> bool {
    let mut crossings = 0;
    for &(from, to) in edges {
        let (x1, y1) = (from.x, from.y);
        let (x2, y2) = (to.x, to.y);
        if (y1 > y) == (y2 > y) {
            continue;
        }
        let cross_x = x1 + (y - y1) * (x2 - x1) / (y2 - y1);
        if cross_x > x {
            crossings += 1;
        }
    }
    crossings % 2 == 1
}

/// The cells of the outline of the rectangle between `from` and `to`
/// (opposite corners), both corners included.
fn rect_cells(from: utul::Position, to: utul::Position) -> Vec<utul::Position> {
    let min_x = from.x.min(to.x);
    let max_x = from.x.max(to.x);
    let min_y = from.y.min(to.y);
    let max_y = from.y.max(to.y);
    let mut cells = Vec::new();
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let edge = x == min_x || x == max_x || y == min_y || y == max_y;
            if edge {
                cells.push(utul::Position { x, y });
            }
        }
    }
    cells
}
