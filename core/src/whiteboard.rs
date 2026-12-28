//! The project whiteboard. Each project has one board, and each thing on it is one row in
//! `board_item`. Every rule for board items lives here, so the app, the agent tools and import all
//! check the same things.
//!
//! The board tables keep their own upgrade counter in `fork_schema`. They never join the numbered
//! `MIGRATIONS` list in `db.rs`, so new upstream steps merge without renumbering.
//!
//! Every write runs in one locked save step (an immediate transaction). Either all of it lands, or
//! none of it does. A change must name the version the writer last read. A newer saved version
//! refuses the change with `CoreError::Conflict`.

use std::collections::{HashMap, HashSet};

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef};
use rusqlite::{Connection, OptionalExtension, Row, ToSql, TransactionBehavior, params, params_from_iter};
use serde::{Deserialize, Serialize};

use crate::db;
use crate::error::CoreError;
use crate::store::ProjectStore;

/// The most items one board holds.
pub(crate) const MAX_ITEMS: usize = 800;
/// The most pen points one board holds, across all its pen lines.
pub(crate) const MAX_BOARD_PEN_POINTS: usize = 200_000;
const MAX_TEXT: usize = 4_000;
const MAX_NAME: usize = 80;
const MAX_PLACE: i64 = 100_000;
const MIN_SIZE: i64 = 24;
const MAX_SIZE: i64 = 4_000;
const MAX_SECTION_SIZE: i64 = 20_000;
const MIN_POINTS: usize = 2;
const MAX_POINTS: usize = 4_000;
/// The space kept between items by the layout helpers.
const GAP: i64 = 24;
/// How far a mind map's column of children starts right of the parent's right edge (R-WB-13).
const MAP_ACROSS: i64 = 48;
/// The space between two cards in one column of a mind map (R-WB-13).
const MAP_DOWN: i64 = 12;
/// The order new branches take their colours in (R-WB-12). White is never picked.
const BRANCH_ORDER: &[&str] = &["yellow", "peach", "pink", "green", "blue", "purple"];

const FILLS: &[&str] = &["yellow", "peach", "pink", "green", "blue", "purple", "white"];
const INKS: &[&str] = &["ink", "black", "white", "red", "orange", "yellow", "green", "blue", "purple", "pink", "teal"];
const SHAPES: &[&str] = &["box", "rounded", "circle", "diamond"];

const TEXT_TOO_LONG: &str = "Words can be at most 4,000 characters.";
const NAME_TOO_LONG: &str = "A title or label can be at most 80 characters.";
pub(crate) const BAD_SIZE: &str = "Sizes must be whole numbers from 24 to 4,000.";
pub(crate) const BAD_SECTION_SIZE: &str = "Section sizes must be whole numbers from 24 to 20,000.";
pub(crate) const OUT_OF_RANGE: &str = "Positions must be whole numbers from -100,000 to 100,000.";
const BOARD_FULL: &str = "A board holds at most 800 items.";
const TOO_MANY_PEN_POINTS: &str = "A board holds at most 200,000 pen points.";
const BAD_ARROW: &str = "An arrow must join two different items on the same board.";
pub(crate) const BAD_ARROW_SHAPE: &str = "An arrow's shape must be empty, 'curve', or 'curved-arrow'.";
pub(crate) const BAD_COLLAPSE: &str = "Only notes can be collapsed.";
/// The one arrow shape besides straight: a smooth S-shaped line with no head, joining a mind map's
/// parent card to its child (R-WB-10).
pub(crate) const CURVE: &str = "curve";
pub(crate) const BAD_POINTS: &str = "A pen line needs 2 to 4,000 points.";

// MARK: Types

/// What an item on the board is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, uniffi::Enum)]
#[serde(rename_all = "lowercase")]
pub enum BoardItemKind {
    Note,
    Shape,
    Text,
    Section,
    Arrow,
    Pen,
}

impl BoardItemKind {
    pub(crate) const ALL: [Self; 6] = [Self::Note, Self::Shape, Self::Text, Self::Section, Self::Arrow, Self::Pen];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Shape => "shape",
            Self::Text => "text",
            Self::Section => "section",
            Self::Arrow => "arrow",
            Self::Pen => "pen",
        }
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == value)
    }

    /// Notes, shapes and sections take a fill. Text, arrows and pen lines take an ink.
    fn colors(self) -> &'static [&'static str] {
        match self {
            Self::Note | Self::Shape | Self::Section => FILLS,
            Self::Text | Self::Arrow | Self::Pen => INKS,
        }
    }

    fn default_color(self) -> &'static str {
        self.colors()[0]
    }
}

impl ToSql for BoardItemKind {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for BoardItemKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let text = value.as_str()?;
        Self::parse(text).ok_or_else(|| FromSqlError::Other(format!("unknown board item kind '{text}'").into()))
    }
}

/// One point of a pen line, measured from the line's top-left corner. Written as `[x, y]` in JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
#[serde(from = "(i64, i64)", into = "(i64, i64)")]
pub struct BoardPoint {
    pub x: i64,
    pub y: i64,
}

impl From<(i64, i64)> for BoardPoint {
    fn from((x, y): (i64, i64)) -> Self {
        Self { x, y }
    }
}

impl From<BoardPoint> for (i64, i64) {
    fn from(point: BoardPoint) -> Self {
        (point.x, point.y)
    }
}

/// One saved item on a project's board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct BoardItem {
    pub id: String,
    pub project_id: String,
    pub kind: BoardItemKind,
    #[serde(default)]
    pub x: i64,
    #[serde(default)]
    pub y: i64,
    #[serde(default)]
    pub width: i64,
    #[serde(default)]
    pub height: i64,
    /// The words of a note, shape or text, the title of a section, or the label of an arrow.
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub color: String,
    /// For shapes only: box, rounded, circle or diamond.
    #[serde(default)]
    pub shape: String,
    /// For pen lines only.
    #[serde(default)]
    pub points: Vec<BoardPoint>,
    /// For arrows only: the two items it joins.
    #[serde(default)]
    pub from_id: Option<String>,
    #[serde(default)]
    pub to_id: Option<String>,
    /// Place in the stack. Sections and the other kinds each have their own stack.
    #[serde(default)]
    pub z: i64,
    pub version: i64,
    /// For notes only: the card's subtree in a mind map is hidden (R-WB-15).
    #[serde(default)]
    #[uniffi(default = false)]
    pub collapsed: bool,
}

/// An item to add. `ref_name` is a short name other items in the same call can point at, so an
/// arrow can join items that don't have ids yet. `from` and `to` take a ref name or a saved id.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NewBoardItem {
    pub ref_name: Option<String>,
    pub kind: BoardItemKind,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
    pub text: String,
    pub color: String,
    pub shape: String,
    pub points: Vec<BoardPoint>,
    pub from: Option<String>,
    pub to: Option<String>,
    /// For notes only (R-WB-15).
    #[uniffi(default = false)]
    pub collapsed: bool,
}

/// A change to one saved item. `version` is the version the writer last read. Only the fields given
/// change. An arrow's ends and an item's kind never change.
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct BoardItemChange {
    pub id: String,
    pub version: i64,
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub text: Option<String>,
    pub color: Option<String>,
    pub shape: Option<String>,
    pub points: Option<Vec<BoardPoint>>,
    #[uniffi(default = None)]
    pub collapsed: Option<bool>,
}

/// An item's box, for the layout helpers. They never read or save the store.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BoardBox {
    pub id: String,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
}

// MARK: Upgrade steps

type Step = fn(&Connection) -> Result<(), CoreError>;

/// Our own upgrade steps, counted in `fork_schema`, never in `PRAGMA user_version`.
const STEPS: &[Step] = &[create_board_items, add_board_collapsed];
const COUNTER: &str = "whiteboard";

/// Runs any board upgrade steps the file is missing, each in its own save step.
pub(crate) fn prepare(conn: &Connection) -> Result<(), CoreError> {
    let applied = applied_steps(conn)?;
    if applied > STEPS.len() {
        return Err(CoreError::Storage {
            message: format!("The data file was written by a newer OpenBoard (whiteboard schema {applied})."),
        });
    }
    for (index, step) in STEPS.iter().enumerate().skip(applied) {
        let transaction = conn.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS fork_schema (name TEXT PRIMARY KEY, version INTEGER NOT NULL);",
        )?;
        step(&transaction)?;
        transaction.execute(
            "INSERT INTO fork_schema (name, version) VALUES (?1, ?2)
             ON CONFLICT (name) DO UPDATE SET version = excluded.version",
            params![COUNTER, index as i64 + 1],
        )?;
        transaction.commit()?;
    }
    Ok(())
}

fn applied_steps(conn: &Connection) -> Result<usize, CoreError> {
    let has_counter = conn
        .query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'fork_schema'", [], |_| Ok(()))
        .optional()?
        .is_some();
    if !has_counter {
        return Ok(0);
    }
    let version: Option<i64> =
        conn.query_row("SELECT version FROM fork_schema WHERE name = ?1", [COUNTER], |row| row.get(0)).optional()?;
    Ok(usize::try_from(version.unwrap_or(0)).unwrap_or(usize::MAX))
}

/// Pen points are JSON, since SQLite has no list type. Every other value has its own column, so the
/// database itself keeps the project and arrow links.
fn create_board_items(conn: &Connection) -> Result<(), CoreError> {
    conn.execute_batch(
        r"
        CREATE TABLE IF NOT EXISTS board_item (
            id          TEXT PRIMARY KEY,
            project_id  TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
            kind        TEXT NOT NULL CHECK (kind IN ('note', 'shape', 'text', 'section', 'arrow', 'pen')),
            z           INTEGER NOT NULL,
            x           INTEGER NOT NULL DEFAULT 0,
            y           INTEGER NOT NULL DEFAULT 0,
            width       INTEGER NOT NULL DEFAULT 0,
            height      INTEGER NOT NULL DEFAULT 0,
            text        TEXT NOT NULL DEFAULT '',
            color       TEXT NOT NULL DEFAULT '',
            shape       TEXT NOT NULL DEFAULT '',
            points      TEXT NOT NULL DEFAULT '[]',
            from_id     TEXT REFERENCES board_item(id) ON DELETE CASCADE,
            to_id       TEXT REFERENCES board_item(id) ON DELETE CASCADE,
            version     INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1)
        );
        CREATE INDEX IF NOT EXISTS board_item_by_project ON board_item (project_id, z);
        CREATE INDEX IF NOT EXISTS board_item_by_from ON board_item (from_id);
        CREATE INDEX IF NOT EXISTS board_item_by_to ON board_item (to_id);
        ",
    )?;
    Ok(())
}

/// Step 2 saves whether a mind map card's subtree is hidden (R-WB-15). Old rows read as open.
fn add_board_collapsed(conn: &Connection) -> Result<(), CoreError> {
    conn.execute_batch(
        "ALTER TABLE board_item ADD COLUMN collapsed INTEGER NOT NULL DEFAULT 0 CHECK (collapsed IN (0, 1));",
    )?;
    Ok(())
}

// MARK: Rules

