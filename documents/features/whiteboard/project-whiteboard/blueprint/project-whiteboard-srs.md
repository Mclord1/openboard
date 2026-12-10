ARTIFACT
--------
Type: SRS Document
Feature: Project Whiteboard
Spec ID: OB-WB-001
Produced by: Flash (SPEC4, standalone)
Execution mode: standalone
Input artifacts: Mclord's request in chat on 07/12/2026, a study of Claude's Whiteboard type, a read of the OpenBoard code, Mclord's mind-map change request on 08/12/2026, Mclord's answers to Q9 to Q11 and his collapse request on 08/12/2026, Mclord's card look decision of 08/12/2026 (option B, the MindMeister look)
Status: PENDING APPROVAL
Next gate: Mclord approval (approve: yes)
Evidence: documents/PROJECT_MAP.md, core/src/db.rs, core/src/model.rs, core/src/store.rs, core/src/agent.rs, core/src/transfer.rs, Sources/OpenBoard/AppModel.swift, Sources/OpenBoard/ProjectView.swift, Sources/OpenBoard/AppCommands.swift, Sources/OpenBoard/ContentView.swift, Sources/OpenBoard/ManageProjectsView.swift, core/src/whiteboard.rs, Sources/OpenBoard/AppModel+Whiteboard.swift

REQUIRED SKILLS USED
--------------------
- voice — PASS — voice-check.py run on this file, 0 blocking findings
- context-node-gate — N/A (standalone SPEC4, no Jax context tree: read documents/PROJECT_MAP.md and the code files listed under Evidence)
- srs-functional — PASS — tickets produced: 12, BE/FE split: yes. Engine and agent tools are BE. Mac screens are FE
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
| Card | A note that is part of a mind map. Brainstorm screen words say "card". The dock tool keeps the name "Note". |
| Curve | An arrow saved with the shape "curve". It joins a parent card to a child card in a mind map. |
| Parent | The card at the start of a curve that ends on this card. When two curves end on it, the older curve's start is the parent. A straight arrow never makes a parent. |
| Older curve | The curve with the lower stack place. New items always go on top, so this is the curve added first. |
| Child and sibling | A child is a card with a given parent. Siblings are children of the same parent. |
| Centre card | A card with no parent. A mind map grows out from it. It stays put while the map moves around it. |
| Map | A centre card plus every card that grows from it. A note is part of a map when a curve starts or ends on it. |
| Subtree | A card's children, their children, and so on down. |
| Collapsed card | A card whose subtree is hidden. Its toggle shows how many cards are hidden. |
| Branch | One child of the centre card, plus every card that grows from that child. |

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
| R-WB-09 Free spot | A Tidy Up grid keeps 24 points between items. Brainstorm mode places new cards by R-WB-13 instead. |
| R-WB-10 Curves | An arrow's shape is either empty, which means straight, or "curve". Any other shape on an arrow is refused. A curve is a smooth S-shaped line with no arrowhead. It runs from its start card's right side to its end card's left side. Each end sits level with the card's middle. A plain card is the exception: there the end sits on its underline (R-WB-16). A curve stays a curve in and out of brainstorm mode, and after a restart. A curve takes the branch colour of the card it ends on. In dark mode it uses a lighter shade of that colour, so it stays clear on the dark board. A straight arrow keeps its head and its ink. Both kinds follow their items when they move. |
| R-WB-11 Card fit | A note fits its words when it is part of a map, or was made in brainstorm mode. Words are 14-point medium, with 12 points of padding on each side. Words sit in the middle of the card, across and down. On a plain card they sit 6 points above the underline instead (R-WB-16). One line of words makes a card about 40 points tall. The width grows with the words from 120 to 240 points. Past 240 points the words wrap, and the height grows instead. Sizes are whole numbers, rounded up, and stay inside R-WB-04. |
| R-WB-12 Branch colours | Branch colours run in this order: yellow, peach, pink, green, blue, purple. The order skips the centre card's own colour. A new child of the centre card takes the first colour in the order that no child uses yet. When every colour is in use, it counts the children and goes round the order again. With a yellow centre and five children, the sixth child gets peach. A card deeper in a branch takes its parent's colour, whatever that is now. |
| R-WB-13 Map layout | The map places every card. The centre card stays where it is. A card's children stand in one column, 48 points right of the card's right edge. Children sit 12 points apart, in their top-to-bottom order. A new card goes at the bottom of its column. Each child gets a band as tall as its whole visible subtree, so subtrees never overlap. A child sits in the middle of its own band, top to bottom. The column of bands is centred, top to bottom, on its parent's middle. A collapsed subtree takes no room. When a map card grows, shrinks, joins, leaves, collapses or expands, every other card in the map moves to keep these gaps. What items outside the map do is open question Q12. |
| R-WB-14 Zoom limits | Zoom runs from 10% to 400%. Every way of zooming stops hard at each limit. A pinch shows no stretch or bounce past a limit. |
| R-WB-15 Collapse | Every card with children shows a small round toggle. It sits just right of the card's right edge, where its curves start. It is level with the card's middle, or with the underline on a plain card. Clicking it hides the card's whole subtree and the curves inside it. Clicking again shows them. A collapsed card's toggle shows how many cards are hidden. Collapsed is saved on the card, so it survives a restart. Hidden cards still count toward the 800-item limit. ⌘/ and the Whiteboard menu item do the same for the current card. |
| R-WB-16 Card looks | A map card's look follows its place in the map. Its saved data stays the same. A card with no parent keeps the note look, with its pastel fill. A child of that card is a branch card: a pill in the strong fill of its colour, with white words. Any deeper card is a plain card: words with no fill, on an underline in its branch line tone. The strong fills are yellow #8a6500, peach #a8501a, pink #a8285e, green #267a3c, blue #2160cc and purple #7446c2. A white card uses grey #55525c. White words keep at least 4.5 to 1 on every fill. Each underline keeps at least 3 to 1 on the board in both modes. All looks share the R-WB-11 size, so a change of look never moves a card. A card in a curve loop with no centre card keeps the note look. |

