ARTIFACT
--------
Type: SRS Document
Feature: Project Whiteboard
Spec ID: OB-WB-001
Produced by: Flash (SPEC4, standalone)
Execution mode: standalone
Input artifacts: Mclord's request in chat on 07/12/2026, a study of Claude's Whiteboard type, a read of the OpenBoard code
Status: PENDING APPROVAL
Next gate: Mclord approval (approve: yes)
Evidence: documents/PROJECT_MAP.md, core/src/db.rs, core/src/model.rs, core/src/store.rs, core/src/agent.rs, core/src/transfer.rs, Sources/OpenBoard/AppModel.swift, Sources/OpenBoard/ProjectView.swift, Sources/OpenBoard/AppCommands.swift, Sources/OpenBoard/ContentView.swift, Sources/OpenBoard/ManageProjectsView.swift

REQUIRED SKILLS USED
--------------------
- voice — PASS — voice-check.py run on this file, 0 blocking findings
- context-node-gate — N/A (standalone SPEC4, no Jax context tree: read documents/PROJECT_MAP.md and the code files listed under Evidence)
- srs-functional — PASS — tickets produced: 11, BE/FE split: yes. Engine and agent tools are BE. Mac screens are FE
- numeric-oracle-check — N/A (standalone SPEC4, no formula-derived numbers: every limit is a chosen rule, listed once in Shared Rules)

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone (no RunState run id); write authorization: standalone write on branch feature/project-docs; input artifacts checked: chat request, PROJECT_MAP.md, code read; template contract: templates/SRS-TEMPLATE.md + skills/srs-functional.md; required output: SRS Document at blueprint/project-whiteboard-srs.md; forbidden output: architecture-only handoff or implementation code; DA entry: N/A in standalone
EXIT: PASS — run: standalone; output checked: blueprint/project-whiteboard-srs.md; template sections checked: SRS validator run; required-skill evidence checked: 4/4; voice check: PASS (0 blocking findings); DA exit: N/A in standalone; next-stage eligibility: Mclord approval

# SRS — Project Whiteboard (whiteboard)

**Spec ID:** OB-WB-001
**Module:** whiteboard
**Sub-feature:** project-whiteboard
**Prepared by:** Flash (SPEC4, standalone)
**Date:** 07/12/2026
**Status:** Draft, waiting for approval
**Branches:** none yet. Build goes on `feature/whiteboard`, cut from `develop`.

Each project gets its own whiteboard. A whiteboard is a big open space for notes, shapes, words, arrows and pen lines.

Tickets are split BE and FE. BE means the Rust engine in `core/` and the `openboard` agent command. FE means the Mac screens in `Sources/OpenBoard/`.

OpenBoard has no web server. Each error names its engine error kind and a short code. The kinds are `InvalidInput`, `NotFound`, `Storage`, `Import` and the new `Conflict`. It also shows the nearest web status number, like 409 for a clash. That keeps it in line with other Team Alpha specs. The `wb_` codes are names for tests and docs. The engine does not send them.

The FE tickets depend on the engine contract at `documents/features/whiteboard/project-whiteboard/project-whiteboard-api-contract.md`. It gets written from real test runs during the BE build.

Proposed IDs follow `OB-WB-[number]-[BE|FE]`. Please confirm them before any tracker tickets are made.

---

## Words used in this spec

| Term | Meaning |
|---|---|
| Board | The one whiteboard that belongs to a project. |
| Item | One thing on a board: a note, shape, text, section, arrow or pen line. |
| Note | A coloured square with words, like a sticky note. |
| Shape | A box, rounded box, circle or diamond. It can hold words. |
| Text | Words with no box around them. |
| Section | A big titled area that groups other items. |
| Arrow | A line that joins two items. It can carry a short label. |
| Pen line | A free line drawn by hand. |
| Version | A counter on each item. It goes up by one on every saved change. |
| Writer | Anything that changes the board: the app, or an agent using the `openboard` command. |
| Inside a section | An item is inside a section when the item's centre point lies within the section's box. |
| Brainstorm mode | A full-window view of the board with the sidebar and project header hidden, built for adding ideas fast with the keyboard. |
| Current note | In brainstorm mode, the note being typed in, or else the last note chosen. |
| Floating toolbar | The small bar of tools that floats over the board, instead of sitting in the project header. |

---

## Shared rules (written once, used by every ticket)

| Rule ID | Rule |
|---|---|
| R-WB-01 Words | Notes, shapes and text hold up to 4,000 characters. A character is one Unicode code point, counted the same way in the engine and the app. Some emoji count as two or more. Line breaks are allowed. Any letters, numbers, signs and emoji are allowed. Empty is allowed. Leading and trailing spaces are kept. |
| R-WB-02 Short names | Section titles and arrow labels hold up to 80 characters. They take no line breaks. Empty is allowed. |
| R-WB-03 Colours | Notes, shapes and sections take a fill: yellow, peach, pink, green, blue, purple, white. Text, arrows and pen lines take an ink: ink, red, blue, green, purple. Any other name is refused. |
| R-WB-04 Place and size | Positions are whole numbers from -100,000 to 100,000. Notes, shapes, text and sections have a width and height in whole numbers from 24 to 4,000. Sections may be up to 20,000. Zero, negative and decimal sizes are refused. Arrows have no size. A thin pen line's box is padded up to 24. |
| R-WB-05 Limits | A board holds at most 800 items. A pen line holds 2 to 4,000 points. A cap on pen points for a whole board is open question Q5. |
| R-WB-06 Version check | A change must name the version the writer last saw. If the stored version is newer, the change is refused and nothing is saved. A new item starts at version 1. |
| R-WB-07 Stacking | Later items sit on top of earlier ones. Sections always sit behind every other kind. |
| R-WB-08 Same board | An arrow may only join two items on the same board. It may not join to another arrow or to itself. |
| R-WB-09 Free spot | A new note in brainstorm mode, or a Tidy Up grid, keeps 24 points between items. A note joined by an arrow sits 64 points away. |

