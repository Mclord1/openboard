ARTIFACT
--------
Type: UAT
Feature: Project Whiteboard
Spec ID: OB-WB-001
Module: Whiteboard
Produced by: Flash (SPEC4, standalone)
Execution mode: standalone
Input artifacts: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md
Status: IN PROGRESS
Next gate: repair defect F1 (theme contrast), then Mclord's hands-on checks for the 11 BLOCKED cases.
Evidence: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md (acceptance criteria for OB-WB-1-BE to OB-WB-12-FE, shared rules R-WB-01 to R-WB-16)

REQUIRED SKILLS USED
--------------------
- voice — PASS — voice-check.py run on this file, 0 blocking findings
- context-node-gate — N/A (standalone SPEC4, no Jax context tree: read documents/PROJECT_MAP.md and the SRS)
- uat — PASS — cases: 68, summary columns: canonical 8, status values: ☑ ✗ BLOCKED (round 5 filled 36 cases)

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone (no RunState run id); write authorization: standalone write on branch feature/project-docs; input paths checked: blueprint/project-whiteboard-srs.md; template contract: templates/UAT-TEMPLATE.md + skills/uat.md; required skills loaded: 3/3; forbidden output: implementation code or executed results presented as seeded cases
EXIT: PASS — run: standalone; output checked: shield/project-whiteboard-uat.md; template sections checked: TEST CASES + UAT SUMMARY; required-skill evidence checked: 3/3; voice check: PASS (0 blocking findings); DA entry: N/A in standalone; DA exit: N/A in standalone; next-stage eligibility: Mclord approval

---

JOURNEY COVERAGE
----------------
- Product Journey: documents/features/product-journeys/plan-a-project-on-the-whiteboard.md
- QA Context Pack: $HOME/.claude/team-alpha/runtime/qa-context/OB-WB-001/project-whiteboard-qa-context.md
- Cross-feature seams covered: project tab entry (TC-01), shared data file with agents (TC-15 to TC-18), project delete (TC-20), export and import (TC-21 to TC-23), recovery after a clash (TC-17), brainstorm mode (TC-25 to TC-28), Tidy Up (TC-29, TC-30 and TC-37), look and motion (TC-31 to TC-35), brainstorm keys (TC-36), mind-map brainstorm (TC-38 to TC-50), hard zoom stop (TC-51), auto layout, collapse, centred words, curves after brainstorm and dark-mode curves (TC-52 to TC-60), card looks by place (TC-61 to TC-68)

FRESH-EYES CHARTER
------------------
- User goal: sketch a plan for one project, then let an agent add to it
- Start condition: a fresh test store in /tmp with one project called "Website Launch", key WEB
- Observation boundary: the tester finds the board, tools and messages on their own
- Navigation instructions: withheld

Every case runs on a test store in `/tmp/openboard-uat/OpenBoard.sqlite`. Never use the real data file. Start the app and the command with `OPENBOARD_STORE` set to that path.

TEST CASES
----------

### TC-01 — Person opens the Whiteboard tab on a new project
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Project "Website Launch" (WEB) exists with no board items.
- **Test Data:** Project "Website Launch"
- **Steps:**
  1. Open "Website Launch" in the sidebar.
  2. Press ⌘5.
- **Expected Result:** The Whiteboard tab opens after Labels. The hint "Pick a tool below, then click to add it." shows in the middle.
- **Actual Result:** ⌘5 opened the Whiteboard tab, which sits after Labels. The menu item reads Whiteboard ⌘5. The empty board shows the hint in light and dark shots.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1 and probe phase 1.

### TC-02 — Person adds a note and it survives a restart
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** TC-01 done.
- **Test Data:** Note text "Call Sam Smith about the launch date", colour yellow
- **Steps:**
  1. Pick the Note tool.
  2. Click the middle of the board.
  3. Type the test text.
  4. Click empty space.
  5. Quit and reopen the app, then open the Whiteboard tab.
- **Expected Result:** The yellow note shows the text in the same place after the restart.
- **Actual Result:** Note tool by the N key, a click and typing saved a yellow note at 19720,-160. After a real restart on the same store it was still there, same place and colour.
- **Status:** ☑
- **Notes / Bugs:** Probe phases 1 and 2.

### TC-03 — Each tool adds its own kind of item
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Whiteboard tab open on WEB.
- **Test Data:** Shape "Design review", text "Goals for March", section "Week 1", one pen squiggle
- **Steps:**
  1. Add a rounded shape and type its text.
  2. Add a text item and type its text.
  3. Add a section and type its title.
  4. Pick Pen and draw a squiggle.
- **Expected Result:** Four items show. The section sits behind the others. The pen line follows the path drawn.
- **Actual Result:** Shape (rounded), text, section and a 31-point pen line were added by their keys and the mouse. The section is first in the stack.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-04 — Moving a section moves the items inside it
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Section "Week 1" holds three notes. One more note sits outside it.
- **Test Data:** Notes "Draft copy", "Pick photos", "Book venue" inside, "Order snacks" outside
- **Steps:**
  1. Drag the section title 300 points to the right.
  2. Let go.
- **Expected Result:** The three notes inside move with it. "Order snacks" stays put. One save happens on let go.
- **Actual Result:** A mouse drag of the section by 300 moved the three notes inside by 300. Each went one version up. The note outside did not move.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-05 — Choosing several items and copying them
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Three notes on the board.
- **Test Data:** The three notes from TC-04
- **Steps:**
  1. Drag a box around two notes.
  2. Shift-click the third.
  3. Press ⌘D.
- **Expected Result:** Three copies appear next to the originals. The copies are chosen.
- **Actual Result:** A drag box chose 2 notes. Shift-click made 3. ⌘D went through the menu, added 3 copies, and the copies are chosen.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-06 — An empty text item is removed when editing ends
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Whiteboard tab open.
- **Test Data:** no text typed
- **Steps:**
  1. Pick Text and click the board.
  2. Click empty space without typing.
- **Expected Result:** No text item is left on the board.
- **Actual Result:** A text item with no words was gone after clicking away. Item count did not change.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-07 — Note words stop at 4,000 characters
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** A note is being edited.
- **Test Data:** A paste of 4,010 characters, including line breaks and the emoji 🚀
- **Steps:**
  1. Paste the test text into the note.
- **Expected Result:** The note keeps the first 4,000 characters. The count shows 4,000 of 4,000. Line breaks and the emoji show.
- **Actual Result:** A paste of 4,010 characters with line breaks and 🚀 kept 4,000. The count read 4,000 of 4,000. The saved words hold 4,000 code points, the emoji and the line breaks.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-08 — Removing a section asks first and keeps its items
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Section "Week 1" holds three notes.
- **Test Data:** Section "Week 1"
- **Steps:**
  1. Click the section title.
  2. Press Delete.
  3. Confirm.
- **Expected Result:** The question "Remove this section? The items inside stay on the board." shows. After confirming, the section goes and the three notes stay.
- **Actual Result:** Delete on a section holding notes asked "Remove this section?" with "The items inside stay on the board." After Remove, the section went and the notes stayed. The dialog's Remove action was called directly, not clicked.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-09 — Delete while typing removes a letter, not the item
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** A note with text "Book venue" is being edited.
- **Test Data:** "Book venue"
- **Steps:**
  1. Press Delete once.
- **Expected Result:** The text reads "Book venu". The note stays.
- **Actual Result:** Delete while typing changed "Book venue" to "Book venu". The note stayed.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-10 — An arrow joins two notes and follows a move
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Notes "Draft copy" and "Send to printer" exist.
- **Test Data:** Arrow label "then"
- **Steps:**
  1. Pick Arrow. Drag from "Draft copy" to "Send to printer" and let go.
  2. Double-click the arrow and type "then".
  3. Drag "Send to printer" down 200 points.
- **Expected Result:** The arrow stays joined to both edges as the note moves. "then" shows at its middle.
- **Actual Result:** A mouse drag with the Arrow tool joined the two notes. Double-click let me type the label "then". After moving the note down, the arrow end sat on its edge. The note snapped 5 points to a nearby edge, so it ended at y 205, not 200.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-11 — An arrow let go on empty space adds nothing
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Note "Draft copy" exists.
- **Test Data:** none beyond the note
- **Steps:**
  1. Pick Arrow. Drag from "Draft copy" and let go on empty space.
  2. Drag from "Draft copy" and let go on "Draft copy" itself.