---

## Ticket 1 of 12 — Whiteboard Storage and Reading (BE)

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

## Ticket 2 of 12 — Change Items with a Version Check (BE)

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

## Ticket 3 of 12 — Agent Tools for the Board (BE)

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

## Ticket 4 of 12 — Boards in Export and Import (BE)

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

## Ticket 5 of 12 — Whiteboard Tab and Canvas (FE)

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
| **Acceptance Criteria** | 1. The Whiteboard tab must appear after Labels in every project, with a menu item and ⌘5. <br>2. When the board is empty, the hint "Pick a tool below, then click to add it." must show in the middle. <br>3. Zoom must run from 10% to 400% and stop hard at each limit (R-WB-14). Zoom to Fit must show every item. Its shortcut is open question Q4, because ⌘0 is already Home. <br>4. When the person comes back to the tab, the place and zoom must be as they left them, until the app quits. <br>5. Each project must show only its own board. <br>6. The canvas must read well in light and dark mode. <br>7. A board of 800 items must open in under one second on an M1 Mac. |
| **Error States & Messages** | 1. [500 Storage] wb_load_failed — "The whiteboard couldn't be opened. Your other work is safe." — A Try Again button reads the board again. |
| **Edge Cases** | 1. The project is deleted by an agent while its board is open: the app goes back to Home, as it does for tasks. <br>2. Items lie very far apart: Zoom to Fit shows them all, down to the 10% limit. <br>3. The person switches project with a swipe: the new project's board shows, not the old one. |
| **Post-conditions** | 1. The board is on screen and ready for editing. |

---

## Ticket 6 of 12 — Add and Edit Items (FE)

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

## Ticket 7 of 12 — Arrows Between Items (FE)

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

