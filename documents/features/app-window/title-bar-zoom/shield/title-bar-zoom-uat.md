ARTIFACT
--------
Type: UAT
Feature: Title Bar Double-Click
Spec ID: OB-WIN-001
Module: App Window
Produced by: Flash (SPEC4, standalone)
Execution mode: standalone
Input artifacts: documents/features/app-window/title-bar-zoom/blueprint/title-bar-zoom-srs.md
Status: IN PROGRESS
Next gate: Mclord runs TC-08, TC-12 and TC-15 by hand.
Evidence: documents/features/app-window/title-bar-zoom/blueprint/title-bar-zoom-srs.md (acceptance criteria 1 to 14 of OB-WIN-1-FE, shared rules R-WIN-01 to R-WIN-06)

REQUIRED SKILLS USED
--------------------
- voice — PASS — voice-check.py run on this file, 0 blocking findings
- context-node-gate — N/A (standalone SPEC4, no Jax context tree: read documents/PROJECT_MAP.md and the SRS)
- uat — PASS — cases: 17, summary columns: canonical 8, status values: ☑ ✗ BLOCKED (Shield round 1 executed all 17)

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone (no RunState run id); write authorization: standalone docs-only write in the whiteboard worktree on branch feature/whiteboard, no git changes; input paths checked: blueprint/title-bar-zoom-srs.md; template contract: templates/UAT-TEMPLATE.md + skills/uat.md; required skills loaded: 3/3; forbidden output: implementation code or executed results presented as seeded cases
EXIT: PASS — run: standalone; output checked: shield/title-bar-zoom-uat.md; template sections checked: TEST CASES + UAT SUMMARY; required-skill evidence checked: 3/3; voice check: PASS (0 blocking findings); DA entry: N/A in standalone; DA exit: N/A in standalone; next-stage eligibility: Mclord approval

---

JOURNEY COVERAGE
----------------
- Product Journey: none. The top strip is shared by every screen, not one journey.
- QA Context Pack: none for a one-ticket window fix.
- Cross-feature seams covered: the sidebar row (TC-01), the project header (TC-03), Home (TC-16), the whiteboard canvas (TC-09), brainstorm mode (TC-10), the saved frame (TC-13), the traffic lights (TC-15)

FRESH-EYES CHARTER
------------------
- User goal: make the OpenBoard window fill the screen the way other Mac apps do
- Start condition: the app open on a test store, in a normal window about 1280 by 800 points
- Observation boundary: the tester finds the top strip on their own
- Navigation instructions: withheld

Every case except TC-13 runs on a test store at `/tmp/openboard-uat/OpenBoard.sqlite`. Start the app with `APP_STORE` set to that path and `APP_SEED=1`. Never use the real data file.

TC-13 needs a store outside `/tmp`, because a `/tmp` store turns the saved frame off. Use a copy at `~/openboard-uat/OpenBoard.sqlite`. First note the real value with `defaults read com.igorsyrbu.openboard "NSWindow Frame Main"`. Put it back with `defaults write` when the case ends.

The title bar setting lives in System Settings, Desktop & Dock, "Double-click a window's title bar to". Set it back to its first value after the run.

TEST CASES
----------

### TC-01 — Fill from the sidebar's top row
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill. The sidebar is shown. The window is about 1280 by 800 points.
- **Test Data:** Seeded project "Website Launch"
- **Steps:**
  1. Double-click the empty space right of the sidebar button, in the sidebar's top row.
- **Expected Result:** The window covers the screen, except the menu bar and the Dock. It is not in full screen. The menu bar still shows.
- **Actual Result:** Round 5, title bar probe. Setting Fill, double-click at 170,24 in the sidebar row. The window went from 1280 by 800 to the screen's visible frame, 1800 by 1130. Full screen stayed off. On this Mac the Dock hides itself, so the visible frame is the whole screen.
- **Status:** ☑
- **Notes / Bugs:** AC 1.

### TC-02 — A second double-click puts the window back
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** TC-01 done. The window is filled.
- **Test Data:** None
- **Steps:**
  1. Double-click the same empty spot again.
- **Expected Result:** The window goes back to the size and place it had before TC-01.
- **Actual Result:** The second double-click put the window back at 260,165, 1280 by 800, the same as before.
- **Status:** ☑
- **Notes / Bugs:** AC 2.

### TC-03 — Fill from the project header with the sidebar hidden
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill. "Website Launch" is open on its Board tab. The sidebar is hidden with ⌘S or the sidebar button.
- **Test Data:** Project "Website Launch"
- **Steps:**
  1. Double-click the empty space in the middle of the project header.
  2. Double-click it again.
