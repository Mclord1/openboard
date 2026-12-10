ARTIFACT
--------
Type: Test Report
Feature: Title Bar Double-Click
Spec ID: OB-WIN-001
Produced by: Shield (standalone terminal QA, FORGE4 rounds 1 and 6 for OB-WIN-1-FE)
Execution mode: standalone
Input artifacts: documents/features/app-window/title-bar-zoom/blueprint/title-bar-zoom-srs.md, documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-uat.md
Status: BLOCKED
Next gate: Mclord runs the Round 6 QA Requirements, then Shield closes the blocked cases
Evidence: documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-uat.md (round 1 results), Sources/OpenBoard/AppKit/MainWindow.swift (the double-click code under test)

REQUIRED SKILLS USED
--------------------
- shield-qa — PASS — diff read, probe proof, 17 cases run, defects T1 and T2
- test-db-safety — PASS — stores under /tmp/obshield, one restart copy outside /tmp that I deleted; QA bundle id com.igorsyrbu.openboard.shieldqa
- targeted-curl — PASS — N/A: window code only, no HTTP endpoints and no engine call
- browser-journey-qa — PASS — N/A: native Mac app; the title bar probe drove the journeys
- voice — PASS — voice-check.py run with --strict on this file

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone FORGE4 round 1 for OB-WIN-1-FE (BATCH4); write authorization: Shield report and UAT only, no code edits, no git changes; input paths checked: SRS, UAT; template contract: skills/shield-qa.md; forbidden output: code fixes, writing Mclord's AppleActionOnDoubleClick or his saved window frame
EXIT: PASS — run: standalone; output checked: this report and the UAT; template sections checked: Commands run, Results, AGENT COMPLETION REPORT; required-skill evidence checked: 5/5; voice check: PASS; next-stage eligibility: Mclord's hands-on checks

# Title Bar Double-Click: Shield QA Report (rounds 1 and 6)

Verdict: BLOCKED. I found no code defect. Every acceptance criterion I could reach passed. Three are still unproven. They are dragging the strip (AC 11) and a second screen (AC 14). The third is two control double-clicks in AC 7.

The ticket is OB-WIN-1-FE. Now a double-click on an empty spot in the top strip follows the Mac's title bar setting. The code is `TitleBarClicks` and `WindowFill` in `Sources/OpenBoard/AppKit/MainWindow.swift`. It sits uncommitted on `feature/whiteboard-mindmap`, together with the mind map ticket.

AGENT PROGRESS — Shield
Round 1, step 2 of 5: gates are green and the probe is proven. Next: run all 17 cases.

## How I tested

I built a QA copy with the bundle id `com.igorsyrbu.openboard.shieldqa`. Its settings live apart from Mclord's, so nothing I set could reach his app.

Screen control was granted, but my first two double-clicks came back as "user interrupt". So I stopped clicking and used the builder's title bar probe. The probe reads a script file and sends two quick mouse events through `NSApp.sendEvent`. That is the same road a real click takes into the app.

Before trusting it, I made sure the probe can show a failure. With the setting None, a double-click left the frame alone. With Fill, the same spot filled the window. A double-click on the sidebar button did not fill it. So a wrong result would show up in the log.

The app reads the setting from its own settings first, then from the global one. So I saved test values in the QA copy's own settings, never in the global domain. That also tested the real read, not only the probe's test file.

## Commands run

```text
OB_SCRATCH=/tmp/obshield/build zsh build-only.sh
APP_STORE=/tmp/obshield/store.sqlite APP_SEED=1 APP_TITLEBAR_SETTING=/tmp/obshield/setting.txt APP_TITLEBAR_PROBE=/tmp/obshield/probe.txt OpenBoard
probe script lines: state, dbl 170 24, dbl 750 32, dbl 750 52, dbl 95 24, dbl 1204 32, dbl 370 32, brainstorm, fullscreen, setframe, triple, greenbutton
defaults write com.igorsyrbu.openboard.shieldqa AppleActionOnDoubleClick None, then Fill   # QA copy only
APP_STORE=$HOME/openboard-uat/OpenBoard.sqlite OpenBoard   # restart check, three launches
defaults delete com.igorsyrbu.openboard.shieldqa AppleActionOnDoubleClick and "NSWindow Frame Main"
system_profiler SPDisplaysDataType
```

## Results