## Ticket 8 of 12 — Live Updates from Other Writers (FE)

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

## Ticket 9 of 12 — Brainstorm Mode (FE)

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
| **Data & Dependencies** | 1. OB-WB-2-BE, adds with temporary names, so a note and its arrow save together. <br>2. OB-WB-6-FE and OB-WB-7-FE for notes and arrows. <br>3. Layout rule R-WB-13. Curves, card sizes and branch colours come from OB-WB-12-FE. |
| **Process / User Flow** | 1. The person presses ⌘. <br>2. The sidebar and project header slide away. The board fills the window. <br>3. If no note is chosen, a new note appears in the middle of the view and typing starts. If a note is chosen, typing starts at the end of its words. <br>4. The person types an idea and presses Return. <br>5. The note is saved. A new note appears under its lowest sibling, joined to the same parent by a curve. Typing starts there. <br>6. The person presses Tab instead. A new note appears to the right, joined by a curve from the current note. <br>7. The person presses Esc to stop typing, then Esc again or ⌘. to leave. |
| **Acceptance Criteria** | 1. ⌘. must enter and leave brainstorm mode, with a menu item in the View menu. <br>2. In brainstorm mode, the sidebar and project header must be hidden. The floating toolbar must stay, showing only the colour, three key hints and "Leave brainstorm". <br>3. While typing in a note, Return must work as OB-WB-12-FE sets out. It adds a sibling joined to the same parent, or a child on the centre card. It never adds an unjoined note. <br>4. While typing in a note, Shift-Return must add a line break. <br>5. While typing in a note, Tab must save it and start a child to its right, joined by a curve (R-WB-10, R-WB-13). The note and curve must save together, or not at all. <br>6. A new note must take its colour by R-WB-12. <br>7. The view must glide to keep the new note on screen. <br>8. When typing ends on an empty new note, that note and its curve must be removed. <br>9. Leaving brainstorm mode must keep every note and show the sidebar and header again. <br>10. Brainstorm mode must not be remembered after the app quits. |
| **Error States & Messages** | 1. [422 InvalidInput] wb_board_full — "This board is full. It holds at most 800 items." — No new note is added. Typing ends. <br>2. [500 Storage] any — "Your change couldn't be saved. Try again." — The note being typed keeps its words on screen, so nothing is lost. |
| **Edge Cases** | 1. The map layout places the new note (R-WB-13). What items outside the map do is open question Q12. <br>2. An agent removes the current note while the person types: typing ends and the message "This item was removed somewhere else." shows. <br>3. The person switches project with ⌃1 to ⌃9: brainstorm mode ends first. <br>4. The board is at 799 items and Return or Tab needs two (a note and a curve): nothing is added and the full-board message shows. <br>5. The person presses ⌘. while typing in a note: brainstorm mode ends. The menu item must win over the text field's own Cancel. <br>6. A new note's spot lies inside a section: the note may land there. Sections never move map cards. |
| **Post-conditions** | 1. Every idea typed is a saved note. Joined ideas have saved curves. |

---

## Ticket 10 of 12 — Look and Smooth Motion (FE)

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

## Ticket 11 of 12 — Tidy Up (FE)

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