/// Checks one item against every rule that needs no other item: words, colours, shape type, place,
/// size and pen points. Board limits and arrow ends are checked where the board is known.
pub(crate) fn check(item: &BoardItem) -> Result<(), CoreError> {
    let kind = item.kind;
    let length = item.text.chars().count();
    match kind {
        BoardItemKind::Note | BoardItemKind::Shape | BoardItemKind::Text => {
            if length > MAX_TEXT {
                return Err(CoreError::invalid(TEXT_TOO_LONG));
            }
        }
        BoardItemKind::Section | BoardItemKind::Arrow => {
            if length > MAX_NAME {
                return Err(CoreError::invalid(NAME_TOO_LONG));
            }
            if item.text.contains(['\n', '\r']) {
                return Err(CoreError::invalid("A title or label can't have line breaks."));
            }
        }
        BoardItemKind::Pen => {
            if !item.text.is_empty() {
                return Err(CoreError::invalid("A pen line holds no words."));
            }
        }
    }
    if !kind.colors().contains(&item.color.as_str()) {
        return Err(CoreError::invalid(format!(
            "'{}' is not a board colour. Use one of: {}.",
            item.color,
            kind.colors().join(", ")
        )));
    }
    match kind {
        BoardItemKind::Shape if !SHAPES.contains(&item.shape.as_str()) => {
            return Err(CoreError::invalid(format!(
                "'{}' is not a shape. Use one of: {}.",
                item.shape,
                SHAPES.join(", ")
            )));
        }
        BoardItemKind::Arrow if !item.shape.is_empty() && !matches!(item.shape.as_str(), CURVE | "curved-arrow") => {
            return Err(CoreError::invalid(BAD_ARROW_SHAPE));
        }
        BoardItemKind::Shape | BoardItemKind::Arrow => {}
        BoardItemKind::Pen if matches!(item.shape.as_str(), "" | "thin" | "medium" | "thick") => {}
        BoardItemKind::Text if item.shape.is_empty() || valid_text_style(&item.shape) => {}
        BoardItemKind::Pen | BoardItemKind::Text => return Err(CoreError::invalid("Invalid drawing style.")),
        _ if !item.shape.is_empty() => return Err(CoreError::invalid("Only shapes take a shape type.")),
        _ => {}
    }
    if item.collapsed && kind != BoardItemKind::Note {
        return Err(CoreError::invalid(BAD_COLLAPSE));
    }
    if kind == BoardItemKind::Arrow {
        if (item.x, item.y, item.width, item.height) != (0, 0, 0, 0) {
            return Err(CoreError::invalid("An arrow has no place or size. It follows the two items it joins."));
        }
        let (Some(from), Some(to)) = (&item.from_id, &item.to_id) else {
            return Err(CoreError::invalid(BAD_ARROW));
        };
        if from == to {
            return Err(CoreError::invalid(BAD_ARROW));
        }
    } else {
        if item.from_id.is_some() || item.to_id.is_some() {
            return Err(CoreError::invalid("Only arrows join items."));
        }
        if !(-MAX_PLACE..=MAX_PLACE).contains(&item.x) || !(-MAX_PLACE..=MAX_PLACE).contains(&item.y) {
            return Err(CoreError::invalid(OUT_OF_RANGE));
        }
        let (largest, message) =
            if kind == BoardItemKind::Section { (MAX_SECTION_SIZE, BAD_SECTION_SIZE) } else { (MAX_SIZE, BAD_SIZE) };
        if !(MIN_SIZE..=largest).contains(&item.width) || !(MIN_SIZE..=largest).contains(&item.height) {
            return Err(CoreError::invalid(message));
        }
    }
    if kind == BoardItemKind::Pen {
        if !(MIN_POINTS..=MAX_POINTS).contains(&item.points.len()) {
            return Err(CoreError::invalid(BAD_POINTS));
        }
        let inside = |point: &BoardPoint| (0..=item.width).contains(&point.x) && (0..=item.height).contains(&point.y);
        if !item.points.iter().all(inside) {
            return Err(CoreError::invalid("Each pen point must sit inside the pen line's box."));
        }
    } else if !item.points.is_empty() {
        return Err(CoreError::invalid("Only pen lines take points."));
    }
    if item.version < 1 {
        return Err(CoreError::invalid("A version starts at 1."));
    }
    Ok(())
}

// Text and pen store their rendering style in the existing shape field.
fn valid_text_style(value: &str) -> bool {
    value.split_once(':').is_some_and(|(font, size)| {
        matches!(font, "system" | "serif" | "mono" | "rounded") && matches!(size, "14" | "18" | "24" | "32" | "48")
    })
}

// MARK: Store functions

#[uniffi::export]
impl ProjectStore {
    /// Every item on the project's board, back to front. Sections come first, since they sit
    /// behind every other kind.
    pub fn board_items(&self, project_id: String) -> Result<Vec<BoardItem>, CoreError> {
        let connection = self.connection();
        require_project(&connection, &project_id)?;
        items_on_board(&connection, &project_id)
    }

    /// Adds items at version 1, all or none. Arrows can join items in the same call by ref name.
    /// Returns the saved items in the order given.
    pub fn add_board_items(&self, project_id: String, items: Vec<NewBoardItem>) -> Result<Vec<BoardItem>, CoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sync = crate::replica::begin_board(&transaction, [&project_id])?;
        let added = add_items(&transaction, &project_id, items)?;
        crate::replica::finish_board(&transaction, sync)?;
        transaction.commit()?;
        Ok(added)
    }

    /// Saves each change, all or none. A change whose version is not the saved one is refused with
    /// `Conflict`, which carries the saved version. Returns the saved items with their new versions.
    pub fn update_board_items(&self, changes: Vec<BoardItemChange>) -> Result<Vec<BoardItem>, CoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sync = crate::replica::begin_board_items(&transaction, changes.iter().map(|change| &change.id))?;
        let mut saved = Vec::with_capacity(changes.len());
        for change in changes {
            saved.push(update_item(&transaction, change)?);
        }
        crate::replica::finish_board(&transaction, sync)?;
        transaction.commit()?;
        Ok(saved)
    }

    /// Moves one item to `index` in its stack, where 0 is the back. Sections stay behind other
    /// kinds. Only this item's version goes up. Returns the whole board in its new order.
    pub fn restack_board_item(&self, id: String, version: i64, index: u32) -> Result<Vec<BoardItem>, CoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let item = board_item(&transaction, &id)?;
        if item.version != version {
            return Err(CoreError::Conflict { id, version: item.version });
        }
        let sync = crate::replica::begin_board(&transaction, [&item.project_id])?;
        let mut stack: Vec<String> = items_on_board(&transaction, &item.project_id)?
            .into_iter()
            .filter(|other| is_section(other.kind) == is_section(item.kind) && other.id != item.id)
            .map(|other| other.id)
            .collect();
        stack.insert((index as usize).min(stack.len()), item.id.clone());
        let mut statement = transaction.prepare_cached("UPDATE board_item SET z = ?2 WHERE id = ?1")?;
        for (z, id) in stack.iter().enumerate() {
            statement.execute(params![id, z as i64])?;
        }
        drop(statement);
        transaction.execute("UPDATE board_item SET version = version + 1 WHERE id = ?1", [&item.id])?;
        let board = items_on_board(&transaction, &item.project_id)?;
        crate::replica::finish_board(&transaction, sync)?;
        transaction.commit()?;
        Ok(board)
    }

    /// Removes items, and every arrow joined to them, all or none. Items inside a removed section
    /// stay. Returns every id that went, joined arrows included.
    pub fn remove_board_items(&self, ids: Vec<String>) -> Result<Vec<String>, CoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sync = crate::replica::begin_board_items(&transaction, ids.iter())?;
        let removed = remove_items(&transaction, &ids)?;
        crate::replica::finish_board(&transaction, sync)?;
        transaction.commit()?;
        Ok(removed)
    }
}

const ITEM_COLUMNS: &str =
    "id, project_id, kind, x, y, width, height, text, color, shape, points, from_id, to_id, z, version, collapsed";
/// Sections first, then the stack, then the id so the order never wobbles.
const BOARD_ORDER: &str = "kind != 'section', z, id";

fn item_from_row(row: &Row) -> rusqlite::Result<BoardItem> {
    let points: String = row.get(10)?;
    let points = serde_json::from_str(&points)
        .map_err(|error| rusqlite::Error::FromSqlConversionFailure(10, rusqlite::types::Type::Text, Box::new(error)))?;
    Ok(BoardItem {
        id: row.get(0)?,
        project_id: row.get(1)?,
        kind: row.get(2)?,
        x: row.get(3)?,
        y: row.get(4)?,
        width: row.get(5)?,
        height: row.get(6)?,
        text: row.get(7)?,
        color: row.get(8)?,
        shape: row.get(9)?,
        points,
        from_id: row.get(11)?,
        to_id: row.get(12)?,
        z: row.get(13)?,
        version: row.get(14)?,
        collapsed: row.get(15)?,
    })
}

fn is_section(kind: BoardItemKind) -> bool {
    kind == BoardItemKind::Section
}

fn require_project(conn: &Connection, project_id: &str) -> Result<(), CoreError> {
    if db::project_exists(conn, project_id)? { Ok(()) } else { Err(CoreError::not_found(project_id)) }
}

pub(crate) fn items_on_board(conn: &Connection, project_id: &str) -> Result<Vec<BoardItem>, CoreError> {
    let sql = format!("SELECT {ITEM_COLUMNS} FROM board_item WHERE project_id = ?1 ORDER BY {BOARD_ORDER}");
    let items = conn.prepare_cached(&sql)?.query_map([project_id], item_from_row)?.collect::<Result<_, _>>()?;
    Ok(items)
}

pub(crate) fn board_item(conn: &Connection, id: &str) -> Result<BoardItem, CoreError> {
    let sql = format!("SELECT {ITEM_COLUMNS} FROM board_item WHERE id = ?1");
    conn.query_row(&sql, [id], item_from_row).optional()?.ok_or_else(|| CoreError::not_found(id))
}

fn item_count(conn: &Connection, project_id: &str) -> Result<usize, CoreError> {
    let count: i64 =
        conn.query_row("SELECT COUNT(*) FROM board_item WHERE project_id = ?1", [project_id], |row| row.get(0))?;
    Ok(count as usize)
}

fn pen_points(conn: &Connection, project_id: &str) -> Result<usize, CoreError> {
    let count: i64 = conn.query_row(
        "SELECT COALESCE(SUM(json_array_length(points)), 0) FROM board_item WHERE project_id = ?1 AND kind = 'pen'",
        [project_id],
        |row| row.get(0),
    )?;
    Ok(count as usize)
}

/// Adds or overwrites one row. Never `INSERT OR REPLACE`: that deletes the row first, and the
/// database would then delete every arrow joined to it.
fn upsert_item(conn: &Connection, item: &BoardItem) -> Result<(), CoreError> {
    let points =
        serde_json::to_string(&item.points).map_err(|error| CoreError::Storage { message: error.to_string() })?;
    conn.prepare_cached(
        "INSERT INTO board_item (id, project_id, kind, x, y, width, height, text, color, shape, points,
                                 from_id, to_id, z, version, collapsed)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
         ON CONFLICT (id) DO UPDATE SET
             project_id = excluded.project_id, kind = excluded.kind, x = excluded.x, y = excluded.y,
             width = excluded.width, height = excluded.height, text = excluded.text, color = excluded.color,
             shape = excluded.shape, points = excluded.points, from_id = excluded.from_id,
             to_id = excluded.to_id, z = excluded.z, version = excluded.version, collapsed = excluded.collapsed",
    )?
    .execute(params![
        item.id,
        item.project_id,
        item.kind,
        item.x,
        item.y,
        item.width,
        item.height,
        item.text,
        item.color,
        item.shape,
        points,
        item.from_id,
        item.to_id,
        item.z,
        item.version,
        item.collapsed
    ])?;
    Ok(())
}

fn add_items(conn: &Connection, project_id: &str, items: Vec<NewBoardItem>) -> Result<Vec<BoardItem>, CoreError> {
    require_project(conn, project_id)?;
    if item_count(conn, project_id)? + items.len() > MAX_ITEMS {
        return Err(CoreError::invalid(BOARD_FULL));
    }
    // Every item gets its id first, so arrows can point at items later in the same call.
    let mut ids = Vec::with_capacity(items.len());
    let mut refs: HashMap<String, (String, BoardItemKind)> = HashMap::new();
    for item in &items {
        let id = db::new_id();
        if let Some(name) = item.ref_name.as_deref().map(str::trim).filter(|name| !name.is_empty())
            && refs.insert(name.to_string(), (id.clone(), item.kind)).is_some()
        {
            return Err(CoreError::invalid(format!("The ref '{name}' is used twice in one call.")));
        }
        ids.push(id);
    }
    // An arrow end is a ref in this call or a saved item on this board, and never an arrow.
    let end = |wanted: &Option<String>| -> Result<Option<String>, CoreError> {
        let Some(wanted) = wanted.as_deref().map(str::trim).filter(|wanted| !wanted.is_empty()) else {
            return Ok(None);
        };
        let (id, kind) = match refs.get(wanted) {
            Some(found) => found.clone(),
            None => match board_item(conn, wanted) {
                Ok(saved) if saved.project_id == project_id => (saved.id, saved.kind),
                _ => return Err(CoreError::invalid(BAD_ARROW)),
            },
        };
        if kind == BoardItemKind::Arrow { Err(CoreError::invalid(BAD_ARROW)) } else { Ok(Some(id)) }
    };
    let mut next_z = HashMap::new();
    for group in [true, false] {
        let top: i64 = conn.query_row(
            "SELECT COALESCE(MAX(z), -1) + 1 FROM board_item WHERE project_id = ?1 AND (kind = 'section') = ?2",
            params![project_id, group],
            |row| row.get(0),
        )?;
        next_z.insert(group, top);
    }
    let mut added = Vec::with_capacity(items.len());
    let mut new_points = 0;
    for (item, id) in items.into_iter().zip(ids) {
        let is_arrow = item.kind == BoardItemKind::Arrow;
        let slot: &mut i64 = next_z.entry(is_section(item.kind)).or_default();
        let z = *slot;
        *slot += 1;
        let saved = BoardItem {
            id,
            project_id: project_id.to_string(),
            kind: item.kind,
            x: item.x,
            y: item.y,
            width: item.width,
            height: item.height,
            text: item.text,
            color: if item.color.trim().is_empty() {
                item.kind.default_color().to_string()
            } else {
                item.color.trim().to_string()
            },
            shape: if item.kind == BoardItemKind::Shape && item.shape.trim().is_empty() {
                SHAPES[0].to_string()
            } else {
                item.shape.trim().to_string()
            },
            points: item.points,
            from_id: if is_arrow { end(&item.from)? } else { item.from.filter(|from| !from.trim().is_empty()) },
            to_id: if is_arrow { end(&item.to)? } else { item.to.filter(|to| !to.trim().is_empty()) },
            z,
            version: 1,
            collapsed: item.collapsed,
        };
        check(&saved)?;
        new_points += saved.points.len();
        added.push(saved);
    }
    if pen_points(conn, project_id)? + new_points > MAX_BOARD_PEN_POINTS {
        return Err(CoreError::invalid(TOO_MANY_PEN_POINTS));
    }
    // Arrows go in last, so the rows they point at already exist.
    for item in added.iter().filter(|item| item.kind != BoardItemKind::Arrow) {
        upsert_item(conn, item)?;
    }
    for item in added.iter().filter(|item| item.kind == BoardItemKind::Arrow) {
        upsert_item(conn, item)?;
    }
    Ok(added)
}

