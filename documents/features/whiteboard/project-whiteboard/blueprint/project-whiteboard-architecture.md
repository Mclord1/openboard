ARTIFACT
--------
Type: Architecture Plan
Feature: Project Whiteboard
Spec ID: OB-WB-001
Produced by: Blueprint
Execution mode: standalone
Input artifacts: revised SRS (blueprint/project-whiteboard-srs.md), including OB-WB-12-FE and R-WB-10 to R-WB-15 from 08/12/2026. Mclord's answers to Q9 to Q11 and his collapse request. Mclord's card look decision of 08/12/2026 (option B, SRS R-WB-16). Design Brief (pixel/project-whiteboard-design-brief.md). Product Journey (documents/features/product-journeys/plan-a-project-on-the-whiteboard.md), no API contract yet (fresh feature). The QA Context Pack path in the SRS does not exist. The Product Journey stands in for it.
Status: READY
Next gate: Flash SPEC4 Completeness Check
Evidence: documents/PROJECT_MAP.md, CLAUDE.md, AGENTS.md, core/src/db.rs, core/src/store.rs, core/src/error.rs, core/src/model.rs, core/src/agent.rs, core/src/transfer.rs, core/src/lib.rs, core/Cargo.toml, Sources/OpenBoard/AppModel.swift, Sources/OpenBoard/AppCommands.swift, Sources/OpenBoard/Presentation.swift, Sources/OpenBoard/ProjectView.swift, Sources/OpenBoard/SidebarView.swift, Sources/OpenBoard/ContentView.swift, Sources/OpenBoard/DataTransfer.swift, linux/src/main.rs, samples/sample-data.json, Package.swift, Sources/OpenBoard/Markdown.swift, Sources/OpenBoard/SpacePager.swift, Sources/OpenBoard/Testing/, pixel/project-whiteboard-design-brief.md, xcrun xctrace list templates, core/src/whiteboard.rs, Sources/OpenBoard/AppModel+Whiteboard.swift, Sources/OpenBoard/AppKit/BoardCanvasView.swift, Sources/OpenBoard/AppKit/BoardPainter.swift

REQUIRED SKILLS USED
--------------------
- agent-work-reporting — PASS — progress kept in chat, completion report returned to Flash
- standalone-agent-mode — PASS — Current hook STANDALONE, Next hook COMPLETE, Next agent None
- context-node-gate — PASS — mode: fallback, nodes read: documents/PROJECT_MAP.md, CLAUDE.md, AGENTS.md
- architecture-plan — PASS — sections produced: minimal/full/security/scalability/performance/failure modes
- four-lens-architecture-check — PASS — decisions checked: 21, blockers: none
- minimal-architecture-check — PASS — new files justified: 6, reused/extended: 17
- numeric-oracle-check — PASS — numeric oracles: computed 19 / TBD 0
- voice — PASS — voice-check.py on the saved file: 0 findings

CONTRACT CHECK
--------------
ENTRY: PASS — input artifacts checked: revised SRS, Pixel Design Brief, Product Journey, code read; template contract: templates/ARCHITECTURE-TEMPLATE.md + skills/architecture-plan.md; required output: Architecture Plan at blueprint/project-whiteboard-architecture.md; forbidden output: implementation code or QA handoff
EXIT: PASS — output checked: blueprint/project-whiteboard-architecture.md; template sections checked: 13/13; required-skill evidence checked: 8/8; voice check: PASS; next gate checked: Flash SPEC4 Completeness Check

# Technical Architecture — Project Whiteboard

**Prepared by:** Blueprint (Team Alpha)
**Feature:** Project Whiteboard
**Spec ID:** OB-WB-001
**Date:** 2026-12-07
**Status:** READY

---

## Minimal Architecture

One new table holds every board item, and one new Rust file owns all board rules.

Think of the engine as a filing cabinet. The board gets its own drawer and its own drawer label. It never shares the label that Igor's drawers use. That is how we stay clear of his future changes.

- Components: one Rust file, `core/src/whiteboard.rs`, for storage, rules, layout maths and tests. Four Swift files for the tab, its actions, the drawing surface and a frame meter.
- Drawing: a Core Animation layer tree inside an `NSScrollView`, not a SwiftUI `Canvas`. See "Drawing and Motion".
- Tables: `board_item` for the items. `fork_schema` holds our own upgrade counter.
- Files: six new files and seventeen small edits to existing ones. See "Files to Create / Modify".
- New endpoints: none. OpenBoard has no web server. It gets five store functions, two layout functions and four MCP tools.

**New files, each with its reason:**

| New file | Why an existing file can't take it |
|---|---|
| `core/src/whiteboard.rs` | `store.rs` and `db.rs` are Igor's files. Board code there would clash on every upstream merge. |
| `Sources/OpenBoard/AppModel+Whiteboard.swift` | `AppModel+Tasks.swift` is about tasks. The repo already splits the model by topic. |
| `Sources/OpenBoard/WhiteboardView.swift` | The SwiftUI shell: floating toolbar, banner and the host for the canvas. `ProjectView.swift` stays a thin tab switch. |
| `Sources/OpenBoard/AppKit/BoardCanvasView.swift` | No existing view draws free shapes at 120 frames a second. The repo keeps AppKit wrappers in `AppKit/`. |
| `Sources/OpenBoard/Testing/FrameMeter.swift` | No tool counts slow frames today. `Testing/` files build only with `TEST_TOOLS`, so the shipped app stays the same. |

**Reused and extended:** the seventeen edits are listed with their roles in "Files to Create / Modify" below.

---

## Research Evidence

| Source | What it showed | Decision it shaped |
|---|---|---|
| `core/src/db.rs` lines 13-22, 41-62 | Upgrades are a list by position. `PRAGMA user_version` counts them. A higher count is refused. | Board upgrades live outside that list. See "Upgrade Steps and the Upstream Clash". |
| `core/src/db.rs` lines 616-646 | Every save uses `INSERT ... ON CONFLICT (id) DO UPDATE`. | Board saves do the same. `INSERT OR REPLACE` would delete the row first and wipe its arrows. |
| `core/src/db.rs` line 47 | `PRAGMA foreign_keys = ON` is set on every open. | Arrows can be removed by the database itself, through `ON DELETE CASCADE`. |
| `core/src/store.rs` lines 18-37, 228-235 | One `ProjectStore` holds one connection behind a lock. Project delete is a plain `DELETE`. | Project delete clears the board with no new code. |
| `core/src/store.rs` lines 647-651 | `data_version` changes only when another connection commits. | The app's own board saves never cause a reload. |
| `core/src/error.rs` | `CoreError` has four kinds, each with named fields, exported through UniFFI. | `Conflict` joins as a fifth kind with an id and a version. |
| `Sources/OpenBoard/Presentation.swift` lines 35-42 | `userMessage` switches over every `CoreError` kind. | The Swift build fails until `Conflict` gets a case there. |
| `linux/src/main.rs` lines 198-209 | Linux shows `error.to_string()` and never matches on kinds. | Linux keeps building with no change. |
| `core/src/agent.rs` lines 33-131, 582-700 | MCP lists `TOOLS`. Delete is command-only and needs `--yes`. | Board removal follows the same pattern. |
| `core/src/transfer.rs` lines 19, 36-54, 249-299 | Format version 8. New lists use `#[serde(default)]`. Checks run before the save step. | Version 9 adds `board_items` the same way. |
| `Sources/OpenBoard/AppModel.swift` lines 10-23, 203-216, 350-377 | Tabs come from `ProjectTab`. The poll skips a reload while a card is dragged. | The board adds its own "busy" flag to that skip rule. |
| `Sources/OpenBoard/AppCommands.swift` lines 83-89 | `⌘0` is Home. Tabs get `⌘1` to `⌘n` by their order. | Whiteboard as the fifth case gets `⌘5`. Zoom to Fit needs another key. |
| `samples/sample-data.json` | It is format version 7, with no board. | It moves to version 9 with one small board. |
| `git branch -a` | `upstream/main` is at `4be33ed`, the same as `main`. Upstream has 8 steps today. | A test trips when upstream adds a step 9. |
| `Package.swift` | There is no Swift test target. Only `cargo test` runs rules. | R-WB-09 layout maths goes in Rust, where it can be tested. |
| `Sources/OpenBoard/Markdown.swift` lines 11-69 | The notes editor already wraps an AppKit `NSScrollView` with `NSViewRepresentable`. | The board canvas follows the same pattern. |
| `Sources/OpenBoard/SpacePager.swift` lines 304, 331 | The project swipe listens for scroll events only in the sidebar. | Board panning in its own scroll view never fights the swipe. |
| Design Brief, Canvas and Items | Words are 14 pt. A note is 160 by 120. The canvas is 1232 by 835 pt in a 1500-wide window. | These sizes feed the memory and detail numbers below. |
| `xcrun xctrace list templates` on this Mac | Xcode is installed and has the "Animation Hitches" template. The repo itself builds without Xcode. | Frames are measured two ways. See "Measuring Smoothness". |
| `system_profiler` on this Mac | Apple M5, 3024 by 1964 built-in screen. | Smoothness is checked at 120 and at 60 frames a second. |
| Brainiac recall, SESSION-MAP entry on "older-client-sync" | Older apps may still open upgraded data. | The plan states what an older build does with a board file. |

---

## Full Architecture

### Overview

Each project gets one board. Every item on it is one row in `board_item`, tied to the project.

The Rust engine checks every rule and every version. Swift and the agent tools only ask the engine to save. This keeps the repo rule that rules live in `core/` with a test.

Each change runs inside one locked save step. Either the whole change lands, or none of it does.

### System Diagram

```
 Mac app (SwiftUI + AppKit)               Agent (Claude)
 WhiteboardView.swift (toolbar, banner)   openboard board ... / MCP tools
 BoardCanvasView.swift (layers, gestures)
        |                                        |
 AppModel+Whiteboard.swift                core/src/agent.rs
        |  UniFFI                                |
        +--------------> ProjectStore <----------+
                         (board functions live in core/src/whiteboard.rs)
                                 |
                        SQLite file: board_item, fork_schema
                                 |
         app polls PRAGMA data_version once a second, then reloads the board
```

### Upgrade Steps and the Upstream Clash

**The problem.** Igor's upgrade list counts steps by position. If we add our step as number 9, his next step 9 lands on the same number. A file that ran our step 9 would then skip his. Worse, his app would think it had run his step 9.

**The fix.** Our steps never enter `MIGRATIONS`. They use their own counter in their own table.

1. `whiteboard.rs` holds its own list, `STEPS`. It has two steps: `create_board_items`, then `add_board_collapsed` for OB-WB-12-FE.
2. The counter is one row in `fork_schema`, named `whiteboard`.
3. `ProjectStore::open` calls `whiteboard::prepare` right after `db::prepare`. That is a one-line change.
4. `whiteboard::prepare` reads the counter, then runs each missing step in its own save step.
5. A counter above the list length is refused. The message matches `wb_store_newer`.