## Ticket 12 of 12 — Mind-Map Brainstorm (FE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WB-12-FE |
| **Title** | Grow a Mind Map in Brainstorm Mode (FE) |
| **Description** | Brainstorm mode builds a mind map, like MindMeister. Cards fit their words, with the words centred. Smooth curves join each parent to its children. Return adds a sibling and Tab adds a child. Each branch keeps one colour. The map lays itself out, so cards never overlap. A toggle on each parent hides or shows its subtree. Cards take the MindMeister look by their place: the centre card stays a note, its children are strong pills, and deeper cards are underlined words. The engine gains the arrow shape "curve", a saved collapsed flag, and the map rules. |
| **Priority / Release** | High — Version 1 (change requests of 08/12/2026) |
| **Actor(s)** | Person using the Mac app. An AI agent may also add curves. |
| **User Story** | As a person brainstorming, I want my ideas to grow into a tidy, coloured map so that I can see how they connect. |
| **Pre-conditions** | 1. Brainstorm mode is on (OB-WB-9-FE). <br>2. The person is typing in a card. |
| **Inputs** | 1. Typing. <br>2. Return, Shift-Return, Tab and Esc while typing. <br>3. The colour button on the floating toolbar. <br>4. A click on a card's toggle, ⌘/, or the Collapse Branch menu item. |
| **Data & Dependencies** | 1. OB-WB-2-BE adds with temporary names, so a card and its curve save in one call. <br>2. OB-WB-3-BE help text and MCP tools, which must name the "curve" shape and the collapsed flag. <br>3. OB-WB-9-FE keys and view glide. <br>4. Rules R-WB-03, R-WB-04, R-WB-10 to R-WB-13, R-WB-15 and R-WB-16. <br>5. `check`, `board_map_parents`, `board_map_layout`, `board_branch_color`, `board_map_looks` and `board_branch_tone` in `core/src/whiteboard.rs`. <br>6. A second board upgrade step, which adds the collapsed flag. <br>7. Brainstorm actions in `Sources/OpenBoard/AppModel+Whiteboard.swift`. |
| **Process / User Flow** | 1. The person presses ⌘. and types "Keyhub" in the centre card. <br>2. The person presses Tab. A child starts to the right, joined by a curve. They type "Backend". <br>3. The person presses Return. A sibling starts under "Backend", joined to "Keyhub". They type "Mobile", press Return, and type "Frontend". <br>4. The person presses Tab on "Frontend" and types "Authentication". It takes the colour of "Frontend". <br>5. Each card grows with its words while the person types. The other cards glide to keep their gaps. Esc ends typing, and the size and places are saved. <br>6. "Keyhub" stays put. Its children form one column, centred on it. <br>7. The person clicks the toggle on "Frontend". "Authentication" and its curve hide, and the toggle shows 1. A second click shows them again. |
| **Acceptance Criteria** | 1. When Return or Tab adds a card in brainstorm mode, the line from its parent must be a curve with no arrowhead (R-WB-10). <br>2. The curve must save as an arrow with the shape "curve". The engine must accept an empty shape or "curve" on an arrow, and refuse any other. A Rust test must cover all three cases. <br>3. When either joined card moves or resizes, its curve must follow at once. Arrows made with the Arrow tool must stay straight, with a head. <br>4. A curve must stay a curve after brainstorm mode ends and after a restart. It must never turn into a straight arrow. <br>5. A new card in brainstorm mode must start 120 points wide and about 40 points tall (R-WB-11). <br>6. While the person types, the card must resize to fit its words (R-WB-11). The new size must save once, with the words, when typing ends. <br>7. A note fits its words when it is part of a map, or was made in brainstorm mode (Q10). A note is part of a map when a curve starts or ends on it. Every other note keeps its saved size. <br>8. While typing in a card that has a parent, Return must save it. A new card must start at the bottom of its siblings' column, joined to the same parent by a curve (R-WB-13). <br>9. The new card and its curve must save together, or not at all. <br>10. While typing in any card with no parent, Return must act like Tab. <br>11. Tab must save the card and start a child to its right, joined by a curve. When the card already has children, the new child goes at the bottom of their column. <br>12. Shift-Return must still add a line break. Esc must still stop typing. When typing ends on an empty new card, the card and its curve must be removed. <br>13. A new child of the centre card must take the next branch colour (R-WB-12). A new card deeper in a branch must take its parent's colour. <br>14. After the person recolours a card, its new children must take the new colour. Cards already there keep their colours. <br>15. The `openboard` help and the MCP tools must say that arrows take an empty shape or "curve". They must also say that notes take a collapsed flag. <br>16. Words must sit in the middle of each card, across and down. On a plain card they must sit centred across, 6 points above the underline (R-WB-16). <br>17. When a map card grows, shrinks, is added or is removed, every other card in that map must move to keep the R-WB-13 gaps. Cards glide to their new places. With Reduce Motion on, they jump. <br>18. Subtrees must never overlap. Each column of children must be centred, top to bottom, on its parent. <br>19. Moved places must save in one call with the change that caused them. That is the words and size when typing ends, or the collapse change. If that save fails, the board reloads and shows the saved places. <br>20. The parent lookup must live in the Rust core, with a test. When two curves end on one card, the older curve's start is the parent (Q9). <br>21. The map layout must be a Rust function with tests. Swift only measures words, draws curves and toggles, and glides cards. <br>22. Every card with children must show a round toggle just right of its right edge (R-WB-15). On a plain card it must sit at the end of the underline. A card with no children shows none. <br>23. Clicking the toggle must hide the card's whole subtree and the curves inside it. Clicking again must show them. The click must not choose the card or start typing. <br>24. A collapsed card's toggle must show how many cards are hidden. The map must close the gap the subtree leaves. <br>25. Collapsed must be saved on the card and survive a restart. <br>26. ⌘/ must collapse or expand the current card. The Whiteboard menu must hold the same action, named Collapse Branch or Expand Branch. It is greyed out when the current card has no children. <br>27. VoiceOver must read the toggle as "Collapse Frontend, 1 card" when open. It must read "Expand Frontend, 1 hidden card" when collapsed. It says "cards" for more than one. <br>28. In dark mode, each curve must use a lighter shade of its branch colour. Each curve must keep at least 3 to 1 contrast with the board in both modes. <br>29. Brainstorm screen words must say "card". The dock tool keeps the name "Note". <br>30. Each map card must draw by its place (R-WB-16). A card with no parent keeps the note look. Its children are branch pills. Every deeper card is a plain card. <br>31. A branch pill must use the strong fill of its colour in both modes, with white 14-point medium words. Its corners are half its height, up to 20 points. White words must keep at least 4.5 to 1 on every fill. <br>32. A plain card must have no fill and no shadow. Its words are #1d1c21 in light mode and #ecebef in dark mode. Its underline runs the card's full width, 1.8 points thick, or 2.4 with Increase Contrast. It takes the branch line tone of the mode. The underline must keep at least 3 to 1 on the board, and the words at least 4.5 to 1. <br>33. The curve into a plain card must end at the left end of its underline. On a plain card with children, the underline must run on to the toggle. <br>34. A plain card must draw selection, hover and the agent ring round a highlight box. The box is the card's width, from 10 points below its top to its bottom, with 8-point corners. Selection is a 2-point ring, 3 points out, in #0a5fd1 light and #5ea2ff dark. The agent ring is 3 points, 4 points out, in #8a6500 light and #ffd63b dark. A click anywhere in the card's box chooses it. <br>35. A plain card must never look like a Text item. It always has its underline and its curve. A Text item never has an underline. VoiceOver must read a plain card as a card joined to its parent. <br>36. When a card's place changes, its look must change with a 0.15-second cross-fade. Its size and place must not change. Looks must stay after brainstorm mode ends and after a restart. <br>37. The look rule and the strong fills must live in the Rust core, as `board_map_looks` and `board_branch_tone`, with tests. A test must check white words at 4.5 to 1 on every fill. It must also check each line tone at 3 to 1 on its board. |
| **Error States & Messages** | 1. [422 InvalidInput] wb_bad_arrow_shape — "An arrow's shape must be empty or 'curve'." — The writer drops the shape or uses "curve". Nothing is saved. <br>2. [422 InvalidInput] wb_board_full — "This board is full. It holds at most 800 items." — No card or curve is added. Typing stays in the card. <br>3. [422 InvalidInput] wb_out_of_range — "Positions must be whole numbers from -100,000 to 100,000." — The map layout passed the edge. No card is added and nothing moves. <br>4. [500 Storage] any — "Your change couldn't be saved. Try again." — The card keeps its words and size on screen, so nothing is lost. <br>5. [422 InvalidInput] wb_bad_collapse — "Only notes can be collapsed." — Nothing is saved. <br>6. [409 Conflict] wb_version_clash — "This item was just changed somewhere else. It now shows the newest version." — The board reloads with the saved places. The map lays out again at the person's next change. |
| **Edge Cases** | 1. An item outside the map sits where a new card should go. This is open question Q12. The advice is that the card lands there anyway. <br>2. The board holds 799 items: Return or Tab needs two slots, so nothing is added. <br>3. A child is dragged away from its place. Its curve follows during the drag, from the parent's right edge to the child's left edge. Where it settles is open question Q13. <br>4. The parent is removed: its curves go with it (OB-WB-2-BE AC 4). Each child becomes the centre card of its own map, so Return on it acts like Tab. <br>5. Two curves end on one card: the older curve's start is the parent (Q9, decided). The newer curve still draws, but the layout skips it. <br>6. A straight arrow ends on a card: it does not make a parent. <br>7. A card's words grow after other cards sit beside or under it: every other card in the map moves to keep the gaps (Q11, decided). <br>8. An agent adds an arrow with the shape "curve": it draws as a curve, and the brainstorm keys treat it as a parent link. The app does not lay the map out on a reload. It lays out at the person's next change to that map. <br>9. The centre card is recoloured to a colour a child already uses: existing children keep their colours. The next child skips the new centre colour. <br>10. The person presses ⌘. while a new card is empty: typing ends, so the card and its curve are removed. <br>11. Curves form a loop, for example from an agent. Cards in a loop with no centre card stay where they are. The layout always ends. <br>12. Tab on a collapsed card: the card expands first, then the new child starts. <br>13. A chosen card is hidden by a collapse: it is dropped from the choice. <br>14. The last child of a collapsed card is removed: the toggle goes away. The saved flag stays but does nothing. <br>15. A centre card is removed: each child becomes a centre card with a note fill. Their children become pills. Nothing moves until the person's next change. <br>16. An agent adds a curve into a centre card: that card becomes a pill or a plain card. Its saved data stays the same. <br>17. A branch card is recoloured white: its pill turns grey #55525c, and its curve uses the plain ink. <br>18. A themed project tints the board: every underline and curve must still keep 3 to 1 on the darkest theme board. |
| **Post-conditions** | 1. Every idea typed is a saved card, joined to its parent by a saved curve. <br>2. Each map card's saved size fits its words. Its saved place follows R-WB-13. <br>3. Each card's collapsed state is saved. |