fn update_item(conn: &Connection, change: BoardItemChange) -> Result<BoardItem, CoreError> {
    let saved = board_item(conn, &change.id)?;
    if saved.version != change.version {
        return Err(CoreError::Conflict { id: change.id, version: saved.version });
    }
    let mut next = saved.clone();
    if let Some(x) = change.x {
        next.x = x;
    }
    if let Some(y) = change.y {
        next.y = y;
    }
    if let Some(width) = change.width {
        next.width = width;
    }
    if let Some(height) = change.height {
        next.height = height;
    }
    if let Some(text) = change.text {
        next.text = text;
    }
    if let Some(color) = change.color {
        next.color = color.trim().to_string();
    }
    if let Some(shape) = change.shape {
        next.shape = shape.trim().to_string();
    }
    if let Some(points) = change.points {
        next.points = points;
    }
    if let Some(collapsed) = change.collapsed {
        next.collapsed = collapsed;
    }
    check(&next)?;
    if next.points.len() > saved.points.len()
        && pen_points(conn, &saved.project_id)? - saved.points.len() + next.points.len() > MAX_BOARD_PEN_POINTS
    {
        return Err(CoreError::invalid(TOO_MANY_PEN_POINTS));
    }
    let points =
        serde_json::to_string(&next.points).map_err(|error| CoreError::Storage { message: error.to_string() })?;
    // The version is checked again here. With the write lock held this can't fail; it stays as a guard.
    let changed = conn
        .prepare_cached(
            "UPDATE board_item
            SET x = ?3, y = ?4, width = ?5, height = ?6, text = ?7, color = ?8, shape = ?9, points = ?10,
                collapsed = ?11, version = version + 1
          WHERE id = ?1 AND version = ?2",
        )?
        .execute(params![
            next.id,
            saved.version,
            next.x,
            next.y,
            next.width,
            next.height,
            next.text,
            next.color,
            next.shape,
            points,
            next.collapsed
        ])?;
    if changed == 0 {
        let version = board_item(conn, &next.id)?.version;
        return Err(CoreError::Conflict { id: next.id, version });
    }
    next.version = saved.version + 1;
    Ok(next)
}

fn remove_items(conn: &Connection, ids: &[String]) -> Result<Vec<String>, CoreError> {
    let mut wanted: Vec<String> = Vec::with_capacity(ids.len());
    for id in ids {
        if !wanted.contains(id) {
            board_item(conn, id)?;
            wanted.push(id.clone());
        }
    }
    if wanted.is_empty() {
        return Ok(wanted);
    }
    let marks = vec!["?"; wanted.len()].join(", ");
    let arrows: Vec<String> = conn
        .prepare(&format!(
            "SELECT id FROM board_item WHERE kind = 'arrow' AND (from_id IN ({marks}) OR to_id IN ({marks})) ORDER BY z, id"
        ))?
        .query_map(params_from_iter(wanted.iter().chain(wanted.iter())), |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    // The database removes the joined arrows in the same statement, through ON DELETE CASCADE.
    conn.execute(&format!("DELETE FROM board_item WHERE id IN ({marks})"), params_from_iter(wanted.iter()))?;
    for arrow in arrows {
        if !wanted.contains(&arrow) {
            wanted.push(arrow);
        }
    }
    Ok(wanted)
}

// MARK: Export and import

/// Every board item, or only one project's, in board order, for the export file.
pub(crate) fn export_items(conn: &Connection, only: Option<&str>) -> Result<Vec<BoardItem>, CoreError> {
    let sql = format!(
        "SELECT {ITEM_COLUMNS} FROM board_item WHERE ?1 IS NULL OR project_id = ?1 ORDER BY project_id, {BOARD_ORDER}"
    );
    let items = conn.prepare_cached(&sql)?.query_map([only], item_from_row)?.collect::<Result<_, _>>()?;
    Ok(items)
}

/// Checks every board item in an import file before anything is saved.
pub(crate) fn check_file(items: &[BoardItem]) -> Result<(), CoreError> {
    let broken = |id: &str, rule: &str| CoreError::import(format!("Item {id} in the file breaks a board rule: {rule}"));
    let mut ids = HashSet::new();
    let mut counts: HashMap<&str, (usize, usize)> = HashMap::new();
    for item in items {
        check(item).map_err(|error| broken(&item.id, &error.to_string()))?;
        if item.id.trim().is_empty() || !ids.insert(item.id.as_str()) {
            return Err(broken(&item.id, "its id is empty or appears twice."));
        }
        let (count, points) = counts.entry(item.project_id.as_str()).or_default();
        *count += 1;
        *points += item.points.len();
        if *count > MAX_ITEMS {
            return Err(broken(&item.id, BOARD_FULL));
        }
        if *points > MAX_BOARD_PEN_POINTS {
            return Err(broken(&item.id, TOO_MANY_PEN_POINTS));
        }
    }
    Ok(())
}

pub(crate) fn replace_synced_board(conn: &Connection, project_id: &str, items: &[BoardItem]) -> Result<(), CoreError> {
    check_file(items)?;
    for item in items {
        if item.project_id != project_id
            || uuid::Uuid::parse_str(&item.id).is_err()
            || board_item(conn, &item.id).is_ok_and(|old| old.project_id != project_id)
        {
            return Err(CoreError::invalid("This whiteboard action contains an item outside its project."));
        }
    }
    conn.execute("DELETE FROM board_item WHERE project_id=?1", [project_id])?;
    let (_, dropped) = import_items(conn, items)?;
    if dropped != 0 {
        return Err(CoreError::invalid("The whiteboard action contains invalid links."));
    }
    Ok(())
}

/// Saves the file's board items with their ids and versions. An item whose project is missing is
/// skipped, and an arrow with a bad end is dropped. Returns how many were saved and how many were
/// skipped or dropped. Fails if a board ends up past its limits, which only a Merge can cause.
pub(crate) fn import_items(conn: &Connection, items: &[BoardItem]) -> Result<(u32, u32), CoreError> {
    let (mut saved, mut dropped) = (0, 0);
    let (arrows, others): (Vec<&BoardItem>, Vec<&BoardItem>) =
        items.iter().partition(|item| item.kind == BoardItemKind::Arrow);
    for item in others {
        if db::project_exists(conn, &item.project_id)? {
            upsert_item(conn, item)?;
            saved += 1;
        } else {
            dropped += 1;
        }
    }
    for arrow in arrows {
        let joins = |end: &Option<String>| {
            end.as_deref()
                .and_then(|id| board_item(conn, id).ok())
                .is_some_and(|item| item.project_id == arrow.project_id && item.kind != BoardItemKind::Arrow)
        };
        if db::project_exists(conn, &arrow.project_id)? && joins(&arrow.from_id) && joins(&arrow.to_id) {
            upsert_item(conn, arrow)?;
            saved += 1;
        } else {
            dropped += 1;
        }
    }
    // A Merge can turn a saved arrow's end into an arrow, or move it to another board. Such arrows go.
    dropped += conn.execute(
        "DELETE FROM board_item WHERE id IN (
             SELECT a.id FROM board_item a
               JOIN board_item f ON f.id = a.from_id
               JOIN board_item t ON t.id = a.to_id
              WHERE a.kind = 'arrow'
                AND (f.kind = 'arrow' OR t.kind = 'arrow' OR f.project_id != a.project_id
                     OR t.project_id != a.project_id))",
        [],
    )? as u32;
    let projects: Vec<String> = conn
        .prepare("SELECT DISTINCT project_id FROM board_item")?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for project_id in projects {
        if item_count(conn, &project_id)? > MAX_ITEMS {
            return Err(CoreError::import(format!(
                "This import would put more than 800 items on one board. {BOARD_FULL}"
            )));
        }
        if pen_points(conn, &project_id)? > MAX_BOARD_PEN_POINTS {
            return Err(CoreError::import(format!("This import would overfill one board. {TOO_MANY_PEN_POINTS}")));
        }
    }
    Ok((saved, dropped))
}

// MARK: Layout helpers

fn out_of_range() -> CoreError {
    CoreError::invalid(OUT_OF_RANGE)
}

/// Lines the boxes up in a grid, in reading order. A new row starts when a box's centre sits more
/// than half the tallest box below the row's first centre. The grid has the square root of the count
/// as columns, rounded up. Each cell fits the largest box, cells sit 24 points apart, and the grid
/// starts at the boxes' top-left. Returns the boxes in reading order with their new places.
#[uniffi::export]
pub fn board_tidy_up(boxes: Vec<BoardBox>) -> Result<Vec<BoardBox>, CoreError> {
    if boxes.is_empty() {
        return Ok(boxes);
    }
    // Doubled centres keep the sums in whole numbers.
    let centre_x = |b: &BoardBox| 2 * b.x + b.width;
    let centre_y = |b: &BoardBox| 2 * b.y + b.height;
    let tallest = boxes.iter().map(|b| b.height).max().unwrap_or(0);
    let widest = boxes.iter().map(|b| b.width).max().unwrap_or(0);
    let left = boxes.iter().map(|b| b.x).min().unwrap_or(0);
    let top = boxes.iter().map(|b| b.y).min().unwrap_or(0);

    let mut sorted = boxes;
    sorted.sort_by(|a, b| (centre_y(a), centre_x(a), &a.id).cmp(&(centre_y(b), centre_x(b), &b.id)));
    let mut rows: Vec<Vec<BoardBox>> = Vec::new();
    for item in sorted {
        match rows.last_mut() {
            Some(row) if centre_y(&item) - centre_y(&row[0]) <= tallest => row.push(item),
            _ => rows.push(vec![item]),
        }
    }
    let mut ordered = Vec::new();
    for mut row in rows {
        row.sort_by(|a, b| (centre_x(a), centre_y(a), &a.id).cmp(&(centre_x(b), centre_y(b), &b.id)));
        ordered.extend(row);
    }

    let columns = (1..).find(|columns: &usize| columns * columns >= ordered.len()).unwrap_or(1);
    for (index, item) in ordered.iter_mut().enumerate() {
        item.x = left + (index % columns) as i64 * (widest + GAP);
        item.y = top + (index / columns) as i64 * (tallest + GAP);
        if item.x > MAX_PLACE || item.y > MAX_PLACE {
            return Err(out_of_range());
        }
    }
    Ok(ordered)
}

// MARK: Mind map

/// One arrow, as the mind map helpers need it. Only arrows with the shape "curve" make a parent.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MapLink {
    pub id: String,
    pub from_id: String,
    pub to_id: String,
    pub shape: String,
    pub z: i64,
}

/// A card's parent in a mind map, and the curve that makes it so.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MapParent {
    pub id: String,
    pub parent_id: String,
    pub link_id: String,
}

/// One card, as the map layout needs it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MapCard {
    pub id: String,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
    pub collapsed: bool,
}

/// Where the map layout puts one card. `children` are in top-to-bottom order. `descendants` counts
/// the whole subtree, hidden or not. A hidden card sits under a collapsed card and keeps its place.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MapPlace {
    pub id: String,
    pub x: i64,
    pub y: i64,
    pub parent_id: Option<String>,
    pub children: Vec<String>,
    pub descendants: u32,
    pub hidden: bool,
}

/// How a map card draws, by its place in the tree (R-WB-16).
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CardLook {
    /// No parent: the note look.
    Centre,
    /// A child of a centre card: a pill in the strong fill.
    Branch,
    /// Deeper down: words on an underline.
    Plain,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MapLook {
    pub id: String,
    pub look: CardLook,
}

/// The strong fill behind a branch pill's white words, and the line tone on the light and dark
/// boards, as `#rrggbb` (R-WB-16).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BranchTone {
    pub fill: String,
    pub line_light: String,
    pub line_dark: String,
}

/// Each card's parent. Straight arrows are skipped. When two curves end on one card, the curve
/// with the lowest z wins (Q9). New items always take the top z, so that is the older curve.
/// Returns one row per child, sorted by id.
#[uniffi::export]
pub fn board_map_parents(links: Vec<MapLink>) -> Vec<MapParent> {
    let mut best: HashMap<&str, &MapLink> = HashMap::new();
    for link in links.iter().filter(|link| link.shape == CURVE && link.from_id != link.to_id) {
        let older = |held: &&MapLink| (link.z, &link.id) < (held.z, &held.id);
        match best.get(link.to_id.as_str()) {
            Some(held) if !older(held) => {}
            _ => {
                best.insert(&link.to_id, link);
            }
        }
    }
    let mut parents: Vec<MapParent> = best
        .into_iter()
        .map(|(id, link)| MapParent { id: id.to_string(), parent_id: link.from_id.clone(), link_id: link.id.clone() })
        .collect();
    parents.sort_by(|a, b| a.id.cmp(&b.id));
    parents
}