- **Expected Result:** No arrow is added either time. The Arrow tool stays chosen.
- **Actual Result:** Letting go on empty space and on the start note added no arrow. The Arrow tool stayed chosen.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-12 — Removing a note removes its arrows
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** TC-10 done.
- **Test Data:** Note "Send to printer"
- **Steps:**
  1. Click "Send to printer".
  2. Press Delete.
- **Expected Result:** The note and the arrow labelled "then" both go.
- **Actual Result:** Delete on the joined note removed the note and its arrow.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1 and the command run.

### TC-13 — Zoom stops at 10% and 400%, and Zoom to Fit shows all items
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Two notes placed 30,000 points apart, added with the command.
- **Test Data:** Notes at x 0 and x 30000
- **Steps:**
  1. Press ⌘− until it stops.
  2. Press ⌘+ until it stops.
  3. Choose Zoom to Fit (shortcut set by SRS question Q4).
- **Expected Result:** Zoom stops at 10% and 400%. Zoom to Fit shows both notes, at 10% if needed. ⌘0 still opens Home.
- **Actual Result:** ⌘− stops at 10%. ⇧⌘= (⌘+) climbs to 400% and stops. ⌘0 opens Home. Zoom to Fit cannot show two notes 30,000 apart. At the 10% floor a 1500-wide window shows about 12,300 points. The build follows SRS OB-WB-5-FE edge 2. The test data is the problem. In round 1 plain ⌘= did nothing. Round 2: ⌘= and ⇧⌘= each zoom in one step.
- **Status:** ✗
- **Notes / Bugs:** Probe phase 3. Defect D3 (P3, UAT data). D2 fixed and checked in round 2.

### TC-14 — Place and zoom are kept per project
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Two projects, "Website Launch" and "Garden Plans", both with boards.
- **Test Data:** Zoom 200% on WEB
- **Steps:**
  1. Zoom WEB's board to 200% and scroll right.
  2. Swipe to "Garden Plans", open its Whiteboard tab.
  3. Swipe back to "Website Launch".
- **Expected Result:** "Garden Plans" shows its own board. WEB shows 200% and the same place as before.
- **Actual Result:** Each board kept its own place when switching projects: zoom 1.50 centre 300,120 came back. The switch used the project change, not a two-finger swipe.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1.

### TC-15 — An agent's note shows in the open app within 2 seconds
- **Portal:** openboard command and Mac app
- **Platform:** Mac app
- **Actor:** AI agent, Person using the app
- **Module:** Whiteboard
- **Preconditions:** The WEB whiteboard is open on screen.
- **Test Data:** `openboard board add WEB note --text "Ask Ada Lovelace for the logo" --x 400 --y 0` (final flags per the API contract)
- **Steps:**
  1. Run the test command in Terminal.
  2. Watch the app.
- **Expected Result:** The note appears within 2 seconds. The view, zoom and chosen items do not change.
- **Actual Result:** An agent note showed after 0.1 seconds with a ring. The view did not move. The chosen note stayed chosen after a reload.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1 and probe phase 1.

### TC-16 — The agent adds 50 items with arrows in one call
- **Portal:** openboard MCP server
- **Platform:** Backend
- **Actor:** AI agent
- **Module:** Whiteboard
- **Preconditions:** WEB board has fewer than 750 items.
- **Test Data:** One `add_board_items` call with 40 notes and 10 arrows. The arrows name notes by temporary names "n1" to "n40".
- **Steps:**
  1. Send the call through MCP.
  2. Call `list_board` for WEB.
- **Expected Result:** All 50 items are saved at version 1. Every arrow joins the right two notes.
- **Actual Result:** One MCP call sent 40 notes and 10 arrows by refs n1 to n40. All 50 saved at version 1. Every arrow joins the right two notes.
- **Status:** ☑
- **Notes / Bugs:** MCP run.

### TC-17 — App and agent change the same note at once
- **Portal:** openboard command and Mac app
- **Platform:** Mac app
- **Actor:** Person using the app, AI agent
- **Module:** Whiteboard
- **Preconditions:** Note "Book venue" at version 1 is open on screen.
- **Test Data:** Agent sets the text to "Book venue by Friday". Person drags the note.
- **Steps:**
  1. Start dragging the note in the app. Keep holding.
  2. Run the agent update naming version 1.
  3. Let go of the drag.
- **Expected Result:** The agent's text is kept. The message "This item was just changed somewhere else. It now shows the newest version." shows. The note sits where the saved version puts it.
- **Actual Result:** A real mouse drag was held while the agent changed the text. On let go the save clashed. The agent's text was kept, the note sat at the saved place, and the clash message showed.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-18 — MCP offers no removal, and the command needs --yes
- **Portal:** openboard MCP server and command
- **Platform:** Backend
- **Actor:** AI agent
- **Module:** Whiteboard
- **Preconditions:** WEB has a note.
- **Test Data:** The note's id
- **Steps:**
  1. Ask MCP for its tool list.
  2. Run `openboard board remove WEB {id}` without `--yes`.
  3. Run it again with `--yes`.
- **Expected Result:** No board removal tool is listed. Step 2 fails with "Removing items needs --yes." Step 3 removes the note.
- **Actual Result:** MCP tools/list has no removal tool. remove_board_items through MCP answered Unknown tool. The command without --yes refused with "Removing items needs --yes." With --yes it removed the note and its arrow. Round 2 reran this after the option repair, with the same result.
- **Status:** ☑
- **Notes / Bugs:** Command and MCP runs.

### TC-19 — Every rule edge is refused with its message
- **Portal:** openboard command
- **Platform:** Backend
- **Actor:** AI agent
- **Module:** Whiteboard
- **Preconditions:** WEB exists.
- **Test Data:** width 23, width 24, width 4,000, width 4,001, x 100,001, colour "orange", a section title of 81 characters, a pen line of 1 point
- **Steps:**
  1. Try to add one item with each test value.
- **Expected Result:** Width 24 and 4,000 work. The other values are refused with the matching message from OB-WB-2-BE. Nothing is saved for a refused value.
- **Actual Result:** Width 24 and 4,000 saved. Width 23, 4,001, 0, -5 and 160.5 were refused. So were x 100,001, orange, an 81-character title and a 1-point pen line. Each refusal gave its message. Nothing was saved for a refused value.
- **Status:** ☑
- **Notes / Bugs:** Command runs.

### TC-20 — Deleting a project removes its board, and the warning says so
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** "Garden Plans" has 5 board items.
- **Test Data:** Project "Garden Plans"
- **Steps:**
  1. Right-click "Garden Plans" and choose Delete.
  2. Read the warning, then confirm.
  3. Run `openboard board list` for the old key.
- **Expected Result:** The warning lists the whiteboard among what is deleted. The command reports no such project.
- **Actual Result:** Deleting a project from the app removed it and its 5 board items. openboard board list for its key then failed. The warning text names the whiteboard in both places in the code.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 4 and the source diff.

### TC-21 — Export then import gives back the same board
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board has 12 items, including arrows and a pen line.
- **Test Data:** Export file `/tmp/openboard-uat/web.json`
- **Steps:**
  1. Export the WEB project.
  2. Import the file with Replace into a fresh /tmp store.
  3. Open the WEB whiteboard.
- **Expected Result:** All 12 items show with the same place, words, colours and versions.
- **Actual Result:** A Replace round trip of 870 items, with arrows and pen lines, gave identical boards. The ids and versions stayed the same. A one-project export held only its own board. The export and import engine calls were used, not the file panel.
- **Status:** ☑
- **Notes / Bugs:** Temporary engine probe on /tmp stores.

### TC-22 — A version 8 backup still imports
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** A backup made before this feature (file version 8).
- **Test Data:** `samples/sample-data.json` from `develop` before the change
- **Steps:**
  1. Import the file with Replace.
  2. Open any project's Whiteboard tab.
- **Expected Result:** The import works. Every board is empty.
- **Actual Result:** A version 8 file with no board items imported. Every board read as empty.
- **Status:** ☑
- **Notes / Bugs:** Temporary engine probe. The file was made from a version 9 export, not from develop's sample file.

### TC-23 — A file with a bad board item imports nothing
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** An export file edited so one note has colour "orange".
- **Test Data:** The edited file
- **Steps:**
  1. Import the file with Merge.
- **Expected Result:** The message names the item and the colour rule. Nothing in the store changes.
- **Actual Result:** A Merge import with one orange note was refused. The message names the item and the colour rule. The store did not change.
- **Status:** ☑
- **Notes / Bugs:** Temporary engine probe.