```sql
CREATE TABLE IF NOT EXISTS fork_schema (
    name     TEXT PRIMARY KEY,
    version  INTEGER NOT NULL
);
-- each step, inside one transaction:
--   run the step, then
INSERT INTO fork_schema (name, version) VALUES ('whiteboard', ?1)
    ON CONFLICT (name) DO UPDATE SET version = excluded.version;
```

**What this buys us.**

- `user_version` stays Igor's alone. His new steps merge and run with no renumbering.
- Igor's own app can open our file. It sees version 8 and ignores the extra tables.
- His app still deletes boards with a project, because the database does the cascade.

**What it costs.** An upstream build's export leaves boards out. Our build is the one to use.

**The tripwire.** A test in `whiteboard.rs` opens a fresh store and checks `PRAGMA user_version` is 8. It fails the day an upstream merge adds a step. That failure is a prompt to run the merge checklist below, then raise the number.

**Merge checklist, before each upstream merge.**

1. Run `git diff main upstream/main -- core/src/db.rs`.
2. Look for a new step that rebuilds the `project` table with `DROP TABLE project`.
3. If one exists, run the board tests on a copy of a real file before merging.

A rebuild with foreign keys on would delete every board item. Igor's own lanes and tasks face the same risk, so he guards it. Checking costs two minutes.

### Data Model / Schema

**Columns versus a JSON blob.** Every single value gets its own column. Only the pen line's list of points is JSON. SQLite has no list type, and a points table could reach 3,200,000 rows. Columns let SQLite enforce the project link and the arrow links itself.

```sql
CREATE TABLE board_item (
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
CREATE INDEX board_item_by_project ON board_item (project_id, z);
CREATE INDEX board_item_by_from ON board_item (from_id);
CREATE INDEX board_item_by_to ON board_item (to_id);
```

**Step 2, `add_board_collapsed`.** This saves the collapse state (SRS R-WB-15). It is the second entry in `STEPS`, so the `whiteboard` counter in `fork_schema` goes from 1 to 2. It runs in its own save step, like step 1.

```sql
ALTER TABLE board_item ADD COLUMN collapsed INTEGER NOT NULL DEFAULT 0 CHECK (collapsed IN (0, 1));
```

Every old row reads as not collapsed. A fork build that knows only step 1 sees counter 2. It refuses the file with the `wb_store_newer` message. Igor's app ignores the column.

**Proposed Table Properties**

| Table | Column | Type | Constraints | Index | Why |
|-------|--------|------|-------------|-------|-----|
| board_item | id | TEXT | primary key, made by `db::new_id()` | primary key | OB-WB-2-BE AC 1 returns the new id |
| board_item | project_id | TEXT | not null, cascade on project delete | `board_item_by_project` | OB-WB-1-BE AC 4 and AC 6 |
| board_item | kind | TEXT | not null, six allowed values | none | OB-WB-1-BE AC 3 |
| board_item | z | INTEGER | not null | `board_item_by_project` | R-WB-07 stacking |
| board_item | x, y | INTEGER | not null, engine checks -100,000 to 100,000 | none | R-WB-04 |
| board_item | width, height | INTEGER | not null, engine checks 24 to 4,000, sections 20,000 | none | R-WB-04. Arrows keep 0. |
| board_item | text | TEXT | not null, engine checks length | none | R-WB-01 and R-WB-02 |
| board_item | color | TEXT | not null, engine checks the list | none | R-WB-03 |
| board_item | shape | TEXT | empty unless kind is shape | none | Shape variants named in the SRS glossary |
| board_item | points | TEXT | JSON pairs, 2 to 4,000 for pen | none | R-WB-05 |
| board_item | from_id, to_id | TEXT | arrows only, cascade on item delete | `board_item_by_from`, `board_item_by_to` | OB-WB-2-BE AC 4, R-WB-08 |
| board_item | version | INTEGER | not null, at least 1 | none | R-WB-06 |
| board_item | collapsed | INTEGER | not null, 0 or 1, default 0. Engine allows 1 on notes only. | none | R-WB-15, OB-WB-12-FE AC 25. Added by step 2. |
| fork_schema | name | TEXT | primary key | primary key | Our own upgrade counter |
| fork_schema | version | INTEGER | not null | none | OB-WB-1-BE AC 1 and `wb_store_newer` |

**Why the arrow indexes matter.** When an item is deleted, SQLite must find arrows that point at it. Without an index it reads the whole table for each deleted item.

**Pen points are stored relative to the item's top-left corner.** Moving a pen line then changes only `x` and `y`. The 4,000 points stay untouched. Each point must sit inside the item's box.

**Rust shapes in `whiteboard.rs`.** These are UniFFI Records, so Swift gets them as plain structs.

| Type | Fields | Serves |
|---|---|---|
| `BoardItemKind` (enum) | Note, Shape, Text, Section, Arrow, Pen | OB-WB-1-BE AC 3 |
| `BoardPoint` | `x: i64`, `y: i64`, written as `[x, y]` in JSON | R-WB-05 |
| `BoardItem` | id, project_id, kind, x, y, width, height, text, color, shape, points, from_id, to_id, z, version, collapsed | OB-WB-1-BE AC 3, R-WB-15 |
| `NewBoardItem` | ref_name, kind, x, y, width, height, text, color, shape, points, from, to, collapsed (default false) | OB-WB-2-BE AC 1, OB-WB-3-BE AC 4 |
| `BoardItemChange` | id, version, and optional x, y, width, height, text, color, shape, points, collapsed | OB-WB-2-BE AC 2, R-WB-15 |

Arrow ends can't change after an arrow is made. The SRS never asks for it. To move an arrow, remove it and draw a new one.

### Services / Business Logic

All board logic lives in `core/src/whiteboard.rs`. It adds a second `#[uniffi::export] impl ProjectStore` block. UniFFI allows several such blocks in one crate. `store.rs` makes its private `connection()` helper `pub(crate)` so the new file can use it.

**Store functions**

| Function | Returns | Serves |
|---|---|---|
| `board_items(project_id)` | every item, sections first, then by `z` | OB-WB-1-BE AC 2, 3, 6 |
| `add_board_items(project_id, items)` | the saved items | OB-WB-2-BE AC 1, 6, 7. OB-WB-3-BE AC 3, 4 |
| `update_board_items(changes)` | the saved items with new versions | OB-WB-2-BE AC 2, 3, 6, 8. OB-WB-3-BE AC 5 |
| `restack_board_item(id, version, index)` | the whole board in its new order | OB-WB-2-BE inputs, R-WB-07 |
| `remove_board_items(ids)` | the ids that went, joined arrows included | OB-WB-2-BE AC 4, 5. OB-WB-3-BE AC 6. OB-WB-7-FE AC 5 |

**The locked save step.** Every write opens `transaction_with_behavior(TransactionBehavior::Immediate)`. That takes the write lock at the start. A second writer waits, up to the existing 5,000 ms busy timeout. No other writer can slip in between the read and the write. If anything returns an error, the step is dropped and SQLite rolls it all back.

**The version check, step by step.** This runs for each change in `update_board_items`.

1. Read the row by id. No row gives `NotFound`, which is `wb_item_missing`.
2. If the stored version differs from the one sent, return `Conflict` with the stored version.
3. Merge the sent fields onto the stored item.
4. Check the merged item against every shared rule.
5. Write it with one statement that checks the version again:

```sql
UPDATE board_item
   SET x = ?3, y = ?4, width = ?5, height = ?6, text = ?7,
       color = ?8, shape = ?9, points = ?10, version = version + 1
 WHERE id = ?1 AND version = ?2;
```

6. If that statement changed 0 rows, return `Conflict`. With the lock held this can't happen. It stays as a second guard.

The same id sent twice in one batch fails on its second copy. Its version already went up, so the whole batch is refused. This is how the SRS edge case "the same change is sent twice" stays safe.

**All or none for batches.** Adds, updates and removals each take a list. The whole list runs inside one locked step. One bad item fails the step, and nothing saves (OB-WB-2-BE AC 8, edge case 5).

**Adding items.**

1. Check the project exists.
2. Count its items. If the count plus the new ones passes 800, refuse with `wb_board_full`.
3. Give every new item an id. Map each `ref_name` to its new id. A repeated `ref_name` is refused.
4. For each arrow, match `from` and `to` to a `ref_name` in the batch or a real id.
5. Both arrow ends must sit on this board. Neither end may be an arrow. The two ends must differ. Any miss is refused with `wb_bad_arrow`.
6. Give each item the next `z` in its group. Sections and the rest keep separate stacks.
7. Insert the non-arrows first, then the arrows, so the links always point at real rows.

**Removing items.** First it lists the ids and their joined arrows, so it can return them. Then one `DELETE ... WHERE id IN (?, ?, ...)` runs, with one placeholder per id. The database removes joined arrows in the same statement. A missing id fails the whole removal. Items inside a removed section stay (OB-WB-2-BE AC 5). "Inside" is only a position, never a link.

**Restacking.** The item's version is checked and raised by one. Its group is renumbered 0, 1, 2 and so on, in the new order. Other items get a new `z` but keep their version. Stacking belongs to the board, not to their content.

**The rules, checked in one place.** `whiteboard::check(item)` runs before every save and on every import.

| Rule | Check | Error code |
|---|---|---|
| R-WB-01 | note, shape and text words up to 4,000 characters | `wb_text_too_long` |
| R-WB-02 | section titles and arrow labels up to 80 characters, no line breaks | `wb_name_too_long` |
| R-WB-03 | note, shape and section use the fill list. Text, arrow and pen use the ink list. | `wb_bad_colour` |
| R-WB-04 | x and y from -100,000 to 100,000. Sizes 24 to 4,000, sections up to 20,000. Arrows skip size. | `wb_out_of_range`, `wb_bad_size` |
| R-WB-05 | pen has 2 to 4,000 points, each inside its box. 800 items per board. | `wb_bad_size`, `wb_board_full` |
| R-WB-08 | arrows join two different non-arrow items on one board | `wb_bad_arrow` |

A "character" means a Unicode scalar, counted with `chars().count()` in Rust. The Mac app counts `unicodeScalars.count`, so both sides agree on emoji.

### Layout Rules in the Engine (R-WB-09)

The repo rule says rules live in `core/` with a test. `Package.swift` has no Swift test target. So the two R-WB-09 sums go in `whiteboard.rs` as plain functions. They read no data and save nothing. Swift passes in the boxes it already holds.

| Function | Input | Output | Serves |
|---|---|---|---|
| `board_free_spot(boxes, from, direction)` | every blocking box, the current note, `below` or `right` | the new note's box | OB-WB-9-FE AC 3, 5, edge case 1 |
| `board_tidy_up(boxes)` | the chosen notes, shapes and text | a new x and y for each | OB-WB-11-FE AC 1 to 3, edge cases 1 and 3 |

Both are `#[uniffi::export]` free functions. A box is a small record: id, x, y, width and height. Only boxes cross into Rust, never the 3,200,000 pen points.