---

## Ticket 1 of 11 — Whiteboard Storage and Reading (BE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-1-BE |
| **Title** | Store a Board per Project and Read It (BE) |
| **Description** | The engine keeps one board for every project. Each item is saved as its own row, with a version. Writers can read all items of one project's board in stacking order. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | System, called by the Mac app or an agent |
| **User Story** | As a person planning a project, I want my board saved with the project so that it is there each time I open it. |
| **Pre-conditions** | 1. The data file has been upgraded to the new layout. <br>2. The project exists. |
| **Inputs** | 1. Project id. |
| **Data & Dependencies** | 1. A new board upgrade step, kept apart from Igor's `MIGRATIONS` list in `core/src/db.rs` (open question Q3). <br>2. `core/src/store.rs`, the object the app and agents call. <br>3. Shared rules R-WB-01 to R-WB-08. |
| **Process / User Flow** | N/A — backend process |
| **Acceptance Criteria** | 1. When an older data file opens, the engine must add the board storage and keep every project and task unchanged. <br>2. When a project has no items, reading its board must return an empty list, not an error. <br>3. When a board has items, reading must return them in stacking order (R-WB-07), each with its kind, place, size, words, colour and version. <br>4. When a project is deleted, every item on its board must be deleted too. <br>5. When a project is archived, its board must be kept unchanged. <br>6. Reading one project's board must never return another project's items. |
| **Error States & Messages** | 1. [404 NotFound] wb_project_missing — "Nothing found with id {id}." — The caller shows the project list again. <br>2. [500 Storage] wb_store_newer — "The data file was written by a newer OpenBoard (schema {n})." — The user updates the app. Nothing is changed. |
| **Edge Cases** | 1. The file was made by an older OpenBoard: the upgrade runs once, inside one safe step, and nothing else changes. <br>2. The upgrade fails half way: the safe step is rolled back and the old file is left as it was. <br>3. Two writers open the file at once: the second one waits, as it already does for tasks. |
| **Post-conditions** | 1. Every project can have a board, empty by default. |

**System Logic.** On opening, the engine runs any missing upgrade steps in order. The board step adds a table of items tied to a project. Reading picks the project's items and sorts them by stacking order.

---

## Ticket 2 of 11 — Change Items with a Version Check (BE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-2-BE |
| **Title** | Add, Change, Remove and Restack Items (BE) |
| **Description** | Writers can add, change, remove and restack items. Each change is checked against the shared rules first. A change to an existing item must pass the version check, so one writer never wipes out another's newer work. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | System, called by the Mac app or an agent |
| **User Story** | As a person who lets an agent edit my board, I want my newer change kept so that the agent never silently writes over it. |
| **Pre-conditions** | 1. The project exists. <br>2. For a change or removal, the writer has read the item and holds its version. |
| **Inputs** | 1. Add: project id, kind, place, size, words, colour, and for arrows the two joined items. Shapes also take a shape type: box, rounded box, circle or diamond. <br>2. Change: item id, the version last seen, and only the fields that change. <br>3. Remove: one or more item ids. <br>4. Restack: item id and its new position in the stack. |
| **Data & Dependencies** | 1. OB-WB-1-BE storage. <br>2. Shared rules R-WB-01 to R-WB-08. |
| **Process / User Flow** | N/A — backend process |
| **Acceptance Criteria** | 1. When an item is added within the rules, the engine must save it at version 1 and return it with its new id. <br>2. When a change names the stored version, the engine must save only the named fields and raise the version by one. <br>3. When a change names an older version, the engine must refuse it, save nothing, and return the stored item's current version. <br>4. When an item is removed, every arrow joined to it must be removed in the same step. <br>5. When a section is removed, the items inside it must stay on the board. <br>6. When any value breaks a shared rule, the engine must refuse the whole change and save nothing. <br>7. When the board already holds 800 items, adding one more must be refused. <br>8. When several items are moved together, the engine must save all of them or none of them. <br>9. When an item is restacked, only that item's version must go up. |
| **Error States & Messages** | 1. [409 Conflict] wb_version_clash — "Item {id} changed since you read it. Read the board again." — The writer reads the item again and decides. <br>2. [422 InvalidInput] wb_text_too_long — "Words can be at most 4,000 characters." — The writer shortens the words. <br>3. [422 InvalidInput] wb_name_too_long — "A title or label can be at most 80 characters." — The writer shortens it. <br>4. [422 InvalidInput] wb_bad_colour — "'{name}' is not a board colour. Use one of: {list}." — The writer picks a listed colour. <br>5. [422 InvalidInput] wb_bad_size — "Sizes must be whole numbers from 24 to 4,000." — The writer fixes the size. <br>6. [422 InvalidInput] wb_out_of_range — "Positions must be from -100,000 to 100,000." — The writer moves it closer. <br>7. [422 InvalidInput] wb_board_full — "A board holds at most 800 items." — The writer removes items first. <br>8. [422 InvalidInput] wb_bad_arrow — "An arrow must join two different items on the same board." — The writer picks two valid items. <br>9. [404 NotFound] wb_item_missing — "Nothing found with id {id}." — The writer reads the board again. |
| **Edge Cases** | 1. The same change is sent twice: the second one names an old version and is refused, so the change is not doubled. <br>2. An item is removed while another writer changes it: the change returns wb_item_missing. <br>3. A pen line has 1 point or more than 4,000: it is refused with wb_bad_size wording for points. <br>4. An arrow's end item is removed between read and write: the arrow add is refused with wb_bad_arrow. <br>5. A batch of moves has one bad item: nothing in the batch is saved. |
| **Post-conditions** | 1. The board holds only items that meet the shared rules. <br>2. No arrow points at a missing item. |