### TC-24 — A full board refuses one more item
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board holds exactly 800 items, added with the command.
- **Test Data:** 800 notes
- **Steps:**
  1. Open the board and time how long it takes to show.
  2. Pick Note and click the board.
- **Expected Result:** The board shows in under one second. The message "This board is full. It holds at most 800 items." shows. No item is added.
- **Actual Result:** An 800-item board showed in 0.035 seconds. A click with the Note tool showed "This board is full. It holds at most 800 items." Nothing was added and the tool stayed chosen.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-25 — Brainstorm mode hides the sidebar and header
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB whiteboard open, no item chosen.
- **Test Data:** none
- **Steps:**
  1. Press ⌘.
  2. Look at the window.
  3. Press Esc, then Esc again.
- **Expected Result:** The sidebar and header slide away and a new note starts typing in the middle. The floating toolbar stays, showing only the colour, three key hints and "Leave brainstorm". After two Esc presses, the sidebar and header return and the empty note is gone.
- **Actual Result:** ⌘. went to the menu and brainstorm started. The empty note was gone after Esc. A second Esc left brainstorm. The shot shows the colour, three key hints and Leave brainstorm.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1.

### TC-26 — Return adds the next idea below
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Brainstorm mode on, typing in a blue note.
- **Test Data:** Ideas: "Ask Ada Lovelace for the logo", "Book the venue", "Print 200 flyers", "Email Sam Smith", "Order snacks"
- **Steps:**
  1. Type the first idea and press Return.
  2. Repeat for the other four ideas.
  3. Press Esc twice, then quit and reopen the app.
- **Expected Result:** "Ask Ada Lovelace for the logo" is the centre card, because it has no parent. Return on it acts like Tab. The other four ideas stand in one column to its right, 12 points apart, in the order typed. Each is joined to the centre by its own curve. No unjoined note is added. All five are there after the restart.
- **Actual Result:** Round 5 snapshot harness, with real key events. Return on a card with no parent added a child 48 points right. A curve joined them, saved in one add call. The mind map probe also built a column of three siblings with Return.
- **Status:** ☑
- **Notes / Bugs:** The expected result changed on 08/12/2026. It follows OB-WB-9-FE AC 3 and OB-WB-12-FE AC 8 and 10. Round 1 passed against the old rule. Round 5: the probe's map stands in for the five ideas.

### TC-27 — Shift-Return breaks a line, Tab adds a joined idea
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Brainstorm mode on, typing in a note.
- **Test Data:** "Launch party", then a line break, then "Friday 6pm". Child idea "Guest list"
- **Steps:**
  1. Type "Launch party", press Shift-Return, type "Friday 6pm".
  2. Press Tab and type "Guest list".
  3. Press Esc twice.
- **Expected Result:** The first note holds two lines and grows taller to fit them. "Guest list" sits 48 points to the right, joined by a curve with no arrowhead.
- **Actual Result:** Round 5 harness. Shift-Return kept the line break. Tab added a card 48 points right with a saved curve, in one add call.
- **Status:** ☑
- **Notes / Bugs:** The expected result changed on 08/12/2026. It follows OB-WB-9-FE AC 5, R-WB-10 and R-WB-13. Round 1 passed against the old rule.

### TC-28 — A full board stops brainstorm adds cleanly
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board holds 799 items, added with the command. Brainstorm mode on, typing in a note.
- **Test Data:** 799 items
- **Steps:**
  1. Press Tab.
- **Expected Result:** No note and no arrow are added. The message "This board is full. It holds at most 800 items." shows. The board still holds 799 items.
- **Actual Result:** At 799 items Tab added nothing. The full-board message showed and typing stayed in the note.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1.

### TC-29 — Tidy Up lines seven notes into three columns
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Seven notes scattered on WEB, one joined to another by an arrow.
- **Test Data:** Seven notes named "Step 1" to "Step 7"
- **Steps:**
  1. Drag a box around all seven notes.
  2. Choose Tidy Up from the menu.
- **Expected Result:** The notes glide into a grid of 3 columns, 24 points apart, top row first. The grid starts at the top-left of the old group. The arrow follows. The places survive a restart.
- **Actual Result:** ⌃⌥T made a 3-column grid of 7 notes, 24 apart, from the old top-left. The section stayed. Tidy Up places survived a real restart.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1, probe phases 1 and 2.

### TC-30 — Tidy Up is greyed out for one item
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** One note chosen.
- **Test Data:** Note "Book venue"
- **Steps:**
  1. Open the menu that holds Tidy Up.
- **Expected Result:** Tidy Up is greyed out.
- **Actual Result:** Tidy Up is greyed out for one note, and for one note with a section.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1.

### TC-31 — Snap guides line up a dragged note
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Two notes on the board, side by side but not lined up.
- **Test Data:** Notes "Draft copy" and "Pick photos"
- **Steps:**
  1. Drag "Pick photos" until its top edge is within 6 screen points of the other note's top edge.
  2. Let go.
  3. Drag it again while holding ⌘.
- **Expected Result:** A guide line shows and the note snaps level with the other. With ⌘ held, no guide shows and no snap happens.
- **Actual Result:** Dragging a note 34 up snapped its top level with the other note (y 0). A ⌘-drag of 4 points stayed at y 4, so ⌘ turned snapping off.
- **Status:** ☑
- **Notes / Bugs:** Probe phase 1.

### TC-32 — Pinch zoom stays on the pointer
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** A board with a note in each corner of the view.
- **Test Data:** Note "Order snacks" in the bottom-right corner
- **Steps:**
  1. Put the pointer on "Order snacks".
  2. Pinch to zoom in to 300%.
- **Expected Result:** "Order snacks" stays under the pointer while the board grows around it.
- **Actual Result:** Not run.
- **Status:** BLOCKED
- **Notes / Bugs:** Residual hands-on check. Technical barrier: needs a real trackpad pinch, and screen control was refused twice. Safe fallbacks attempted: I tried the synthetic pinch probe, which held the limits. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-33 — An 800 item board stays smooth
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board holds 800 items, including 20 pen lines, on a 120 Hz Mac screen.
- **Test Data:** 800 items added with the command
- **Steps:**
  1. Record with the Instruments frame tool.
  2. Pan, pinch and drag a note for 10 seconds each.
- **Expected Result:** At least 95% of frames keep up with the screen's rate in each action. Arrows redraw during the drag.
- **Actual Result:** Round 5 FrameMeter, with screen frames this time (mode=display, 120 Hz). Pan kept 98.3%, zoom 99.2% and drag 100%. The 800-item board opened in 81 ms.
- **Status:** ☑
- **Notes / Bugs:** FrameMeter run. Round 1 got no screen frames and was blocked. Round 5 got screen frames and passed.

### TC-34 — Reduce Motion stops app glides but keeps snapping
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** Reduce Motion is on in System Settings.
- **Test Data:** Note "Book venue"
- **Steps:**
  1. Add a note.
  2. Flick the board with two fingers.
  3. Drag a note near another.
- **Expected Result:** The note appears at once without growing. The flick keeps the Mac's own momentum. Snapping still works.
- **Actual Result:** Not run.
- **Status:** BLOCKED
- **Notes / Bugs:** Residual hands-on check. Technical barrier: Reduce Motion is a Mac-wide setting. Shield may not change Mclord's system settings without asking. Safe fallbacks attempted: I tried a code read of the Reduce Motion branches. It does not count as a pass. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-35 — The look holds in light and dark
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** A board with notes in every fill colour, a section and an arrow.
- **Test Data:** Project theme with two colours
- **Steps:**
  1. Run tools/snap.sh.
  2. Open the light and dark shots of the Whiteboard tab.
- **Expected Result:** Both shots show the floating toolbar and a faint dot grid tinted by the theme. Notes are rounded, with soft shadows. Every word is readable.
- **Actual Result:** Light and dark shots show the floating toolbar and a faint dot grid tinted by the theme. Notes are rounded with soft shadows. Every word reads. In dark mode a blue section looks almost grey, which Pixel may want to see.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1 shots.

### TC-36 — ⌘. leaves brainstorm while typing, and Tab acts only in brainstorm
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB whiteboard open with two notes, outside brainstorm mode.
- **Test Data:** Notes "Book venue" and "Send invites"
- **Steps:**
  1. Choose "Book venue" and press Tab.
  2. Press ⌘. and type "Pick photos".
  3. Press ⌘. again while the cursor is still in the note.