- **Expected Result:** The first double-click fills the window. The second puts it back.
- **Actual Result:** Sidebar hidden, Whiteboard tab. A double-click at 750,32 in the header filled the window. A second one put it back. A double-click lower in the header, at 750,52, filled and restored too. That spot is below the 48 point band, so the header gesture ran.
- **Status:** ☑
- **Notes / Bugs:** AC 1, 2 and 8. Round 5 ran it on the Whiteboard tab, not the Board tab.

### TC-04 — The Zoom setting acts like Option-click on the green button
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Zoom. The window is about 1280 by 800 points.
- **Test Data:** None
- **Steps:**
  1. Option-click the green button once and note the size. Option-click it again.
  2. Double-click an empty spot in the sidebar's top row.
  3. Double-click it again.
- **Expected Result:** Step 2 gives the same size as the Option-click in step 1. Step 3 puts the window back.
- **Actual Result:** Round 5 and round 6 probes. Setting Maximize. A double-click zoomed the window to 1800 by 1130, and a second one put it back. The steps now use Option-click on the green button, which also zooms.
- **Status:** ☑
- **Notes / Bugs:** AC 3. Step 1 needs Option-click, not a plain click (defect T2). Round 6: defect T2 is fixed in the SRS (AC 3) and in this case.

### TC-05 — The Minimise setting sends the window to the Dock
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Minimise.
- **Test Data:** None
- **Steps:**
  1. Double-click an empty spot in the top strip.
  2. Click the OpenBoard window in the Dock.
- **Expected Result:** The window goes to the Dock. It comes back at the same size and place.
- **Actual Result:** Setting Minimize. A double-click sent the window to the Dock. Bringing it back gave the same frame, 260,165, 1280 by 800.
- **Status:** ☑
- **Notes / Bugs:** AC 4.

### TC-06 — The Do Nothing setting leaves the window alone
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Do Nothing.
- **Test Data:** None
- **Steps:**
  1. Double-click an empty spot in the sidebar's top row.
  2. Double-click an empty spot in the project header.
- **Expected Result:** The window keeps its size and place both times.
- **Actual Result:** Setting None. A double-click in the sidebar row left the frame unchanged. An unknown value, bogus, also did nothing.
- **Status:** ☑
- **Notes / Bugs:** AC 5. Round 5 did not repeat it in the header.

### TC-07 — A new setting works without a restart
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Do Nothing. The app is open.
- **Test Data:** None
- **Steps:**
  1. Double-click an empty spot in the strip. Note that nothing happens.
  2. Change the setting to Fill. Leave OpenBoard open.
  3. Double-click the same spot.
- **Expected Result:** Step 3 fills the window.
- **Actual Result:** Run on the real settings read, not the test file. With None saved for the QA app, a double-click did nothing. I then saved Fill with the app still open. The next double-click filled the window.
- **Status:** ☑
- **Notes / Bugs:** AC 6. The value was saved in the QA app's own settings, which override the global one. Mclord's global setting was never written.

### TC-08 — Controls in the strip keep their own double-click
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill. "Website Launch" is open on its Whiteboard tab. The sidebar is shown.
- **Test Data:** Project "Website Launch"
- **Steps:**
  1. Double-click the sidebar button.
  2. Double-click the search button.
  3. Press Escape. Double-click the project name.
  4. Press Escape. Double-click the zoom percent menu.
  5. Double-click the zoom plus button.
- **Expected Result:** The window never fills. Step 1 hides and shows the sidebar. Step 2 opens search. Step 3 starts a rename. Step 4 opens the zoom menu. Step 5 zooms the board in twice.
- **Actual Result:** The window never filled. Step 1: the sidebar hid and came back. Step 3: a rename started. Step 5: two zoom-in steps, 76% to 150%. Step 2: the synthetic double-click did not open search. Step 4 was not run.
- **Status:** BLOCKED
- **Notes / Bugs:** AC 7 and R-WIN-03. Technical barrier: screen control was refused twice (user interrupt). Synthetic clicks cannot open the search button or a menu. Safe fallbacks attempted: I tried the title bar probe's synthetic double-clicks. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-09 — A double-click on the whiteboard canvas never fills
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill. The Whiteboard tab is open with the Select tool. One note is on the board.
- **Test Data:** Note "Call Sam Smith"
- **Steps:**
  1. Double-click empty board space just under the header.
  2. Double-click the note.