/// The colour for a new child of the centre card (R-WB-12). It takes the branch order without the
/// centre's colour, and returns the first colour no child uses yet. When every colour is taken, it
/// goes round by how many children there are.
#[uniffi::export]
pub fn board_branch_color(centre: String, used: Vec<String>) -> String {
    let order: Vec<&str> = BRANCH_ORDER.iter().copied().filter(|color| *color != centre).collect();
    if let Some(free) = order.iter().find(|color| !used.iter().any(|taken| taken == *color)) {
        return free.to_string();
    }
    order[used.len() % order.len()].to_string()
}

/// Each map card's look (R-WB-16). Zero steps up to a card with no parent is `Centre`, one or more is
/// `Branch`. A card whose way up runs into a loop is `Centre`. Cards
/// that no curve touches are left out. Returns one row per card, sorted by id.
#[uniffi::export]
pub fn board_map_looks(links: Vec<MapLink>) -> Vec<MapLook> {
    let parents: HashMap<String, String> =
        board_map_parents(links.clone()).into_iter().map(|row| (row.id, row.parent_id)).collect();
    let mut cards: Vec<&str> = links
        .iter()
        .filter(|link| link.shape == CURVE && link.from_id != link.to_id)
        .flat_map(|link| [link.from_id.as_str(), link.to_id.as_str()])
        .collect();
    cards.sort_unstable();
    cards.dedup();
    cards
        .into_iter()
        .map(|id| {
            let mut seen = HashSet::from([id]);
            let mut current = id;
            let mut steps = 0;
            let mut in_loop = false;
            while let Some(parent) = parents.get(current) {
                if !seen.insert(parent.as_str()) {
                    in_loop = true;
                    break;
                }
                current = parent;
                steps += 1;
            }
            let look = match steps {
                _ if in_loop => CardLook::Centre,
                0 => CardLook::Centre,
                _ => CardLook::Branch,
            };
            MapLook { id: id.to_string(), look }
        })
        .collect()
}

/// The strong fill and line tones for one fill colour (R-WB-16). White gives a grey pill and the
/// plain inks. Any other name fails like R-WB-03.
#[uniffi::export]
pub fn board_branch_tone(color: String) -> Result<BranchTone, CoreError> {
    let (fill, line_light, line_dark) = match color.as_str() {
        "yellow" => ("#8a6500", "#8a6500", "#ffd75e"),
        "peach" => ("#a8501a", "#a8501a", "#ffae73"),
        "pink" => ("#a8285e", "#a8285e", "#ff8fb8"),
        "green" => ("#267a3c", "#267a3c", "#66d487"),
        "blue" => ("#2160cc", "#2160cc", "#74abff"),
        "purple" => ("#7446c2", "#7446c2", "#bf9cff"),
        "white" => ("#55525c", "#1d1c21", "#ecebef"),
        _ => {
            return Err(CoreError::invalid(format!(
                "'{color}' is not a board colour. Use one of: {}.",
                FILLS.join(", ")
            )));
        }
    };
    Ok(BranchTone { fill: fill.into(), line_light: line_light.into(), line_dark: line_dark.into() })
}

/// The colours a map draws with on one board, each one stepped until it reads there (R-WB-16).
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BoardTones {
    /// Each fill colour's line tone, for curves, underlines and toggles. Keyed by colour name.
    pub lines: HashMap<String, String>,
    /// A plain card's words.
    pub words: String,
    /// The ring round a chosen plain card or pill.
    pub selection: String,
    /// The ring round items another writer changed, on every item.
    pub agent: String,
    /// The centre card's toggle.
    pub centre: String,
    /// The ring round a toggle that has keyboard focus.
    pub focus: String,
}

/// Lines, toggles and rings need 3 to 1 on the board. Words need 4.5 to 1.
const LINE_CONTRAST: f64 = 3.0;
const WORDS_CONTRAST: f64 = 4.5;

/// The map's colours on a board that can show any of `backdrop`, as "#rrggbb" (R-WB-16). A theme
/// tints the board, so Swift passes every colour the tint can make, grain included. Each tone keeps
/// its design colour when that already reads on every one of them. Otherwise it steps toward black
/// in light mode, or toward white in dark mode, until it clears its bar on all of them. An empty
/// backdrop means the plain board. A colour that is not "#rrggbb" fails.
#[uniffi::export]
pub fn board_tones(backdrop: Vec<String>, dark: bool) -> Result<BoardTones, CoreError> {
    let mut boards = backdrop.iter().map(|hex| rgb(hex)).collect::<Result<Vec<_>, _>>()?;
    if boards.is_empty() {
        boards.push(if dark { [0x3e, 0x3b, 0x42] } else { [0xda, 0xd6, 0xdf] });
    }
    let fit = |hex: &str, minimum: f64| -> String {
        let base = rgb(hex).unwrap_or([0, 0, 0]);
        to_hex(readable(base, &boards, dark, minimum))
    };
    let mut lines = HashMap::new();
    for color in FILLS {
        let tone = board_branch_tone((*color).to_string())?;
        lines.insert((*color).to_string(), fit(if dark { &tone.line_dark } else { &tone.line_light }, LINE_CONTRAST));
    }
    let pick = |light: &str, night: &str| if dark { night.to_string() } else { light.to_string() };
    Ok(BoardTones {
        lines,
        words: fit(&pick("#1d1c21", "#ecebef"), WORDS_CONTRAST),
        selection: fit(&pick("#0a5fd1", "#5ea2ff"), LINE_CONTRAST),
        agent: fit(&pick("#8a6500", "#ffd63b"), LINE_CONTRAST),
        centre: fit(&pick("#55525c", "#b8b5bf"), LINE_CONTRAST),
        focus: fit(&pick("#0a5fd1", "#2b72d6"), LINE_CONTRAST),
    })
}

/// Steps `base` toward black (light mode) or white (dark mode) in 2% steps, and returns the first
/// colour that clears `minimum` on every board. When that way never clears it, it tries the other
/// way. When neither does, it returns black or white, whichever reads best.
fn readable(base: [u8; 3], boards: &[[u8; 3]], dark: bool, minimum: f64) -> [u8; 3] {
    let worst = |color: [u8; 3]| boards.iter().map(|board| contrast_ratio(color, *board)).fold(f64::INFINITY, f64::min);
    let (first, second) = if dark { ([255; 3], [0; 3]) } else { ([0; 3], [255; 3]) };
    for toward in [first, second] {
        for step in 0..=50 {
            let color = mix(base, toward, f64::from(step) / 50.0);
            if worst(color) >= minimum {
                return color;
            }
        }
    }
    if worst(first) >= worst(second) { first } else { second }
}

fn mix(from: [u8; 3], to: [u8; 3], amount: f64) -> [u8; 3] {
    let channel = |at: usize| (f64::from(from[at]) + (f64::from(to[at]) - f64::from(from[at])) * amount).round() as u8;
    [channel(0), channel(1), channel(2)]
}

fn rgb(hex: &str) -> Result<[u8; 3], CoreError> {
    let bad = || CoreError::invalid(format!("'{hex}' is not a colour. Use #rrggbb."));
    let digits = hex.strip_prefix('#').filter(|digits| digits.len() == 6 && digits.is_ascii()).ok_or_else(bad)?;
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).map_err(|_| bad());
    Ok([channel(0)?, channel(2)?, channel(4)?])
}

fn to_hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

/// WCAG relative luminance of an sRGB colour.
fn relative_luminance(color: [u8; 3]) -> f64 {
    let channel = |value: u8| {
        let value = f64::from(value) / 255.0;
        if value <= 0.039_28 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(color[0]) + 0.7152 * channel(color[1]) + 0.0722 * channel(color[2])
}

/// WCAG contrast between two colours, from 1 to 21.
fn contrast_ratio(one: [u8; 3], two: [u8; 3]) -> f64 {
    let (one, two) = (relative_luminance(one), relative_luminance(two));
    (one.max(two) + 0.05) / (one.min(two) + 0.05)
}

/// Lays a mind map out (R-WB-13). A card with no parent keeps its place. Each column of children
/// starts 48 points right of its parent's right edge, with 12 points between cards, and is centred
/// on the parent. Each child gets a band as tall as its own subtree, so subtrees never overlap.
/// Children keep their top-to-bottom order by y, and a tie goes to the older curve. A collapsed
/// card's subtree is hidden, keeps its saved place and takes no room. Cards in a curve loop with no
/// card above them keep their places. Each card is placed at most once, so the layout always ends.
/// Any place past 100,000 fails the whole call. Returns one place per card, in the order given.
#[uniffi::export]
pub fn board_map_layout(cards: Vec<MapCard>, links: Vec<MapLink>) -> Result<Vec<MapPlace>, CoreError> {
    let index: HashMap<&str, usize> = cards.iter().enumerate().map(|(i, card)| (card.id.as_str(), i)).collect();
    let z_of: HashMap<&str, i64> = links.iter().map(|link| (link.id.as_str(), link.z)).collect();
    let mut parent: Vec<Option<usize>> = vec![None; cards.len()];
    let mut parent_link_z: Vec<i64> = vec![0; cards.len()];
    for row in board_map_parents(links.clone()) {
        if let (Some(&child), Some(&up)) = (index.get(row.id.as_str()), index.get(row.parent_id.as_str())) {
            parent[child] = Some(up);
            parent_link_z[child] = z_of.get(row.link_id.as_str()).copied().unwrap_or(0);
        }
    }
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); cards.len()];
    for (child, up) in parent.iter().enumerate() {
        if let Some(up) = up {
            children[*up].push(child);
        }
    }
    for list in &mut children {
        list.sort_by(|&a, &b| {
            (cards[a].y, parent_link_z[a], &cards[a].id).cmp(&(cards[b].y, parent_link_z[b], &cards[b].id))
        });
    }

    // Visit each tree from its top card, parents before children. Loop cards are never reached.
    let mut order: Vec<usize> = (0..cards.len()).filter(|&i| parent[i].is_none()).collect();
    let mut reached = vec![false; cards.len()];
    for &top in &order {
        reached[top] = true;
    }
    let mut next = 0;
    while next < order.len() {
        let card = order[next];
        next += 1;
        for &child in &children[card] {
            if !reached[child] {
                reached[child] = true;
                order.push(child);
            }
        }
    }

    // Bands and counts, children before parents.
    let mut band: Vec<i64> = cards.iter().map(|card| card.height).collect();
    let mut descendants = vec![0u32; cards.len()];
    for &card in order.iter().rev() {
        let below = &children[card];
        descendants[card] = below.iter().map(|&child| 1 + descendants[child]).sum();
        if !cards[card].collapsed && !below.is_empty() {
            band[card] = cards[card].height.max(column_height(below, &band));
        }
    }

    // Places, parents before children.
    let mut x: Vec<i64> = cards.iter().map(|card| card.x).collect();
    let mut y: Vec<i64> = cards.iter().map(|card| card.y).collect();
    let mut hidden = vec![false; cards.len()];
    for &card in &order {
        let below = &children[card];
        if hidden[card] || cards[card].collapsed {
            for &child in below {
                hidden[child] = true;
            }
            continue;
        }
        if below.is_empty() {
            continue;
        }
        let left = x[card] + cards[card].width + MAP_ACROSS;
        let mut top = y[card] + (cards[card].height - column_height(below, &band)).div_euclid(2);
        for &child in below {
            x[child] = left;
            y[child] = top + (band[child] - cards[child].height).div_euclid(2);
            if x[child].abs() > MAX_PLACE || y[child].abs() > MAX_PLACE {
                return Err(out_of_range());
            }
            top += band[child] + MAP_DOWN;
        }
    }

    Ok(cards
        .iter()
        .enumerate()
        .map(|(i, card)| MapPlace {
            id: card.id.clone(),
            x: x[i],
            y: y[i],
            parent_id: parent[i].map(|up| cards[up].id.clone()),
            children: children[i].iter().map(|&child| cards[child].id.clone()).collect(),
            descendants: descendants[i],
            hidden: hidden[i],
        })
        .collect())
}