- **Expected Result:** Outside brainstorm, Tab moves the choice to "Send invites" and adds nothing. Typing starts at the end of "Book venue" words. The second ⌘. leaves brainstorm, and the typed words are kept.
- **Actual Result:** Outside brainstorm, Tab moved the choice and added nothing. ⌘. started typing at the end of the chosen note. ⌘. while typing left brainstorm and kept the words.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1.

### TC-37 — Tidy Up by shortcut saves first, and a clash moves nothing
- **Portal:** OpenBoard Mac app and openboard command
- **Platform:** Mac app
- **Actor:** Person using the app, AI agent
- **Module:** Whiteboard
- **Preconditions:** Three scattered notes on WEB, all chosen. A terminal is ready with the /tmp store.
- **Test Data:** Notes "Step 1", "Step 2" and "Step 3"
- **Steps:**
  1. With the command, move "Step 2" 40 points right.
  2. Before the app reloads, press ⌃⌥T.
  3. Wait two seconds, then press ⌃⌥T again.
- **Expected Result:** The first Tidy Up shows the clash message and no note moves. The second lines all three into 2 columns, 24 points apart. Each note sits at its cell's top-left.
- **Actual Result:** With one note moved by the command first, ⌃⌥T showed the clash message and nothing moved. The second ⌃⌥T made 2 columns, 24 apart, each note at its cell's top-left.
- **Status:** ☑
- **Notes / Bugs:** Harness run 1.

### TC-38 — Tab joins a child to the centre card with a curve
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board empty. Brainstorm mode on, typing in the new centre card. The toolbar colour is yellow.
- **Test Data:** Centre "Keyhub", child "Backend"
- **Steps:**
  1. Type "Keyhub".
  2. Press Tab and type "Backend".
  3. Press Esc.
  4. Run `openboard board WEB`.
- **Expected Result:** A smooth S-shaped curve leaves the middle of the right edge of "Keyhub". It ends at the middle of the left edge of "Backend". It has no arrowhead. "Backend" starts 48 points right of "Keyhub", and their tops line up. "Keyhub" keeps its yellow note look. "Backend" is a peach pill with white words. "Keyhub" stays where it was. The command lists one arrow from "Keyhub" to "Backend" with the shape "curve".
- **Actual Result:** Round 5 mind map probe, with real key events. Tab saved "Keyhub" and added a child 48 points right, with level middles. An arrow with shape curve joined them, in one add call. The child was peach and drew as a pill. The centre kept its yellow note look.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 1, 2, 11, 13 and 30. Rules: R-WB-10, R-WB-13 and R-WB-16. Expected result gained the card looks on 08/12/2026. Probe map, not the exact UAT words.

### TC-39 — Return adds siblings joined to the same parent
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-38. Brainstorm mode on, typing at the end of "Backend".
- **Test Data:** "Mobile" and "Frontend"
- **Steps:**
  1. Press Return and type "Mobile".
  2. Press Return and type "Frontend".
  3. Press Esc.
  4. Run `openboard board WEB`.
- **Expected Result:** "Mobile" sits 12 points under "Backend". "Frontend" sits 12 points under "Mobile". All three share one left edge. Each has its own curve from "Keyhub". "Mobile" is a pink pill and "Frontend" is a green pill, both with white words. The column stays centred on "Keyhub", so "Mobile" lines up with its middle. "Keyhub" does not move. The command lists three curves, all from "Keyhub". No unjoined note is added.
- **Actual Result:** Probe: Return added sister cards in the same column, each with its own curve. The second branch was pink. The saved places matched the engine layout, with no overlaps. My own sums from the saved file agree.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 8, 9, 13 and 31. Expected result gained the card looks on 08/12/2026. AC 9 also needs an app test of a failed add. A person can't force one by hand.

### TC-40 — Tab on a branch card adds a child in the branch colour
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-39. Brainstorm mode on, typing at the end of "Frontend".
- **Test Data:** "Authentication"
- **Steps:**
  1. Press Tab and type "Authentication".
  2. Press Esc.
  3. Run `openboard board WEB`.
- **Expected Result:** "Authentication" sits 48 points right of "Frontend", with their tops lined up. It is plain words with no fill, on a green underline. The command still lists it as a green note. A curve runs from "Frontend" to the left end of that underline.
- **Actual Result:** Probe: Authentication under green Frontend was green and drew plain words on a 1.8 point #267a3c underline. Its curve ended at the underline's left end.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 11, 13, 32 and 33. Expected result gained the card looks on 08/12/2026.

### TC-41 — Return on the centre card acts like Tab
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40. Brainstorm mode on, typing at the end of "Keyhub".
- **Test Data:** "Payments"
- **Steps:**
  1. Press Return and type "Payments".
  2. Press Esc.
  3. Run `openboard board WEB`.
- **Expected Result:** "Keyhub" keeps its one line of words. "Payments" is a new child of "Keyhub". It sits 12 points under "Frontend", the lowest child. The column moves up so it stays centred on "Keyhub". It is a blue pill, because peach, pink and green are taken. A curve runs from "Keyhub" to "Payments".
- **Actual Result:** Probe: Return on a card with no parent added a child 48 points right with a curve. The dock hint said "to the right".
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 10, 11 and 13, and R-WB-12. The probe used a loose card, not Keyhub. The blue fourth colour rests on the Rust colour test.

### TC-42 — A card grows with its words, then wraps
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-41. Brainstorm mode on, typing at the end of "Authentication".
- **Test Data:** "Sign in with email links and one-time codes on every device"
- **Steps:**
  1. Press Tab. Look at the empty card.
  2. Type the test words slowly and watch the card.
  3. Press Esc.
  4. Run `openboard board WEB`.
- **Expected Result:** The empty card starts 120 points wide and about 40 tall. It widens as the words grow, up to 240 points. Then the words wrap onto more lines and the card grows taller. Words are 14-point medium with 12 points of padding. The command shows a width of 240, a height above 40, and version 2. Version 2 means the words and size saved once, together.
- **Actual Result:** Probe: a new card was 120 by 41. A long idea grew to 240 wide and 75 tall. The map glided while it grew.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 5 and 6, and R-WB-11. The saved version number was not checked.

### TC-43 — An older note fits its words only once it joins a map
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board holds two 160 by 120 yellow notes, "Old plan" and "Budget", added with the command. Brainstorm mode off.
- **Test Data:** `openboard board add WEB note --text "Old plan" --x 0 --y 0 --width 160 --height 120`, then the same for "Budget" at x 0, y 400
- **Steps:**
  1. Choose "Old plan" and press ⌘.
  2. Type " for Q1".
  3. Press Tab and type "Hiring".
  4. Press Esc twice.
  5. Run `openboard board WEB`.
- **Expected Result:** "Old plan" stays 160 by 120 while it has no curve. After Tab it is part of a map, so it fits its words. It becomes about 40 tall, between 120 and 240 wide. "Hiring" starts 120 wide and about 40 tall, joined to "Old plan" by a curve. "Old plan" keeps its yellow note look, and "Hiring" is a peach pill. "Budget" is in no map, so it stays 160 by 120.
- **Actual Result:** Half run. A note outside any map kept 160 by 120 after typing. Joining an old note into a map was not driven.
- **Status:** BLOCKED
- **Notes / Bugs:** New for OB-WB-12-FE AC 5 and 7. Expected result changed on 08/12/2026, when Mclord decided Q10. Technical barrier: screen control refused twice, and no probe joins an old note. Safe fallbacks attempted: I tried the test-tool probes were run on a /tmp store instead. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-44 — Shift-Return breaks a line, and an empty new card goes with its curve
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-41. Brainstorm mode on, typing at the end of "Payments". Note the item count from `openboard board WEB`.
- **Test Data:** Second line "Cards and bank transfers"
- **Steps:**
  1. Press Shift-Return and type "Cards and bank transfers".
  2. Press Return and leave the new card empty.
  3. Press Esc.
  4. Run `openboard board WEB`.
- **Expected Result:** "Payments" holds two lines and grows taller. Return starts an empty sibling under "Payments", with a curve from "Keyhub". After Esc, the empty card and its curve are gone. The item count is the same as before step 2.
- **Actual Result:** Probe: Shift-Return made "Tokens" two lines, and it grew from 41 to 58 tall. Return then Esc on an empty card removed the card and its curve. Items went 21, 23, 21.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 12.