**Free spot.** This ran each time brainstorm mode added a note. OB-WB-12-FE replaces it with the map layout, so `board_free_spot` goes away. See "Mind-Map Brainstorm" further down.

1. Below starts at the current note's left edge, 24 points under it.
2. Right starts at its top edge, 64 points to its right.
3. The new note copies the current note's size.
4. A spot is taken when it comes within 24 points of a blocking box. Notes, shapes, text and pen lines block. Sections and arrows don't, because notes may sit inside sections.
5. A taken spot moves one step: down by height plus 24, or right by width plus 24.
6. If the spot would pass 100,000, the call fails with the `wb_out_of_range` text.

**Tidy Up.** This runs once when the person picks Tidy Up.

1. The function sorts the boxes into reading order. It sorts by centre top to bottom. A new row starts at a centre far below the row's first centre. "Far" means more than half the tallest box. Each row then sorts left to right.
2. Columns = the square root of the count, rounded up. Rows = the count divided by columns, rounded up.
3. Each cell is as wide as the widest box and as tall as the tallest.
4. The grid starts at the smallest x and the smallest y of the chosen boxes.
5. Box number i goes to column i mod columns and row i div columns. Its top-left sits at the top-left of its cell, with 24 points between cells.
6. Any place past 100,000 fails the call with the `wb_out_of_range` text. Nothing moves.

Swift then saves every new place in one `update_board_items` call. That makes it all or none (OB-WB-11-FE AC 5).

### The New Conflict Error and Swift

`error.rs` gains one kind:

```rust
#[error("Item {id} changed since you read it. Read the board again.")]
Conflict { id: String, version: i64 },
```

UniFFI turns this into a Swift case, `CoreError.Conflict(id: String, version: Int64)`. Swift can read the stored version straight from the error.

Three places see it:

- **Swift.** `Presentation.swift` must add a `.Conflict` case to `userMessage`. Without it the switch is incomplete and the build fails. The text is the SRS line for OB-WB-6-FE.
- **Agents.** The CLI prints `error.to_string()`, which is the text above. MCP returns it with `isError: true`.
- **Linux.** It prints `error.to_string()` and needs no change.

The `wb_*` codes in the SRS are names for tests and docs. They don't become runtime fields. Adding a code field to every error would change Igor's error type in every file.

### Endpoints

OpenBoard has no web server, so there are no HTTP paths. These are the calls each writer can make. There are no accounts, so "Auth" is the file itself. The concurrency plan covers the app plus any number of agent processes on one file.

| Method | Path | Auth | Permission | Concurrency plan (10k baseline) |
|--------|------|------|------------|---------------------------------|
| store fn | `board_items` | local file access | anyone who can open the file | Read only. WAL mode lets reads run during a write. |
| store fn | `add_board_items` | local file access | same | Locked write. Others wait up to 5,000 ms. |
| store fn | `update_board_items` | local file access | same | Locked write plus a version check per item. |
| store fn | `restack_board_item` | local file access | same | Locked write plus a version check. |
| store fn | `remove_board_items` | local file access | app and command only | Locked write. No version check, per the SRS inputs. |
| MCP tool | `list_board` | local process | agent | Calls `board_items`. |
| MCP tool | `add_board_items` | local process | agent | Up to 50 items a call, all or none. |
| MCP tool | `update_board_items` | local process | agent | Up to 50 changes a call, each with a version. |
| MCP tool | `restack_board_item` | local process | agent | One item, with a version. |
| command | `openboard board remove WEB ID... --yes` | local process | agent, only with `--yes` | Hidden tool `remove_board_items`. Not in `TOOLS`. |

The 10k baseline does not apply. OpenBoard serves one person on one machine. The real load is one app and a few agents. SQLite lets one writer in at a time, and the lock queues the rest.

**MCP tool schemas.** These go into `TOOLS` in `agent.rs`, after `restore_task`.

```json
{ "name": "list_board",
  "description": "List every item on a project's whiteboard, back to front, with its id and version.",
  "inputSchema": { "type": "object",
    "properties": { "project": { "type": "string", "description": "Project key, like WEB" } },
    "required": ["project"] } }

{ "name": "add_board_items",
  "description": "Add up to 50 items to a project's whiteboard, all or none. Arrows may join items in the same call by their ref.",
  "inputSchema": { "type": "object",
    "properties": {
      "project": { "type": "string" },
      "items": { "type": "array", "maxItems": 50, "items": { "type": "object",
        "properties": {
          "ref":    { "type": "string", "description": "Short name other items in this call can point at" },
          "kind":   { "type": "string", "enum": ["note", "shape", "text", "section", "arrow", "pen"] },
          "x": { "type": "integer" }, "y": { "type": "integer" },
          "width": { "type": "integer" }, "height": { "type": "integer" },
          "text":   { "type": "string" },
          "color":  { "type": "string", "enum": ["yellow", "peach", "pink", "green", "blue", "purple", "white", "ink", "red"] },
          "shape":  { "type": "string", "enum": ["box", "rounded", "circle", "diamond"] },
          "points": { "type": "array", "items": { "type": "array", "items": { "type": "integer" }, "minItems": 2, "maxItems": 2 } },
          "from":   { "type": "string", "description": "Arrow start: an item id or a ref" },
          "to":     { "type": "string", "description": "Arrow end: an item id or a ref" } },
        "required": ["kind"] } } },
    "required": ["project", "items"] } }

{ "name": "update_board_items",
  "description": "Change up to 50 items. Each needs the version you last read. Only the fields given change.",
  "inputSchema": { "type": "object",
    "properties": {
      "project": { "type": "string" },
      "items": { "type": "array", "maxItems": 50, "items": { "type": "object",
        "properties": {
          "id": { "type": "string" }, "version": { "type": "integer" },
          "x": { "type": "integer" }, "y": { "type": "integer" },
          "width": { "type": "integer" }, "height": { "type": "integer" },
          "text": { "type": "string" }, "color": { "type": "string" },
          "shape": { "type": "string" }, "points": { "type": "array" } },
        "required": ["id", "version"] } } },
    "required": ["project", "items"] } }

{ "name": "restack_board_item",
  "description": "Move one item in the stack. Index 0 is the back. Sections stay behind other items.",
  "inputSchema": { "type": "object",
    "properties": { "id": { "type": "string" }, "version": { "type": "integer" }, "index": { "type": "integer" } },
    "required": ["id", "version", "index"] } }
```

The color enum lists each name once. The engine still checks the right list for each kind.

**Agent rules on top of the engine.**

- More than 50 items gives `wb_too_many`. The cap lives in `agent.rs`, so the app can still move a section holding 200 items.
- `update_board_items` checks every id belongs to `project`. An id from another board reads as `wb_item_missing`.
- A decimal size like `12.5` is refused with the `wb_bad_size` text, not a JSON parse error.
- Width and height are required for every kind except arrow. Color defaults to `yellow` for fill kinds and `ink` for ink kinds.

**Command forms.** `parse_command` gets one new word, `board`.

```
openboard board WEB                                  list_board
openboard board add WEB --items '<JSON array>'       add_board_items
openboard board edit WEB --items '<JSON array>'      update_board_items
openboard board restack <ID> <INDEX> --version <N>   restack_board_item
openboard board remove WEB <ID>... --yes             remove_board_items (hidden)
```

A lowercase `add`, `edit`, `restack` or `remove` after `board` is a sub-command. Anything else is a project key. Keys are always uppercase, so they never clash. `--items` arrives as a string, and the tool parses it as a JSON array. Without `--yes`, `remove` returns `Command::Refused` with the `wb_remove_unconfirmed` text.

**The agent guide.** One new "Whiteboard" block goes into the top part of `AGENTS.md`, above the marker line. It explains the four tools, the version check, and "read the board before you add". This meets OB-WB-3-BE AC 7.

### Export Version 9

- `VERSION` in `transfer.rs` goes from 8 to 9. Its comment gains "version 9 whiteboards".
- `ExportFile` gains `#[serde(default)] board_items: Vec<BoardItem>`. Files from version 8 and older read as empty boards.
- `BoardItem.collapsed` is `#[serde(default)]`. A version 9 file without it reads as not collapsed. The build is unreleased, so this needs no file version change.
- Export calls `whiteboard::export_items(connection, only)`. A one-project export keeps only that board (OB-WB-4-BE AC 2).
- `validate` calls `whiteboard::check_file(&file)`. It runs every shared rule on every item. It also checks that ids are unique and no board passes 800. A failure gives `wb_import_bad_item` and saves nothing.
- Replace adds `DELETE FROM board_item;` at the front of its delete list.
- Import calls `whiteboard::import_items(&transaction, &file.board_items)` after pins.

**Inside `import_items`.**

1. An item whose project is missing is skipped and counted.
2. Non-arrows go in first, using `ON CONFLICT (id) DO UPDATE`. Ids and versions are kept as they are in the file.
3. Arrows go in next. An arrow with a bad end is dropped and counted. A bad end is missing, is an arrow, or sits on another board.
4. After Merge, any board over 800 items fails the whole import.

`ImportSummary` gains `board_items: u32` and `dropped_board_items: u32`. Swift and Linux only read this struct, so new fields break nothing. `DataTransfer.swift` adds both numbers to its message when they are above 0.

The daily backup calls `export_json`, so it picks up boards with no change to `Backups.swift`.

### Mac App: Where Board State Lives

The repo rule says loaded arrays are written only in `AppModel.swift`. Swift extensions can't hold stored values, so the state goes there.

| State | Lives in | Why |
|---|---|---|
| `boardItems: [BoardItem]` | `AppModel.swift` | Loaded data, written only by `reloadBoard` and `replaceLocally` |
| `boardSelection: Set<String>` | `AppModel.swift` | Must survive a reload (OB-WB-8-FE AC 2) |
| `boardViewports: [String: BoardViewport]` | `AppModel.swift` | Place and zoom per project until the app quits (OB-WB-5-FE AC 4). Q8 would add a save to settings. |
| `isBrainstorming: Bool` | `AppModel.swift` | Hides the sidebar and header (OB-WB-9-FE AC 2). Never saved (AC 10). |
| `boardBusy: Bool` | `AppModel.swift` | True while a drag, resize, pen stroke or pinch is live |
| tool choice, drag offset, pen stroke, text being typed, snap guides, layers | `WhiteboardView.swift` and `BoardCanvasView.swift` | Short-lived screen state. It never needs saving. |

`ProjectTab` gains `whiteboard` as its fifth case. `AppCommands.swift` then gives it `⌘5` with no new code. `ProjectView.swift` and `SidebarView.swift` each gain one case in their switches.

**Write on release.** A drag moves a picture of the items on screen. Nothing saves until the mouse is let go. Then one call to `update_board_items` sends every moved item with its version. A section's drag includes every item whose centre was inside it when the drag began. All of them save, or none do (OB-WB-6-FE AC 3, 4, 5).

**Typing.** The editor holds its own copy of the words and the version it started with. It saves once when editing ends. A stale version comes back as `Conflict`.