/// The height of a column of children: their bands plus 12 points between each.
fn column_height(children: &[usize], band: &[i64]) -> i64 {
    let bands: i64 = children.iter().map(|&child| band[child]).sum();
    bands + MAP_DOWN * (children.len() as i64 - 1).max(0)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::model::TaskStatus;
    use crate::store::IN_MEMORY;

    fn store() -> Arc<ProjectStore> {
        ProjectStore::open(IN_MEMORY.into()).unwrap()
    }

    fn project(store: &ProjectStore, name: &str) -> String {
        store.create_project(name.into()).unwrap().id
    }

    fn note(text: &str, x: i64, y: i64) -> NewBoardItem {
        NewBoardItem {
            ref_name: None,
            kind: BoardItemKind::Note,
            x,
            y,
            width: 160,
            height: 120,
            text: text.into(),
            color: "yellow".into(),
            shape: String::new(),
            points: Vec::new(),
            from: None,
            to: None,
            collapsed: false,
        }
    }

    fn named(name: &str, item: NewBoardItem) -> NewBoardItem {
        NewBoardItem { ref_name: Some(name.into()), ..item }
    }

    fn arrow(from: &str, to: &str) -> NewBoardItem {
        NewBoardItem {
            kind: BoardItemKind::Arrow,
            width: 0,
            height: 0,
            color: "ink".into(),
            from: Some(from.into()),
            to: Some(to.into()),
            ..note("", 0, 0)
        }
    }

    fn section(title: &str) -> NewBoardItem {
        NewBoardItem { kind: BoardItemKind::Section, width: 800, height: 600, ..note(title, 0, 0) }
    }

    fn pen(points: usize) -> NewBoardItem {
        NewBoardItem {
            kind: BoardItemKind::Pen,
            width: 4_000,
            height: 24,
            color: "ink".into(),
            points: (0..points as i64).map(|i| BoardPoint { x: i % 4_001, y: i % 25 }).collect(),
            ..note("", 0, 0)
        }
    }

    fn change(item: &BoardItem) -> BoardItemChange {
        BoardItemChange { id: item.id.clone(), version: item.version, ..Default::default() }
    }

    fn texts(store: &ProjectStore, project_id: &str) -> Vec<String> {
        store.board_items(project_id.into()).unwrap().into_iter().map(|item| item.text).collect()
    }

    fn temp_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("openboard-test-{}", db::new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn is_invalid(result: Result<impl std::fmt::Debug, CoreError>, message: &str) {
        match result {
            Err(CoreError::InvalidInput { message: got }) => assert!(got.contains(message), "{got} vs {message}"),
            other => panic!("expected InvalidInput '{message}', got {other:?}"),
        }
    }

    // MARK: Storage and reading (OB-WB-1-BE)

    #[test]
    fn upgrading_an_upstream_store_adds_boards_and_keeps_everything() {
        let dir = temp_dir();
        let path = dir.join("store.sqlite").to_string_lossy().into_owned();
        {
            // A file written by upstream OpenBoard: Igor's steps only, no board tables.
            let connection = Connection::open(&path).unwrap();
            db::prepare(&connection).unwrap();
            connection
                .execute_batch(
                    "INSERT INTO project (id, name, sort_order, created_at, key) VALUES ('p1', 'Website Launch', 1, 1, 'WEB');
                     INSERT INTO lane VALUES ('l1', 'p1', 'To Do', 'todo', 1);
                     INSERT INTO task (id, project_id, lane_id, number, title, status, priority, sort_order, created_at)
                          VALUES ('t1', 'p1', 'l1', 1, 'Book venue', 'todo', 'none', 1, 1);",
                )
                .unwrap();
            let tables: i64 = connection
                .query_row("SELECT COUNT(*) FROM sqlite_master WHERE name IN ('board_item', 'fork_schema')", [], |r| {
                    r.get(0)
                })
                .unwrap();
            assert_eq!(tables, 0);
        }
        let store = ProjectStore::open(path.clone()).unwrap();
        assert_eq!(store.projects(false).unwrap()[0].name, "Website Launch");
        assert_eq!(store.tasks("p1".into()).unwrap()[0].title, "Book venue");
        assert!(store.board_items("p1".into()).unwrap().is_empty());
        assert_eq!(applied_steps(&store.connection()).unwrap(), STEPS.len());
        drop(store);
        // Opening again runs nothing twice.
        let store = ProjectStore::open(path).unwrap();
        store.add_board_items("p1".into(), vec![note("Send invites", 0, 0)]).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failed_board_step_changes_nothing() {
        let dir = temp_dir();
        let path = dir.join("store.sqlite").to_string_lossy().into_owned();
        {
            let connection = Connection::open(&path).unwrap();
            db::prepare(&connection).unwrap();
            connection
                .execute_batch(
                    "INSERT INTO project (id, name, sort_order, created_at, key) VALUES ('p1', 'Website Launch', 1, 1, 'WEB');
                     CREATE VIEW board_item AS SELECT id FROM project;",
                )
                .unwrap();
        }
        assert!(matches!(ProjectStore::open(path.clone()), Err(CoreError::Storage { .. })));
        let connection = Connection::open(&path).unwrap();
        assert_eq!(applied_steps(&connection).unwrap(), 0, "the counter must not move");
        let fork_table: Option<i64> = connection
            .query_row("SELECT 1 FROM sqlite_master WHERE name = 'fork_schema'", [], |r| r.get(0))
            .optional()
            .unwrap();
        assert_eq!(fork_table, None, "the whole step rolls back");
        let name: String = connection.query_row("SELECT name FROM project", [], |r| r.get(0)).unwrap();
        assert_eq!(name, "Website Launch");
        drop(connection);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_newer_board_schema_is_refused() {
        let dir = temp_dir();
        let path = dir.join("store.sqlite").to_string_lossy().into_owned();
        drop(ProjectStore::open(path.clone()).unwrap());
        Connection::open(&path)
            .unwrap()
            .execute("UPDATE fork_schema SET version = 3 WHERE name = 'whiteboard'", [])
            .unwrap();
        match ProjectStore::open(path) {
            Err(CoreError::Storage { message }) => {
                assert_eq!(message, "The data file was written by a newer OpenBoard (whiteboard schema 3).")
            }
            other => panic!("expected a newer-schema error, got {:?}", other.map(|_| ())),
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Fails the day an upstream merge adds a migration. Run the merge checklist in the architecture
    /// plan, then raise the number.
    #[test]
    fn upstream_schema_is_still_eight_steps() {
        let store = store();
        let version: i64 = store.connection().query_row("PRAGMA user_version", [], |row| row.get(0)).unwrap();
        assert_eq!(version, 8);
    }

    #[test]
    fn an_empty_board_reads_as_an_empty_list() {
        let store = store();
        let web = project(&store, "Website Launch");
        assert_eq!(store.board_items(web).unwrap(), Vec::new());
        assert!(matches!(store.board_items("missing".into()), Err(CoreError::NotFound { .. })));
    }

    #[test]
    fn items_read_back_to_front_with_sections_first() {
        let store = store();
        let web = project(&store, "Website Launch");
        store.add_board_items(web.clone(), vec![note("Book venue", 0, 0), section("Week 1")]).unwrap();
        store.add_board_items(web.clone(), vec![note("Send invites", 200, 0), section("Week 2")]).unwrap();
        assert_eq!(texts(&store, &web), ["Week 1", "Week 2", "Book venue", "Send invites"]);
        let items = store.board_items(web).unwrap();
        assert_eq!(items.iter().map(|item| item.z).collect::<Vec<_>>(), [0, 1, 0, 1]);
        let first = &items[2];
        assert_eq!(
            (first.kind, first.x, first.y, first.width, first.height, first.color.as_str(), first.version),
            (BoardItemKind::Note, 0, 0, 160, 120, "yellow", 1)
        );
    }

    #[test]
    fn deleting_a_project_deletes_its_board() {
        let store = store();
        let web = project(&store, "Website Launch");
        store
            .add_board_items(
                web.clone(),
                vec![named("a", note("Book venue", 0, 0)), named("b", note("Send invites", 300, 0)), arrow("a", "b")],
            )
            .unwrap();
        store.delete_project(web.clone()).unwrap();
        let left: i64 = store.connection().query_row("SELECT COUNT(*) FROM board_item", [], |r| r.get(0)).unwrap();
        assert_eq!(left, 0);
    }

    #[test]
    fn archiving_keeps_it() {
        let store = store();
        let web = project(&store, "Website Launch");
        store.add_board_items(web.clone(), vec![note("Book venue", 0, 0)]).unwrap();
        let before = store.board_items(web.clone()).unwrap();
        store.set_project_archived(web.clone(), true).unwrap();
        assert_eq!(store.board_items(web.clone()).unwrap(), before);
        store.set_project_archived(web.clone(), false).unwrap();
        assert_eq!(store.board_items(web).unwrap(), before);
    }

    #[test]
    fn boards_never_mix_projects() {
        let store = store();
        let web = project(&store, "Website Launch");
        let home = project(&store, "Home");
        store.add_board_items(web.clone(), vec![note("Book venue", 0, 0)]).unwrap();
        store.add_board_items(home.clone(), vec![note("Paint the hall", 0, 0)]).unwrap();
        assert_eq!(texts(&store, &web), ["Book venue"]);
        assert_eq!(texts(&store, &home), ["Paint the hall"]);
        // An arrow can't reach across to another board.
        let other = store.board_items(home).unwrap().remove(0).id;
        let mine = store.board_items(web.clone()).unwrap().remove(0).id;
        is_invalid(store.add_board_items(web, vec![arrow(&mine, &other)]), BAD_ARROW);
    }

    // MARK: Changes and the version check (OB-WB-2-BE)

    #[test]
    fn new_items_start_at_version_one() {
        let store = store();
        let web = project(&store, "Website Launch");
        let added = store.add_board_items(web.clone(), vec![note("Book venue", 10, 20)]).unwrap();
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].version, 1);
        assert!(!added[0].id.is_empty());
        assert_eq!(store.board_items(web).unwrap(), added);
    }

    #[test]
    fn a_change_saves_only_named_fields_and_raises_the_version() {
        let store = store();
        let web = project(&store, "Website Launch");
        let saved = store.add_board_items(web.clone(), vec![note("Book venue", 10, 20)]).unwrap().remove(0);
        let changed = store
            .update_board_items(vec![BoardItemChange {
                x: Some(300),
                text: Some("Book venue by Friday".into()),
                ..change(&saved)
            }])
            .unwrap()
            .remove(0);
        assert_eq!(changed, BoardItem { x: 300, text: "Book venue by Friday".into(), version: 2, ..saved });
        assert_eq!(store.board_items(web).unwrap(), vec![changed]);
    }

    #[test]
    fn a_stale_version_is_refused_with_the_current_one() {
        let store = store();
        let web = project(&store, "Website Launch");
        let saved = store.add_board_items(web.clone(), vec![note("Book venue", 0, 0)]).unwrap().remove(0);
        let first = BoardItemChange { text: Some("Book venue by Friday".into()), ..change(&saved) };
        store.update_board_items(vec![first.clone()]).unwrap();
        // The same change sent twice names an old version, so it is not doubled.
        match store.update_board_items(vec![first]) {
            Err(CoreError::Conflict { id, version }) => assert_eq!((id, version), (saved.id.clone(), 2)),
            other => panic!("expected a clash, got {other:?}"),
        }
        assert_eq!(texts(&store, &web), ["Book venue by Friday"]);
        // A missing item reads as missing, not as a clash.
        assert!(matches!(
            store.update_board_items(vec![BoardItemChange { id: "gone".into(), version: 1, ..Default::default() }]),
            Err(CoreError::NotFound { .. })
        ));
    }

    #[test]
    fn the_same_item_twice_in_one_batch_is_refused() {
        let store = store();
        let web = project(&store, "Website Launch");
        let saved = store.add_board_items(web.clone(), vec![note("Book venue", 0, 0)]).unwrap().remove(0);
        let result = store.update_board_items(vec![
            BoardItemChange { x: Some(5), ..change(&saved) },
            BoardItemChange { x: Some(9), ..change(&saved) },
        ]);
        assert!(matches!(result, Err(CoreError::Conflict { .. })));
        assert_eq!(store.board_items(web).unwrap(), vec![saved]);
    }

    #[test]
    fn removing_an_item_removes_its_arrows() {
        let store = store();
        let web = project(&store, "Website Launch");
        let added = store
            .add_board_items(
                web.clone(),
                vec![
                    named("venue", note("Book venue", 0, 0)),
                    named("invites", note("Send invites", 300, 0)),
                    named("menu", note("Pick the menu", 600, 0)),
                    arrow("venue", "invites"),
                    arrow("menu", "venue"),
                    arrow("invites", "menu"),
                ],
            )
            .unwrap();
        let removed = store.remove_board_items(vec![added[0].id.clone()]).unwrap();
        assert_eq!(removed, [added[0].id.clone(), added[3].id.clone(), added[4].id.clone()]);
        let left: Vec<String> = store.board_items(web).unwrap().into_iter().map(|item| item.id).collect();
        assert_eq!(left, [added[1].id.clone(), added[2].id.clone(), added[5].id.clone()]);
        // A missing id removes nothing at all.
        assert!(matches!(
            store.remove_board_items(vec![added[1].id.clone(), "gone".into()]),
            Err(CoreError::NotFound { .. })
        ));
        assert!(store.remove_board_items(Vec::new()).unwrap().is_empty());
    }

    #[test]
    fn removing_a_section_keeps_what_was_inside() {
        let store = store();
        let web = project(&store, "Website Launch");
        let added = store.add_board_items(web.clone(), vec![section("Week 1"), note("Book venue", 40, 60)]).unwrap();
        assert_eq!(store.remove_board_items(vec![added[0].id.clone()]).unwrap(), [added[0].id.clone()]);
        assert_eq!(texts(&store, &web), ["Book venue"]);
    }

    #[test]
    fn restacking_moves_one_item_and_raises_only_its_version() {
        let store = store();
        let web = project(&store, "Website Launch");
        let added = store
            .add_board_items(web.clone(), vec![note("A", 0, 0), note("B", 0, 0), note("C", 0, 0), section("S")])
            .unwrap();
        let board = store.restack_board_item(added[2].id.clone(), 1, 0).unwrap();
        assert_eq!(board.iter().map(|item| item.text.as_str()).collect::<Vec<_>>(), ["S", "C", "A", "B"]);
        assert_eq!(board.iter().map(|item| item.version).collect::<Vec<_>>(), [1, 2, 1, 1]);
        // A section stays behind, however high it is asked to go.
        let board = store.restack_board_item(added[3].id.clone(), 1, 99).unwrap();
        assert_eq!(board[0].text, "S");
        assert!(matches!(
            store.restack_board_item(added[2].id.clone(), 1, 0),
            Err(CoreError::Conflict { version: 2, .. })
        ));
    }

    /// One row per rule edge: the value at the limit works, one past it is refused.
    #[test]
    fn every_rule_edge_is_checked() {
        let store = store();
        let web = project(&store, "Website Launch");
        let base = || note("Book venue", 0, 0);
        let cases: Vec<(&str, NewBoardItem, Option<&str>)> = vec![
            ("x at -100,000", NewBoardItem { x: -100_000, ..base() }, None),
            ("x at 100,000", NewBoardItem { x: 100_000, ..base() }, None),
            ("x at -100,001", NewBoardItem { x: -100_001, ..base() }, Some(OUT_OF_RANGE)),
            ("y at 100,001", NewBoardItem { y: 100_001, ..base() }, Some(OUT_OF_RANGE)),
            ("width 24", NewBoardItem { width: 24, ..base() }, None),
            ("width 4,000", NewBoardItem { width: 4_000, ..base() }, None),
            ("width 23", NewBoardItem { width: 23, ..base() }, Some(BAD_SIZE)),
            ("width 4,001", NewBoardItem { width: 4_001, ..base() }, Some(BAD_SIZE)),
            ("width 0", NewBoardItem { width: 0, ..base() }, Some(BAD_SIZE)),
            ("height -1", NewBoardItem { height: -1, ..base() }, Some(BAD_SIZE)),
            ("section 20,000", NewBoardItem { width: 20_000, height: 20_000, ..section("Big") }, None),
            ("section 20,001", NewBoardItem { width: 20_001, ..section("Big") }, Some(BAD_SECTION_SIZE)),
            ("section 23", NewBoardItem { height: 23, ..section("Small") }, Some(BAD_SECTION_SIZE)),
            ("4,000 characters", NewBoardItem { text: "a".repeat(4_000), ..base() }, None),
            ("4,001 characters", NewBoardItem { text: "a".repeat(4_001), ..base() }, Some(TEXT_TOO_LONG)),
            // Each emoji here is one code point but four bytes: the count is by code point.
            ("4,000 emoji", NewBoardItem { text: "🎉".repeat(4_000), ..base() }, None),
            ("4,001 emoji", NewBoardItem { text: "🎉".repeat(4_001), ..base() }, Some(TEXT_TOO_LONG)),
            // A flag is two code points, so 2,001 flags are 4,002 characters.
            ("2,000 flags", NewBoardItem { text: "🇳🇬".repeat(2_000), ..base() }, None),
            ("2,001 flags", NewBoardItem { text: "🇳🇬".repeat(2_001), ..base() }, Some(TEXT_TOO_LONG)),
            ("empty words", NewBoardItem { text: String::new(), ..base() }, None),
            ("line breaks and spaces", NewBoardItem { text: "  Book venue\nSend invites  ".into(), ..base() }, None),
            ("title of 80", section(&"T".repeat(80)), None),
            ("title of 81", section(&"T".repeat(81)), Some(NAME_TOO_LONG)),
            ("title with a line break", section("Week\n1"), Some("line breaks")),
            (
                "colour orange",
                NewBoardItem { color: "orange".into(), ..base() },
                Some("'orange' is not a board colour"),
            ),
            ("ink on a note", NewBoardItem { color: "ink".into(), ..base() }, Some("Use one of: yellow, peach")),
            (
                "fill on text",
                NewBoardItem { kind: BoardItemKind::Text, color: "peach".into(), ..base() },
                Some("Use one of: ink, black"),
            ),
            (
                "formatted black text",
                NewBoardItem { kind: BoardItemKind::Text, color: "black".into(), shape: "serif:32".into(), ..base() },
                None,
            ),
            (
                "invalid font size",
                NewBoardItem { kind: BoardItemKind::Text, color: "ink".into(), shape: "serif:900".into(), ..base() },
                Some("Invalid drawing style"),
            ),
            ("thick pen", NewBoardItem { shape: "thick".into(), ..pen(2) }, None),
            ("shape circle", NewBoardItem { kind: BoardItemKind::Shape, shape: "circle".into(), ..base() }, None),
            (
                "shape star",
                NewBoardItem { kind: BoardItemKind::Shape, shape: "star".into(), ..base() },
                Some("'star' is not a shape"),
            ),
            ("shape on a note", NewBoardItem { shape: "box".into(), ..base() }, Some("Only shapes")),
            ("pen of 2 points", pen(2), None),
            ("pen of 4,000 points", pen(4_000), None),
            ("pen of 1 point", pen(1), Some(BAD_POINTS)),
            ("pen of 4,001 points", pen(4_001), Some(BAD_POINTS)),
            (
                "pen point outside",
                NewBoardItem { points: vec![BoardPoint { x: 0, y: 0 }, BoardPoint { x: 4_001, y: 0 }], ..pen(2) },
                Some("inside"),
            ),
            (
                "points on a note",
                NewBoardItem { points: vec![BoardPoint { x: 0, y: 0 }; 2], ..base() },
                Some("Only pen lines"),
            ),
            ("words on a pen line", NewBoardItem { text: "hi".into(), ..pen(2) }, Some("no words")),
        ];
        for (name, item, refused) in cases {
            let before = store.board_items(web.clone()).unwrap().len();
            let result = store.add_board_items(web.clone(), vec![item]);
            match refused {
                None => assert!(result.is_ok(), "{name}: {result:?}"),
                Some(message) => {
                    match &result {
                        Err(CoreError::InvalidInput { message: got }) => {
                            assert!(got.contains(message), "{name}: {got}")
                        }
                        other => panic!("{name}: expected a refusal, got {other:?}"),
                    }
                    assert_eq!(store.board_items(web.clone()).unwrap().len(), before, "{name} saved something");
                }
            }
        }
        // The same rules guard changes.
        let saved = store.add_board_items(web.clone(), vec![base()]).unwrap().remove(0);
        is_invalid(store.update_board_items(vec![BoardItemChange { width: Some(4_001), ..change(&saved) }]), BAD_SIZE);
        is_invalid(
            store.update_board_items(vec![BoardItemChange { color: Some("ink".into()), ..change(&saved) }]),
            "not a board colour",
        );
        assert_eq!(store.board_items(web).unwrap().last().unwrap(), &saved);
    }

    #[test]
    fn the_801st_item_is_refused() {
        let store = store();
        let web = project(&store, "Website Launch");
        let batch = |count: usize| (0..count).map(|i| note(&format!("Idea {i}"), 0, 0)).collect::<Vec<_>>();
        store.add_board_items(web.clone(), batch(799)).unwrap();
        // 799 + 2 is refused whole, as brainstorm's note and arrow would be.
        is_invalid(store.add_board_items(web.clone(), batch(2)), BOARD_FULL);
        assert_eq!(store.board_items(web.clone()).unwrap().len(), 799);
        store.add_board_items(web.clone(), batch(1)).unwrap();
        is_invalid(store.add_board_items(web.clone(), batch(1)), BOARD_FULL);
        assert_eq!(store.board_items(web).unwrap().len(), 800);
    }

    #[test]
    fn a_board_holds_at_most_200000_pen_points() {
        let store = store();
        let web = project(&store, "Website Launch");
        store.add_board_items(web.clone(), (0..49).map(|_| pen(4_000)).collect()).unwrap();
        let long = store.add_board_items(web.clone(), vec![pen(3_998)]).unwrap().remove(0);
        // 199,998 plus 2 is exactly the cap, so it fits. Two more do not.
        let short = store.add_board_items(web.clone(), vec![pen(2)]).unwrap().remove(0);
        assert_eq!(pen_points(&store.connection(), &web).unwrap(), 200_000);
        is_invalid(store.add_board_items(web.clone(), vec![pen(2)]), TOO_MANY_PEN_POINTS);
        // Growing a line past the cap is refused. Shrinking is fine.
        let grow = vec![BoardPoint { x: 0, y: 0 }, BoardPoint { x: 5, y: 5 }, BoardPoint { x: 9, y: 9 }];
        is_invalid(
            store.update_board_items(vec![BoardItemChange { points: Some(grow), ..change(&short) }]),
            TOO_MANY_PEN_POINTS,
        );
        let shrink = vec![BoardPoint { x: 0, y: 0 }, BoardPoint { x: 10, y: 10 }];
        store.update_board_items(vec![BoardItemChange { points: Some(shrink), ..change(&long) }]).unwrap();
        store.add_board_items(web, vec![pen(2)]).unwrap();
    }

    #[test]
    fn one_bad_item_saves_nothing_in_a_batch() {
        let store = store();
        let web = project(&store, "Website Launch");
        let saved =
            store.add_board_items(web.clone(), vec![note("Book venue", 0, 0), note("Send invites", 0, 0)]).unwrap();
        is_invalid(
            store
                .add_board_items(web.clone(), vec![note("Fine", 0, 0), NewBoardItem { width: 3, ..note("Bad", 0, 0) }]),
            BAD_SIZE,
        );
        let moves = vec![
            BoardItemChange { x: Some(500), ..change(&saved[0]) },
            BoardItemChange { x: Some(100_001), ..change(&saved[1]) },
        ];
        is_invalid(store.update_board_items(moves), OUT_OF_RANGE);
        assert_eq!(store.board_items(web).unwrap(), saved);
    }

    #[test]
    fn arrows_must_join_two_items_on_one_board() {
        let store = store();
        let web = project(&store, "Website Launch");
        let saved = store
            .add_board_items(
                web.clone(),
                vec![named("a", note("Book venue", 0, 0)), named("b", note("Send invites", 300, 0))],
            )
            .unwrap();
        let (a, b) = (saved[0].id.clone(), saved[1].id.clone());
        let joined =
            store.add_board_items(web.clone(), vec![NewBoardItem { text: "then".into(), ..arrow(&a, &b) }]).unwrap();
        assert_eq!((joined[0].from_id.as_deref(), joined[0].to_id.as_deref()), (Some(a.as_str()), Some(b.as_str())));
        is_invalid(store.add_board_items(web.clone(), vec![arrow(&a, &a)]), BAD_ARROW);
        is_invalid(store.add_board_items(web.clone(), vec![arrow(&a, &joined[0].id)]), BAD_ARROW);
        is_invalid(store.add_board_items(web.clone(), vec![arrow(&a, "nowhere")]), BAD_ARROW);
        is_invalid(store.add_board_items(web.clone(), vec![NewBoardItem { to: None, ..arrow(&a, &b) }]), BAD_ARROW);
        is_invalid(
            store.add_board_items(web.clone(), vec![NewBoardItem { x: 5, ..arrow(&a, &b) }]),
            "no place or size",
        );
        is_invalid(
            store.add_board_items(web.clone(), vec![NewBoardItem { from: Some(a.clone()), ..note("x", 0, 0) }]),
            "Only arrows",
        );
        is_invalid(
            store.add_board_items(web.clone(), vec![named("c", note("x", 0, 0)), named("c", note("y", 0, 0))]),
            "used twice",
        );
        // An end removed between read and write is refused.
        store.remove_board_items(vec![b.clone()]).unwrap();
        is_invalid(store.add_board_items(web.clone(), vec![arrow(&a, &b)]), BAD_ARROW);
        assert_eq!(store.board_items(web).unwrap().len(), 1);
    }

    #[test]
    fn colours_and_shapes_get_defaults() {
        let store = store();
        let web = project(&store, "Website Launch");
        let added = store
            .add_board_items(
                web,
                vec![
                    NewBoardItem { color: String::new(), ..note("Book venue", 0, 0) },
                    NewBoardItem { kind: BoardItemKind::Shape, color: String::new(), ..note("Venue", 0, 0) },
                    NewBoardItem { kind: BoardItemKind::Text, color: String::new(), ..note("Words", 0, 0) },
                ],
            )
            .unwrap();
        let picked: Vec<(&str, &str)> = added.iter().map(|item| (item.color.as_str(), item.shape.as_str())).collect();
        assert_eq!(picked, [("yellow", ""), ("yellow", "box"), ("ink", "")]);
    }

    #[test]
    fn two_writers_on_one_file_clash_cleanly() {
        let dir = temp_dir();
        let path = dir.join("store.sqlite").to_string_lossy().into_owned();
        let app = ProjectStore::open(path.clone()).unwrap();
        let web = project(&app, "Website Launch");
        let saved = app.add_board_items(web.clone(), vec![note("Book venue", 0, 0)]).unwrap().remove(0);
        let agent = ProjectStore::open(path).unwrap();
        let seen = app.data_version().unwrap();
        agent
            .update_board_items(vec![BoardItemChange { text: Some("Book venue by Friday".into()), ..change(&saved) }])
            .unwrap();
        assert_ne!(app.data_version().unwrap(), seen, "the app must notice the agent's write");
        let dragged = BoardItemChange { x: Some(400), ..change(&saved) };
        assert!(matches!(app.update_board_items(vec![dragged]), Err(CoreError::Conflict { version: 2, .. })));
        let now = app.board_items(web).unwrap().remove(0);
        assert_eq!((now.text.as_str(), now.x, now.version), ("Book venue by Friday", 0, 2));
        drop((app, agent));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn tasks_are_untouched_by_board_changes() {
        let store = store();
        let web = store.create_project("Website Launch".into()).unwrap();
        let lane = store.lanes(web.id.clone()).unwrap().into_iter().find(|l| l.status == TaskStatus::Todo).unwrap();
        let task = store.create_task(lane.id, "Book venue".into(), true).unwrap();
        let saved = store.add_board_items(web.id.clone(), vec![note("Book venue", 0, 0)]).unwrap();
        store.remove_board_items(vec![saved[0].id.clone()]).unwrap();
        assert_eq!(store.tasks(web.id).unwrap(), vec![task]);
    }

    // MARK: Layout helpers (R-WB-09)

    fn boxed(id: &str, x: i64, y: i64) -> BoardBox {
        BoardBox { id: id.into(), x, y, width: 160, height: 120 }
    }

    // MARK: Mind map (OB-WB-12-FE)

    fn card(id: &str, x: i64, y: i64, width: i64, height: i64) -> MapCard {
        MapCard { id: id.into(), x, y, width, height, collapsed: false }
    }

    fn curve(id: &str, from: &str, to: &str, z: i64) -> MapLink {
        MapLink { id: id.into(), from_id: from.into(), to_id: to.into(), shape: CURVE.into(), z }
    }

    fn places(cards: Vec<MapCard>, links: Vec<MapLink>) -> HashMap<String, MapPlace> {
        board_map_layout(cards, links).unwrap().into_iter().map(|place| (place.id.clone(), place)).collect()
    }

    fn spot(places: &HashMap<String, MapPlace>, id: &str) -> (i64, i64) {
        (places[id].x, places[id].y)
    }

    #[test]
    fn a_first_child_sits_48_right_and_level() {
        let laid = places(
            vec![card("root", 0, 0, 160, 120), card("new", 999, 999, 120, 40)],
            vec![curve("l1", "root", "new", 1)],
        );
        // 0 + 160 + 48 across. Down: 0 + (120 - 40) / 2, so the child's middle meets the parent's.
        assert_eq!(spot(&laid, "new"), (208, 40));
        assert_eq!(laid["new"].parent_id.as_deref(), Some("root"));
        assert_eq!(laid["root"].children, vec!["new".to_string()]);
    }

    #[test]
    fn children_sit_12_apart_centred_on_the_parent() {
        let laid = places(
            vec![
                card("root", 0, 0, 160, 120),
                card("a", 0, 0, 120, 40),
                card("b", 0, 1, 120, 40),
                card("c", 0, 2, 120, 40),
            ],
            vec![curve("l1", "root", "a", 1), curve("l2", "root", "b", 2), curve("l3", "root", "c", 3)],
        );
        // The column is 3 x 40 + 2 x 12 = 144 tall. Its top is (120 - 144) / 2 = -12.
        assert_eq!(spot(&laid, "a"), (208, -12));
        assert_eq!(spot(&laid, "b"), (208, 40));
        assert_eq!(spot(&laid, "c"), (208, 92));
        assert_eq!(laid["root"].children, vec!["a".to_string(), "b".into(), "c".into()]);
        assert_eq!(laid["root"].descendants, 3);
    }

    #[test]
    fn children_keep_their_order_and_a_tie_goes_to_the_older_curve() {
        let laid = places(
            vec![
                card("root", 0, 0, 160, 40),
                card("late", 0, 50, 120, 40),
                card("old", 0, 50, 120, 40),
                card("top", 0, -400, 120, 40),
            ],
            vec![curve("l1", "root", "late", 9), curve("l2", "root", "old", 2), curve("l3", "root", "top", 5)],
        );
        assert_eq!(laid["root"].children, vec!["top".to_string(), "old".into(), "late".into()]);
    }

    #[test]
    fn a_growing_card_moves_the_rest_of_the_map() {
        let links = vec![curve("l1", "root", "a", 1), curve("l2", "root", "b", 2), curve("l3", "root", "c", 3)];
        let laid = places(
            vec![
                card("root", 0, 0, 160, 120),
                card("a", 0, 0, 120, 40),
                card("b", 0, 1, 120, 80),
                card("c", 0, 2, 120, 40),
            ],
            links,
        );
        // 40 + 80 + 40 + 24 = 184 tall, so the top is (120 - 184) / 2 = -32.
        assert_eq!(spot(&laid, "a"), (208, -32));
        assert_eq!(spot(&laid, "b"), (208, 20));
        assert_eq!(spot(&laid, "c"), (208, 112));
    }

    fn two_branches(collapsed: bool) -> (Vec<MapCard>, Vec<MapLink>) {
        let mut a = card("a", 0, 0, 120, 40);
        a.collapsed = collapsed;
        let cards = vec![
            card("root", 0, 0, 160, 40),
            a,
            card("b", 0, 10, 120, 40),
            card("a1", 0, 0, 120, 40),
            card("a2", 0, 1, 120, 40),
            card("a3", 0, 2, 120, 40),
        ];
        let links = vec![
            curve("l1", "root", "a", 1),
            curve("l2", "root", "b", 2),
            curve("l3", "a", "a1", 3),
            curve("l4", "a", "a2", 4),
            curve("l5", "a", "a3", 5),
        ];
        (cards, links)
    }

    #[test]
    fn subtrees_take_their_own_height_and_never_overlap() {
        let (cards, links) = two_branches(false);
        let laid = places(cards, links);
        // a's band is 3 x 40 + 24 = 144. The column is 144 + 12 + 40 = 196, from (40 - 196) / 2 = -78.
        assert_eq!(spot(&laid, "a"), (208, -26));
        assert_eq!(spot(&laid, "b"), (208, 78));
        // a's own children: 208 + 120 + 48 across, from -26 + (40 - 144) / 2 = -78 down.
        assert_eq!(spot(&laid, "a1"), (376, -78));
        assert_eq!(spot(&laid, "a2"), (376, -26));
        assert_eq!(spot(&laid, "a3"), (376, 26));
        // The lowest card of a's subtree ends 12 above b.
        assert_eq!(laid["a3"].y + 40 + 12, laid["b"].y);
        assert_eq!(laid["root"].descendants, 5);
    }

    #[test]
    fn a_collapsed_subtree_is_hidden_and_takes_no_room() {
        let (cards, links) = two_branches(true);
        let laid = places(cards, links);
        // a takes only its own 40, so the column is 40 + 12 + 40 = 92, from (40 - 92) / 2 = -26.
        assert_eq!(spot(&laid, "a"), (208, -26));
        assert_eq!(spot(&laid, "b"), (208, 26));
        for hidden in ["a1", "a2", "a3"] {
            assert!(laid[hidden].hidden);
        }
        // Hidden cards keep their saved places.
        assert_eq!(spot(&laid, "a2"), (0, 1));
        assert!(!laid["a"].hidden && !laid["b"].hidden);
        assert_eq!(laid["a"].descendants, 3);
    }

    #[test]
    fn the_centre_card_never_moves() {
        let laid =
            places(vec![card("root", 500, -300, 200, 90), card("a", 0, 0, 120, 40)], vec![curve("l1", "root", "a", 1)]);
        assert_eq!(spot(&laid, "root"), (500, -300));
        assert_eq!(laid["root"].parent_id, None);
    }

    #[test]
    fn a_curve_loop_is_left_in_place() {
        let laid = places(
            vec![card("a", 10, 20, 120, 40), card("b", 30, 40, 120, 40), card("c", 50, 60, 120, 40)],
            vec![curve("l1", "a", "b", 1), curve("l2", "b", "a", 2), curve("l3", "b", "c", 3)],
        );
        assert_eq!(spot(&laid, "a"), (10, 20));
        assert_eq!(spot(&laid, "b"), (30, 40));
        assert_eq!(spot(&laid, "c"), (50, 60));
    }

    #[test]
    fn a_layout_past_the_edge_is_refused() {
        let links = vec![curve("l1", "root", "a", 1)];
        is_invalid(
            board_map_layout(vec![card("root", 99_800, 0, 160, 40), card("a", 0, 0, 120, 40)], links.clone()),
            OUT_OF_RANGE,
        );
        is_invalid(
            board_map_layout(vec![card("root", 0, -100_000, 160, 40), card("a", 0, 0, 120, 200)], links.clone()),
            OUT_OF_RANGE,
        );
        // Exactly at the edge is still allowed: 99,792 + 160 + 48 = 100,000.
        let laid = places(vec![card("root", 99_792, 0, 160, 40), card("a", 0, 0, 120, 40)], links);
        assert_eq!(spot(&laid, "a"), (100_000, 0));
    }

    #[test]
    fn the_older_curve_is_the_parent() {
        let parents = board_map_parents(vec![curve("l1", "a", "c", 5), curve("l2", "b", "c", 9)]);
        assert_eq!(parents, vec![MapParent { id: "c".into(), parent_id: "a".into(), link_id: "l1".into() }]);
        // Send to Back on the second curve makes it the older one.
        let parents = board_map_parents(vec![curve("l1", "a", "c", 5), curve("l2", "b", "c", 1)]);
        assert_eq!(parents[0].parent_id, "b");
    }

    #[test]
    fn straight_arrows_make_no_parent() {
        let straight = MapLink { shape: String::new(), ..curve("l1", "a", "b", 1) };
        assert!(board_map_parents(vec![straight.clone()]).is_empty());
        assert!(board_map_looks(vec![straight]).is_empty());
    }

    #[test]
    fn branch_colours_skip_the_centre_and_go_round() {
        let pick = |centre: &str, used: &[&str]| {
            board_branch_color(centre.into(), used.iter().map(|color| color.to_string()).collect())
        };
        assert_eq!(pick("yellow", &[]), "peach");
        assert_eq!(pick("yellow", &["peach"]), "pink");
        assert_eq!(pick("yellow", &["peach", "pink"]), "green");
        // A recoloured child frees its old colour.
        assert_eq!(pick("yellow", &["pink", "green"]), "peach");
        assert_eq!(pick("white", &[]), "yellow");
        // All five used: go round by count, 5 % 5 = 0, then 6 % 5 = 1.
        let five = ["peach", "pink", "green", "blue", "purple"];
        assert_eq!(pick("yellow", &five), "peach");
        assert_eq!(pick("yellow", &[&five[..], &["peach"]].concat()), "pink");
    }

    fn looks(links: Vec<MapLink>) -> HashMap<String, CardLook> {
        board_map_looks(links).into_iter().map(|row| (row.id, row.look)).collect()
    }

    #[test]
    fn board_map_looks_follow_the_place_in_the_tree() {
        let got = looks(vec![
            curve("l1", "keyhub", "frontend", 1),
            curve("l2", "frontend", "auth", 2),
            curve("l3", "auth", "tokens", 3),
            MapLink { shape: String::new(), ..curve("l4", "keyhub", "loose", 4) },
        ]);
        assert_eq!(got["keyhub"], CardLook::Centre);
        assert_eq!(got["frontend"], CardLook::Branch);
        assert_eq!(got["auth"], CardLook::Branch);
        assert_eq!(got["tokens"], CardLook::Branch);
        assert!(!got.contains_key("loose"), "cards no curve touches are left out");
    }

    #[test]
    fn board_map_looks_shift_up_when_a_centre_card_goes() {
        // Removing "keyhub" removes its curves too, so its child becomes a centre card.
        let got = looks(vec![curve("l2", "frontend", "auth", 2), curve("l3", "auth", "tokens", 3)]);
        assert_eq!(got["frontend"], CardLook::Centre);
        assert_eq!(got["auth"], CardLook::Branch);
        assert_eq!(got["tokens"], CardLook::Branch);
    }

    #[test]
    fn board_map_looks_treat_a_loop_as_centre_cards() {
        let got = looks(vec![curve("l1", "a", "b", 1), curve("l2", "b", "a", 2)]);
        assert_eq!(got["a"], CardLook::Centre);
        assert_eq!(got["b"], CardLook::Centre);
    }

    fn luminance(hex: &str) -> f64 {
        let channel = |at: usize| {
            let value = f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap()) / 255.0;
            if value <= 0.039_28 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
    }

    fn contrast(a: &str, b: &str) -> f64 {
        let (one, two) = (luminance(a), luminance(b));
        (one.max(two) + 0.05) / (one.min(two) + 0.05)
    }

    #[test]
    fn board_branch_tone_keeps_words_and_lines_readable() {
        for color in FILLS {
            let tone = board_branch_tone(color.to_string()).unwrap();
            assert!(contrast("#ffffff", &tone.fill) >= 4.5, "white words on {color}");
            assert!(contrast(&tone.line_light, "#dad6df") >= 3.0, "{color} line on the light board");
            assert!(contrast(&tone.line_dark, "#3e3b42") >= 3.0, "{color} line on the dark board");
        }
        // Plain card words keep 4.5 to 1 on both boards.
        assert!(contrast("#1d1c21", "#dad6df") >= 4.5);
        assert!(contrast("#ecebef", "#3e3b42") >= 4.5);
        let green = board_branch_tone("green".into()).unwrap();
        assert_eq!((green.fill.as_str(), green.line_dark.as_str()), ("#267a3c", "#66d487"));
        let white = board_branch_tone("white".into()).unwrap();
        assert_eq!(
            (white.fill.as_str(), white.line_light.as_str(), white.line_dark.as_str()),
            ("#55525c", "#1d1c21", "#ecebef")
        );
    }

    /// Every tone in `tones` against every board in `boards`.
    fn every_tone_reads(tones: &BoardTones, boards: &[&str]) {
        for board in boards {
            for (color, line) in &tones.lines {
                assert!(contrast(line, board) >= 3.0, "{color} line {line} on {board}");
            }
            for (name, ring) in [
                ("selection", &tones.selection),
                ("agent", &tones.agent),
                ("centre", &tones.centre),
                ("focus", &tones.focus),
            ] {
                assert!(contrast(ring, board) >= 3.0, "{name} ring {ring} on {board}");
            }
            assert!(contrast(&tones.words, board) >= 4.5, "words {} on {board}", tones.words);
        }
    }

    #[test]
    fn board_tones_keep_the_design_colours_on_the_plain_board() {
        let light = board_tones(vec![], false).unwrap();
        assert_eq!(light.lines["peach"], "#a8501a");
        assert_eq!(light.lines["green"], "#267a3c");
        assert_eq!(light.lines["white"], "#1d1c21");
        assert_eq!(
            (light.words.as_str(), light.selection.as_str(), light.agent.as_str(), light.centre.as_str()),
            ("#1d1c21", "#0a5fd1", "#8a6500", "#55525c")
        );
        assert_eq!(light.focus, "#0a5fd1");
        let dark = board_tones(vec![], true).unwrap();
        assert_eq!(dark.lines["blue"], "#74abff");
        assert_eq!(
            (dark.words.as_str(), dark.selection.as_str(), dark.agent.as_str(), dark.centre.as_str()),
            ("#ecebef", "#5ea2ff", "#ffd63b", "#b8b5bf")
        );
        // The brief's dark focus blue #2b72d6 reads only 2.3 to 1 on the dark board, so it steps lighter.
        assert_ne!(dark.focus, "#2b72d6");
        every_tone_reads(&light, &["#dad6df"]);
        every_tone_reads(&dark, &["#3e3b42"]);
    }

    #[test]
    fn board_tones_step_darker_on_a_dark_theme_wash() {
        // Shield round 5: a near-black theme at full strength made the light board #bfbfc0.
        let tones = board_tones(vec!["#bfbfc0".into()], false).unwrap();
        every_tone_reads(&tones, &["#bfbfc0"]);
        // The yellow line darkens but stays a colour, not black.
        assert_ne!(tones.lines["yellow"], "#8a6500");
        assert_ne!(tones.lines["yellow"], "#000000");
        assert_ne!(tones.agent, "#8a6500");
    }

    #[test]
    fn board_tones_step_lighter_on_a_light_theme_wash() {
        // Shield round 5: a white and yellow theme made the dark board #545452.
        let tones = board_tones(vec!["#545452".into()], true).unwrap();
        every_tone_reads(&tones, &["#545452"]);
        assert_ne!(tones.selection, "#5ea2ff");
    }

    #[test]
    fn board_tones_read_on_every_extreme_board() {
        // Every grey from black to white, alone, in both modes, and the gradient corners a theme
        // can reach together.
        for dark in [false, true] {
            for level in (0..=255).step_by(5) {
                let board = format!("#{level:02x}{level:02x}{level:02x}");
                let tones = board_tones(vec![board.clone()], dark).unwrap();
                every_tone_reads(&tones, &[board.as_str()]);
            }
        }
        let corners = ["#ffffff", "#c8c8c9", "#b4b4b6", "#1a237e", "#ffeb3b", "#000000"];
        for dark in [false, true] {
            for (one, two) in [(0, 1), (1, 2), (0, 2), (4, 1)] {
                let boards = [corners[one], corners[two]];
                let tones = board_tones(boards.iter().map(|hex| (*hex).to_string()).collect(), dark).unwrap();
                every_tone_reads(&tones, &boards);
            }
        }
    }

    #[test]
    fn board_tones_refuse_a_bad_colour() {
        is_invalid(board_tones(vec!["teal".into()], false), "is not a colour");
        is_invalid(board_tones(vec!["#12345".into()], false), "is not a colour");
        is_invalid(board_tones(vec!["#gg0000".into()], true), "is not a colour");
    }

    #[test]
    fn board_branch_tone_refuses_an_unknown_colour() {
        is_invalid(board_branch_tone("teal".into()), "is not a board colour");
        is_invalid(board_branch_tone("ink".into()), "is not a board colour");
    }

    #[test]
    fn arrows_take_no_shape_or_a_curve() {
        let store = store();
        let web = project(&store, "Website Launch");
        let base = || vec![named("a", note("Keyhub", 0, 0)), named("b", note("Backend", 300, 0))];
        let mut items = base();
        items.push(arrow("a", "b"));
        let straight = store.add_board_items(web.clone(), items).unwrap();
        assert_eq!(straight[2].shape, "");
        let mut items = base();
        items.push(NewBoardItem { shape: CURVE.into(), ..arrow("a", "b") });
        let curved = store.add_board_items(web.clone(), items).unwrap();
        assert_eq!(curved[2].shape, "curve");
        let mut items = base();
        items.push(NewBoardItem { shape: "box".into(), ..arrow("a", "b") });
        is_invalid(store.add_board_items(web.clone(), items), BAD_ARROW_SHAPE);
        // Updates pass the same check, and a curve can turn straight again.
        let line = &curved[2];
        is_invalid(
            store.update_board_items(vec![BoardItemChange { shape: Some("zigzag".into()), ..change(line) }]),
            BAD_ARROW_SHAPE,
        );
        let saved =
            store.update_board_items(vec![BoardItemChange { shape: Some(String::new()), ..change(line) }]).unwrap();
        assert_eq!(saved[0].shape, "");
        // Notes still refuse every shape, curve included.
        is_invalid(
            store.add_board_items(web, vec![NewBoardItem { shape: CURVE.into(), ..note("x", 0, 0) }]),
            "Only shapes take a shape type.",
        );
    }

    #[test]
    fn only_notes_can_be_collapsed() {
        let store = store();
        let web = project(&store, "Website Launch");
        is_invalid(
            store.add_board_items(web.clone(), vec![NewBoardItem { collapsed: true, ..section("Ideas") }]),
            BAD_COLLAPSE,
        );
        let saved = store
            .add_board_items(
                web.clone(),
                vec![named("a", note("a", 0, 0)), named("b", note("b", 300, 0)), arrow("a", "b")],
            )
            .unwrap();
        is_invalid(
            store.update_board_items(vec![BoardItemChange { collapsed: Some(true), ..change(&saved[2]) }]),
            BAD_COLLAPSE,
        );
        let folded = store
            .add_board_items(web.clone(), vec![NewBoardItem { collapsed: true, ..note("Frontend", 0, 0) }])
            .unwrap();
        assert!(folded[0].collapsed);
        assert_eq!(store.board_items(web).unwrap().len(), 4);
    }

    #[test]
    fn collapsed_is_saved_and_raises_the_version() {
        let store = store();
        let web = project(&store, "Website Launch");
        let saved = store.add_board_items(web.clone(), vec![note("Frontend", 0, 0)]).unwrap();
        assert!(!saved[0].collapsed);
        let folded = store
            .update_board_items(vec![BoardItemChange { collapsed: Some(true), x: Some(40), ..change(&saved[0]) }])
            .unwrap();
        assert!(folded[0].collapsed);
        assert_eq!((folded[0].version, folded[0].x), (2, 40));
        assert!(store.board_items(web.clone()).unwrap()[0].collapsed);
        // A change that does not name collapsed keeps it.
        let moved = store.update_board_items(vec![BoardItemChange { y: Some(9), ..change(&folded[0]) }]).unwrap();
        assert!(moved[0].collapsed);
        let open =
            store.update_board_items(vec![BoardItemChange { collapsed: Some(false), ..change(&moved[0]) }]).unwrap();
        assert!(!open[0].collapsed);
        assert_eq!(open[0].version, 4);
    }

    #[test]
    fn step_two_adds_collapsed_to_an_old_board() {
        let dir = temp_dir();
        let path = dir.join("store.sqlite").to_string_lossy().into_owned();
        {
            // A file from before step 2: board items, but no collapsed column.
            let connection = Connection::open(&path).unwrap();
            db::prepare(&connection).unwrap();
            create_board_items(&connection).unwrap();
            connection
                .execute_batch(
                    "CREATE TABLE fork_schema (name TEXT PRIMARY KEY, version INTEGER NOT NULL);
                     INSERT INTO fork_schema VALUES ('whiteboard', 1);
                     INSERT INTO project (id, name, sort_order, created_at, key) VALUES ('p1', 'Website Launch', 1, 1, 'WEB');
                     INSERT INTO board_item (id, project_id, kind, z, x, y, width, height, text, color)
                          VALUES ('n1', 'p1', 'note', 1, 10, 20, 160, 120, 'Keyhub', 'yellow');",
                )
                .unwrap();
        }
        let store = ProjectStore::open(path).unwrap();
        assert_eq!(applied_steps(&store.connection()).unwrap(), 2);
        let items = store.board_items("p1".into()).unwrap();
        assert_eq!((items[0].text.as_str(), items[0].collapsed, items[0].version), ("Keyhub", false, 1));
        let version: i64 = store.connection().query_row("PRAGMA user_version", [], |row| row.get(0)).unwrap();
        assert_eq!(version, 8, "the board step never touches upstream's counter");
        drop(store);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn tidy_up_makes_a_square_grid_in_reading_order() {
        // Seven scattered notes from (100, 200). Rows by centre, then left to right.
        let notes = vec![
            boxed("n3", 900, 230),
            boxed("n1", 100, 200),
            boxed("n2", 500, 260),
            boxed("n5", 400, 600),
            boxed("n4", 150, 640),
            boxed("n7", 600, 900),
            boxed("n6", 300, 880),
        ];
        let tidy = board_tidy_up(notes).unwrap();
        let order: Vec<&str> = tidy.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(order, ["n1", "n2", "n3", "n4", "n5", "n6", "n7"]);
        let places: Vec<(i64, i64)> = tidy.iter().map(|b| (b.x, b.y)).collect();
        assert_eq!(places, [(100, 200), (284, 200), (468, 200), (100, 344), (284, 344), (468, 344), (100, 488)]);
        // Column counts: 2 and 4 items make 2 columns, 5 make 3.
        let columns = |count: i64| {
            let tidy = board_tidy_up((0..count).map(|i| boxed(&i.to_string(), i * 1_000, 0)).collect()).unwrap();
            tidy.iter().filter(|b| b.y == 0).count()
        };
        assert_eq!((columns(2), columns(4), columns(5)), (2, 2, 3));
        assert!(board_tidy_up(Vec::new()).unwrap().is_empty());
    }

    #[test]
    fn tidy_up_cells_fit_the_largest_item() {
        let boxes = vec![
            BoardBox { id: "a".into(), x: 0, y: 0, width: 100, height: 50 },
            BoardBox { id: "b".into(), x: 500, y: 10, width: 300, height: 80 },
            BoardBox { id: "c".into(), x: 0, y: 400, width: 40, height: 200 },
        ];
        let tidy = board_tidy_up(boxes).unwrap();
        let places: Vec<(&str, i64, i64, i64)> = tidy.iter().map(|b| (b.id.as_str(), b.x, b.y, b.width)).collect();
        // Cells are 300 wide and 200 tall, 24 apart. Sizes stay as they were.
        assert_eq!(places, [("a", 0, 0, 100), ("b", 324, 0, 300), ("c", 0, 224, 40)]);
    }

    #[test]
    fn tidy_up_past_the_edge_is_refused() {
        let boxes = vec![
            BoardBox { id: "a".into(), x: 99_000, y: 0, width: 4_000, height: 24 },
            BoardBox { id: "b".into(), x: 99_000, y: 0, width: 24, height: 24 },
        ];
        is_invalid(board_tidy_up(boxes), OUT_OF_RANGE);
    }
}