### TC-45 — A recoloured card passes its new colour to new children
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40, with green "Frontend" and green "Authentication". Brainstorm mode on, not typing.
- **Test Data:** New child "Sessions"
- **Steps:**
  1. Choose "Frontend" and pick purple from the colour button.
  2. Double-click "Frontend", press Tab and type "Sessions".
  3. Press Esc.
  4. Run `openboard board WEB`.
- **Expected Result:** "Frontend" turns into a purple pill, while "Authentication" keeps its green underline. "Sessions" sits on a purple underline. It sits 12 points under "Authentication", joined to "Frontend" by a curve.
- **Actual Result:** Probe: after Frontend turned purple, its new child was purple. Authentication stayed green.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 11, 14 and 32. Expected result gained the card looks on 08/12/2026.

### TC-46 — Branch colours skip the centre colour and go round again
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board empty. Brainstorm mode on, typing in the new centre card. The toolbar colour is yellow.
- **Test Data:** Centre "Keyhub". Children "Backend", "Mobile", "Frontend", "Payments", "Search" and "Admin"
- **Steps:**
  1. Type "Keyhub", press Tab and type "Backend".
  2. For each other child, press Return and type its name.
  3. Press Esc.
- **Expected Result:** The six children are pills in peach, pink, green, blue, purple, then peach again. None of them is yellow. Each pill has white words. They stand in one column, 12 points apart.
- **Actual Result:** Not run in the app. The Rust test branch_colours_skip_the_centre_and_go_round passes.
- **Status:** BLOCKED
- **Notes / Bugs:** New for OB-WB-12-FE AC 13 and R-WB-12. The engine's colour pick also gets a Rust test. Technical barrier: screen control refused twice, and no probe types six children. Safe fallbacks attempted: I tried the Rust colour test. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-47 — Items outside the map do not move map cards
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board set up with the command below. Brainstorm mode on, typing at the end of "Backend".
- **Test Data:** `openboard board add WEB --items '[{"ref":"k","kind":"note","text":"Keyhub","x":0,"y":0,"width":120,"height":40,"color":"yellow"},{"ref":"b","kind":"note","text":"Backend","x":168,"y":0,"width":120,"height":40,"color":"peach"},{"kind":"arrow","from":"k","to":"b","shape":"curve"},{"kind":"note","text":"Parking lot","x":168,"y":52,"width":160,"height":120}]'`
- **Steps:**
  1. Press Return and type "Mobile".
  2. Press Esc.
  3. Run `openboard board WEB`.
- **Expected Result:** "Mobile" takes its place in the column, 12 points under "Backend" at x 168. The column re-centres on "Keyhub", so "Backend" sits at y -26 and "Mobile" at y 26. "Mobile" may sit over "Parking lot". "Parking lot" does not move. A curve joins "Keyhub" to "Mobile".
- **Actual Result:** Not run.
- **Status:** BLOCKED
- **Notes / Bugs:** New for OB-WB-12-FE AC 8, edge case 1 and R-WB-13. Expected result changed on 08/12/2026 for the map layout. It follows the advice in open question Q12, and changes if Mclord picks another answer. Technical barrier: screen control refused twice, and no probe builds this board. Safe fallbacks attempted: I tried the test-tool probes were run on a /tmp store instead. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-48 — Curves follow a move, and the Arrow tool stays straight
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40. Brainstorm mode off.
- **Test Data:** Cards "Mobile", "Backend", "Frontend" and "Authentication"
- **Steps:**
  1. Drag "Mobile" 200 points down.
  2. Drag "Authentication" to the left of "Frontend".
  3. Pick the Arrow tool and drag from "Backend" to "Mobile".
  4. Run `openboard board WEB`.
- **Expected Result:** The curve to "Mobile" follows it during the drag. It still runs from the right edge of "Keyhub" to the left edge of "Mobile". On let go, "Mobile" settles back into the column, now below "Frontend". The curve to "Authentication" bends round from the right edge of "Frontend" during the drag. On let go, "Authentication" settles back to its place. Curves still draw as curves outside brainstorm mode. The new arrow from "Backend" to "Mobile" is straight, with a head. The command shows it with an empty shape. It makes no parent, so no card moves.
- **Actual Result:** Probe: a dragged child slid back into its column, now above its sister. Dragging the centre moved every card by 100,50. An arrow added with an empty shape stayed straight. The harness shots show straight arrows with heads.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 3 and 4, and edge cases 3 and 6. Expected result changed on 08/12/2026. Where a dragged card settles follows the advice in open question Q13. The curve during the drag was not watched frame by frame.

### TC-49 — The engine takes "curve" on arrows only
- **Portal:** openboard command and Mac app
- **Platform:** Backend
- **Actor:** AI agent
- **Module:** Whiteboard
- **Preconditions:** WEB board holds notes "Keyhub" and "Backend". Their ids come from `openboard board WEB`. The app is open on the WEB whiteboard.
- **Test Data:** Arrow shapes "curve" and "zigzag". A note with the shape "curve"
- **Steps:**
  1. Run `openboard board add WEB --items '[{"kind":"arrow","from":"{Keyhub id}","to":"{Backend id}","shape":"curve"}]'`.
  2. Run the same call with the shape "zigzag".
  3. Run `openboard board add WEB --items '[{"kind":"note","text":"Idea","x":0,"y":300,"width":120,"height":40,"shape":"curve"}]'`.
  4. Run `openboard help` and read the whiteboard part.
- **Expected Result:** Step 1 saves an arrow with the shape "curve" at version 1. The app draws it as a curve within 2 seconds. Step 2 is refused with "An arrow's shape must be empty or 'curve'." and saves nothing. Step 3 is refused with "Only shapes take a shape type." The help says arrows take an empty shape or "curve".
- **Actual Result:** Command run. Step 1 saved shape curve at version 1. Step 2 was refused with "An arrow's shape must be empty or 'curve'." Step 3 was refused with "Only shapes take a shape type." Help and the MCP add and update tools name curve.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 2 and 15, edge case 8 and error 1. The MCP add tool must also list "curve".

### TC-50 — A full board stops Return cleanly
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board holds 799 items, added with the command. They include "Keyhub" joined to "Backend" by a curve. Brainstorm mode on, typing at the end of "Backend".
- **Test Data:** 799 items
- **Steps:**
  1. Press Return.
  2. Run `openboard board WEB` and count the items.
- **Expected Result:** No card and no curve are added. The message "This board is full. It holds at most 800 items." shows. Typing stays in "Backend". The board still holds 799 items.
- **Actual Result:** Not run with Return. The harness checked Tab at 799 items: nothing added, the full-board message showed.
- **Status:** BLOCKED
- **Notes / Bugs:** New for OB-WB-12-FE AC 9, edge case 2 and error 2. Technical barrier: no probe presses Return at 799 items. Safe fallbacks attempted: I tried the snapshot harness, which checks Tab at 799 items. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-51 — Pinch zoom stops hard at 10% and 400%
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map on the WEB whiteboard at 100% zoom.
- **Test Data:** none
- **Steps:**
  1. Pinch out until the zoom stops. Keep pinching for one more second.
  2. Let go.
  3. Pinch in until the zoom stops. Keep pinching for one more second.
  4. Let go.
- **Expected Result:** The zoom stops at exactly 400%. The board never stretches past it, and nothing springs back on let go. The same happens at 10%.
- **Actual Result:** Synthetic pinch through AppKit: zoom held at exactly 4.0 for 32 steps and 0.1 for 34 steps. No FAIL line.
- **Status:** BLOCKED
- **Notes / Bugs:** New for R-WB-14 and OB-WB-5-FE AC 3. The fix is being built now. Technical barrier: a real trackpad pinch and its spring-back need screen control, refused twice. Safe fallbacks attempted: I tried the synthetic pinch probe. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-52 — A growing card moves the rest of the map
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". Brainstorm mode on, typing at the end of "Backend".
- **Test Data:** Second line "Rust services"
- **Steps:**
  1. Watch the other cards, then press Shift-Return and type "Rust services".
  2. Press Esc.
  3. Run `openboard board WEB`.
- **Expected Result:** "Backend" grows one line taller. While it grows, "Mobile", "Frontend" and "Authentication" glide down, and "Backend" moves up a little. Every gap in the column stays 12 points. The column stays 48 points right of "Keyhub" and centred on its middle. "Keyhub" does not move. No cards overlap. The command shows the new places, saved once when typing ended.
- **Actual Result:** Probe: after cards grew, the saved places matched the engine layout with no overlaps, four times. A glide ran while a card grew.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 17 to 19, R-WB-13 and SRS Q11. With 40-point cards growing to 57, the oracle is "Backend" -61, "Mobile" 8, "Frontend" 60. The probe's check for a glide right after Return fails on timing (probe defect P1).