**Handling a clash.** `AppModel+Whiteboard.swift` wraps board calls in `attemptBoard`. It works like `attempt`, plus two rules:

- `Conflict` reloads the board and shows the OB-WB-6-FE clash message. The saved version wins.
- `NotFound` reloads the board and shows "This item was removed somewhere else."

**Reload rules from the once-a-second poll.**

1. The board is read only while its project's Whiteboard tab is showing (OB-WB-8-FE AC 5).
2. The poll's skip rule gains `self.boardBusy == false`. A live drag finishes first, and the next tick catches up.
3. Typing does not pause the poll. The open editor keeps its words, and other items update around it.
4. A reload swaps `boardItems` and drops selected ids that no longer exist. It never touches the viewport.
5. Own saves use `replaceLocally` with the returned items. They don't change `data_version`, so no extra reload happens.

**Drawing.** `BoardCanvasView` draws the board. The next section explains why it is not a SwiftUI `Canvas`. Only the item being typed in gets a real text field, using the repo's `PlainTextField`. `AGENTS.md` warns that SwiftUI text fields leak a little each time they appear.

**Menus and keys.** Every action needs a menu item, by repo rule.

| Action | Key | Note |
|---|---|---|
| Whiteboard tab | `⌘5` | Comes free from `ProjectTab` order |
| Zoom In, Zoom Out | `⌘+`, `⌘−` | Free today |
| Zoom to Fit | proposed `⇧⌘0` | `⌘0` is already Home. SRS question Q4. |
| Duplicate | `⌘D` | Free today |
| Select All | `⌘A` | Board only when the canvas has focus |
| Remove | Delete | Off while a text field has focus (OB-WB-6-FE edge case 4) |
| Brainstorm | `⌘.` | In the View menu (OB-WB-9-FE AC 1) |
| Collapse Branch, Expand Branch | `⌘/` | Whiteboard menu. Acts on the current card. Free today, and text fields don't use it. Greyed out when the card has no children (OB-WB-12-FE AC 26). |
| Tidy Up | from the Design Brief | Greyed out with fewer than two movable items (OB-WB-11-FE AC 6) |

The "Remove this section?" prompt is a new thing shown over the window. By repo rule it needs a `Presentation` case, so it closes any other sheet.

The project delete text in `ContentView.swift` line 333 and `ManageProjectsView.swift` line 72 adds "whiteboard" to its list.

### Drawing and Motion (OB-WB-10-FE)

**Decision.** The board draws with a tree of Core Animation layers inside an AppKit `NSScrollView`. SwiftUI wraps it with `NSViewRepresentable`, as `Markdown.swift` already does. My first plan used one SwiftUI `Canvas`. That will not meet AC 8.

**Why a single `Canvas` falls short.** Think of a `Canvas` as a painter who repaints the whole wall each time you step sideways.

- A `Canvas` runs its whole drawing code whenever an input changes. The pan offset is an input, so every pan frame redraws all 800 items.
- Each redraw lays out the words of every note again. At 120 frames a second there are only 8.33 ms per frame.
- `.drawingGroup()` moves the painting onto the graphics chip. It still runs the drawing code and the word layout every frame.
- A split into a still `Canvas` plus a moving one helps pan. But each drag start, drag end and agent reload repaints the still layer whole. That is one large stall each time.

**Why layers work.** A layer is like a sticker. It is painted once, then the window server slides and scales it on the graphics chip. Nothing is repainted while you pan or zoom.

| Piece | How it is drawn | Serves |
|---|---|---|
| World | One container layer that holds every item layer. The scroll view's zoom scales it. | AC 4, AC 8 |
| Note, shape, text, section | One layer each. Its picture is painted once, then only moved. | AC 3, AC 8 |
| Pen line | One layer each, painted to a picture like a note. Points are never re-stroked during pan. | AC 8, R-WB-05 |
| Arrow | One `CAShapeLayer` each, with a short path. | OB-WB-7-FE, AC 7 |
| Shadow | `shadowPath` is set on every shadowed layer. Without it, Core Animation works out the shadow from the picture every frame. | AC 3, AC 8 |
| Dot grid | One screen-sized layer behind the scroll view, filled with a 24-point dot tile. | AC 2 |
| Snap guide | One `CAShapeLayer`, shown only during a drag. | AC 6 |

**Pan and zoom are one transform.** The `NSScrollView` turns on `allowsMagnification`. Its limits are 0.1 and 4.0 (OB-WB-5-FE AC 3). This gives three things free from the Mac:

- Pinch zoom centres on the fingers (AC 4).
- A two-finger flick glides and slows like every other Mac scroll view (AC 5).
- Pan and zoom move the world layer with no repainting (AC 8).

The board's area is fixed from -100,000 to 120,000 points on each side. That covers every place R-WB-04 allows, plus the widest section. Scroll bars stay hidden.

The dot grid never repaints during a pan. Its layer is one tile larger than the view. On each scroll it shifts by the scroll offset, modulo the tile size. A zoom change repaints only the small tile. Below 25% zoom the grid's opacity goes to 0 (AC 2).

**Sharp pictures after a zoom.** A picture painted at 100% looks soft at 400%. So each item picture has a scale step: 0.25, 0.5, 1, 2 or 4. The step is the smallest one at or above the zoom.

1. During a live pinch, pictures keep their old step and scale with the world. They may look soft for a moment.
2. When the pinch ends, or 150 ms after the last `⌘+`, visible items repaint at the new step.
3. That repaint runs on a background queue. Each finished picture is set on the main thread.

Only items in view hold a picture. An item that leaves the view drops its picture and repaints when it comes back. Painting all 800 notes at full size would need about 234 MiB. One screen of pictures needs about 15.7 MiB. See "Numeric Oracles".

**Level of detail at low zoom (SRS edge case 3).** Words are 14 pt. At 25% zoom they would be 3.5 pt on screen, too small to read. So below 25% zoom, notes, shapes and sections show as plain coloured blocks with no words. A plain block is a layer `backgroundColor` with no picture at all. That keeps a dense board at 10% cheap. The 25% line matches the grid fade, so both change together.

**Dragging (OB-WB-6-FE, OB-WB-7-FE AC 2, AC 7).** Each frame of a drag does three small jobs.

1. Move the dragged layers by setting `position`. Animations are off, so the layers follow the pointer exactly.
2. Redraw only the arrows joined to dragged items. A map from each item to its arrows is built at each reload.
3. Check for a snap.

**Snapping, kept cheap (AC 6).** At drag start the view lists the left, centre and right x of every other item. It lists the top, middle and bottom y the same way. Each list is sorted once. During the drag, binary search looks up the dragged box's three x values and three y values. A match within 6 screen points snaps, and the closer one wins (edge case 1). Six screen points is 6 divided by the zoom in board points. Holding ⌘ skips the search. Per frame this is about 36 comparisons per axis, whatever the board size.

**Grow-in and glides.** A new item scales up from 0.8 over 0.15 s (AC 9). App-started glides use `NSAnimationContext`: brainstorm keep-in-view, Zoom to Fit and Tidy Up. When `NSWorkspace.shared.accessibilityDisplayShouldReduceMotion` is true, items appear at once and app-started glides jump (AC 10). The app watches for that setting to change. Increase Contrast swaps in the Design Brief's stronger colours.

**Hit testing.** A click checks item boxes from the top of the stack down. At 800 items that is 800 box tests per click, which is trivial. Layer hit testing is not used, because the layers hold pictures, not shapes.

**Agent reloads stay small.** A reload compares the new items with the old ones by id and version. Only new, changed or removed items touch their layers. This also tells the view which items another writer changed. That is enough for the Design Brief's agent ring (G8), with no new engine field.

**Spike first.** Forge builds the layer tree first, before the other screen work. It tests it on a seeded 800-item board with the frame checks below. If it fails AC 8, two fallbacks come first. Drop shadows below 50% zoom, and paint pen lines at one step lower. A Metal renderer is the last resort. It would add much more code for one tab.

### Measuring Smoothness (OB-WB-10-FE AC 8)

AC 8 asks that at least 95% of frames keep up with the screen. A frame "keeps up" when it shows on the screen refresh it was meant for. Two tools measure it.

**1. An in-app frame meter, repeatable and needing no Xcode.** `Testing/FrameMeter.swift` builds only with `TEST_TOOLS`. It uses the view's display link, `NSView.displayLink(target:selector:)`, from macOS 14. Each tick, it compares the real time with the time the frame was due. A late frame counts as slow.

1. `SeedData.swift` gains an 800-item board seed. It holds 700 notes, 40 sections, 50 arrows and 10 long pen lines. Each pen line has 4,000 points.
2. `SnapshotRunner.swift` gains a board run with three 10 s parts. First it pans. Then it zooms from 10% to 400% and back. Last it drags 20 items.
3. Each run logs a line such as `FRAMES pan total=1200 slow=31 kept=97.4%`.
4. A run passes when `kept` is at least 95%.

This drives the scroll view in code, so it skips the trackpad event path. The second tool covers that.

**2. Instruments, for a real trackpad session.** This Mac has Xcode and its "Animation Hitches" template. Run it on a `/tmp` store:

```
xcrun xctrace record --template 'Animation Hitches' --time-limit 30s \
  --env APP_STORE=/tmp/openboard-board800/store.sqlite \
  --output /tmp/board800.trace --launch -- ~/Applications/OpenBoard.app/Contents/MacOS/OpenBoard
```

During the 30 s, pinch, flick and drag by hand. The trace shows each hitch, meaning a frame that came late. Slow frames over all frames must stay at 5% or less.

Both runs happen on the built-in 120 Hz screen. They run again at 60 Hz, on an outside screen or in Low Power Mode (edge case 2). The 95% rule is checked against each screen's own rate. Results go in the QA notes with the trace file path.

### Brainstorm Mode (OB-WB-9-FE)

No engine change is needed. Every save uses functions this plan already has.

| Key while typing | What happens | Calls |
|---|---|---|
| Return | Save the words. Add a note below. | `update_board_items` for the words, `board_free_spot(below)`, then `add_board_items` with one note |
| Shift-Return | A line break in the note | none |
| Tab | Save the words. Add a note to the right, joined by an arrow. | `update_board_items`, `board_free_spot(right)`, then one `add_board_items` call holding the note (ref `new`) and an arrow from the current id to `new` |
| Esc | Stop typing. Esc again leaves the mode. | a removal if the new note is empty |

The note and its arrow go in one `add_board_items` call. The engine saves both or neither (AC 5). At 799 items that call needs 2 slots, so the engine refuses it with `wb_board_full` (edge case 4).

When typing ends on an empty new note, one `remove_board_items` call takes it. Its arrow goes with it through the database cascade (AC 8).

OB-WB-12-FE changes this table. Return and Tab now add a card joined by a curve. The card fits its words and takes a branch colour. See the next section but one. The view then glides to keep it on screen (AC 7). With Reduce Motion on, it jumps instead.