**System Logic.** Each change opens one database step. The engine checks the rules, then the version, then saves. If any check fails, the step is cancelled. The file's change counter goes up, so the app notices within one second.

---

## Ticket 3 of 11 — Agent Tools for the Board (BE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-3-BE |
| **Title** | Let Agents Read and Change a Board (BE) |
| **Description** | AI agents can read a project's board and add or change items. They use the `openboard` command or its MCP server. MCP (Model Context Protocol) is the standard way AI tools call an app's actions. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | System, called by an AI agent |
| **User Story** | As a person using Claude with OpenBoard, I want Claude to lay out a plan on my project's board so that I can see it and move things around. |
| **Pre-conditions** | 1. The agent can run `openboard` or reach its MCP server. <br>2. The project exists and has a key, like WEB. |
| **Inputs** | 1. Project key. <br>2. For changes: item id, version, and the fields to change. <br>3. For adds: kind, place, size, words, colour. |
| **Data & Dependencies** | 1. OB-WB-2-BE. <br>2. `core/src/agent.rs` tool list and command reader. <br>3. The help text at the top of `AGENTS.md`, which the command prints. |
| **Process / User Flow** | N/A — backend process |
| **Acceptance Criteria** | 1. MCP must list four new tools: `list_board`, `add_board_items`, `update_board_items` and `restack_board_item`. <br>2. `list_board` must return every item with its id, kind, place, size, words, colour and version. <br>3. `add_board_items` must add up to 50 items in one call, all or none. <br>4. Items in one `add_board_items` call may join arrows to each other using short temporary names. <br>5. `update_board_items` must apply the version check (R-WB-06) to every item. <br>6. MCP must not offer removal. The `openboard board remove` command must remove items only with `--yes`. <br>7. The built-in help must explain the board tools and the version check in plain words. |
| **Error States & Messages** | 1. [404 NotFound] wb_project_missing — "No project with key '{key}'. Projects: {keys}." — The agent picks a listed key. <br>2. [409 Conflict] wb_version_clash — "Item {id} changed since you read it. Read the board again." — The agent calls `list_board` and tries again. <br>3. [422 InvalidInput] wb_too_many — "Send at most 50 items in one call." — The agent splits the call. <br>4. [422 InvalidInput] wb_remove_unconfirmed — "Removing items needs --yes." — The agent adds `--yes` if the person agreed. <br>5. Any rule error from OB-WB-2-BE — the same message — the agent fixes the value. |
| **Edge Cases** | 1. The agent sends the same add twice: two copies are added, because adds have no version. The help text warns agents to read first. <br>2. The app is open while the agent writes: the app shows the change within one second. <br>3. The agent names an arrow end that is neither a real id nor a name in the same call: the whole call is refused. |
| **Post-conditions** | 1. Agents can build and edit boards without touching tasks. |

**System Logic.** The command turns each call into the same engine change as the app uses. The engine applies the shared rules and the version check. The tool then returns the saved items with their new versions.

---

## Ticket 4 of 11 — Boards in Export and Import (BE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-4-BE |
| **Title** | Carry Boards Through Export, Import and Daily Backups (BE) |
| **Description** | Export files and the daily backup include every board. Importing a file brings its boards back. Older files without boards still import. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | System, called by the Mac app's Export and Import menu and the daily backup |
| **User Story** | As a person who backs up my work, I want my boards in the backup so that I never lose a plan. |
| **Pre-conditions** | 1. OB-WB-1-BE is in place. |
| **Inputs** | 1. Export: all projects, or one project. <br>2. Import: a JSON file and the mode, Replace or Merge. |
| **Data & Dependencies** | 1. `core/src/transfer.rs`, export file version goes from 8 to 9. <br>2. `samples/sample-data.json`, which a test imports. <br>3. `Sources/OpenBoard/Backups.swift`, which writes the daily export. |
| **Process / User Flow** | N/A — backend process |
| **Acceptance Criteria** | 1. A full export must hold every item of every board. <br>2. A one-project export must hold only that project's board. <br>3. Exporting then importing with Replace must give back identical boards, ids and versions included. <br>4. Importing with Merge must add new items and overwrite items with the same id. <br>5. Importing a version 8 or older file must succeed and give its projects empty boards. <br>6. An imported arrow that points at a missing item must be dropped, and the summary must say how many were dropped. <br>7. The sample data file must include one small board, and its import test must pass. <br>8. When a Merge import would push a board past 800 items, the whole import must be refused. |
| **Error States & Messages** | 1. [422 Import] wb_import_bad_item — "Item {id} in the file breaks a board rule: {rule}." — Nothing is imported. The person fixes or picks another file. <br>2. [422 Import] wb_import_newer — "This file was made by a newer OpenBoard." — The person updates the app. |
| **Edge Cases** | 1. The file has more than 800 items for one board: the import is refused with wb_import_bad_item. <br>2. Merge brings an item for a project not in the file or the store: the item is skipped and counted. <br>3. The daily backup runs while an agent writes: the backup holds a complete earlier state. |
| **Post-conditions** | 1. Boards survive backup, export and import. |

