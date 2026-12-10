ARTIFACT
--------
Type: UAT
Feature: Project Whiteboard
Spec ID: OB-WB-001
Module: Whiteboard
Produced by: Flash (SPEC4, standalone)
Execution mode: standalone
Input artifacts: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md
Status: READY
Next gate: Mclord approval (approve: yes), then implementation, then execution
Evidence: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md (acceptance criteria for OB-WB-1-BE to OB-WB-8-FE, shared rules R-WB-01 to R-WB-08)

REQUIRED SKILLS USED
--------------------
- voice — PASS — voice-check.py run on this file, 0 blocking findings
- context-node-gate — N/A (standalone SPEC4, no Jax context tree: read documents/PROJECT_MAP.md and the SRS)
- uat — PASS — cases: 37, summary columns: canonical 8, status values: — (seeded, none executed)

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone (no RunState run id); write authorization: standalone write on branch feature/project-docs; input paths checked: blueprint/project-whiteboard-srs.md; template contract: templates/UAT-TEMPLATE.md + skills/uat.md; required skills loaded: 3/3; forbidden output: implementation code or executed results presented as seeded cases
EXIT: PASS — run: standalone; output checked: shield/project-whiteboard-uat.md; template sections checked: TEST CASES + UAT SUMMARY; required-skill evidence checked: 3/3; voice check: PASS (0 blocking findings); DA entry: N/A in standalone; DA exit: N/A in standalone; next-stage eligibility: Mclord approval

---

JOURNEY COVERAGE
----------------
- Product Journey: documents/features/product-journeys/plan-a-project-on-the-whiteboard.md
- QA Context Pack: $HOME/.claude/team-alpha/runtime/qa-context/OB-WB-001/project-whiteboard-qa-context.md
- Cross-feature seams covered: project tab entry (TC-01), shared data file with agents (TC-15 to TC-18), project delete (TC-20), export and import (TC-21 to TC-23), recovery after a clash (TC-17), brainstorm mode (TC-25 to TC-28), Tidy Up (TC-29, TC-30 and TC-37), look and motion (TC-31 to TC-35), brainstorm keys (TC-36)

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Expected Result:** Five blue notes stand in one column, 24 points apart, in the order typed. All five are there after the restart.
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Expected Result:** The first note holds two lines. "Guest list" sits 64 points to the right, joined by an arrow from the first note.
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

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
- **Actual Result:**
- **Status:** —
- **Notes / Bugs:** —

---

UAT SUMMARY
-----------

| # | Test Case ID | Portal | Platform | Actor | Module | Status | Notes / Bugs |
|---|---|---|---|---|---|---|---|
| 1 | TC-01 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 2 | TC-02 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 3 | TC-03 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 4 | TC-04 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 5 | TC-05 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 6 | TC-06 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 7 | TC-07 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 8 | TC-08 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 9 | TC-09 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 10 | TC-10 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 11 | TC-11 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 12 | TC-12 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 13 | TC-13 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 14 | TC-14 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 15 | TC-15 | openboard command and Mac app | Mac app | AI agent, Person using the app | Whiteboard | — | — |
| 16 | TC-16 | openboard MCP server | Backend | AI agent | Whiteboard | — | — |
| 17 | TC-17 | openboard command and Mac app | Mac app | Person using the app, AI agent | Whiteboard | — | — |
| 18 | TC-18 | openboard MCP server and command | Backend | AI agent | Whiteboard | — | — |
| 19 | TC-19 | openboard command | Backend | AI agent | Whiteboard | — | — |
| 20 | TC-20 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 21 | TC-21 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 22 | TC-22 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 23 | TC-23 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 24 | TC-24 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 25 | TC-25 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 26 | TC-26 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 27 | TC-27 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 28 | TC-28 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 29 | TC-29 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 30 | TC-30 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 31 | TC-31 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 32 | TC-32 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 33 | TC-33 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 34 | TC-34 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 35 | TC-35 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 36 | TC-36 | OpenBoard Mac app | Mac app | Person using the app | Whiteboard | — | — |
| 37 | TC-37 | OpenBoard Mac app and openboard command | Mac app | Person using the app, AI agent | Whiteboard | — | — |

Total cases: 37
☑ Pass: 0 | ✗ Fail: 0 | BLOCKED: 0 | — Not Tested: 37

Outcome: IN PROGRESS
Blockers: none
Next action: Build the feature, then run every case on a /tmp store. A case is Met only with evidence from the app or command path a person uses.