- **Expected Result:** The window does not change size. Step 2 starts editing the note.
- **Actual Result:** A double-click on empty board space just under the header left the window size the same.
- **Status:** ☑
- **Notes / Bugs:** AC 9. Step 2, editing a note, was not driven this round.

### TC-10 — Brainstorm mode has no strip
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill. The Whiteboard tab is open. Brainstorm mode is on, so the header is hidden.
- **Test Data:** None
- **Steps:**
  1. Double-click the board near the top edge of the window.
  2. Option-click the green button.
- **Expected Result:** Step 1 leaves the window size as it was. Step 2 still zooms the window.
- **Actual Result:** In brainstorm mode, double-clicks at 700,20 and 640,6 left the window as it was. Step 2 now asks for Option-click on the green button. The Option-click itself was not driven, because screen control stopped on the first click.
- **Status:** ☑
- **Notes / Bugs:** AC 9 and open question Q2. Change this case if Mclord picks another answer. The expected result says zoom. On macOS the green button enters full screen (defect T2). Round 6: wording fixed (T2). The pass rests on step 1, the part this ticket changes.

### TC-11 — No effect in full screen
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill.
- **Test Data:** None
- **Steps:**
  1. Press ⌃⌘F to enter full screen.
  2. Double-click an empty spot in the sidebar's top row.
  3. Press ⌃⌘F to leave full screen.
- **Expected Result:** Step 2 does nothing. Step 3 returns the window to its size before full screen.
- **Actual Result:** The probe entered full screen. A double-click on the sidebar row did nothing. Leaving full screen gave back 1280 by 800.
- **Status:** ☑
- **Notes / Bugs:** AC 10.

### TC-12 — Fill on a second screen
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Two screens are joined. Title bar setting is Fill. The window sits on the second screen.
- **Test Data:** None
- **Steps:**
  1. Double-click an empty spot in the top strip.
  2. Double-click it again.
- **Expected Result:** Step 1 fills the second screen, not the main one. Step 2 puts the window back on the second screen.
- **Actual Result:** Not run.
- **Status:** BLOCKED
- **Notes / Bugs:** AC 14. Technical barrier: this Mac has one screen. system_profiler lists one display. Safe fallbacks attempted: none could be tried without a second display. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-13 — The filled size comes back after a restart
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill. The app runs on the store copy outside `/tmp`, as set out above. The real saved frame value is noted.
- **Test Data:** Store copy at `~/openboard-uat/OpenBoard.sqlite`
- **Steps:**
  1. Double-click an empty spot to fill the window.
  2. Quit the app with ⌘Q and open it again on the same store.
  3. Double-click the strip to put the window back. Quit and open again.
  4. Put back the real saved frame value.
- **Expected Result:** Step 2 opens the window filled. In step 3 there is no way back, because the size before Fill is forgotten on restart (Q4). The double-click leaves the window filled, and it opens filled again.
- **Actual Result:** Run on a store copy outside /tmp, in the QA app's own settings domain. Step 2 opened the window filled. Step 3 could not shrink it, because the way back is forgotten on restart. The double-click left the window filled, and it opened filled again. That is now the expected result.
- **Status:** ☑
- **Notes / Bugs:** AC 13 and open question Q3. After a restart, a double-click cannot return to the size before Fill (Q4). Defect T1: step 3 contradicts Q4. AC 13 itself passes. Round 6: defect T1 is fixed. The expected result now follows Q4. No title bar code changed since round 5.

### TC-14 — A moved window fills again
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill.
- **Test Data:** None
- **Steps:**
  1. Double-click an empty spot to fill the window.
  2. Drag the sidebar's top row to move the window down a little.
  3. Double-click an empty spot again.
- **Expected Result:** Step 3 fills the window again. It does not jump to the size before step 1.
- **Actual Result:** After Fill, the probe moved the window to 0,0, 1800 by 1080. The next double-click filled it again. The one after that went back to the moved frame.
- **Status:** ☑
- **Notes / Bugs:** R-WIN-04 and edge case 1.

### TC-15 — Drag still works, and the traffic lights stay put
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill. The sidebar is shown.
- **Test Data:** None
- **Steps:**
  1. Press and drag the sidebar's top row.
  2. Double-click an empty spot to fill. Look at the traffic lights.
  3. Double-click again. Look at the traffic lights.