| AC | Result | Evidence |
|---|---|---|
| 1 Fill | Pass | 1280 by 800 became 1800 by 1130, the screen's visible frame. Full screen stayed off. |
| 2 Way back | Pass | The second double-click gave back 260,165, 1280 by 800. |
| 3 Zoom | Pass | `window.zoom` ran and undid itself. The green button enters full screen instead (T2). |
| 4 Minimise | Pass | The window went to the Dock and came back the same size. |
| 5 Do nothing | Pass | None and an unknown value left the frame alone. |
| 6 No restart | Pass | I changed None to Fill in the QA copy's settings with the app open. The next double-click filled. |
| 7 Controls win | Partly | The sidebar button, project name and zoom plus kept their own clicks. Search and the zoom menu were not reached. |
| 8 Strip size | Pass | The sidebar row, the header above and below 48 points, and Home all worked. |
| 9 Canvas and brainstorm | Pass | Double-clicks on the board and in brainstorm mode left the window alone. |
| 10 Full screen | Pass | In real full screen, a double-click did nothing. |
| 11 Drag | BLOCKED | Needs a real drag. The probe has no drag, and screen control was interrupted. |
| 12 Traffic lights | Pass | The close button's centre sat at 22 by 24 after Fill and after the way back. |
| 13 Restart | Pass | On a store outside /tmp, the app opened filled. |
| 14 Second screen | BLOCKED | This Mac has one display. |

Edge cases: a triple click ran one action (edge case 5). A moved window filled again (edge case 1). A window already at full size kept a way back (edge case 2). Edge cases 3, 4 and 6 were not run.

## Defects

### T1 (P3, UAT data): TC-13 step 3 can never pass

TC-13 step 3 says to double-click back to the small size after a restart. Q4 says the way back is forgotten on restart. So after a restart, a double-click fills again and nothing changes. The app does what Q4 says. The case should expect that, or drop step 3.

### T2 (P3, wording): the green button enters full screen

AC 3, TC-04 and TC-10 say the green button zooms. On today's macOS a plain click on the green button enters full screen. Option-click zooms. The app's Zoom setting calls `window.zoom`, the same as Option-click. So the code is right, and the cases should say Option-click.

### Observations, not defects

- On this Mac the Dock hides itself, so the visible frame is the whole screen. I could not see Fill leave room for the Dock.
- After a restart, a filled window has no double-click way back. That follows Q4, but it may surprise people.
- A double-click on a word in the header, such as the "Whiteboard" crumb, does nothing. The code treats text as a name, not an empty spot.

AGENT PROGRESS — Shield
Round 1, step 4 of 5: all 17 cases have a result. Next: run the checks on both files and hand off.

## Keeping Mclord's data safe

The QA copy has its own bundle id. I wrote two keys into its settings only, and deleted both afterwards. Mclord's global title bar setting is still missing, as before. His saved "Main" frame still reads 258 165 1280 800. The restart copy in `~/openboard-uat` is deleted. So is `/tmp/obshield`.

## Browser Journey QA

N/A. OpenBoard is a native Mac app with no web page. The title bar probe drove each journey instead.

## Curl

N/A. This ticket changes window code only. It calls no engine function and has no HTTP endpoint.

## COVERAGE SELF-CHALLENGE

| Question | Answer |
|---|---|
| Which risk did I test least? | A real mouse. The probe's events skip the window server. |
| Why? | Screen control was interrupted twice. |
| What could still break? | A real drag might now be eaten by the double-click watcher. Search or the zoom menu might lose their double-click. |
| What covers it now? | The probe for every other path, and a code read of the watcher, which passes single clicks through. |
| What is left? | The QA Requirements below. |

## Tests Executed

1. Build with test tools into `/tmp/obshield/build`: 0 warnings.
2. Probe: Fill and back from the sidebar row.
3. Probe: None, Minimize, Maximize and an unknown value.
4. Probe: the sidebar button, project name, zoom plus and search.
5. Probe: Home and the header with the sidebar hidden, and the header below 48 points.
6. Probe: the board canvas and brainstorm mode.
7. Probe: a moved window, a triple click, full screen and the green button.
8. Real settings read: None, then Fill, without a restart.
9. Restart check on a store outside /tmp, three launches.
10. Display count with `system_profiler`.
11. Two real double-clicks on the QA copy. Both were interrupted.

## QA Requirements (round 1)

1. Build this branch with `./build.sh` and open OpenBoard. Your data is safe: the build only replaces the app.
2. Open System Settings, Desktop & Dock. Note your "Double-click a window's title bar to" choice.
3. Set it to Fill. Double-click the empty space right of the sidebar button. The window should fill the screen.
4. Double-click the same spot again. The window should go back to its old size.
5. Press and drag the same strip. The window should move as before (AC 11).
6. Double-click the Search button in the sidebar. Search should open, and the window should not fill.
7. Open a project's Whiteboard. Double-click the zoom percent. Its menu should open, and the window should not fill.
8. If you have a second screen, drag the window onto it. Repeat steps 3 and 4 there (AC 14).
9. Set the choice back to what you noted in step 2.
10. Tell Shield what you saw for steps 5 to 8.