**System Logic.** Swift measures the words and works out the card size, because Swift owns the fonts. The Rust core owns every map rule. That means the arrow shape check, the parent lookup, the branch colour and the map layout. Swift passes in each card's size and collapsed flag. The core gives back every card's new place. Swift draws the curves and toggles, and glides cards to their places. The core also says each card's look, and gives each colour's strong fill and line tones. Swift draws the look it is given. Return or Tab sends the card and its curve in one `add_board_items` call. So they save together. The words, size and moved places then save in one `update_board_items` call.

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
| OB-WB-5-FE | tab, empty hint, zoom limits with a hard stop on pinch (R-WB-14), light and dark | `tools/snap.sh` shots, manual check on the built app |
| OB-WB-6-FE | each tool, move, resize, multi-choose, section move | manual check on the built app with a /tmp store |
| OB-WB-7-FE | arrow joins, follow on move, labels | manual check on the built app |
| OB-WB-8-FE | live agent change, clash message | manual check with the app and the command on one /tmp store |
| OB-WB-9-FE | keyboard flow, note and curve saved together, empty note removed | manual check on the built app |
| OB-WB-10-FE | look in light and dark, snapping, Reduce Motion, frame rate | `tools/snap.sh` shots, Instruments frame timing on an 800 item board |
| OB-WB-11-FE | grid order and columns, all-or-none save | manual check on the built app, plus a Rust test of the batch move |
| OB-WB-12-FE | curve shape rule, card fit, centred words, Return and Tab links, branch colours, map layout, collapse, dark-mode curves, card looks by place, strong fill contrast | Rust tests for the arrow shape, parent lookup, branch colour, map layout, collapsed flag, card looks and tone contrast. Manual check on the built app, with VoiceOver for the toggle. `tools/snap.sh` light and dark shots of a map. |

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
| 9 | Type five ideas in brainstorm mode with Return | The first is the centre. The other four stand in one column to its right, each joined by a curve | OB-WB-9-FE AC 3, OB-WB-12-FE AC 8 and 10 |
| 10 | Tidy Up seven scattered notes | Three columns, reading order kept | OB-WB-11-FE AC 2 |
| 11 | Pinch zoom with the pointer on a corner note | That note stays under the pointer | OB-WB-10-FE AC 4 |
| 12 | Build a "Keyhub" map: Backend, Mobile and Frontend, then Authentication under Frontend | "Keyhub" stays a yellow note. Backend, Mobile and Frontend are peach, pink and green pills with white words. Authentication is plain words on a green underline. Every link is a curve | OB-WB-12-FE AC 8, 11, 13 |
| 13 | Type a long idea into a new card | The card grows to 240 points wide, then grows taller | OB-WB-12-FE AC 6 |
| 14 | Recolour "Frontend" purple, then press Tab on it | Frontend is a purple pill. The new child sits on a purple underline. Authentication stays green | OB-WB-12-FE AC 14 |
| 15 | Pinch past 400% and past 10% | Zoom stops hard at each limit, with no stretch | R-WB-14 |
| 16 | Make "Backend" two lines long | The other cards move to keep 12-point gaps. The column stays centred on "Keyhub" | OB-WB-12-FE AC 17, 18 |
| 17 | Click the toggle on "Frontend", then restart | "Authentication" stays hidden. The toggle shows 1 | OB-WB-12-FE AC 23 to 25 |
| 18 | Press ⌘/ on "Frontend" with VoiceOver on | VoiceOver reads "Expand Frontend, 1 hidden card" | OB-WB-12-FE AC 26, 27 |
| 19 | Leave brainstorm mode and switch to dark mode | Every link is still a curve, in a lighter branch shade | OB-WB-12-FE AC 4, 28 |
| 20 | Remove "Keyhub" from the map in seed 12 | Each pill turns into a note. "Authentication" turns into a green pill. No card moves | OB-WB-12-FE AC 36, edge case 15 |
| 21 | Choose "Authentication", then hover it and add a Text item beside it | A blue ring sits round its words and underline. The Text item has no underline | OB-WB-12-FE AC 34, 35 |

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
| **Error code constants** | `CoreError` in `core/src/error.rs`. New kind `Conflict`. Codes: wb_project_missing, wb_store_newer, wb_version_clash, wb_text_too_long, wb_name_too_long, wb_bad_colour, wb_bad_size, wb_out_of_range, wb_board_full, wb_bad_arrow, wb_item_missing, wb_too_many, wb_remove_unconfirmed, wb_import_bad_item, wb_import_newer, wb_load_failed, wb_bad_arrow_shape, wb_bad_collapse. |
| **Permissions** | None. Anyone who can open the file can change the board, as with tasks. |
| **Project decisions honored** | Rules live in `core/` with tests. Never test on the real data file. MCP offers no delete. Every action has a menu item and a shortcut. |