**System Logic.** Export adds a list of board items to the file. Import checks every item against the shared rules before it saves anything.

---

## Ticket 5 of 11 — Whiteboard Tab and Canvas (FE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-5-FE |
| **Title** | Open a Project's Whiteboard and Move Around It (FE) |
| **Description** | Each project gets a fifth tab called Whiteboard. It shows that project's board as a large space you can scroll and zoom. An empty board shows a short hint on how to start. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | Person using the Mac app |
| **User Story** | As a person planning a project, I want a whiteboard next to my tasks so that I can sketch ideas without leaving the app. |
| **Pre-conditions** | 1. A project is open. |
| **Inputs** | 1. Click on the Whiteboard tab, or the ⌘5 shortcut, or the menu item. <br>2. Two-finger scroll, pinch, ⌘+ and ⌘−. |
| **Data & Dependencies** | 1. OB-WB-1-BE. <br>2. `ProjectTab` in `Sources/OpenBoard/AppModel.swift`. <br>3. Tab menu in `Sources/OpenBoard/AppCommands.swift`. <br>4. Engine contract file named at the top. |
| **Process / User Flow** | 1. The person opens a project. <br>2. The person picks Whiteboard. <br>3. The app reads the board and draws every item. <br>4. The person scrolls to pan and pinches to zoom. <br>5. The person leaves the tab. The app remembers the place and zoom for that project. |
| **Acceptance Criteria** | 1. The Whiteboard tab must appear after Labels in every project, with a menu item and ⌘5. <br>2. When the board is empty, the hint "Pick a tool below, then click to add it." must show in the middle. <br>3. Zoom must run from 10% to 400%. Zoom to Fit must show every item. Its shortcut is open question Q4, because ⌘0 is already Home. <br>4. When the person comes back to the tab, the place and zoom must be as they left them, until the app quits. <br>5. Each project must show only its own board. <br>6. The canvas must read well in light and dark mode. <br>7. A board of 800 items must open in under one second on an M1 Mac. |
| **Error States & Messages** | 1. [500 Storage] wb_load_failed — "The whiteboard couldn't be opened. Your other work is safe." — A Try Again button reads the board again. |
| **Edge Cases** | 1. The project is deleted by an agent while its board is open: the app goes back to Home, as it does for tasks. <br>2. Items lie very far apart: Zoom to Fit shows them all, down to the 10% limit. <br>3. The person switches project with a swipe: the new project's board shows, not the old one. |
| **Post-conditions** | 1. The board is on screen and ready for editing. |

---

## Ticket 6 of 11 — Add and Edit Items (FE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-6-FE |
| **Title** | Add, Edit, Move, Resize and Remove Items (FE) |
| **Description** | A small toolbar lets the person add notes, shapes, text, sections and pen lines. They can type in items, move them, resize them, recolour them and remove them. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | Person using the Mac app |
| **User Story** | As a person brainstorming, I want to drop notes and shapes and drag them around so that I can group my ideas. |
| **Pre-conditions** | 1. The Whiteboard tab is open. |
| **Inputs** | 1. Tool choice: Select, Note, Shape, Text, Section, Pen, Arrow. <br>2. Clicks, drags and typing. <br>3. Colour choice from R-WB-03. <br>4. Delete key, ⌘A, ⌘D. |
| **Data & Dependencies** | 1. OB-WB-2-BE. <br>2. Shared rules R-WB-01 to R-WB-07. |
| **Process / User Flow** | 1. The person picks a tool. <br>2. The person clicks the board. The item appears there and is saved. <br>3. For a note, shape or text, typing starts at once. <br>4. The person clicks away. The words are saved. <br>5. The person drags an item. It is saved when the mouse is let go. <br>6. The person drags a corner handle. The new size is saved on let go. <br>7. The person presses Delete. The chosen items and their arrows go. |
| **Acceptance Criteria** | 1. Each tool must add its item where the person clicks. <br>2. Double-clicking a note, shape, text or section must start editing its words. <br>3. A move or resize must be saved once, when the mouse is let go. <br>4. Moving a section must move every item inside it. <br>5. Shift-click and a drag box must choose several items. All chosen items must move together. <br>6. ⌘D must copy the chosen items next to the originals. <br>7. When the person stops editing an empty text item, it must be removed. <br>8. The Pen tool must draw a line that follows the pointer and save it on let go. <br>9. Typing past 4,000 characters must be stopped, with the count shown. <br>10. Removing a section that holds items must ask: "Remove this section? The items inside stay on the board." |
| **Error States & Messages** | 1. [422 InvalidInput] wb_board_full — "This board is full. It holds at most 800 items." — The tool stays chosen. Nothing is added. <br>2. [409 Conflict] wb_version_clash — "This item was just changed somewhere else. It now shows the newest version." — The item redraws with the saved version. <br>3. [500 Storage] any — "Your change couldn't be saved. Try again." — The item goes back to where it was. |
| **Edge Cases** | 1. The person drags an item past the edge of view: the view scrolls along with it. <br>2. The person double-clicks fast twice: only one item is added. <br>3. An agent removes an item while the person types in it: the typing ends and the message "This item was removed somewhere else." shows. <br>4. The person presses Delete while typing: it deletes a letter, not the item. |
| **Post-conditions** | 1. Every change on screen is saved in the engine. |