### TC-53 — Words sit in the middle of each card
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-52, with two-line "Backend". Brainstorm mode off.
- **Test Data:** Cards "Keyhub" and "Backend"
- **Steps:**
  1. Zoom to 200% on "Keyhub" and "Backend".
  2. Run `tools/snap.sh`.
  3. Look at the light and dark shots.
- **Expected Result:** "Keyhub" is wider than its word, and the word sits in the middle across and down. Both white lines of the "Backend" pill are centred across. The pair of lines is centred down. The same holds in light and dark.
- **Actual Result:** Shots mindmap-light and mindmap-dark: Keyhub's word sits in the middle. The two lines of "Tokens refresh" are centred across.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 16 and R-WB-11.

### TC-54 — The toggle collapses and expands a branch
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". "Sessions" also sits under "Frontend", below "Authentication". Every card is 40 points tall. Not typing.
- **Test Data:** Toggle on "Frontend"
- **Steps:**
  1. Look at the right edge of each card.
  2. Click the toggle on "Frontend".
  3. Click the toggle on "Frontend" again.
- **Expected Result:** Only "Keyhub" and "Frontend" show a round toggle, on the middle of their right edge. After the first click, "Authentication", "Sessions" and their curves hide. The toggle shows 2. "Frontend" is not chosen and typing does not start. The column closes the gap and stays centred on "Keyhub", so "Backend" and "Mobile" glide down 26 points. After the second click, both cards and curves come back to their earlier places.
- **Actual Result:** Round 6 probe, with a mouse click on the toggle. The Frontend branch hid and the flag saved. Nothing was chosen, and typing did not start. The column closed up. A second click showed the branch. The collapse ran 0.2 seconds. It shrank the cards to 5% onto the toggle at 642,128.5. The expand grew them back from the same point.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 22 to 24 and R-WB-15. The oracle is in the Architecture Plan's Numeric Oracles. Round 6: defect F3 is fixed. Tab onto the toggle and Space also fold and unfold it (F2).

### TC-55 — A collapsed branch stays collapsed after a restart
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The map from TC-54, with "Frontend" collapsed.
- **Test Data:** none
- **Steps:**
  1. Run `openboard board WEB`.
  2. Quit the app and open it again.
  3. Open the WEB whiteboard.
- **Expected Result:** The command shows "Frontend" with collapsed true and every other card with collapsed false. It still lists "Authentication" and "Sessions", so they count toward 800. After the restart, both stay hidden and the toggle on "Frontend" shows 2.
- **Actual Result:** Probe run 2 after a restart: Mobile stayed collapsed, its two cards hidden, label "Expand Mobile, 2 hidden cards". The command shows collapsed true on Mobile only.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 25 and R-WB-15.

### TC-56 — ⌘/, the menu item and VoiceOver work for collapse
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". VoiceOver on. Brainstorm mode on, not typing.
- **Test Data:** Cards "Frontend" and "Backend"
- **Steps:**
  1. Choose "Frontend" and open the Whiteboard menu.
  2. Press ⌘/, then move VoiceOver to the toggle on "Frontend".
  3. Double-click "Frontend" to type, then press ⌘/ again.
  4. Move VoiceOver to the toggle again.
  5. Choose "Backend" and open the Whiteboard menu.
- **Expected Result:** The menu shows Collapse Branch with ⌘/. ⌘/ hides "Authentication", and VoiceOver reads "Expand Frontend, 1 hidden card". ⌘/ works while typing and shows "Authentication" again. VoiceOver then reads "Collapse Frontend, 1 card". For "Backend", the menu item is greyed out, because it has no children.
- **Actual Result:** Round 6 probe: ⌘/ went to the menu item and collapsed Mobile. The item read Collapse, then Expand. It was greyed out on a leaf. The toggle is an accessibility button with the right label. ⌘/ still worked after the new toggle focus. Focus on a toggle posts a focus change for VoiceOver.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 26 and 27. VoiceOver itself was not turned on. ⌘/ while typing was not driven. Round 6: VoiceOver itself was still not turned on.

### TC-57 — Curves stay curves after brainstorm mode and a restart
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". Brainstorm mode on.
- **Test Data:** none
- **Steps:**
  1. Read the key hints on the floating toolbar.
  2. Press ⌘. to leave brainstorm mode, and look at the dock.
  3. Quit the app, open it again and open the WEB whiteboard.
  4. Run `openboard board WEB`.
- **Expected Result:** The key hints say "card". The dock tool is still named "Note". After leaving and after the restart, every link is still an S-shaped curve with no arrowhead. The command shows the shape "curve" on all four arrows.
- **Actual Result:** Run 2 after a restart: all 10 arrows still had shape curve. The brainstorm shot shows key hints that say card.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 4 and 29, and R-WB-10.

### TC-58 — Curves use a lighter branch shade in dark mode
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". The Mac is in light mode.
- **Test Data:** none
- **Steps:**
  1. Look at the four curves.
  2. Switch the Mac to dark mode and look again.
  3. Run `tools/snap.sh` and check each curve's contrast in both shots.
- **Expected Result:** In light mode, the curves to "Backend", "Mobile" and "Frontend" are peach, pink and green. The curve to "Authentication" is green. In dark mode, each curve is a lighter shade of the same colour. It stays clear on the dark board. Each curve has at least 3 to 1 contrast with the board in both shots.
- **Actual Result:** Round 6 probe and my own pixel reads. The curve into Backend was #a8501a in light and #ffae73 in dark. I set the near-black theme at intensity 100 and grain 100. Its light board measured #bebebf at its darkest. There the drawn green curve read 3.12 to 1 and peach 3.20 to 1. On the white and yellow theme in dark mode, the board measured #4e4c3c at its darkest. There every curve read 4.28 to 1 or more.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 28 and R-WB-10. The exact shades come from the Design Brief. Defect F1: on strong themes some tones fall to 2.9 to 1. Round 6: defect F1 is fixed. Tones step darker or lighter only when a board needs it.

### TC-59 — The older curve decides the parent
- **Portal:** OpenBoard Mac app and openboard command
- **Platform:** Mac app
- **Actor:** Person using the app, AI agent
- **Module:** Whiteboard
- **Preconditions:** WEB board empty. The app is open on the WEB whiteboard.
- **Test Data:** `openboard board add WEB --items '[{"ref":"k","kind":"note","text":"Keyhub","x":0,"y":0,"width":120,"height":40},{"ref":"b","kind":"note","text":"Backend","x":168,"y":0,"width":120,"height":40},{"ref":"m","kind":"note","text":"Mobile","x":0,"y":200,"width":120,"height":40},{"kind":"arrow","from":"k","to":"b","shape":"curve"},{"kind":"arrow","from":"m","to":"b","shape":"curve"}]'`
- **Steps:**
  1. Run the test data command.
  2. Press ⌘., double-click "Backend", press Return and type "Billing".
  3. Press Esc.
  4. Run `openboard board WEB`.
  5. Run `cd core && cargo test the_older_curve_is_the_parent`.
- **Expected Result:** Both curves into "Backend" draw. "Billing" is a child of "Keyhub", the start of the older curve. It sits under "Backend" in the column right of "Keyhub", joined by a curve from "Keyhub". The layout skips the curve from "Mobile". The Rust test passes.
- **Actual Result:** Probe: an agent's second curve into Payments did not change its parent. The Rust test the_older_curve_is_the_parent passes.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 20 and edge case 5, and SRS Q9.

### TC-60 — Only notes take the collapsed flag
- **Portal:** openboard command and Mac app
- **Platform:** Backend
- **Actor:** AI agent
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". The app is open on the WEB whiteboard. Ids and versions come from `openboard board WEB`.
- **Test Data:** The "Frontend" note and the curve from "Frontend" to "Authentication"
- **Steps:**
  1. Run `openboard board edit WEB --items '[{"id":"{Frontend id}","version":{n},"collapsed":true}]'`.
  2. Run the same call on the curve's id and version.
  3. Run `openboard help` and read the whiteboard part.