---

## Notes (skill rule — max 3 items)

1. Open decisions for Mclord, each with a recommendation. Q1: Undo (⌘Z) is not in Version 1. Recommend shipping without it, since the app has no undo today. Q2: Linux gets no whiteboard in Version 1. Recommend a follow-up. Q3: Keep our upgrade step apart from Igor's numbered list, with its own counter. Recommend yes, so his future steps merge cleanly. Q4: Zoom to Fit shortcut. Recommend ⇧⌘0. Q5: Cap pen points per board. Recommend 200,000, about 2.4 MB, to keep the one-second load. Q6: Take Pixel's screen rules from the Design Brief. They cover tool shortcuts, default sizes, delete prompts and keyboard use. They also add a two-second yellow ring on agent changes, and a character count from 3,800. Q7: Only one message shows at a time, and a newer one replaces the older. Recommend yes. Q8: Keep a board's place and zoom after a restart. Pixel says yes, Blueprint says session only. Recommend yes. Q9 was decided by Mclord on 08/12/2026. When two curves end on one card, the older curve's start is the parent. The lookup lives in the Rust core, with a test. Q10 is decided. A note fits its words when it is part of a map, or was made in brainstorm mode. Part of a map means a curve starts or ends on it. A lone card made in brainstorm mode is remembered until the app quits. Q11 is decided. When a card changes size, its map's other cards move to keep the gaps (R-WB-13). This replaces the earlier advice. Q12 is open. An item outside the map sits where a map card should go. Recommend the card goes there anyway, so the columns stay neat. Q13 is open. A person drags a card inside a map. Recommend it settles back into its column, in the order where it was dropped. Dragging the centre card moves the whole map. Q14 was decided by Mclord on 08/12/2026. Map cards take the MindMeister look, option B, by their place in the map (R-WB-16). Data does not change.
2. The project delete warning in `ContentView.swift` line 333 and `ManageProjectsView.swift` line 72 must add "whiteboard" to its list. This is part of OB-WB-1-BE's join with the app.
3. Board words are not searched by ⌘K in Version 1. This was assumed, not stated by Mclord.