---

## Ticket 7 of 11 — Arrows Between Items (FE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-7-FE |
| **Title** | Join Items with Arrows (FE) |
| **Description** | The person draws an arrow from one item to another. The arrow stays joined when either item moves. It can carry a short label. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | Person using the Mac app |
| **User Story** | As a person mapping steps, I want arrows between items so that I can show what leads to what. |
| **Pre-conditions** | 1. The board holds at least two items that can be joined. |
| **Inputs** | 1. Arrow tool, a drag from one item to another. <br>2. A label typed after double-clicking the arrow. |
| **Data & Dependencies** | 1. OB-WB-2-BE. <br>2. Rules R-WB-02 and R-WB-08. |
| **Process / User Flow** | 1. The person picks the Arrow tool. <br>2. The person drags from item A. <br>3. Item B lights up as the pointer goes over it. <br>4. The person lets go on item B. The arrow is saved. <br>5. The person double-clicks the arrow and types a label. |
| **Acceptance Criteria** | 1. An arrow must start and end on the edges of its two items. <br>2. When either item moves or resizes, the arrow must follow at once. <br>3. Letting go on empty space, on the start item or on another arrow must add no arrow. <br>4. A label must show at the middle of the arrow. <br>5. Removing either joined item must remove the arrow. |
| **Error States & Messages** | 1. [422 InvalidInput] wb_bad_arrow — "An arrow must join two different items." — No arrow is added. The tool stays chosen. <br>2. [422 InvalidInput] wb_name_too_long — "A label can be at most 80 characters." — Typing past 80 stops. |
| **Edge Cases** | 1. Two arrows join the same two items: both are kept and drawn side by side. <br>2. Items overlap: the arrow is drawn short, between the facing edges. <br>3. An agent removes item B during the drag: the add is refused and nothing is drawn. |
| **Post-conditions** | 1. The arrow is saved and stays joined. |

---

## Ticket 8 of 11 — Live Updates from Other Writers (FE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-8-FE |
| **Title** | Show Agent Changes Live and Handle Clashes (FE) |
| **Description** | When an agent changes the board, the open whiteboard updates by itself within about one second. If the person was changing the same item, the clash is handled plainly. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | Person using the Mac app, System, AI agent |
| **User Story** | As a person who works with Claude, I want to watch Claude's changes appear so that I know what it did. |
| **Pre-conditions** | 1. The Whiteboard tab is open. <br>2. An agent writes to the same data file. |
| **Inputs** | 1. The file's change counter, read once a second by the app. |
| **Data & Dependencies** | 1. The once-a-second check in `Sources/OpenBoard/AppModel.swift`. <br>2. OB-WB-3-BE. |
| **Process / User Flow** | 1. An agent adds a note. <br>2. Within about one second the app sees the file changed. <br>3. The app reads the board again and draws the new note. <br>4. The person's own view, zoom and choice stay as they were. |
| **Acceptance Criteria** | 1. An agent's add, change or removal must show within 2 seconds. <br>2. A reload must not move the view, change the zoom or drop the person's chosen items that still exist. <br>3. A reload must not interrupt typing. The item being typed in updates when typing ends. <br>4. When the person's save hits a version clash, the saved version must win, and the message in OB-WB-6-FE must show. <br>5. Only the open project's board may be read again. |
| **Error States & Messages** | 1. [409 Conflict] wb_version_clash — "This item was just changed somewhere else. It now shows the newest version." — The person redoes their change if they still want it. <br>2. [404 NotFound] wb_item_missing — "This item was removed somewhere else." — The item disappears. |
| **Edge Cases** | 1. The agent changes the item the person is dragging: the drag finishes, the save clashes, and the agent's version shows. <br>2. Many agent changes land in one second: the app reads once and draws the end result. <br>3. The board tab is closed: no board reads happen. |
| **Post-conditions** | 1. The screen matches the saved board. |

---