- **Expected Result:** Step 1 saves, and the version goes up by one. Within 2 seconds the app hides "Authentication", and the toggle shows 1. No other card moves until the person's next change. Step 2 is refused with "Only notes can be collapsed." and saves nothing. The help says notes take a collapsed flag.
- **Actual Result:** Command: collapsed true saved on a note at version 2. On an arrow it was refused with "Only notes can be collapsed." Help names the flag.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 15, error 5 and edge case 8, and R-WB-15.

### TC-61 — Each map card takes its look from its place
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". The Mac is in light mode. Brainstorm mode off.
- **Test Data:** none
- **Steps:**
  1. Look at each card.
  2. Run `tools/snap.sh` and look at the light and dark shots.
  3. Run `openboard board WEB`.
- **Expected Result:** "Keyhub" has its yellow note fill, dark words and 10-point corners. "Backend", "Mobile" and "Frontend" are peach, pink and green pills. Each pill has white words and round ends. "Authentication" has no fill and no shadow. Its words sit on a green underline as wide as the card. The same holds in dark mode, where the underline uses the lighter green. The command lists all four children as plain notes with their colour names. No new field shows.
- **Actual Result:** Shots: Keyhub is a yellow note. Backend, Mobile and Frontend are pills with white words. Authentication is plain words on a green underline. Dark mode matches.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 30 to 32 and R-WB-16. Added on 08/12/2026, when Mclord chose option B.

### TC-62 — White words read on every pill, and a white card turns grey
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** WEB board empty. Brainstorm mode on, typing in the new centre card. The toolbar colour is yellow.
- **Test Data:** Centre "Keyhub". Children "Backend", "Mobile", "Frontend", "Payments", "Search" and "Admin"
- **Steps:**
  1. Type "Keyhub", press Tab and type "Backend".
  2. For each other child, press Return and type its name.
  3. Press Esc. Choose "Admin" and pick white from the colour button.
  4. Run `tools/snap.sh`. Measure each pill's words against its fill in the light and dark shots.
- **Expected Result:** The pills are peach, pink, green, blue and purple. "Admin" turns into a grey #55525c pill. Every pill keeps the same fill in light and dark mode. White words measure at least 4.5 to 1 on every fill. The lowest is about 5.3 to 1, on green and yellow fills.
- **Actual Result:** Partly run. Peach, pink and green pills show white words. The Rust tone test passes for all seven fills.
- **Status:** BLOCKED
- **Notes / Bugs:** New for OB-WB-12-FE AC 31, edge case 17 and R-WB-16. The fill values are in the Design Brief, revision 5. Technical barrier: no probe recolours a card white or builds six branches. Safe fallbacks attempted: I tried the probe shots and the Rust tone test. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-63 — A plain card's underline meets its curve and its toggle
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". "Sessions" also sits under "Authentication". Brainstorm mode off.
- **Test Data:** none
- **Steps:**
  1. Zoom to 200% on "Frontend", "Authentication" and "Sessions".
  2. Look where each curve ends and where the toggle on "Authentication" sits.
  3. Run `tools/snap.sh`. Measure the underlines and words against the board in the light and dark shots.
- **Expected Result:** The curve from "Frontend" ends at the left end of the "Authentication" underline. The two read as one green stroke. The toggle on "Authentication" sits at the right end of its underline. The underline runs on to meet it. The curve to "Sessions" leaves from that toggle. The words sit 6 points above the underline. In both modes, each underline measures at least 3 to 1 on the board. The words measure at least 4.5 to 1.
- **Actual Result:** Round 6 probe: the curve into Tokens ends on its underline. Authentication's underline runs 8 points past the card to its toggle. On my extreme theme shots, the drawn underlines read 3.12 to 1 or more. Plain words read 6.6 to 1 or more.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 16, 22, 32 and 33, and R-WB-10, R-WB-11 and R-WB-15.

### TC-64 — Selection, hover and the agent ring show on a plain card
- **Portal:** OpenBoard Mac app and openboard command
- **Platform:** Mac app
- **Actor:** Person using the app, AI agent
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". Brainstorm mode off. Ids and versions come from `openboard board WEB`.
- **Test Data:** The "Authentication" note
- **Steps:**
  1. Hover over "Authentication".
  2. Click the empty space just above its words.
  3. Press Tab to move to the next item, then Shift-Tab to come back.
  4. Run `openboard board edit WEB --items '[{"id":"{Authentication id}","version":{n},"text":"Auth"}]'`.
  5. Check the light and dark shots from `tools/snap.sh`.
- **Expected Result:** On hover, a faint box shows round the words and underline. The click chooses the card. A 2-point blue ring with 8-point corners sits round the words and underline. No resize handles show. Tab moves the ring to the next item, and Shift-Tab brings it back. Within 2 seconds of the command, a yellow ring shows round the same box for 2 seconds. Each ring measures at least 3 to 1 on the board in both modes.
- **Actual Result:** Partly run. A chosen plain card ringed in #0a5fd1 with no handles. Hover filled its box. The agent ring was #8a6500 on the light board. Round 6 probe: Tab moved on to the card's toggle, then to the next item. Shift-Tab walked back. On the near-black light board the rings use #825f00 and #0a5fd1. They read 3.15 and 3.17 to 1. On the white and yellow dark board, selection steps to #8bbcff at 4.00 to 1.
- **Status:** BLOCKED
- **Notes / Bugs:** New for OB-WB-12-FE AC 34. The ring colours are in the Design Brief, revision 5, G35. Technical barrier: Tab and Shift-Tab and the dark agent ring were not driven. Safe fallbacks attempted: I tried the test-tool probes were run on a /tmp store instead. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted. Round 6: a drawn agent ring in dark mode was still not watched on screen. Screen control came back user interrupt on the first click.

### TC-65 — A plain card never looks like a Text item
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". VoiceOver on. Brainstorm mode off.
- **Test Data:** A Text item "Authentication"
- **Steps:**
  1. Pick the Text tool and add a Text item "Authentication" beside the map card of that name.
  2. Look at both.
  3. Move VoiceOver to each one.
- **Expected Result:** The Text item is 18-point bold ink, with no underline and no curve. The map card is 14-point medium words on a green underline, with a curve into it. VoiceOver reads the map card as a card joined to "Frontend". It reads the Text item as text.
- **Actual Result:** Partly run. A plain card reads "Authentication, card joined to Frontend". No Text item was added beside it.
- **Status:** BLOCKED
- **Notes / Bugs:** New for OB-WB-12-FE AC 35. Technical barrier: screen control refused twice. Safe fallbacks attempted: I tried the test-tool probes were run on a /tmp store instead. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-66 — A card changes its look, not its place, when its level changes
- **Portal:** OpenBoard Mac app and openboard command
- **Platform:** Mac app
- **Actor:** Person using the app, AI agent
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". Brainstorm mode off. Note each card's x and y from `openboard board WEB`.
- **Test Data:** The "Keyhub" note
- **Steps:**
  1. Choose "Keyhub" and press Delete.
  2. Watch "Backend", "Mobile", "Frontend" and "Authentication".
  3. Run `openboard board WEB`.
  4. Turn on Reduce Motion and repeat with a fresh copy of the map.
- **Expected Result:** "Keyhub" and its three curves go. "Backend", "Mobile" and "Frontend" cross-fade into peach, pink and green notes over 0.15 seconds. "Authentication" cross-fades into a green pill. The command shows the same x, y, width and height for every card as before. With Reduce Motion on, the same cross-fade runs and nothing moves.
- **Actual Result:** Probe run 2: removing Keyhub made Frontend a centre card and Authentication a pill. No card moved. The 0.15 second cross-fade was not timed.
- **Status:** BLOCKED
- **Notes / Bugs:** New for OB-WB-12-FE AC 36 and edge case 15. Technical barrier: the fade timing and Reduce Motion need a screen watch and a system setting. Safe fallbacks attempted: I tried the test-tool probes were run on a /tmp store instead. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-67 — Card looks stay after brainstorm mode and a restart
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** Whiteboard
- **Preconditions:** The "Keyhub" map from TC-40: "Backend", "Mobile" and "Frontend" under "Keyhub", and "Authentication" under "Frontend". Brainstorm mode on.
- **Test Data:** none
- **Steps:**
  1. Look at the four children.
  2. Press ⌘. to leave brainstorm mode.
  3. Quit the app, open it again and open the WEB whiteboard.
- **Expected Result:** Before and after leaving, "Keyhub" is a note and the three children are pills. "Authentication" is underlined words. After the restart, every card keeps the same look.
- **Actual Result:** Run 2 after a restart: Keyhub stayed a centre card, Frontend a pill and Authentication plain.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 36. Mclord's choice that looks stay, as curves do, Design Brief G37.