## Round 1 completion record

Agent: Shield
Agent mode: Standalone terminal QA (FORGE4 round 1 for OB-WIN-1-FE, BATCH4)
Feature: Title Bar Double-Click, OB-WIN-1-FE (Mac)
Status: BLOCKED
Steps completed: 4 of 5
Required skills: shield-qa, targeted-curl, browser-journey-qa, test-db-safety, voice, agent-work-reporting
Progress updates: 2
Progress delivery: live
Current hook: STANDALONE
Next hook: COMPLETE
Next agent: None
Contract result: BLOCKED

### WORK COMPLETED

1. Read the diff for `MainWindow.swift`, `ContentView.swift`, `ProjectView.swift` and `SidebarView.swift`.
2. Built a QA copy with 0 warnings.
3. Proved the title bar probe can show a failure.
4. Ran all 17 UAT cases. 13 pass, 1 fails on its own wording, 3 are blocked.
5. Ran the restart check outside /tmp and cleaned it up.

### SKILLS USED

- shield-qa — PASS — 17 cases run, defects T1 and T2, this report
- targeted-curl — PASS — N/A: window code only, no HTTP endpoints
- browser-journey-qa — PASS — N/A: native Mac app; the probe drove the journeys
- test-db-safety — PASS — /tmp/obshield stores and one restart copy, all deleted; QA settings only
- voice — PASS — voice-check run with --strict on this report and the UAT
- agent-work-reporting — PASS — two progress blocks and this report

### ARTIFACTS CREATED

- [title-bar-zoom-shield-report.md](documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-shield-report.md)

### ARTIFACTS UPDATED

- [title-bar-zoom-uat.md](documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-uat.md)

### ARTIFACTS REMOVED

- `/tmp/obshield` — the QA build, QA copy and test stores, deleted after the run

### VALIDATION PERFORMED

- Build: 0 warnings.
- Probe proof: None left the frame alone, Fill changed it.
- 17 cases: 13 pass, 1 fail on wording, 3 blocked.
- validate-artifact.py and voice-check.py pass on the UAT and this report.

### DECISIONS AND ASSUMPTIONS

- I stopped clicking after two interrupts, as Shield did in round 4 of the whiteboard.
- I set test values in the QA copy's own settings, never in the global domain.
- I judged Zoom against Option-click, since a plain green click enters full screen.

### BLOCKERS OR REMAINING RISKS

- AC 11 needs a real drag, and AC 14 needs a second screen.
- AC 7 is unproven for the Search button and the zoom menu.
- T1 and T2 need the UAT and SRS wording fixed.

### HANDOFF

Inputs for next agent:
- [title-bar-zoom-shield-report.md](documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-shield-report.md)
- [title-bar-zoom-uat.md](documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-uat.md)
- [title-bar-zoom-srs.md](documents/features/app-window/title-bar-zoom/blueprint/title-bar-zoom-srs.md)
- [MainWindow.swift](Sources/OpenBoard/AppKit/MainWindow.swift)

## Round 6: wording repair check

Verdict: BLOCKED. Defects T1 and T2 are fixed, and TC-13 now passes. No title bar code changed. AC 7, AC 11 and AC 14 still need a person at the Mac.

AGENT PROGRESS — Shield
Round 6, step 2 of 4: the wording fixes are read, and the probe still passes. Next: the UAT and this report.

### What I checked

- **T2 is fixed.** SRS AC 3 now says Zoom must act like Option-click on the green button. TC-04 and TC-10 use Option-click too.
- **T1 is fixed.** TC-13 now expects no way back after a restart, as Q4 decided. My round 1 result matches it, so TC-13 passes.
- **No code changed.** `MainWindow.swift`, `ContentView.swift`, `ProjectView.swift`, `SidebarView.swift` and `TitleBarProbe.swift` were last saved at 14:07. My round 1 probe ran at 14:17.
- **The new build still behaves.** Fill on a double-click, then back on the second. Maximize did the same.
- **Screen control.** Access to the QA copy was granted, and a screenshot worked. The first click came back "user interrupt" again, so I stopped.

AGENT PROGRESS — Shield
Round 6, step 3 of 4: the UAT is updated. Next: run the checks on both files and hand off.

## Commands run (round 6)