## Ticket 9 of 11 — Brainstorm Mode (FE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-9-FE |
| **Title** | Add Ideas Fast in Brainstorm Mode (FE) |
| **Description** | Brainstorm mode hides everything but the board. The person adds notes with the keyboard alone. Each new note lands in a tidy spot beside the last one, so ideas flow without the mouse. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | Person using the Mac app |
| **User Story** | As a person with a head full of ideas, I want to type them out one after another so that I don't lose them while I fiddle with the mouse. |
| **Pre-conditions** | 1. The Whiteboard tab is open. |
| **Inputs** | 1. ⌘. or the Brainstorm button on the floating toolbar, to enter and to leave. <br>2. Typing. <br>3. Return, Shift-Return, Tab and Esc. |
| **Data & Dependencies** | 1. OB-WB-2-BE, adds with temporary names, so a note and its arrow save together. <br>2. OB-WB-6-FE and OB-WB-7-FE for notes and arrows. <br>3. Layout rule R-WB-09. |
| **Process / User Flow** | 1. The person presses ⌘. <br>2. The sidebar and project header slide away. The board fills the window. <br>3. If no note is chosen, a new note appears in the middle of the view and typing starts. If a note is chosen, typing starts at the end of its words. <br>4. The person types an idea and presses Return. <br>5. The note is saved. A new note appears below it, and typing starts there. <br>6. The person presses Tab instead. A new note appears to the right, joined by an arrow from the current note. <br>7. The person presses Esc to stop typing, then Esc again or ⌘. to leave. |
| **Acceptance Criteria** | 1. ⌘. must enter and leave brainstorm mode, with a menu item in the View menu. <br>2. In brainstorm mode, the sidebar and project header must be hidden. The floating toolbar must stay, showing only the colour, three key hints and "Leave brainstorm". <br>3. While typing in a note, Return must save it and start a new note below it (R-WB-09). <br>4. While typing in a note, Shift-Return must add a line break. <br>5. While typing in a note, Tab must save it and start a new note to its right, joined by an arrow. The note and arrow must save together, or not at all. <br>6. A new note must take the colour of the current note. <br>7. The view must glide to keep the new note on screen. <br>8. When typing ends on an empty new note, that note and its arrow must be removed. <br>9. Leaving brainstorm mode must keep every note and show the sidebar and header again. <br>10. Brainstorm mode must not be remembered after the app quits. |
| **Error States & Messages** | 1. [422 InvalidInput] wb_board_full — "This board is full. It holds at most 800 items." — No new note is added. Typing ends. <br>2. [500 Storage] any — "Your change couldn't be saved. Try again." — The note being typed keeps its words on screen, so nothing is lost. |
| **Edge Cases** | 1. The spot for a new note is taken: the note moves further down, or further right for Tab, until it finds a free spot. <br>2. An agent removes the current note while the person types: typing ends and the message "This item was removed somewhere else." shows. <br>3. The person switches project with ⌃1 to ⌃9: brainstorm mode ends first. <br>4. The board is at 799 items and Tab needs two (a note and an arrow): nothing is added and the full-board message shows. <br>5. The person presses ⌘. while typing in a note: brainstorm mode ends. The menu item must win over the text field's own Cancel. <br>6. The free spot lies inside a section: the note may land there. Sections and arrows never block a new note. |
| **Post-conditions** | 1. Every idea typed is a saved note. Joined ideas have saved arrows. |

---

## Ticket 10 of 11 — Look and Smooth Motion (FE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-10-FE |
| **Title** | Make the Board Look Calm and Move Smoothly (FE) |
| **Description** | The board should feel as smooth as the best whiteboard apps. It has a faint dot grid, soft rounded notes and a small floating toolbar. Panning, zooming and dragging never stutter, and items snap into line. |
| **Priority / Release** | High — Version 1 |
| **Actor(s)** | Person using the Mac app |
| **User Story** | As a person who works on the board for hours, I want it to look calm and move smoothly so that it is a pleasure to use. |
| **Pre-conditions** | 1. The Whiteboard tab is open. |
| **Inputs** | 1. Trackpad pinch and two-finger scroll, mouse wheel, ⌘+ and ⌘−. <br>2. Drags of items. <br>3. The Mac's Reduce Motion and Increase Contrast settings. |
| **Data & Dependencies** | 1. OB-WB-5-FE, OB-WB-6-FE and OB-WB-7-FE. <br>2. The project's theme colours in `Sources/OpenBoard/SpaceTheme.swift`. <br>3. The Design Brief for exact sizes, colours and timings. |
| **Process / User Flow** | 1. The person opens the board. <br>2. A faint dot grid shows behind the items, tinted by the project theme. <br>3. The person pinches. The board zooms in around their fingers. <br>4. The person flicks two fingers. The board glides and slows to a stop. <br>5. The person drags a note near another. A guide line shows and the note snaps into line. |
| **Acceptance Criteria** | 1. The tools must sit in a floating toolbar at the bottom centre, 20 points above the edge. It must fade to 40% while an item is dragged under it. Zoom controls stay in the project header. <br>2. A dot grid must show behind every item. It must fade out below 25% zoom. <br>3. Notes must have rounded corners and a soft shadow, in light and dark mode. <br>4. Pinch zoom must centre on the pointer, not on the middle of the window. <br>5. A two-finger flick must glide and slow to a stop, as scrolling does elsewhere on the Mac. <br>6. When a dragged item's edge or centre comes within 6 screen points of another item's, a guide line must show and the item must snap to it. Holding ⌘ while dragging must turn snapping off. <br>7. Arrows must redraw while their items are dragged, not only after. <br>8. Panning, zooming and dragging on a board of 800 items must keep up with the screen's refresh rate (up to 120 frames a second) for at least 95% of frames. <br>9. A new item must grow in over about 0.15 seconds. <br>10. With Reduce Motion on, items must appear at once and the app must not start its own glides. The Mac's own flick momentum stays, because the person causes it. Snapping still works. |
| **Error States & Messages** | 1. [500 Storage] wb_load_failed — "The whiteboard couldn't be opened. Your other work is safe." — Same card as OB-WB-5-FE. No other new messages. |
| **Edge Cases** | 1. Two guide lines apply at once: the closer one wins. <br>2. The Mac is on battery saver or an older screen at 60 frames a second: the 95% rule applies to that screen's own rate. <br>3. Below 25% zoom, words would be too small to read. Items draw as plain coloured blocks, to stay smooth. |
| **Post-conditions** | 1. Nothing is saved by this ticket alone. It changes how the board looks and moves. |

---