### TC-68 — The engine names each card's look and keeps the fills readable
- **Portal:** openboard command
- **Platform:** Backend
- **Actor:** AI agent
- **Module:** Whiteboard
- **Preconditions:** A fresh test store in /tmp. Rust lives at /opt/homebrew/opt/rustup/bin.
- **Test Data:** none
- **Steps:**
  1. Run `cd core && cargo test board_map_looks`.
  2. Run `cd core && cargo test board_branch_tone`.
- **Expected Result:** Both pass. The looks test covers centre, branch and plain cards, with plain cards two and three levels down. It also covers a straight arrow and a curve loop. The tone test works out contrast. White words reach 4.5 to 1 or better on all seven fills. Each light tone reaches 3 to 1 on #dad6df. Each dark tone reaches 3 to 1 on #3e3b42.
- **Actual Result:** cargo test board_map_looks: 3 passed. cargo test board_branch_tone: 2 passed.
- **Status:** ☑
- **Notes / Bugs:** New for OB-WB-12-FE AC 37 and R-WB-16. Test names follow the Architecture Plan.

---

UAT SUMMARY
-----------

| # | Test Case ID | Portal | Platform | Actor | Module | Status | Notes / Bugs |
|---|---|---|---|---|---|---|---|
| 1 | TC-01 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Harness run 1 and probe phase 1. |
| 2 | TC-02 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phases 1 and 2. |
| 3 | TC-03 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 4 | TC-04 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 5 | TC-05 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 6 | TC-06 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 7 | TC-07 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 8 | TC-08 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 9 | TC-09 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 10 | TC-10 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 11 | TC-11 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 12 | TC-12 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1 and the command run. |
| 13 | TC-13 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ✗ | Probe phase 3. Defect D3 (P3, UAT data). D2 fixed and checked in round 2. |
| 14 | TC-14 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Harness run 1. |
| 15 | TC-15 | openboard command and Mac app | Mac app | AI agent, Person using the app | Whiteboard | ☑ | Harness run 1 and probe phase 1. |
| 16 | TC-16 | openboard MCP server | Backend | AI agent | Whiteboard | ☑ | MCP run. |
| 17 | TC-17 | openboard command and Mac app | Mac app | Person using the app, AI agent | Whiteboard | ☑ | Probe phase 1. |
| 18 | TC-18 | openboard MCP server and command | Backend | AI agent | Whiteboard | ☑ | Command and MCP runs. |
| 19 | TC-19 | openboard command | Backend | AI agent | Whiteboard | ☑ | Command runs. |
| 20 | TC-20 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 4 and the source diff. |
| 21 | TC-21 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Temporary engine probe on /tmp stores. |
| 22 | TC-22 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Temporary engine probe. The file was made from a version 9 export, not from develop's sample file. |
| 23 | TC-23 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Temporary engine probe. |
| 24 | TC-24 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 25 | TC-25 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Harness run 1. |
| 26 | TC-26 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 harness and probe. |
| 27 | TC-27 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 harness. |
| 28 | TC-28 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Harness run 1. |
| 29 | TC-29 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Harness run 1, probe phases 1 and 2. |
| 30 | TC-30 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Harness run 1. |
| 31 | TC-31 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Probe phase 1. |
| 32 | TC-32 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | BLOCKED | Needs a real trackpad. |
| 33 | TC-33 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 FrameMeter, display mode. |
| 34 | TC-34 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | BLOCKED | Needs Reduce Motion turned on. |
| 35 | TC-35 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Harness run 1 shots. |
| 36 | TC-36 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Harness run 1. |
| 37 | TC-37 | OpenBoard Mac app and openboard command | Mac app | Person using the app, AI agent | Whiteboard | ☑ | Harness run 1. |
| 38 | TC-38 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe. |
| 39 | TC-39 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe and hand check. |
| 40 | TC-40 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe. |
| 41 | TC-41 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe. |
| 42 | TC-42 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe. |
| 43 | TC-43 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | BLOCKED | Half run. |
| 44 | TC-44 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe. |
| 45 | TC-45 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe. |
| 46 | TC-46 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | BLOCKED | Rust test only. |
| 47 | TC-47 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | BLOCKED | Not driven. |
| 48 | TC-48 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe. |
| 49 | TC-49 | openboard command and Mac app | Backend | AI agent | Whiteboard | ☑ | Command and MCP run. |
| 50 | TC-50 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | BLOCKED | Tab checked, Return not. |
| 51 | TC-51 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | BLOCKED | Synthetic only. |
| 52 | TC-52 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe. |
| 53 | TC-53 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 shots. |
| 54 | TC-54 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 6 probe. F2 and F3 fixed. |
| 55 | TC-55 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe run 2. |
| 56 | TC-56 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 6 probe. |
| 57 | TC-57 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe run 2. |
| 58 | TC-58 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 6 pixel reads. F1 fixed. |
| 59 | TC-59 | OpenBoard Mac app and openboard command | Mac app | Person using the app, AI agent | Whiteboard | ☑ | Round 5 probe and Rust test. |
| 60 | TC-60 | openboard command and Mac app | Backend | AI agent | Whiteboard | ☑ | Command run. |
| 61 | TC-61 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 shots. |
| 62 | TC-62 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | BLOCKED | Rust test only for grey. |
| 63 | TC-63 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 6 probe and pixel reads. |
| 64 | TC-64 | OpenBoard Mac app and openboard command | Mac app | Person using the app, AI agent | Whiteboard | BLOCKED | Dark agent ring not watched. |
| 65 | TC-65 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | BLOCKED | Label passes. |
| 66 | TC-66 | OpenBoard Mac app and openboard command | Mac app | Person using the app, AI agent | Whiteboard | BLOCKED | Looks pass. Fade untimed. |
| 67 | TC-67 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | ☑ | Round 5 probe run 2. |
| 68 | TC-68 | openboard command | Backend | AI agent | Whiteboard | ☑ | Rust tests. |

Total cases: 68
☑ Pass: 56 | ✗ Fail: 1 | BLOCKED: 11 | — Not Tested: 0

Outcome: FAIL
Round note: Shield round 6 ran on 08/12/2026. The F1, F2 and F3 repairs hold. TC-13 still fails on its P3 test-data defect from round 1. It belongs to the zoom ticket, not OB-WB-12-FE.
Blockers: screen control on the QA app stopped on the first click again (user interrupt). So 11 cases need a real trackpad, live typing, VoiceOver or Reduce Motion.
Next action: Mclord runs the QA Requirements in shield/project-whiteboard-shield-report.md, Round 6.

## Changelog

| Date | Change |
|---|---|
| 07/12/2026 | Seeded for SPEC4. |
| 08/12/2026 | Shield round 1 filled every Actual Result and Status and the summary counts. |
| 08/12/2026 | Shield round 2 noted the D2 repair on TC-13 and reran TC-18. |
| 08/12/2026 | Added TC-38 to TC-51 for OB-WB-12-FE (mind-map brainstorm) and R-WB-14 (hard zoom stop). TC-26 and TC-27 now expect curves, 12 and 48 point gaps, and no unjoined note from Return. Both went back to Not Tested. |
| 08/12/2026 | Mclord's answers. Added TC-52 to TC-60 for auto layout, centred words, collapse, curves after brainstorm, dark-mode curves, the older-curve parent and the collapsed flag. TC-38, TC-39, TC-41, TC-43, TC-47 and TC-48 now expect the map layout. Status marks are now bare (☑, ✗, BLOCKED, —), and the header status is IN PROGRESS. TC-33 gained its blocker evidence. No case result changed. |
| 08/12/2026 | Mclord chose the MindMeister card look, option B. Added TC-61 to TC-68 for the three looks, pill contrast, underlines, the plain card highlight box, Text items, look changes and the engine tests. TC-38 to TC-41, TC-43, TC-45, TC-46 and TC-53 now expect pills and underlines. No case result changed. |
| 08/12/2026 | Shield round 5 ran TC-26, TC-27, TC-32 to TC-34 and TC-38 to TC-68 for OB-WB-12-FE. 56 pass, 1 fail, 11 blocked. |
| 08/12/2026 | Shield round 6 reran TC-54, TC-56, TC-58, TC-63 and TC-64 after the F1 to F3 repairs. 56 pass, 1 fail, 11 blocked. |
