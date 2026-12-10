ARTIFACT
--------
Type: SRS Document
Feature: Title Bar Double-Click
Spec ID: OB-WIN-001
Produced by: Flash (SPEC4, standalone)
Execution mode: standalone
Input artifacts: Mclord's report in chat on 08/12/2026 (double-clicking the top strip does nothing), a read of the OpenBoard window code
Status: READY
Next gate: OB-WIN-1-FE build, then Shield UAT
Evidence: documents/PROJECT_MAP.md, Sources/OpenBoard/OpenBoardApp.swift, Sources/OpenBoard/AppKit/MainWindow.swift, Sources/OpenBoard/ContentView.swift, Sources/OpenBoard/SidebarView.swift, Sources/OpenBoard/ProjectView.swift, Sources/OpenBoard/WhiteboardView.swift, Sources/OpenBoard/AppKit/BoardCanvasView.swift, Sources/OpenBoard/Settings.swift, Info.plist.in

REQUIRED SKILLS USED
--------------------
- voice — PASS — voice-check.py run on this file, 0 blocking findings
- context-node-gate — N/A (standalone SPEC4, no Jax context tree: read documents/PROJECT_MAP.md and the code files listed under Evidence)
- srs-functional — PASS — tickets produced: 1, BE/FE split: no. The fix is window code only, with no engine rule or data
- numeric-oracle-check — N/A (standalone SPEC4, no formula-derived numbers: the 48 point strip is read from TrafficLights in MainWindow.swift)

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone (no RunState run id); write authorization: standalone docs-only write in the whiteboard worktree on branch feature/whiteboard, no git changes; input artifacts checked: chat report, PROJECT_MAP.md, code read; template contract: templates/SRS-TEMPLATE.md + skills/srs-functional.md; required output: SRS Document at blueprint/title-bar-zoom-srs.md; forbidden output: architecture-only handoff or implementation code; DA entry: N/A in standalone
EXIT: PASS — run: standalone; output checked: blueprint/title-bar-zoom-srs.md; template sections checked: SRS validator run; required-skill evidence checked: 4/4; voice check: PASS (0 blocking findings); DA exit: N/A in standalone; next-stage eligibility: Mclord approval

# SRS — Title Bar Double-Click (app-window)

**Spec ID:** OB-WIN-001
**Module:** app-window
**Sub-feature:** title-bar-zoom
**Prepared by:** Flash (SPEC4, standalone)
**Date:** 08/12/2026
**Status:** Approved by Mclord on 08/12/2026. Q1 to Q5 are decided.
**Branches:** none yet. The build goes on a `bugfix/` branch cut from `develop`.

In most Mac apps, a double-click on the title bar does something. It can fill the screen, zoom or minimise. Each person picks the action in System Settings. In OpenBoard a double-click on the top strip does nothing at all.

The cause is in `Sources/OpenBoard/OpenBoardApp.swift` line 29. It sets `.windowStyle(.hiddenTitleBar)`. So the window has no real title bar. Our own SwiftUI views fill the top strip instead. They take the double-click, and macOS never sees it.

Think of a doorbell that got painted over. The bell still works, but the press never reaches it.

This spec has one ticket. It is FE only, which means the Mac screens in `Sources/OpenBoard/`. It needs nothing from the Rust engine.

The app shows no error message for this fix. Each error state still gets a code and the nearest web status number. Other Team Alpha specs do the same. OpenBoard has no web server, so the numbers are labels only.

The proposed ID is `OB-WIN-1-FE`. Please confirm it before any tracker ticket is made.

---

## Words used in this spec

| Term | Meaning |
|---|---|
| Top strip | The band along the top of the window where a title bar would be. R-WIN-02 gives its size on each screen. |
| Empty spot | A place in the top strip with no button, menu, field or name under the pointer. |
| Title bar setting | The choice in System Settings, Desktop & Dock, "Double-click a window's title bar to". |
| Fill | The window covers the whole screen, except the menu bar and the Dock. This is not macOS full screen. |
| Zoom | The standard Mac zoom, the same as Option-click on the green button. A plain click on that button enters full screen. |
| Full screen | The macOS mode where the window gets its own space and the menu bar hides. |
| Saved frame | The window's size and place, saved under the name "Main" in `AppKit/MainWindow.swift` line 39. |
| Traffic lights | The red, yellow and green window buttons. `TrafficLights` in `MainWindow.swift` moves them in from the corner. |