## Ticket 11 of 11 — Tidy Up (FE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-11-FE |
| **Title** | Line Up Chosen Items in a Neat Grid (FE) |
| **Description** | Tidy Up takes a messy pile of chosen notes and lines them up in a neat grid. They glide into place. Arrows follow them. |
| **Priority / Release** | Medium — Version 1 |
| **Actor(s)** | Person using the Mac app |
| **User Story** | As a person who just brainstormed, I want my scattered notes lined up so that I can read them in order. |
| **Pre-conditions** | 1. Two or more notes, shapes or text items are chosen. |
| **Inputs** | 1. The Tidy Up menu item, ⌃⌥T, the right-click menu, or the button that shows over a selection. |
| **Data & Dependencies** | 1. OB-WB-2-BE batch move, all or none. <br>2. Layout rule R-WB-09. |
| **Process / User Flow** | 1. The person chooses several notes. <br>2. The person picks Tidy Up. <br>3. The new places are saved in one step. <br>4. Only after the save, the notes glide into a grid. |
| **Acceptance Criteria** | 1. Tidy Up must place the chosen items in reading order: top row first, left to right. A new row starts when an item's centre sits more than half the tallest item's height below the row's first centre. <br>2. The grid must have as many columns as the square root of the count, rounded up. 7 notes make 3 columns. <br>3. Items must sit 24 points apart. The grid's top-left corner must match the top-left of the chosen items before. Each item sits at the top-left of its cell. <br>4. Sections, arrows and pen lines in the choice must stay where they are. <br>5. All moved items must save together, or none of them. <br>6. With fewer than two items that can move, Tidy Up must be greyed out. |
| **Error States & Messages** | 1. [409 Conflict] wb_version_clash — "This item was just changed somewhere else. It now shows the newest version." — No item moves. The board shows the saved places. <br>2. [500 Storage] any — "Your change couldn't be saved. Try again." — No item moves. |
| **Edge Cases** | 1. Items have different sizes: each grid cell is as big as the largest item. <br>2. An agent moves one chosen item just before the save: the save clashes and nothing moves. <br>3. The grid would pass the board's edge limit (R-WB-04): it is refused with wb_out_of_range wording and nothing moves. |
| **Post-conditions** | 1. The chosen items sit in a saved grid. |

---

## QA Research Evidence

Use case checked: a shared whiteboard with many writers, and OpenBoard's own two-writer setup.
Sources checked:
- Claude's Whiteboard type, read on 07/12/2026 through the Claude Artifacts connector. It keeps one record per item. Each write carries a version. Sections sit behind other items. A board holds at most 800 items.
- `core/src/db.rs` lines 41-62 — upgrades run in order, inside one safe step each.
- `Sources/OpenBoard/AppModel.swift` line 206 — the app checks the file's change counter once a second.
- `core/src/agent.rs` lines 33-34. MCP leaves out deleting on purpose. Agents archive instead.
- `Sources/OpenBoard/ContentView.swift` line 333 — the project delete warning lists what is deleted.
- `documents/PROJECT_MAP.md`. Rules go in the engine with a test. Never test on the real data file.
Data type decisions:
- Position and size — integer — screen points are whole, and whole numbers compare exactly in tests.
- Version — integer from 1 — a counter is the simplest clash check.
- Pen points — a list of integer pairs, JSON format — one list keeps the whole line in one item.
Human QA impact:
- QA must cause a clash on purpose. Change one item in the app and with the command at once.
- QA must test the edges of every number in R-WB-04 and R-WB-05.

---

## QA Requirements

| Requirement ID | QA focus | Required evidence |
|---|---|---|
| OB-WB-1-BE | data integrity, upgrade of an old file, delete and archive | Rust unit tests against a store in /tmp |
| OB-WB-2-BE | rule edges, version clash, all-or-none batches | Rust unit tests, plus `openboard` command runs against a /tmp store |
| OB-WB-3-BE | tool list, temporary names, no MCP removal | Rust unit tests for MCP messages, plus command runs |
| OB-WB-4-BE | round trip, old file import, dropped arrows | Rust unit tests, sample data import test |
| OB-WB-5-FE | tab, empty hint, zoom limits, light and dark | `tools/snap.sh` shots, manual check on the built app |
| OB-WB-6-FE | each tool, move, resize, multi-choose, section move | manual check on the built app with a /tmp store |
| OB-WB-7-FE | arrow joins, follow on move, labels | manual check on the built app |
| OB-WB-8-FE | live agent change, clash message | manual check with the app and the command on one /tmp store |
| OB-WB-9-FE | keyboard flow, note and arrow saved together, empty note removed | manual check on the built app |
| OB-WB-10-FE | look in light and dark, snapping, Reduce Motion, frame rate | `tools/snap.sh` shots, Instruments frame timing on an 800 item board |
| OB-WB-11-FE | grid order and columns, all-or-none save | manual check on the built app, plus a Rust test of the batch move |

---

## Human QA Seed Cases