`isBrainstorming` hides the sidebar and the project header. The floating toolbar stays (AC 2). Changing project, including with `⌃1` to `⌃9`, sets it to false first (edge case 3). It lives only in memory, so a restart forgets it (AC 10).

If the add fails, the note being typed keeps its words on screen (Storage error 2). Nothing typed is lost.

### Tidy Up (OB-WB-11-FE)

No new engine storage is needed.

1. Swift keeps only notes, shapes and text from the choice. Sections, arrows and pen lines stay put (AC 4).
2. With fewer than two left, the menu item is greyed out (AC 6).
3. Swift calls `board_tidy_up` with their boxes. A place past the board edge fails here, and nothing moves (edge case 3).
4. Swift sends every new place in one `update_board_items` call, with each item's version.
5. On success the layers glide to the saved places. Arrows follow on each frame.
6. On `Conflict` nothing has moved. The board reloads and shows the clash message (error 1, edge case 2).

The plan saves first and glides after. That way a clash is known before anything moves. See question 4 below.

### Mind-Map Brainstorm (OB-WB-12-FE)

This change turns brainstorm mode into a mind map that lays itself out. The rule of thumb is simple. The engine owns every rule that a test can check with numbers. Swift owns fonts, drawing and motion.

**Where each rule lives.**

| Rule | Lives in | Tested by |
|---|---|---|
| Arrow shape is empty or "curve" (R-WB-10) | `check` in `core/src/whiteboard.rs` | Rust test |
| Collapsed only on notes (R-WB-15) | `check` in `core/src/whiteboard.rs` | Rust test |
| Collapsed flag saved | `collapsed` column, upgrade step 2 | Rust test |
| Parent lookup, older curve wins (Q9) | `board_map_parents` in `core/src/whiteboard.rs` | Rust tests |
| Branch colour (R-WB-12) | `board_branch_color` in `core/src/whiteboard.rs` | Rust test |
| Card look by place: centre, branch or plain (R-WB-16) | `board_map_looks` in `core/src/whiteboard.rs` | Rust tests |
| Strong fill and line tones per colour (R-WB-16) | `board_branch_tone` in `core/src/whiteboard.rs` | Rust contrast test |
| Map layout: every place, from sizes, collapsed flags and gaps (R-WB-13) | `board_map_layout` in `core/src/whiteboard.rs` | Rust tests |
| Measuring words, card size, centred words (R-WB-11) | Swift, `AppModel+Whiteboard.swift` | Hand check, UAT |
| Drawing curves, looks, underlines, highlight boxes and toggles | Swift, `BoardCanvasView.swift` and `BoardPainter.swift` | Hand check, snapshots |
| Gliding cards to new places | Swift, `BoardCanvasView.swift` | Hand check |

**What lives in the Rust core (`core/src/whiteboard.rs`).**

1. **Arrow shape check (R-WB-10).** `check` today refuses any shape on a non-shape item. Arrows now take `""` or `"curve"`. Any other arrow shape fails with "An arrow's shape must be empty or 'curve'." Notes, text, sections and pen lines keep the old refusal. Updates go through the same `check`. Export and import call it too, so curves round trip. A curve is saved data, so it stays a curve after brainstorm mode and after a restart.
2. **Collapsed check (R-WB-15).** `check` refuses `collapsed` on anything but a note. The message is "Only notes can be collapsed." with the code `wb_bad_collapse`. Every writer passes through it: the app, the command, MCP and import.
3. **Parent lookup (Q9).** The lookup is `board_map_parents(links: Vec<MapLink>) -> Vec<MapParent>`. A `MapLink` holds an arrow's id, from_id, to_id, shape and z. Straight arrows are skipped. For each card, the curve with the lowest z wins. New items always get the top z, so the lowest z is the curve added first. Only Bring to Front or Send to Back on a curve can change this. It reads no data and saves nothing.
4. **Branch colour pick (R-WB-12).** `board_branch_color(centre: String, used: Vec<String>) -> String`. It builds the order yellow, peach, pink, green, blue, purple, minus the centre colour. It returns the first colour not in `used`. When all are used, it returns the colour at `used.len()` modulo the list length.
5. **Map layout (R-WB-13).** `board_map_layout(cards: Vec<MapCard>, links: Vec<MapLink>) -> Result<Vec<MapPlace>, CoreError>`. A `MapCard` holds id, x, y, width, height and collapsed. A `MapPlace` holds id, x, y, parent_id, children, descendants and hidden. The steps follow.

**How the layout works.**

1. It finds parents with `board_map_parents`. A card with children and no parent is a centre card. It keeps its place.
2. Children keep their top-to-bottom order, by current y. A tie goes to the older curve. A new card sits last.
3. A card's band height is its own height when it is collapsed or has no children. Otherwise it is the larger of its own height and its children's bands plus 12 between each.
4. The column of children starts 48 points right of the parent's right edge. Its top is the parent's y plus half of (parent height minus column height). That half is rounded down.
5. Each child sits in its band. Its top is band top plus half the spare height, rounded down.
6. Every card under a collapsed card gets `hidden` true and keeps its saved place. `descendants` counts the whole subtree, hidden or not. The toggle label uses it.
7. A card in a curve loop with no centre card keeps its place. Each card is placed at most once, so the layout always ends.
8. Any place past 100,000 fails the whole call with the `wb_out_of_range` text. Nothing moves.

6. **Card looks (R-WB-16).** `board_map_looks(links: Vec<MapLink>) -> Vec<MapLook>`. A `MapLook` holds an id and a look: `Centre`, `Branch` or `Plain`. It calls `board_map_parents`, then counts each card's steps up to a card with no parent. Zero steps gives `Centre` and one gives `Branch`. Two or more give `Plain`. A card in a loop with no centre card is `Centre`. Cards with no curve are left out, so they draw as plain notes. It saves nothing, so it runs on every board load, not only after a layout.
7. **Branch tones (R-WB-16).** `board_branch_tone(color: String) -> BranchTone`. A `BranchTone` holds three hex strings: `fill`, `line_light` and `line_dark`. The table is in the Design Brief, revision 5. White gives fill `#55525c` and the plain inks as lines. Any other name fails like R-WB-03. One test works out WCAG contrast in Rust. It checks white on every fill at 4.5 to 1. It checks `line_light` on `#dad6df` at 3 to 1. It checks `line_dark` on `#3e3b42` at 3 to 1.

Each of the seven is `#[uniffi::export]` and gets Rust tests (see Testing Plan). The whole map is at most 800 cards, so one layout is a few thousand sums. Swift can call it on every size change.

**What stays in Swift.**

1. **Words to size (R-WB-11).** Swift measures the words with the 14-point medium font. The text may be up to 216 points wide, which is 240 minus two 12-point pads. Width is the measured width plus 24, held between 120 and 240. Height is the measured height plus 24, rounded up, at most 4,000. Words draw centred across and down.
2. **Which notes fit (Q10).** A note fits when a curve starts or ends on it. `AppModel+Whiteboard.swift` also keeps a set of card ids made in brainstorm mode, for this run of the app. Every other note keeps its size.
3. **Running the layout.** After each of the person's own map changes, Swift calls `board_map_layout`. Those changes are adds, removals, size changes, collapses, expands and finished drags. It compares each new place with the saved one. The changed cards glide there over the Design Brief's timing. With Reduce Motion on, they jump. A reload from another writer does not run the layout, so the app never fights an agent.
4. **Drawing the curve.** `BoardCanvasView.arrowPath` gains a curve form. Start is the right side of the parent's toggle. End is the middle of the child's left edge. For a `Plain` child, the end is the left end of its underline, at the card's bottom. Let `d` be half the gap across, but at least 24. The first control point sits `d` right of the start, level with it. The second sits `d` left of the end, level with it. No head is drawn. Hit tests stroke the path 8 points wide. Curves under a collapsed card are not drawn.
5. **Curve colour.** A curve takes the branch colour of the card it ends on. It uses `line_light` or `line_dark` from `board_branch_tone`, so no hex values live in Swift. Each keeps 3 to 1 contrast with its board.
6. **The toggle.** A small round control sits just right of a parent's right edge. It is level with the middle, or with the underline on a `Plain` card. Open, it shows a hollow circle. Collapsed, it shows the `descendants` count. A click flips `collapsed` and does not choose the card. Its VoiceOver label is "Collapse Frontend, 1 card" or "Expand Frontend, 1 hidden card".
7. **Hard zoom stop (R-WB-14).** `magnify(with:)` clamps each pinch step to `BoardEditor.zoomRange` before it is applied.
8. **Drawing the looks (R-WB-16).** `BoardPainter` draws a `Centre` card as a note. It draws a `Branch` card as a pill in `fill`, with white words. The pill's corners are half its height, up to 20. A `Plain` card has no fill or shadow. Its words sit 6 points above a full-width underline in the line tone. All three use the saved size, so a look change moves nothing. A changed look cross-fades over 0.15 seconds.
9. **Plain card highlight box.** Selection, hover and the agent ring draw round a highlight box. It spans the card's width, from 10 points below its top to its bottom. Its corners are 8 points. Selection uses fixed `#0a5fd1` light and `#5ea2ff` dark. The system accent is too faint on the light board. The agent ring uses `#8a6500` light and `#ffd63b` dark, on every item. Map cards show no resize handles.
10. **Tones on a themed board (Shield F1).** A theme tints the page behind the board, so fixed tones can drop under their bar. `board_tones(backdrop, dark)` in the Rust core takes every colour the board can show. It returns each line tone, the plain words, and the selection, agent, centre and focus rings. Each tone keeps its design colour when that reads on every board colour. If not, it steps 2% at a time toward black in light mode, or white in dark mode. Lines and rings need 3 to 1. Words need 4.5 to 1. Swift works out the board colours from the window colour, the theme wash and the grain. It also reads the real page behind the board. That happens 0.35 seconds after a theme, mode or size change. It hides the board's layers for one off-screen drawing and reads 20 small patches. Both sets go to `board_tones`.
11. **Toggle focus and the fold motion.** Tab moves from a map card onto its toggle, then on to the next item. Shift-Tab walks back. A focused toggle shows a 2-point ring, 2 points out, in the focus tone. Space folds or unfolds it. A collapse shrinks each hidden card and line onto its toggle as it fades. It ends at 5% size after 0.2 seconds. An expand grows them back out. With Reduce Motion they only fade, over 0.15 seconds.

**Key flow.**

| Action | Calls, in order |
|---|---|
| Tab | `update_board_items` for this card's words and size. A layout run with the new card (ref `new`, 120 by 40) as the last child of this card. Colour from `board_branch_color` if this is a centre card, else this card's colour. Then one `add_board_items` call with the card at its laid-out place and a curve from this card to `new`. Other cards glide but are not saved yet. |
| Tab on a collapsed card | As Tab, with `collapsed` false in the same `update_board_items` call. |
| Return, card has a parent | As Tab, but the new card is the last child of this card's parent. |
| Return, card with no parent | Exactly as Tab (AC 10). |
| Typing changes the size | A layout run. The changed cards glide. Nothing saves. |
| Typing ends | One `update_board_items` call with the words, the size and every moved place. |
| Esc, or ⌘., on an empty new card | One `remove_board_items` call. The curve goes with it through the database cascade. A layout run puts the others back, then their places save. |
| Toggle click or `⌘/` | A layout run with the flipped flag. One `update_board_items` call with `collapsed` and every moved place. |