---

## Shared rules (written once, used by every ticket)

| Rule ID | Rule |
|---|---|
| R-WIN-01 The setting | The app reads `AppleActionOnDoubleClick` from the global defaults domain at each double-click. "Fill" means Fill. "Maximize" means Zoom. "Minimize" means minimise. "None" means do nothing. Any other value also means do nothing. A missing key means Fill on macOS 15 and later, and Zoom on older versions (Q1, decided). Sources are listed under QA Research Evidence. |
| R-WIN-02 Strip size | With the sidebar shown, the sidebar's top row counts. It is 48 points tall, from `Sidebar.titleBarRowHeight`. On a project page, the frame above the page card counts, and so does the project header down to its divider. On Home, the top 48 points of the window count. With the sidebar hidden, the same page rules run across the full width. In brainstorm mode there is no strip (Q2, decided). |
| R-WIN-03 Controls win | A double-click on a control in the strip does only what that control does today. Controls include the traffic lights, the sidebar button, the search button and the project icon. They also include the project name, the tab actions, the scope chips and the whiteboard zoom buttons and menu. |
| R-WIN-04 Fill and back | A second double-click after Fill puts the window back to its size and place from before. If the window was moved or resized after Fill, a double-click fills it again. |
| R-WIN-05 Full screen | In full screen a double-click on the strip does nothing. |
| R-WIN-06 Saved frame | The frame saved as "Main" follows every change, Fill included. The app opens next time at the last saved frame. |

---

## Ticket 1 of 1 — Double-Click the Top Strip (FE)

| Field | Requirement Specification |
|:------|:--------------------------|
| **Requirement ID** | OB-WIN-1-FE |
| **Title** | Double-Click the Top Strip Follows the Mac Setting (FE) |
| **Description** | A double-click on an empty spot in the top strip does what the title bar setting says. It can fill, zoom, minimise or do nothing. Controls in the strip keep their own clicks. |
| **Priority / Release** | Medium — next bug-fix release |
| **Actor(s)** | Person using the app |
| **User Story** | As a Mac user, I want to double-click the top of the window so that it acts like every other app I use. |
| **Pre-conditions** | 1. The main window is open and not in full screen. <br>2. No sheet and no search palette covers the window. |
| **Inputs** | 1. A double-click on the top strip. <br>2. The title bar setting, read when the double-click lands. |
| **Data & Dependencies** | 1. No API contract. This ticket calls no engine function. <br>2. `Sources/OpenBoard/OpenBoardApp.swift` line 29, the hidden title bar. <br>3. `Sources/OpenBoard/AppKit/MainWindow.swift`, the traffic lights and the "Main" saved frame. <br>4. `Sources/OpenBoard/ContentView.swift` and `SidebarView.swift`, the drag areas in the strip. <br>5. `Sources/OpenBoard/ProjectView.swift`, the project header. <br>6. Shared rules R-WIN-01 to R-WIN-06. |
| **Process / User Flow** | 1. The person double-clicks an empty spot in the top strip. <br>2. The app checks for full screen. In full screen it stops here. <br>3. The app reads the title bar setting. <br>4. The window fills, zooms, minimises or stays as it is. <br>5. A second double-click after Fill or Zoom puts the window back. |
| **Acceptance Criteria** | 1. When the setting is Fill, a double-click on an empty spot must make the window cover its screen, except the menu bar and the Dock. <br>2. When the window is filled, a second double-click must put it back to its earlier size and place. <br>3. When the setting is Zoom, a double-click must do what Option-click on the green button does. A second double-click must undo it. <br>4. When the setting is Minimise, a double-click must send the window to the Dock. <br>5. When the setting is Do Nothing, a double-click must leave the window as it is. <br>6. When the setting changes while the app is open, the next double-click must follow the new setting. No restart is needed. <br>7. A double-click on a control in the strip must do only what that control does today (R-WIN-03). A double-click on the project name still starts a rename. <br>8. The strip must match R-WIN-02 with the sidebar shown, with it hidden, on Home and on every project tab. <br>9. A double-click on the whiteboard canvas must never fill or zoom the window. That includes brainstorm mode. <br>10. In full screen, a double-click on the strip must do nothing. <br>11. A single press and drag on the sidebar row or the frame must still move the window, as today. <br>12. After Fill and after the way back, the traffic lights must sit at their usual place, 22 by 24 points from the top left. <br>13. After Fill, quitting and opening the app must bring the window back at the filled size and place. <br>14. On a second screen, Fill must cover that screen, not the main one. The way back must return the window to the same screen. |
| **Error States & Messages** | 1. [422 InvalidInput] win_setting_unknown — message: none shown — the app treats the value as Do Nothing. <br>2. [404 NotFound] win_screen_gone — message: none shown — the earlier frame's screen was unplugged, so the window goes back to its earlier size on the screen it is on now. <br>3. [409 Conflict] win_full_screen — message: none shown — the double-click is ignored, and the green button still works. |
| **Edge Cases** | 1. The person moves the window after Fill, then double-clicks: it fills again (R-WIN-04). <br>2. The window is already as large as Fill would make it: a double-click changes nothing that shows, and a second one still has a way back. <br>3. The rename field for the project name is open: a double-click on an empty spot acts on the window, and the rename stays as a single click leaves it today. <br>4. The sidebar is hidden and peeks in from the left: the peeking sidebar's top row counts as the strip. <br>5. Three quick clicks count as one double-click, not two. <br>6. A double-click as the app opens, before the window is ready, does nothing. |
| **Post-conditions** | 1. The window has the size the setting asked for. <br>2. The "Main" saved frame holds that size and place. |