| # | Scenario | Expected result | Source |
|---|---|---|---|
| 1 | Open the Whiteboard tab on a new project | Empty hint shows | OB-WB-5-FE AC 2 |
| 2 | Add a yellow note "Call Sam Smith about the launch" | Note shows and survives a restart | OB-WB-6-FE AC 1 |
| 3 | Drag a section holding three notes | All three move with it | OB-WB-6-FE AC 4 |
| 4 | Join two notes with an arrow, then move one | Arrow follows | OB-WB-7-FE AC 2 |
| 5 | An agent adds a note while the tab is open | Note shows within 2 seconds | OB-WB-8-FE AC 1 |
| 6 | App and agent change the same note at once | Saved version wins, message shows | OB-WB-8-FE AC 4 |
| 7 | Delete the project | Board goes with it, warning names the whiteboard | OB-WB-1-BE AC 4 |
| 8 | Import a version 8 backup | Import works, boards are empty | OB-WB-4-BE AC 5 |
| 9 | Type five ideas in brainstorm mode with Return | Five notes in a column, all saved | OB-WB-9-FE AC 3 |
| 10 | Tidy Up seven scattered notes | Three columns, reading order kept | OB-WB-11-FE AC 2 |
| 11 | Pinch zoom with the pointer on a corner note | That note stays under the pointer | OB-WB-10-FE AC 4 |

---

## Journey Relationships

- Product Journey: `documents/features/product-journeys/plan-a-project-on-the-whiteboard.md`
- QA Context Pack: `$HOME/.claude/team-alpha/runtime/qa-context/OB-WB-001/project-whiteboard-qa-context.md`
- Affected feature seams: project delete removes the board, so its warning must name the whiteboard. The agent command and the open app share one data file. Export and the daily backup move to file version 9.
- Role handoffs: an agent writes, the app shows. The person changes, the agent reads again.
- Recovery paths: a clash shows the saved version. A bad import changes nothing. The daily backup restores a lost board.

---

## Cross-cutting non-functional requirements

| Topic | Requirement |
|---|---|
| **Token TTLs** | N/A. OpenBoard has no accounts or logins. |
| **Crypto policy** | N/A. The data stays in the local file, as today. |
| **Cookie attrs** | N/A. There is no web layer. |
| **Throttles** | None. One person and their agents. Batches are capped at 50 items a call. |
| **API response envelope** | N/A for HTTP. Tool results use the same JSON shape the existing task tools use. |
| **Error code constants** | `CoreError` in `core/src/error.rs`. New kind `Conflict`. Codes: wb_project_missing, wb_store_newer, wb_version_clash, wb_text_too_long, wb_name_too_long, wb_bad_colour, wb_bad_size, wb_out_of_range, wb_board_full, wb_bad_arrow, wb_item_missing, wb_too_many, wb_remove_unconfirmed, wb_import_bad_item, wb_import_newer, wb_load_failed. |
| **Permissions** | None. Anyone who can open the file can change the board, as with tasks. |
| **Project decisions honored** | Rules live in `core/` with tests. Never test on the real data file. MCP offers no delete. Every action has a menu item and a shortcut. |

---

## Notes (skill rule — max 3 items)

1. Open decisions for Mclord, each with a recommendation. Q1: Undo (⌘Z) is not in Version 1. Recommend shipping without it, since the app has no undo today. Q2: Linux gets no whiteboard in Version 1. Recommend a follow-up. Q3: Keep our upgrade step apart from Igor's numbered list, with its own counter. Recommend yes, so his future steps merge cleanly. Q4: Zoom to Fit shortcut. Recommend ⇧⌘0. Q5: Cap pen points per board. Recommend 200,000, about 2.4 MB, to keep the one-second load. Q6: Take Pixel's screen rules from the Design Brief. They cover tool shortcuts, default sizes, delete prompts and keyboard use. They also add a two-second yellow ring on agent changes, and a character count from 3,800. Q7: Only one message shows at a time, and a newer one replaces the older. Recommend yes. Q8: Keep a board's place and zoom after a restart. Pixel says yes, Blueprint says session only. Recommend yes.
2. The project delete warning in `ContentView.swift` line 333 and `ManageProjectsView.swift` line 72 must add "whiteboard" to its list. This is part of OB-WB-1-BE's join with the app.
3. Board words are not searched by ⌘K in Version 1. This was assumed, not stated by Mclord.

---

## Out of scope (whole feature)

- Live cursors and more than one person at once.
- Pictures, AI drawings and working mini web pages on the board.
- Linking a note to a task.
- Undo and redo.
- An automatic mind-map layout, as in MindMeister. Tidy Up covers simple grids only.
- Timers, voting and stamps, which are for group sessions.
- Search of board words.
- The Linux app.

---

## Approvals & audit

- DP1 approved: N/A in standalone SPEC4.
- DP2 amended + approved: N/A in standalone SPEC4.
- DA round 1: N/A in standalone SPEC4.
- DP3 decisions adopted: none yet. Q1 to Q3 are open.
- critique-and-revise: applied to the ticket split and the version rule.
- Brainiac recall: 1 principle applied (edges, joins and weak evidence).
- Template compliance: produced via `srs-functional` skill + Team Alpha conventions from `templates/SRS-TEMPLATE.md`.

---

## Changelog

| Date | Change |
|---|---|
| 07/12/2026 | First draft for SPEC4. |
| 07/12/2026 | Added tickets 9 to 11 (brainstorm mode, look and motion, Tidy Up) and rule R-WB-09, after a look at MindMeister and FigJam. |
| 07/12/2026 | Completeness check: Q6 to Q8 added from the Design Brief. Colour and size rules per kind, shape type, restack version, Merge over 800, one clash message, Q3 to Q5 added from the Architecture Plan. |
| 07/12/2026 | Second completeness check: toolbar place, hint wording, screen-point snapping, momentum under Reduce Motion, 25% detail line, Tidy Up rows, save before glide and ⌃⌥T, from Design Brief G12 to G21 and Architecture Plan D4 to D6. |