The card and its curve go in one add call. So they save together or not at all (AC 9). Moved places save in the same update call as the change that caused them (AC 19). A clash or failure there reloads the board. The saved places then show, and the next change lays the map out again. Places are derived from the tree, so nothing is lost.

**Agent side.** The `add_board_items` tool's `shape` list in `core/src/agent.rs` gains `curve`, with a note that it is for arrows. The add and edit tools gain `collapsed`, for notes only. `AGENTS.md` says both in one line each (AC 15).

---

### Design Brief Side Notes

| Side note | Answer in this plan |
|---|---|
| `list_board` item shape | Every field is in `BoardItem`. The names differ a little: `text` covers words, titles and labels. `shape` is the shape type. `z` is the stack place. `color` is the colour name. |
| Change results return saved items | Yes. Adds and updates return saved items with new versions. Remove returns every id it took away, arrows included. |
| The whole stored item on a clash | `Conflict` carries the stored version. The app reloads the board at once, which brings the whole item. |
| An error code string | Swift picks the message by error kind. The `wb_*` codes stay names for tests (assumption 9). |
| Batch add with temporary names for ⌘D | `add_board_items` takes `ref_name` from the app too, not only from agents. |
| Who made the last change (G8) | The reload diff tells the app which items another writer changed. No engine field is needed. |
| Who works out what is inside a section | The app, with the centre-point rule, then one all-or-none move. |

### Data Flow

**The person moves a note.**

1. `WhiteboardView` tracks the drag on screen. `boardBusy` is true.
2. On release, the model calls `update_board_items` with the note's id, version and new place.
3. The engine locks, checks the version, checks the rules, saves, and raises the version.
4. Swift gets the saved note back and calls `replaceLocally`. `boardBusy` goes false.

**An agent adds a note while the tab is open.**

1. The agent calls `add_board_items`. Its own process commits to the file.
2. Within one second the app's poll sees `data_version` change.
3. The app calls `board_items` and redraws. View, zoom and selection stay put.

**Both change the same note.**

1. The agent saves first. The note goes from version 3 to version 4.
2. The app saves with version 3. The engine returns `Conflict` with version 4.
3. The app reloads and shows the clash message. The agent's version stays on screen.

### Build Sequence

1. `core/src/error.rs`: add `Conflict`.
2. `core/src/whiteboard.rs`: types, `check`, the fork steps, the five store functions, the two layout functions, and their tests.
3. `core/src/store.rs`: call `whiteboard::prepare` in `open`, and make `connection()` `pub(crate)`.
4. `core/src/lib.rs`: add `mod whiteboard;` and export its public types.
5. `core/src/transfer.rs` and `samples/sample-data.json`: version 9, with a small board in the sample.
6. `core/src/agent.rs` and `AGENTS.md`: four tools, the hidden remove tool, the `board` command, and the guide block.
7. In `core/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
8. In `linux/`: `cargo test` and `cargo clippy --all-targets`, to prove Linux still builds.
9. Write `project-whiteboard-api-contract.md` from real `openboard board` runs against a `/tmp` store.
10. Swift spike: `BoardCanvasView` with the seeded 800-item board, plus `FrameMeter`. Run both frame checks before going on.
11. Swift: `Presentation.swift` case first, so the build passes. Then the tab, state, actions, view, menus, delete text and import message.
12. Brainstorm mode and Tidy Up, on top of the finished canvas.
13. `./build.sh` with no warnings. Then `tools/snap.sh`, and check the light and dark shots. Then the frame checks again.

### Testing Plan

Every test uses an in-memory store or a file under `/tmp/openboard-test-{id}/`. None touches the real store. Two-writer tests need a real file, because two connections can't share an in-memory store.

| Test (in `whiteboard.rs` unless named) | Proves |
|---|---|
| `upgrading_an_upstream_store_adds_boards_and_keeps_everything` | OB-WB-1-BE AC 1, edge case 1 |
| `a_failed_board_step_changes_nothing` (a view named `board_item` makes the step fail) | OB-WB-1-BE edge case 2 |
| `a_newer_board_schema_is_refused` | `wb_store_newer` |
| `upstream_schema_is_still_eight_steps` | The merge tripwire |
| `an_empty_board_reads_as_an_empty_list` | OB-WB-1-BE AC 2 |
| `items_read_back_to_front_with_sections_first` | OB-WB-1-BE AC 3, R-WB-07 |
| `deleting_a_project_deletes_its_board`, `archiving_keeps_it` | OB-WB-1-BE AC 4, 5 |
| `boards_never_mix_projects` | OB-WB-1-BE AC 6 |
| `new_items_start_at_version_one` | OB-WB-2-BE AC 1 |
| `a_change_saves_only_named_fields_and_raises_the_version` | OB-WB-2-BE AC 2 |
| `a_stale_version_is_refused_with_the_current_one` | OB-WB-2-BE AC 3, edge case 1 |
| `removing_an_item_removes_its_arrows` | OB-WB-2-BE AC 4 |
| `removing_a_section_keeps_what_was_inside` | OB-WB-2-BE AC 5 |
| `every_rule_edge_is_checked` (one table of values, see Numeric Oracles) | OB-WB-2-BE AC 6, R-WB-01 to 05 |
| `the_801st_item_is_refused` | OB-WB-2-BE AC 7 |
| `one_bad_item_saves_nothing_in_a_batch` | OB-WB-2-BE AC 8, edge case 5 |
| `arrows_must_join_two_items_on_one_board` | R-WB-08, OB-WB-2-BE edge case 4 |
| `two_writers_on_one_file_clash_cleanly` | R-WB-06 across connections, `data_version` changes |
| `a_first_child_sits_48_right_and_level` (replaces `free_spot_below_and_right_keep_the_gaps`) | R-WB-13, OB-WB-12-FE AC 11 |
| `children_sit_12_apart_centred_on_the_parent` | R-WB-13, OB-WB-12-FE AC 8, 18 |
| `a_growing_card_moves_the_rest_of_the_map` | OB-WB-12-FE AC 17, edge case 7 |
| `subtrees_take_their_own_height_and_never_overlap` | OB-WB-12-FE AC 18 |
| `a_collapsed_subtree_is_hidden_and_takes_no_room` | R-WB-15, OB-WB-12-FE AC 23, 24 |
| `the_centre_card_never_moves` | R-WB-13 |
| `a_curve_loop_is_left_in_place` | OB-WB-12-FE edge case 11 |
| `a_layout_past_the_edge_is_refused` (replaces `free_spot_past_the_edge_is_refused`) | R-WB-04, OB-WB-12-FE error 3 |
| `the_older_curve_is_the_parent` | Q9, OB-WB-12-FE AC 20, edge case 5 |
| `straight_arrows_make_no_parent` | OB-WB-12-FE edge case 6 |
| `only_notes_can_be_collapsed` | R-WB-15, OB-WB-12-FE error 5 |
| `collapsed_is_saved_and_raises_the_version` | OB-WB-12-FE AC 25 |
| `step_two_adds_collapsed_to_an_old_board` | Upgrade step 2, counter 2 |
| `arrows_take_no_shape_or_a_curve` | R-WB-10, OB-WB-12-FE AC 2 |
| `branch_colours_skip_the_centre_and_go_round` | R-WB-12, OB-WB-12-FE AC 13 |
| `board_map_looks_follow_the_place_in_the_tree` | R-WB-16, OB-WB-12-FE AC 30, 37 |
| `board_map_looks_shift_up_when_a_centre_card_goes` | OB-WB-12-FE AC 36, edge case 15 |
| `board_map_looks_treat_a_loop_as_centre_cards` | R-WB-16, OB-WB-12-FE edge case 11 |
| `board_branch_tone_keeps_words_and_lines_readable` | R-WB-16, OB-WB-12-FE AC 31, 32, 37 |
| `board_branch_tone_refuses_an_unknown_colour` | R-WB-03, R-WB-16 |
| `tidy_up_makes_a_square_grid_in_reading_order` | OB-WB-11-FE AC 1, 2, 3 |
| `tidy_up_cells_fit_the_largest_item` | OB-WB-11-FE edge case 1 |
| `tidy_up_past_the_edge_is_refused` | OB-WB-11-FE edge case 3 |
| `agent.rs`: `mcp_lists_board_tools_but_not_removal` | OB-WB-3-BE AC 1, 6 |
| `agent.rs`: `agents_add_items_joined_by_refs` | OB-WB-3-BE AC 3, 4, edge case 3 |
| `agent.rs`: `more_than_fifty_items_are_refused` | `wb_too_many` |
| `agent.rs`: `board_command_lines_become_tool_calls` | command forms, `--yes` |
| `agent.rs`: `the_guide_explains_the_board` | OB-WB-3-BE AC 7 |
| `transfer.rs`: `boards_round_trip_with_ids_and_versions` | OB-WB-4-BE AC 1, 3 |
| `transfer.rs`: `one_project_exports_only_its_board` | OB-WB-4-BE AC 2 |
| `transfer.rs`: `merge_overwrites_items_and_keeps_their_arrows` | OB-WB-4-BE AC 4, and no `INSERT OR REPLACE` |
| `transfer.rs`: `version_eight_files_import_with_empty_boards` | OB-WB-4-BE AC 5 |
| `transfer.rs`: `dangling_arrows_are_dropped_and_counted` | OB-WB-4-BE AC 6 |
| `transfer.rs`: `a_board_over_800_items_is_refused` | OB-WB-4-BE edge case 1 |
| `transfer.rs`: `bundled_sample_data_imports` (extended) | OB-WB-4-BE AC 7 |
| `transfer.rs`: `curve_arrows_round_trip` | R-WB-10 with OB-WB-4-BE AC 3 |
| `transfer.rs`: `collapsed_cards_round_trip` | R-WB-15 with OB-WB-4-BE AC 3 |
| `agent.rs`: `the_add_tool_lists_the_curve_shape` | OB-WB-12-FE AC 15 |
| `agent.rs`: `the_edit_tool_takes_collapsed` | OB-WB-12-FE AC 15 |

The SRS checks the FE tickets by hand. That runs on the built app with a `/tmp` store. AC 8 of OB-WB-10-FE also gets the two frame checks in "Measuring Smoothness". `tools/snap.sh` covers light and dark.

### Numeric Oracles

Each number below comes from an SRS rule by a shown formula.

- Rule edges for `every_rule_edge_is_checked`: accept -100,000 and 100,000, refuse -100,001 and 100,001. Accept sizes 24 and 4,000, refuse 23 and 4,001. Accept a section width of 20,000, refuse 20,001. Accept 4,000 characters, refuse 4,001. Accept 80, refuse 81. Accept 2 and 4,000 points, refuse 1 and 4,001. Each edge is the rule's limit, plus or minus 1.
- Most points on one board: 800 items x 4,000 points = 3,200,000 points.
- Largest pen line in storage: each pair like `[4000,4000]` is 11 characters. n pairs need n - 1 commas and 2 brackets. So 11 x 4,000 + 3,999 + 2 = 48,001 bytes.
- Largest board of pen lines: 48,001 x 800 = 38,400,800 bytes, about 36.6 MiB. This drives SRS question Q5.
- Largest words on one board: 4,000 characters x 4 bytes in UTF-8 x 800 items = 12,800,000 bytes.
- Frame time: 1,000 ms / 120 = 8.33 ms at 120 Hz. 1,000 ms / 60 = 16.67 ms at 60 Hz.
- The 95% rule over a 10 s run at 120 Hz: 10 x 120 = 1,200 frames. At most 1,200 x 0.05 = 60 may be slow.
- Every note painted at full size: a 160 by 120 note on a 2x screen is 320 x 240 pixels. At 4 bytes a pixel that is 307,200 bytes. Times 800 = 245,760,000 bytes, about 234.4 MiB.
- One screen of pictures: the canvas is 1,232 by 835 pt. At 2x that is 2,464 x 1,670 = 4,114,880 pixels. Times 4 bytes = 16,459,520 bytes, about 15.7 MiB.
- Words at the detail line: 14 pt x 0.25 = 3.5 pt on screen.
- Snap reach in board points: 6 / zoom. At 10% that is 60. At 400% it is 1.5.
- Snap search: 800 items x 3 lines = 2,400 values per axis. A binary search takes about 12 steps, since 2 to the 12th is 4,096. Three lookups per axis make about 36 steps.
- Tidy Up columns: 7 items give ceil(2.65) = 3 columns and ceil(7 / 3) = 3 rows. With 2 or 4 items the grid has 2 columns, and with 5 it has 3.
- Tidy Up places: seven 160 by 120 notes from (100, 200). Item 4 sits in column 1, row 1, at (100 + 184, 200 + 144) = (284, 344). Item 6 sits in column 0, row 2, at (100, 200 + 288) = (100, 488).
- Free spot: from a 160 by 120 note at (0, 0), Return gives (0, 0 + 120 + 24) = (0, 144). Tab gives (0 + 160 + 64, 0) = (224, 0).
- Map layout, one child: a 120 by 40 "Keyhub" at (0, 0). Its child sits at x = 0 + 120 + 48 = 168. Its top is 0 + floor((40 - 40) / 2) = 0, level with "Keyhub".
- Map layout, three children of 40: the column is 3 x 40 + 2 x 12 = 144 tall. Its top is floor((40 - 144) / 2) = -52. "Backend" sits at y -52, "Mobile" at 0 and "Frontend" at 52.
- A card grows: "Backend" goes from 40 to 57. The column is 57 + 40 + 40 + 24 = 161. Its top is floor((40 - 161) / 2) = -61. "Backend" moves to -61, "Mobile" to -61 + 57 + 12 = 8, and "Frontend" to 60.
- Collapse: "Frontend" has two 40-point children, so its band is 40 + 12 + 40 = 92. The column is 40 + 40 + 92 + 24 = 196, with top -78. "Backend" sits at -78 and "Mobile" at -26. Collapsing "Frontend" makes its band 40. The column is 144 again, so "Backend" and "Mobile" move down 26.
- Layout cost: each card is placed once, and each curve read once. At 800 cards that is a few thousand sums per run.
- Branch colours: a yellow centre with no children gives peach. With peach, pink and green used, it gives blue. With all five used, 5 mod 5 = 0 gives peach. A white centre with all six used gives yellow.
- Card looks: centre, child and grandchild give `Centre`, `Branch` and `Plain`. A great-grandchild is still `Plain`. Removing the centre makes the child `Centre` and the grandchild `Branch`.
- Pill corners: a one-line pill is 41 tall, so its corner is min(41 / 2, 20) = 20. A 58-point pill also gets 20.
- Plain card words: a 41-point card has 17 points of words. The underline sits at the bottom, and the words end 6 above it. So the words start 41 - 1.8 - 6 - 17 = 16.2 points down, about 16. The highlight box starts at 10, 6 above the words.
- Tone contrast: white on green `#267a3c` is 5.34 to 1. White on yellow `#8a6500` is 5.33 to 1, the lowest. Yellow `#8a6500` on `#dad6df` is 3.72 to 1, the lowest light line. Blue `#74abff` on `#3e3b42` is 4.72 to 1, the lowest dark line.
- Card fit: 120 = 96 + 2 x 12 at the narrowest. 240 = 216 + 2 x 12 at the widest. One 14-point line is about 17 points tall, so 17 + 24 = 41, about 40.
- Free spot worst case (before OB-WB-12-FE): the smallest step is 24 + 24 = 48 points over a 200,000-point range. That is ceil(200,000 / 48) = 4,167 steps of up to 800 box tests each.
- Slowest live update: an agent write just after a poll tick waits 1 s for the next tick. Then the board reload runs. Total = 1 s + reload time. OB-WB-8-FE AC 1 asks for 2 s, so a reload must stay under 1 s. That is the same budget as OB-WB-5-FE AC 7.