**System Logic.** The fix must find double-clicks on empty spots only. Notes item 1 gives the recommended way to do that. A full screen check comes first. Then the app reads the setting and runs the matching window action.

**VoiceOver.** Nothing new is read aloud. The strip adds no new item for VoiceOver. VoiceOver users already have the green button and the Window menu.

---

## QA Research Evidence

Use case checked: a Mac app with a hidden title bar that must still honour the title bar setting.
Sources checked:
- Chromium, `components/remote_cocoa/app_shim/native_widget_mac_nswindow.mm`, read on 08/12/2026 (https://chromium.googlesource.com/chromium/src/+/refs/heads/main/components/remote_cocoa/app_shim/native_widget_mac_nswindow.mm). It reads `AppleActionOnDoubleClick`. "Fill" calls `_zoomFill:` when the window has it. "Maximize" or a missing key calls `performZoom:`. "Minimize" calls `performMiniaturize:`. Anything else does nothing.
- Mozilla bug 1928041 (https://bugzilla.mozilla.org/show_bug.cgi?id=1928041). Firefox also hides its title bar and had this same bug. macOS 15 added Fill as a new choice. Comment 19 says Fill covers the space between the menu bar and the Dock.
- IINA issue 6658 (https://github.com/iina/iina/issues/6658). It handled only "Maximize", so Fill did nothing on newer macOS.
- `defaults read -g AppleActionOnDoubleClick` on Mclord's Mac on 08/12/2026: the key does not exist. Yet Mclord says other apps fill. So a missing key means Fill on this macOS, not Zoom (Q1).
- `Sources/OpenBoard/AppKit/MainWindow.swift` lines 38-39 and 106: the "Main" frame, and the 48 point title bar height.
- `Sources/OpenBoard/OpenBoardApp.swift` lines 62-70 and 108: a test store in `/tmp` turns the saved frame off.
Data type decisions:
- The setting: a text value, read fresh at each double-click, so a change needs no restart.
- The earlier frame: a window rectangle kept in memory only. It is not saved across a restart (Q4).
Human QA impact:
- QA must change the title bar setting four times and check each one.
- The restart check cannot use a `/tmp` store, since that turns the saved frame off (Q3).

---

## QA Requirements

| Requirement ID | QA focus | Required evidence |
|---|---|---|
| OB-WIN-1-FE | each title bar setting, controls in the strip, strip size per screen, full screen, a second screen, restart | manual check on the built app, and `tools/snap.sh` light and dark shots to show the strip looks the same |

---

## Human QA Seed Cases

| # | Scenario | Expected result | Source |
|---|---|---|---|
| 1 | Setting Fill, double-click the sidebar's top row | The window covers the screen, except the menu bar and Dock | OB-WIN-1-FE AC 1 |
| 2 | Double-click again | The window goes back to its earlier size and place | OB-WIN-1-FE AC 2 |
| 3 | Setting Minimise, double-click the strip | The window goes to the Dock | OB-WIN-1-FE AC 4 |
| 4 | Double-click the project name | A rename starts, and the window stays the same size | OB-WIN-1-FE AC 7 |
| 5 | Double-click the strip in full screen | Nothing happens | OB-WIN-1-FE AC 10 |
| 6 | Fill, quit, then open the app | The window opens filled | OB-WIN-1-FE AC 13 |

---

## Journey Relationships

- Product Journey: none. This is window behaviour shared by every screen, not one journey.
- QA Context Pack: none for a one-ticket window fix.
- Affected feature seams: the sidebar and its peek, the project header, the whiteboard zoom controls and canvas, brainstorm mode, and the saved frame.
- Role handoffs: none. One person uses the window.
- Recovery paths: the green button and the Window menu still size the window if a double-click lands in the wrong place.

---

## Cross-cutting non-functional requirements

| Topic | Requirement |
|---|---|
| **Token TTLs** | N/A. OpenBoard has no accounts. |
| **Crypto policy** | N/A. No data changes. |
| **Cookie attrs** | N/A. There is no web layer. |
| **Throttles** | None. One double-click runs one action. |
| **API response envelope** | N/A. No engine call. |
| **Error code constants** | None in `core/src/error.rs`. The `win_` codes above are names for tests and docs only. |
| **Permissions** | None. Reading a global default needs no permission. |
| **Project decisions honored** | No engine rule changes, so no Rust test. `./build.sh` builds with no warnings. `tools/snap.sh` shots stay the same. Never test on the real data file. |

---

## Notes (skill rule — max 3 items)

1. How to build it, with a recommendation. Option A: pass the double-click on to the title bar view AppKit keeps behind our views. Then macOS runs the person's own setting, including the missing key case. Option B: read the setting ourselves, as Chromium does. Use `_zoomFill:` for Fill when the window has it, and `performZoom:` or `performMiniaturize:` for the rest. If `_zoomFill:` is gone, set the frame to the screen's visible frame and keep the old one. Recommend B, since Firefox and Chromium ship it, and keep A as a spike if B falls short.
2. The project header had no drag gesture before this ticket, unlike the sidebar row and the frame. Its empty space now drags the window too (Q5).
3. Mclord decided the open questions on 08/12/2026. Q1: a missing key means Fill on macOS 15 and later. It means Zoom on older macOS. Q2: brainstorm mode has no double-click strip. The green window button still works. Q3: the restart test uses a store copy outside `/tmp`. Note the saved "Main" frame value first. Put it back afterwards. Q4: the size before Fill is forgotten on restart. Q5: yes, the empty header space also drags the window.

---

## Out of scope (whole feature)

- A real visible title bar, or any change to the window's look.
- Changes to full screen itself.
- The Linux app. GTK has its own title bar handling.
- Window tiling by dragging to a screen edge.

---

## Approvals & audit

- DP1 approved: N/A in standalone SPEC4.
- DP2 amended + approved: N/A in standalone SPEC4.
- DA round 1: N/A in standalone SPEC4.
- DP3 decisions adopted: Q1 to Q5, decided by Mclord on 08/12/2026 (see Notes item 3).
- critique-and-revise: applied to the strip size rule and the restart check.
- Brainiac recall: not run in this subagent.
- Template compliance: produced via `srs-functional` skill + Team Alpha conventions from `templates/SRS-TEMPLATE.md`.

---

## Changelog

| Date | Change |
|---|---|
| 08/12/2026 | First draft, after Mclord found the top strip ignores a double-click. |
| 08/12/2026 | Mclord approved the spec and decided Q1 to Q5. R-WIN-01, R-WIN-02 and the Notes now say what was decided. |
| 08/12/2026 | AC 3 and the Zoom term now compare with Option-click on the green button. On current macOS a plain click enters full screen (Shield T2). |