---

## Out of scope (whole feature)

- Live cursors and more than one person at once.
- Pictures, AI drawings and working mini web pages on the board.
- Linking a note to a task.
- Undo and redo.
- Timers, voting and stamps, which are for group sessions.
- Search of board words.
- The Linux app.

---

## Approvals & audit

- DP1 approved: N/A in standalone SPEC4.
- DP2 amended + approved: N/A in standalone SPEC4.
- DA round 1: N/A in standalone SPEC4.
- DP3 decisions adopted: Q9 to Q11, decided by Mclord on 08/12/2026. The other questions are open.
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
| 08/12/2026 | Added ticket OB-WB-12-FE (mind-map brainstorm) and rules R-WB-10 to R-WB-14, after Mclord compared brainstorm mode with MindMeister. R-WB-09 now covers Tidy Up only. OB-WB-9-FE AC 3, 5, 6 and 8 and edge cases 1 and 4 now point to the new behaviour. OB-WB-5-FE AC 3 names the hard zoom stop. Added Q9 to Q11, QA rows and seed cases 12 to 15. |
| 08/12/2026 | Mclord's answers. Q9 to Q11 are decided. R-WB-10 keeps curves after brainstorm mode and sets dark-mode shades. R-WB-11 centres words and fits any map card. R-WB-13 is now a full map layout, so cards move to keep their gaps. New rule R-WB-15 adds collapse, saved on the card, with ⌘/. OB-WB-12-FE gains AC 16 to 29, errors 5 and 6, and edge cases 11 to 14. The parent lookup and map layout move into the Rust core. Removed the old out-of-scope line on re-layout. Added Q12, Q13 and seed cases 16 to 19. |
| 08/12/2026 | Mclord chose the MindMeister card look, option B (Q14). New rule R-WB-16 sets the three looks and the strong fills. R-WB-10, R-WB-11 and R-WB-15 now place curve ends, words and toggles on a plain card's underline. OB-WB-12-FE gains AC 30 to 37 and edge cases 15 to 18. AC 16 and AC 22 now cover plain cards. Seed cases 12 and 14 changed, and 20 and 21 are new. Data does not change. |