### Requirement Map

| SRS item | Where it is built |
|---|---|
| OB-WB-1-BE | `board_item`, `fork_schema`, `whiteboard::prepare`, `board_items`, project cascade |
| OB-WB-2-BE | `add_board_items`, `update_board_items`, `restack_board_item`, `remove_board_items`, `check`, `Conflict` |
| OB-WB-3-BE | four `TOOLS` entries, hidden `remove_board_items`, `board` command, `AGENTS.md` block |
| OB-WB-4-BE | `VERSION` 9, `board_items` in `ExportFile`, `check_file`, `import_items`, `ImportSummary` fields, sample data |
| OB-WB-5-FE | `ProjectTab.whiteboard`, `WhiteboardView`, `boardViewports`, zoom menu items |
| OB-WB-6-FE | `AppModel+Whiteboard.swift` actions, write on release, `attemptBoard`, remove prompt |
| OB-WB-7-FE | arrow adds through `add_board_items`, edge points drawn from item boxes |
| OB-WB-8-FE | poll skip rule, `reloadBoard` scope, editor keeps its copy, clash message |
| OB-WB-9-FE | `isBrainstorming`, `board_map_layout`, note plus curve in one `add_board_items` call |
| OB-WB-10-FE | `BoardCanvasView` layer tree, `NSScrollView` zoom and glide, picture steps, detail line, snap lists, `FrameMeter` |
| OB-WB-11-FE | `board_tidy_up`, one `update_board_items` batch, glide after save |
| OB-WB-12-FE | `check` arrow shapes and collapsed, `board_map_parents`, `board_branch_color`, `board_map_layout`, `board_map_looks`, `board_branch_tone`, upgrade step 2, Swift word sizing, curve path and shades, toggle, glide, card plus curve in one `add_board_items` call |
| R-WB-01 to R-WB-08 | `whiteboard::check`, plus the database links for R-WB-08 |
| R-WB-09 | `board_tidy_up` in `whiteboard.rs` |
| R-WB-10, R-WB-12, R-WB-13 | `check`, `board_branch_color`, `board_map_parents` and `board_map_layout` in `whiteboard.rs`. Curve shades in `BoardPainter.swift`. |
| R-WB-16 | `board_map_looks` and `board_branch_tone` in `whiteboard.rs`. Looks and highlight boxes drawn in `BoardPainter.swift` and `BoardCanvasView.swift`. |
| R-WB-15 | `collapsed` column and step 2, `check`, `board_map_layout` hidden flags, the Swift toggle and `⌘/` |
| R-WB-11, R-WB-14 | Swift word sizing in `AppModel+Whiteboard.swift`. The zoom clamp in `BoardCanvasView.magnify(with:)`. |
| Error codes | `NotFound`, `InvalidInput`, `Storage`, `Import`, new `Conflict`. `wb_load_failed` is the Swift text for a `Storage` error on read. |

### Security

- **Who can write.** Anyone who can open the file, as today. The SRS sets no permission rules.
- **Agents can't wipe a board through MCP.** Removal is command-only and needs `--yes`. This matches the task tools.
- **No SQL injection.** Every value is a bound `?` placeholder. The remove list builds one `?` per id, never by joining text.
- **No code runs from board words.** The canvas draws words as plain text. No Markdown links, no web content.
- **Private words stay local.** They live in the file and in exports, like task notes today.
- **Big inputs are capped early.** 50 items a call and 4,000 points an item cap the work after a call is parsed.

### Scalability

- One board read is one query on `board_item_by_project`. At most 800 rows come back. The sort by section then `z` runs in memory.
- No call loops one query per item, except updates. Those are capped at 800 per batch, all inside one lock.
- Deleting an item finds its arrows through `board_item_by_from` and `board_item_by_to`, so no full scan.
- Many agents queue on SQLite's single write lock. Each board write holds it for a few milliseconds.
- No background jobs. Nothing here is slow enough to need one.

### Performance

- Opening an 800-item board means one indexed query plus decoding points. It must stay under 1 s on an M1 (OB-WB-5-FE AC 7).
- The worst case is 36.6 MiB of pen points. That would miss the 1 s goal. SRS question Q5 proposes a board-wide cap.
- Pan and zoom change one transform on the graphics chip. No item repaints while they run.
- Only items in view hold a picture, so picture memory stays near one screen, about 15.7 MiB.
- Below 25% zoom, items are plain blocks with no picture and no words.
- A drag frame touches only the dragged layers, their arrows and one snap search.
- The poll reads the board only when it is on screen and the file changed.
- Moving a pen line rewrites 2 numbers, not 4,000 points, because points are relative.
- The release check: seed an 800-item board in a `/tmp` store, open the tab, and time it. Then run both frame checks.

### Failure Modes