```text
OB_SCRATCH=/tmp/obshield/build zsh build-only.sh
APP_STORE=/tmp/obshield/store.sqlite APP_SEED=1 APP_TITLEBAR_SETTING=setting.txt APP_TITLEBAR_PROBE=probe.txt OpenBoard
probe lines: state, dbl 170 24, state, dbl 170 24, state (setting missing, then Maximize)
grep -n "Acceptance Criteria" blueprint/title-bar-zoom-srs.md
```

## Results (round 6)

| Area | Result |
|---|---|
| Build | 0 warnings. |
| Title bar probe | Fill and Maximize both fill on the first double-click and go back on the second. |
| Wording | T1 and T2 fixed. |
| UAT | 14 pass, 0 fail, 3 blocked. |
| Screen control | Granted. The first click came back "user interrupt". |

## Tests Executed (round 6)

1. Read SRS AC 3 and UAT cases TC-04, TC-10 and TC-13.
2. Compared file save times with my round 1 probe log.
3. Ran the title bar probe on the new build with the setting missing, then Maximize.
4. One screenshot and one click on the QA copy. The click was interrupted.

## QA Requirements

1. Build this branch with `./build.sh` and open OpenBoard. Your data is safe: the build only replaces the app.
2. Open System Settings, Desktop & Dock. Note your "Double-click a window's title bar to" choice. Set it to Fill.
3. Press and drag the empty strip right of the sidebar button. The window should move as before (AC 11).
4. Double-click the Search button in the sidebar. Search should open, and the window should not fill (AC 7).
5. Open a project's Whiteboard. Double-click the zoom percent. Its menu should open, and the window should not fill (AC 7).
6. If you have a second screen, drag the window onto it. Double-click the strip, then again. It should fill that screen and come back there (AC 14).
7. Set the choice back to what you noted in step 2.
8. Tell Shield what you saw for steps 3 to 6.

## AGENT COMPLETION REPORT

Agent: Shield
Agent mode: Standalone terminal QA (FORGE4 round 6 for OB-WIN-1-FE, BATCH4)
Feature: Title Bar Double-Click, OB-WIN-1-FE (Mac)
Status: BLOCKED
Steps completed: 3 of 4
Required skills: shield-qa, targeted-curl, browser-journey-qa, test-db-safety, voice, agent-work-reporting
Progress updates: 4
Progress delivery: live
Current hook: STANDALONE
Next hook: COMPLETE
Next agent: None
Contract result: BLOCKED

### WORK COMPLETED

1. Checked the T1 and T2 wording fixes in the SRS and the UAT.
2. Confirmed no title bar code changed since round 1.
3. Re-ran the title bar probe on the new build.
4. Marked TC-04, TC-10 and TC-13 as passing.
5. Tried screen control once more. It stopped on the first click.

### SKILLS USED

- shield-qa — PASS — wording checked, probe re-run, three cases updated
- targeted-curl — PASS — N/A: window code only, no HTTP endpoints
- browser-journey-qa — PASS — N/A: native Mac app; the probe drove the journeys
- test-db-safety — PASS — /tmp/obshield stores only, all deleted; no settings written
- voice — PASS — voice-check run with --strict on this report and the UAT
- agent-work-reporting — PASS — two progress blocks this round and this report

### ARTIFACTS CREATED

- none — logs sit in the session scratchpad, folder evidence/shield-r6

### ARTIFACTS UPDATED

- [title-bar-zoom-shield-report.md](documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-shield-report.md)
- [title-bar-zoom-uat.md](documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-uat.md)

### ARTIFACTS REMOVED

- `/tmp/obshield` — the QA build, QA copy and test stores, deleted after the run

### VALIDATION PERFORMED

- Build with 0 warnings. The title bar probe passes.
- validate-artifact.py and voice-check.py pass on the UAT and this report.

### DECISIONS AND ASSUMPTIONS

- TC-10 passes on step 1. Step 2 is the stock Option-click, which this ticket does not change.
- I stopped clicking after the interrupt, as the coordinator asked.

### BLOCKERS OR REMAINING RISKS

- AC 11 needs a real drag, and AC 14 needs a second screen.
- AC 7 is unproven for the Search button and the zoom menu.

### HANDOFF

Inputs for next agent:
- [title-bar-zoom-shield-report.md](documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-shield-report.md)
- [title-bar-zoom-uat.md](documents/features/app-window/title-bar-zoom/shield/title-bar-zoom-uat.md)
- [title-bar-zoom-srs.md](documents/features/app-window/title-bar-zoom/blueprint/title-bar-zoom-srs.md)
- [MainWindow.swift](Sources/OpenBoard/AppKit/MainWindow.swift)