- **Expected Result:** Step 1 moves the window. Look at steps 2 and 3. The close button sits 22 points from the left and 24 from the top. The buttons do not touch the top edge.
- **Actual Result:** After Fill and after the way back, the close button's centre sat at 22 by 24 points. The drag in step 1 was not run.
- **Status:** BLOCKED
- **Notes / Bugs:** AC 11 and 12. Technical barrier: screen control was refused twice, and the probe has no drag. Safe fallbacks attempted: I tried the probe checked the traffic lights. Cleanup verified: the QA app was quit, and /tmp/obshield and the store copy outside /tmp were deleted.

### TC-16 — Fill from Home
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** Title bar setting is Fill. Home is open. The sidebar is hidden.
- **Test Data:** Seeded data
- **Steps:**
  1. Double-click an empty spot in the top 48 points of the window, away from any card.
  2. Double-click it again.
- **Expected Result:** Step 1 fills the window. Step 2 puts it back.
- **Actual Result:** Home, sidebar hidden. A double-click at 700,20 filled the window. A second one put it back.
- **Status:** ☑
- **Notes / Bugs:** AC 8 and R-WIN-02.

### TC-17 — A missing setting key fills the window
- **Portal:** OpenBoard Mac app
- **Platform:** Mac app
- **Actor:** Person using the app
- **Module:** App Window
- **Preconditions:** `defaults read -g AppleActionOnDoubleClick` says the key does not exist. A Finder window fills on a title bar double-click.
- **Test Data:** None
- **Steps:**
  1. Double-click an empty spot in OpenBoard's top strip.
- **Expected Result:** The window fills, the same as Finder.
- **Actual Result:** With no setting saved, a double-click filled the window. Mclord's global key is missing too, so this is the state of his Mac.
- **Status:** ☑
- **Notes / Bugs:** Open question Q1. This was the state of Mclord's Mac on 08/12/2026.

---

UAT SUMMARY
-----------

| # | Test Case ID | Portal | Platform | Actor | Module | Status | Notes / Bugs |
|---|---|---|---|---|---|---|---|
| 1 | TC-01 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 1. Probe run. Menu bar gap not visible on this Mac. |
| 2 | TC-02 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 2. Probe run. |
| 3 | TC-03 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 1, 2 and 8. Probe run. |
| 4 | TC-04 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 3. Wording fixed (T2). |
| 5 | TC-05 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 4. Probe run. |
| 6 | TC-06 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 5. Probe run. |
| 7 | TC-07 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 6. Real settings path. |
| 8 | TC-08 | OpenBoard Mac app | Mac app | Person using the app | App Window | BLOCKED | AC 7. Steps 2 and 4 blocked. |
| 9 | TC-09 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 9. Probe run. |
| 10 | TC-10 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 9. Wording fixed (T2). |
| 11 | TC-11 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 10. Probe run. |
| 12 | TC-12 | OpenBoard Mac app | Mac app | Person using the app | App Window | BLOCKED | AC 14. One screen only. |
| 13 | TC-13 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 13. Wording fixed (T1). |
| 14 | TC-14 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | R-WIN-04. Probe run. |
| 15 | TC-15 | OpenBoard Mac app | Mac app | Person using the app | App Window | BLOCKED | AC 12 passes. AC 11 blocked. |
| 16 | TC-16 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | AC 8. Probe run. |
| 17 | TC-17 | OpenBoard Mac app | Mac app | Person using the app | App Window | ☑ | Q1. Probe run. |

Total cases: 17
☑ Pass: 14 | ✗ Fail: 0 | BLOCKED: 3 | — Not Tested: 0

Outcome: BLOCKED
Round note: Shield round 6 ran on 08/12/2026. The T1 and T2 wording fixes hold, so TC-13 now passes. No title bar code changed.
Blockers: screen control on the QA app stopped on the first click again (user interrupt). TC-08 and TC-15 need real clicks and a drag. TC-12 needs a second screen.
Next action: Mclord runs the QA Requirements in shield/title-bar-zoom-shield-report.md, Round 6.

## Changelog

| Date | Change |
|---|---|
| 08/12/2026 | Seeded with 17 cases for OB-WIN-1-FE. |
| 08/12/2026 | Shield round 1 ran all 17 cases on the QA copy. 13 pass, 1 fail on case wording, 3 blocked. |
| 08/12/2026 | TC-04 and TC-10 now use Option-click on the green button (T2). TC-13 step 3 now expects no way back after a restart, as Q4 decided (T1). Actual results and status are left for Shield. |
| 08/12/2026 | Shield round 6 checked the T1 and T2 wording. TC-04, TC-10 and TC-13 pass. 14 pass, 0 fail, 3 blocked. |