| What goes wrong | What the design does |
|---|---|
| Two writers change one item | The second gets `Conflict` with the stored version. Nothing of theirs saves. |
| A batch has one bad item | The locked step rolls back. Nothing saves. |
| An upgrade step fails half way | Its save step rolls back. The counter stays where it was. |
| An older fork build opens a newer board schema | It refuses with the `wb_store_newer` message and changes nothing. |
| Igor's app opens our file | It works and ignores boards. Its exports leave boards out. |
| Upstream adds a step 9 | It runs as normal. Our tripwire test fails until the checklist is done. |
| Merge import uses `INSERT OR REPLACE` by mistake | Arrows would vanish. A named test catches it. |
| The write lock is held for over 5 s | SQLite returns busy, shown as a `Storage` error. The app's item goes back to where it was. |
| An agent removes an item mid-edit | The save returns `NotFound`. The app reloads and says so. |
| The project is deleted while its board is open | `reload` already sends the app to Home. The board empties with it. |
| A board read fails | The tab shows the `wb_load_failed` text and a Try Again button. |
| Frames drop below 95% on 800 items | The spike catches it before the screens are built. Fallbacks come in a set order. |
| Pictures look soft during a pinch | They repaint at the right step when the pinch ends. |
| The brainstorm note and arrow can't both fit | The engine refuses both. The full-board message shows. |
| Tidy Up clashes with an agent | Nothing moves, because the save happens before the glide. |
| Reduce Motion is switched on mid-session | The app sees the change and stops app-started glides at once. |
| A brainstorm card and its curve can't both fit | The engine refuses both. The full-board message shows, and typing stays in the card. |
| An older fork build imports a file with curves | Its `check` refuses the arrow shape, so the import changes nothing. The build is unreleased, so no file version bump. |
| A card grows next to other cards | The layout moves every other card in the map to keep the gaps (SRS Q11). |
| The save of moved places clashes or fails | The board reloads with the saved places. The next change lays the map out again. |
| Curves form a loop | Cards in the loop keep their places. The layout ends, since each card is placed once. |
| An older fork build opens a file after step 2 | It refuses with the `wb_store_newer` message and changes nothing. |
| An agent adds a curve while the map is open | It draws at once. The map lays out at the person's next change, so the two writers never fight. |

### Files to Create / Modify

| File | Action | Role |
|------|--------|------|
| `core/src/whiteboard.rs` | Create | Types, rules, fork upgrade steps, five store functions, two layout functions, import and export helpers, tests |
| `core/src/error.rs` | Modify | Add `Conflict { id, version }` |
| `core/src/store.rs` | Modify | Call `whiteboard::prepare` in `open`. Make `connection()` `pub(crate)`. |
| `core/src/lib.rs` | Modify | `mod whiteboard;` and `pub use` of its types |
| `core/src/transfer.rs` | Modify | `VERSION` 9, `board_items`, Replace delete, import call, summary fields |
| `core/src/agent.rs` | Modify | Four tools, hidden remove tool, `board` command, tests |
| `AGENTS.md` | Modify | One "Whiteboard" block in the agent guide |
| `samples/sample-data.json` | Modify | Version 9, one small board |
| `Sources/OpenBoard/Presentation.swift` | Modify | `.Conflict` case in `userMessage`. Needed for the build. |
| `Sources/OpenBoard/AppModel.swift` | Modify | `ProjectTab.whiteboard`, stored board state, `reloadBoard`, `replaceLocally`, poll skip rule |
| `Sources/OpenBoard/AppModel+Whiteboard.swift` | Create | Board actions and `attemptBoard` |
| `Sources/OpenBoard/WhiteboardView.swift` | Create | SwiftUI shell: floating toolbar, banner, brainstorm keys, canvas host |
| `Sources/OpenBoard/AppKit/BoardCanvasView.swift` | Create | `NSScrollView` and layer tree, gestures, snapping, picture steps, hit tests |
| `Sources/OpenBoard/Testing/FrameMeter.swift` | Create | Counts slow frames with the display link. `TEST_TOOLS` only. |
| `Sources/OpenBoard/Testing/SeedData.swift` | Modify | An 800-item board seed |
| `Sources/OpenBoard/Testing/SnapshotRunner.swift` | Modify | Scripted pan, zoom and drag runs that log `FRAMES` lines |
| `Sources/OpenBoard/ProjectView.swift` | Modify | Whiteboard case in both tab switches |
| `Sources/OpenBoard/SidebarView.swift` | Modify | Tab symbol for the sidebar |
| `Sources/OpenBoard/AppCommands.swift` | Modify | Zoom, Duplicate, Select All, Remove, Brainstorm and Tidy Up menu items |
| `Sources/OpenBoard/ContentView.swift`, `ManageProjectsView.swift` | Modify | Delete warning names the whiteboard. `ContentView` also hides the sidebar in brainstorm mode. |
| `Sources/OpenBoard/DataTransfer.swift` | Modify | Import message counts board items |
| `core/src/whiteboard.rs` (OB-WB-12-FE) | Modify | Arrow shape and collapsed checks, step 2, `board_map_parents`, `board_branch_color`, `board_map_layout`, `board_map_looks`, `board_branch_tone`, tests. `board_free_spot` goes. |
| `core/src/agent.rs`, `AGENTS.md` (OB-WB-12-FE) | Modify | `curve` in the add tool's shape list, `collapsed` in the add and edit tools, and the guide |
| `core/src/transfer.rs` (OB-WB-12-FE) | Modify | Round trip test for `collapsed` |
| `Sources/OpenBoard/AppModel+Whiteboard.swift` (OB-WB-12-FE) | Modify | Fit set, word sizing, layout runs, Return, Tab and collapse flow |
| `Sources/OpenBoard/AppKit/BoardCanvasView.swift` (OB-WB-12-FE) | Modify | Curve path and hit test, toggle and its VoiceOver label, glides, live resize while typing, hard zoom clamp, plain card highlight box |
| `Sources/OpenBoard/AppKit/BoardPainter.swift` (OB-WB-12-FE) | Modify | Centred words, the three card looks and the underline, curve shades from `board_branch_tone` |
| `Sources/OpenBoard/AppCommands.swift` (OB-WB-12-FE) | Modify | Collapse Branch or Expand Branch on `⌘/` |
| `documents/features/whiteboard/project-whiteboard/project-whiteboard-api-contract.md` | Create during build | Written from real command runs only |

---

## Observations

- The SRS now carries my first-round findings as rules and as questions Q3 to Q5. This plan follows them.
- The drawing approach changed from one SwiftUI `Canvas` to a layer tree. The engine and storage did not change for tickets 9 to 11, apart from two pure layout functions.
- The edits to Igor's files did not grow. `store.rs` gets one line and `error.rs` one kind. `transfer.rs`, `agent.rs`, `lib.rs` and `AGENTS.md` get small additions.
- The QA Context Pack path in the SRS still does not exist on disk.

## Questions / Blockers

No blockers. These points in the SRS are unclear or clash:

1. OB-WB-10-FE AC 1 wants a floating toolbar. The Design Brief puts the tools in the header strip and turns down a floating rail. The SRS should win, because brainstorm mode hides the header (OB-WB-9-FE AC 2).
2. OB-WB-10-FE AC 10 says the view must not glide with Reduce Motion. AC 5 says a flick glides as it does elsewhere on the Mac. The Mac keeps flick glides with Reduce Motion on. I read AC 10 as app-started glides only.
3. OB-WB-10-FE AC 6 says "within 6 points". It does not say screen or board points. The plan uses screen points, so snapping feels the same at every zoom.
4. OB-WB-11-FE edge case 2 suggests the save comes after the glide. Error 2 says items glide back. The plan saves first, then glides, so a clash is caught before anything moves.
5. OB-WB-11-FE AC 1 says "top row first" but loose notes rarely share a row. The plan groups rows by centre, with half the tallest box as the limit.
6. OB-WB-11-FE does not say where a small item sits in a big cell. The plan uses the cell's top-left.
7. R-WB-09 says "between items". It does not say if sections block a new note. The plan lets notes land inside sections.
8. OB-WB-10-FE edge case 3 says "at 10% zoom". The plan drops words below 25%, to match the grid fade in AC 2.
9. Brainstorm Tab and the Design Brief's G11 both use Tab. They don't clash, because brainstorm Tab acts only while typing. QA should still test both.
10. `⌘.` is the Mac's standard "cancel" key. A menu item should take it before a text field does. QA should check it while typing.

Decisions for Mclord, each with my recommendation:

- **SRS Q3, Q4 and Q5** stand as written. They are the separate upgrade counter, `⇧⌘0` and a 200,000-point board cap.
- **SRS Q8, keeping place and zoom after a restart.** The architecture allows it with one settings write per project. I now recommend yes, in line with Pixel.
- **D4. Floating toolbar or header strip** (question 1). Recommend the floating toolbar.
- **D5. Tidy Up save timing** (question 4). Recommend save first, then glide.
- **D6. Snap distance in screen points** (question 3). Recommend screen points.
- **SRS Q9 to Q11** were decided by Mclord on 08/12/2026. This plan follows them.
- **SRS Q12, items outside the map.** Recommend the layout ignores them, so map cards may sit over them.
- **SRS Q13, dragging a map card.** Recommend the card settles back into its column, in the order where it was dropped.

## Assumptions Log

| Assumption | Why | Who can change it |
|---|---|---|
| Arrow ends can't change after creation | No SRS ticket asks for it | Mclord |
| Remove needs no version | The SRS inputs list ids only | Mclord |
| `wb_*` codes are names for tests and docs, not runtime fields | Existing errors carry no codes | Mclord |
| A brainstorm note copies the current note's size | R-WB-09 gives gaps, not sizes | Mclord, Pixel |
| A lone card made in brainstorm mode fits its words only until the app quits | Q10 names no saved field for it | Mclord |
| Children keep their order by current top edge | Mclord gave gaps and centring, not order | Mclord |
| Words hide below 25% zoom | 14 pt words are 3.5 pt there | Pixel |
| Pictures repaint 150 ms after the last zoom step | Fast enough to look instant, slow enough to skip mid-steps | Forge after the spike |
| A Metal renderer is not needed | Layers move on the graphics chip already. The spike confirms or refutes this. | Forge after the spike |

---

## Changelog

| Date | Change |
|---|---|
| 2026-12-07 | First Architecture Plan for SPEC4 OB-WB-001. |
| 2026-12-07 | Revised for SRS tickets 9 to 11 and rule R-WB-09. Drawing moves from one SwiftUI `Canvas` to a Core Animation layer tree in an `NSScrollView`. Added layout functions, frame measuring, brainstorm and Tidy Up flows, and Design Brief side notes. |
| 2026-12-08 | Added "Mind-Map Brainstorm (OB-WB-12-FE)". The arrow shape check, branch colour pick and map spot move into the Rust core. Swift keeps word sizing, parent lookup, curve drawing and the hard zoom clamp. Updated the Requirement Map, Testing Plan, Numeric Oracles, Failure Modes and file list. |
| 2026-12-08 | Mclord's answers. The parent lookup and a full map layout now live in the Rust core, with tests. `board_free_spot` goes. Upgrade step 2 adds the saved `collapsed` column under the `fork_schema` counter. Swift measures words, draws curves, shades and toggles, and glides cards. Added `⌘/` for collapse. Removed the old "nothing moves" failure mode. |
| 2026-12-08 | Mclord chose the MindMeister card look, option B (SRS R-WB-16). Added `board_map_looks` and `board_branch_tone` to the Rust core, with a contrast test. Curve shades now come from the core. Swift draws the three looks and the plain card highlight box. Curves end on a plain card's underline. Data does not change. Updated the rule table, Testing Plan, Numeric Oracles, Requirement Map and file list. |
| 2026-12-08 | Build notes. An open toggle is a hollow circle, not a minus. The agent ring colours apply to every item. |
| 2026-12-08 | Repair round 1. Added `board_tones` for themed boards (Shield F1), toggle focus with Space (F2), and the shrink into the toggle (F3). |
