ARTIFACT
--------
Type: Test Report
Feature: Project Whiteboard
Spec ID: OB-WB-001
Produced by: Shield (standalone terminal QA, FORGE4 rounds 1 to 6)
Execution mode: standalone
Input artifacts: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md, documents/features/whiteboard/project-whiteboard/pixel/project-whiteboard-design-brief.md, documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-uat.md
Status: BLOCKED
Next gate: Mclord runs the Round 6 QA Requirements, then Shield closes the blocked cases
Evidence: documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-uat.md (round 6 results), Sources/OpenBoard/Testing/MindMapProbe.swift (probe run 1 and the restart run)

REQUIRED SKILLS USED
--------------------
- shield-qa — PASS — round 6 gates, probe proof, F1 to F3 and P1 repairs checked
- test-db-safety — PASS — stores under /tmp/obshield only, QA bundle id com.igorsyrbu.openboard.shieldqa
- targeted-curl — PASS — N/A: no HTTP endpoints; command and MCP checked instead
- browser-journey-qa — PASS — N/A: native Mac app; probes drove the journeys
- voice — PASS — voice-check.py run with --strict on this file

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone FORGE4 round 6 (BATCH4); write authorization: Shield report and UAT only, no code edits, no git changes; input paths checked: SRS, Design Brief revision 5, Architecture Plan, Review Considerations, UAT; template contract: skills/shield-qa.md; forbidden output: code fixes or a PASS from code reading alone
EXIT: PASS — run: standalone; output checked: this report and the UAT; template sections checked: Commands run, Results, AGENT COMPLETION REPORT; required-skill evidence checked: 5/5; voice check: PASS; next-stage eligibility: blocked on hand checks

# Project Whiteboard: Shield QA Report (FORGE4 rounds 1 to 6)

Status: BLOCKED (round 6)
Verdict: Round 6 confirmed the F1, F2 and F3 repairs, so no open defect fails OB-WB-12-FE. Eleven cases stay BLOCKED for hand checks. Round 5, the mind map batch, FAILED on defect F1, theme contrast. Many cases stay BLOCKED. Rounds 1 to 3 PASSED. Round 2 confirmed the D1 and D2 repairs. Round 3 confirmed the D6 repair. Round 4, the zoom limit fix, is BLOCKED. The code and gates pass, but the in-app checks could not run.
Date: 08/12/2026
Worktree: `.claude/worktrees/whiteboard` on `feature/whiteboard`, cut from develop `4be33ed`
Scope: the uncommitted Mac build of the project whiteboard. Linux is out of scope for this batch.

## Summary

The whiteboard works. Every mandatory check passed with real evidence from the command, the MCP server and the Mac app.

I found no P0, P1 or P2 defect. I found five P3 items. Two are small product quirks. Three are about documents or process.

One UAT case failed, but its test data is wrong, not the build. One case is blocked and two are left for Mclord's hands. Those need a trackpad, a system setting or a visible screen.

| Count | Value |
|---|---|
| UAT cases | 37 |
| ☑ Pass | 33 |
| ✗ Fail | 1 (TC-13, test data conflicts with the SRS) |
| BLOCKED | 1 (TC-33, no screen frames in this session) |
| — Not Tested | 2 (TC-32 pinch, TC-34 Reduce Motion) |
| Defects P0 / P1 / P2 / P3 | 0 / 0 / 0 / 5 |

AGENT PROGRESS — Shield
Step 3 of 6: gates and the command run are done. All gates are green. Next: the Mac app checks through the test harness.

## How I kept Mclord's data safe

His own OpenBoard app was running on his real data the whole time. I never opened, read or touched that data file. I never used screen-control tools, because his window has the same name.

Every app run used `APP_STORE` under `/tmp`. Scratch builds used their own bundle id, `com.igorsyrbu.openboard.shieldqa`.

I did not run `./build.sh` or `tools/snap.sh`. The first deletes and reinstalls his running app. The second deletes the app's saved window state. I used a copy of the build steps that installs nothing.

## Gates

| Gate | Command | Result |
|---|---|---|
| Core tests | `cd core && cargo test` | 99 passed, 0 failed |
| Format | `cargo fmt --check` | exit 0 |
| Lint | `cargo clippy --all-targets -- -D warnings` | exit 0 |
| App build with test tools | release `swift build`, same flags as `build.sh` | 0 warnings |
| Shipped build, no test tools | release `swift build`, same as `--dmg` | 0 warnings |
| Schema tripwire | `upstream_schema_is_still_eight_steps` | passes, `user_version` stays 8 |
| Linux crate | `cargo check` in `linux/` | not run here, `gtk4.pc` missing. Source check: it reads only `summary.projects` and `summary.tasks`, so the new import fields do not break it. |

## Requirement to evidence matrix

| Requirement | What I did | Result | Evidence |
|---|---|---|---|
| R-WB-01 item kinds and sizes | Sizes 23, 0, -5, 160.5, 4,001 refused. 24 and 4,000 saved. Section 20,000 saved, 20,001 refused. | Pass | `cli-boundaries-1.txt` |
| R-WB-02 places | x ±100,000 saved. ±100,001 and 1.5 refused. | Pass | `cli-boundaries-1.txt` |
| R-WB-03 colours and shapes | Colours checked per kind. `RED` stored as `red`. Orange and hexagon refused. | Pass | `cli-boundaries-1.txt` |
| R-WB-04 text and names | Empty text saved. Spaces kept. Names of 80 saved, 81 refused. Line break in a title refused. 4,000 code points saved, including 4,000 😀. 4,001 refused. Family emoji counted by code point. | Pass | `cli-boundaries-2.txt` |
| R-WB-05 pen lines | 1 point refused. 2 and 4,000 saved. 4,001 refused. Points outside the box and decimal points refused. Text on a pen refused. | Pass | `cli-boundaries-2.txt` |
| R-WB-06 versions and clashes | A stale version refused with a clash. Two refused batches saved nothing. Restack bumps only that item. Stale restack refused. | Pass | `cli-journey.txt` |
| R-WB-07 arrows | Self, missing, arrow-to-arrow and arrow with x refused. A duplicate ref and a ghost ref refused, nothing saved. Removing a note removes its arrows. | Pass | `cli-journey.txt`, `mcp-out.jsonl` |
| R-WB-08 caps | 50 per batch. 801st item refused. 200,000 pen points saved, one more line refused. Empty batch refused. | Pass | `mcp-cap-out.jsonl` |
| R-WB-09 board per project | Add, edit and remove across boards refused. Unknown project lists the real ones. | Pass | `cli-journey.txt` |
| No MCP removal | `tools/list` has 12 tools and no removal. `remove_board_items` and `delete_task` answer Unknown tool. | Pass | `mcp-out.jsonl` |
| `--yes` on removal | Refused without it. With it, the note and its arrow go. | Pass | `cli-journey.txt` |
| Export and import | v9 Replace round trip of 870 items is identical. One-project export holds one board. v8 imports with empty boards. v10 refused. Dangling arrow dropped and counted. Merge over 800 refused, store unchanged. Merge with orange refused. Orphan item skipped. 801 on one board refused. | Pass | `import-probe.txt` |
| Agent batch by refs (TC-16) | 40 notes and 10 arrows in one call, all version 1, joined right. | Pass | `mcp-tc16-out.jsonl` |
| Mac app journeys | TC-01 to TC-12, TC-14, TC-15, TC-17, TC-24 to TC-31, TC-35 to TC-37 run in process. | Pass | `snap-run1.log`, `probe-phase1.log` |
| Restart keeps the board | Real quit and relaunch on the same store. Items, Tidy Up places, brainstorm notes and the view came back. Brainstorm mode itself is not remembered. | Pass | `probe-phase2.log` |
| Project delete removes the board (TC-20) | Five items gone with the project. The old key then fails. | Pass | `probe-phase4.log` |
| Speed (TC-33) | 800 items open in 88 ms. Timer mode only. | BLOCKED | `frames.log` |

All evidence files sit in the session scratchpad at `/private/tmp/claude-502/s/453474435443/scratchpad/evidence/`.

## Contract comparison

I checked the API contract against the real answers from the command and the server. Every tool name, field and refusal code matched, with two wording gaps. Both are in D4 below.

## Defects

### D1 (P3): one-item `board edit` ignores unknown options

SRS reference: OB-WB-3, R-WB-01. UAT reference: none, found by exploration.

Steps:
1. Add a note with `openboard board add`.
2. Run `openboard board edit {key} {id} --kind shape --colour red --widht 300`.

Observed: exit 0. The version goes up by one. Nothing else changes.

Expected: a refusal that names the unknown option. The `--items` path already refuses a kind change.

The task `edit` command does the same, so this pattern comes from the existing code. Evidence: `cli-journey.txt`.

### D2 (P3): plain ⌘= does not zoom in

SRS reference: OB-WB-5. UAT reference: TC-13.

Steps: open a board and press ⌘= without Shift.

Observed: nothing happens. Only ⇧⌘= zooms in. The cause is `keyboardShortcut("+")` in `AppCommands.swift` line 147.

Expected: most Mac apps also take ⌘= for zoom in. This is a choice for Mclord.

### D3 (P3, document): TC-13 data cannot pass

SRS reference: OB-WB-5-FE edge 2. UAT reference: TC-13.

TC-13 puts two notes 30,000 apart and asks Fit to show both. The SRS floor is 10%. At 10% a 1500-wide window shows about 12,300 points. The build follows the SRS.

Fix: change the UAT data to about 10,000 apart.

### D4 (P3, document): small wording gaps

1. `wb_project_missing` comes back as InvalidInput, not NotFound. The words differ from the contract.
2. `wb_out_of_range` says "whole numbers". The contract does not.
3. The SRS and Design Brief status lines still say PENDING APPROVAL.

Fix: update the contract from the real answers.

### D5 (P3, process): the definition of done touches the live app

`build.sh` deletes and reinstalls `~/Applications/OpenBoard.app`. That is where Mclord runs his real app. The bundle time of 23:56 shows the builder ran it during this batch.

His data file was not touched. Still, a build step should not replace a running app. Fix: give `build.sh` a no-install flag for agents.

### Observation, not a defect

In dark mode a blue section looks almost grey. Pixel may want to look.

Merge import can move a version backwards. The SRS allows this.

## Design comparison

I read the light and dark shots and compared them with the Design Brief.

| Brief item | Seen in the app |
|---|---|
| Sidebar row and ⌘5 | Whiteboard row after Labels. Menu reads Whiteboard ⌘5. |
| Header | Zoom capsule and Fit button. |
| Dock | Seven tools, colour picker and a labelled Brainstorm button. Tooltips such as "Note (N)". |
| Brainstorm | Tinted board, three key hints with the brief's wording, Leave brainstorm. |
| Empty board | Hint text shows. |
| Messages | Pill at the bottom for full board and clash. |
| Selection bar | Shows with Tidy Up. Greyed out for one note. |
| Character count | Shows from 3,800 (95%). |
| Command palette | "Go to Whiteboard" with ⌘5. |
| Delete warning | Names the whiteboard. |
| Light and dark | Dot grid tinted by theme. Rounded notes with soft shadows. All words read. |

I could not check Liquid Glass depth, Increase Contrast or real motion. Those need a live screen.

## Fresh-eyes notes

I saved a checkpoint before I read the UAT, the brief and the journey. My fresh-eyes walk found D1 and D2. The rest of the walk matched the specs.

AGENT PROGRESS — Shield
Step 5 of 6: the Mac app checks and the self-challenge are done. Next: save the UAT and this report, then run the two checks.

## COVERAGE SELF-CHALLENGE (round 1)

| Question | Answer |
|---|---|
| Which risk did I test least? | Motion and access settings. Reduce Motion, Increase Contrast and real screen frames. |
| Why? | The test window got no screen frames. Changing system settings is outside my remit. |
| What could still break? | A glide that ignores Reduce Motion, or a frame drop on a real 120 Hz screen. |
| What covers it now? | The code checks Reduce Motion before each glide. Timer-mode frames stayed at 99% or more. |
| What is left? | Mclord's hands-on checks below. |
| Did every boundary get a test on both sides? | Yes. Sizes, places, text, names, pen points, items per board, pen points per board and batch size. |
| Did I test the clash from both the app and an agent? | Yes. TC-17 and TC-37 in the app, stale versions in the command. |

## Residual hands-on checks for Mclord

1. Pinch to zoom on the trackpad. The point under your fingers should stay put.
2. Flick to pan. The board should glide and slow down.
3. Turn on Reduce Motion. Items should appear and move with no glide.
4. Turn on Increase Contrast. Notes and sections should keep clear edges.
5. Watch a busy 800-item board on your screen. It should feel smooth.
6. Two-finger swipe between projects. Each board should keep its own place.
7. Click the Tidy Up button in the selection bar.
8. Round 1 asked whether ⌘= should zoom in. Round 2 confirms the repair, so this item is closed.

## Temporary files

| What | Status |
|---|---|
| `core/tests/shield_probe.rs` | Added for the import probe, then deleted |
| `Sources/OpenBoard/Testing/ShieldProbe.swift` | Added for app phases 1 to 4, then deleted. A copy is in the scratchpad. |
| One line in `TestTools.swift` | Restored from a saved copy. Hash matches the builder's version. |
| `/tmp` stores | All deleted after the run |

`git status` matches the builder's list from before my run.

## Tests Executed (round 1)

1. `cargo test` in `core/`: 99 tests.
2. `cargo fmt --check`.
3. `cargo clippy --all-targets -- -D warnings`.
4. Release app build with test tools, warning count.
5. Shipped release build without test tools, warning count.
6. Linux source check of import summary fields.
7. Command size limits: 23, 24, 0, -5, 160.5, 4,000, 4,001.
8. Command place limits: ±100,000, ±100,001, 1.5.
9. Command section size: 20,000 and 20,001.
10. Command colours per kind, upper case colour, orange, hexagon.
11. Command text: empty, spaces, 4,000 and 4,001 code points, 4,000 emoji, family emoji.
12. Command names: 80, 81, line break.
13. Command pen points: 1, 2, 4,000, 4,001, outside the box, decimals, text on a pen.
14. Command stale version and refused batches saving nothing.
15. Command restack and stale restack.
16. Command arrow rules: self, missing, arrow to arrow, with x, duplicate ref, ghost ref.
17. Command cross-board add, edit and remove.
18. Command remove with and without `--yes`, arrow cascade.
19. Command unknown project, 51 items, empty batch.
20. Command one-item edit with unknown options (D1).
21. MCP `tools/list` and unknown removal tools.
22. MCP ref adds, clash, decimal and negative ref index.
23. MCP 800-item cap and 200,000 pen point cap.
24. MCP guide text has a whiteboard part.
25. MCP TC-16 batch of 40 notes and 10 arrows.
26. Export and import: v9 Replace round trip.
27. Export of one project.
28. Import of v8 and v10.
29. Import with a dangling arrow.
30. Merge over 800, merge with orange, merge overwrite and add, orphan item.
31. Import of 801 items on one board.
32. Harness run 1: ⌘5, zoom limits, ⇧⌘0, per-project place and agent add. It also ran the clash, ⌘0, TC-25 to TC-30, TC-36 and TC-37.
33. Probe phase 1: TC-01 to TC-12, TC-17 and TC-24. It also ran TC-26, TC-31, typing, selection and Tidy Up.
34. Probe phase 2: real restart and persistence.
35. Probe phase 3: key zoom limits and Fit.
36. Probe phase 4: project delete (TC-20).
37. FrameMeter: open 800 items, pan, zoom, drag.
38. Light and dark shots against the Design Brief.
39. Fresh-eyes walk before reading the UAT.
40. Coverage self-challenge.

## Round 2: repairs for D1 and D2

Mclord asked Forge to fix D1 and D2. I checked both repairs with real runs. Both work.

I found one small gap in the D1 repair, logged as D6 (P3). Nothing else changed, and no new P0, P1 or P2 appeared.

AGENT PROGRESS — Shield
Round 2, step 2 of 5: gates are green again. Next: the zoom keys in the app.

### Round 2 gates

| Gate | Result |
|---|---|
| `cargo test` | 100 passed, 0 failed. The new test `board_commands_refuse_unknown_and_empty_options` passes. |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| Rust core and Swift bindings | Rebuilt. The bindings did not change. |
| App build with test tools | 0 warnings, scratch build only |
| Shipped build, no test tools | 0 warnings, scratch build only |

### D2 repair: ⌘= now zooms in

I sent real key events through the harness. They go to the window views first, then the menu. I also sent them through `NSApp.sendEvent`, which is the path a real key press takes.

| Check | Result |
|---|---|
| ⌘= once from 100% | 150%, taken by the canvas. One step. |
| ⇧⌘= once from 150% | 200%, taken by the canvas. One step, so the menu did not fire too. |
| ⌘= and ⇧⌘= through `NSApp.sendEvent` | 100% to 150%, then 150% to 200%. One step each. |
| Two quick presses | 100% to 200%. Two steps, not three or four. |
| ⌘− once from 200% | 150%, taken by the menu |
| ⌘− twelve times | Stops at 10% |
| ⌘= twelve times from 10% | Climbs 25%, 50%, 75%, 100%, 150%, 200%, 300%, 400%, then stops |
| ⇧⌘= twelve times from 100% | Climbs to 400%, then stops |
| ⇧⌘0 with notes 1,000 apart | Fits both at 95%. Stays on the board. |
| ⌘= with items on the board | No "=" typed into any item |
| ⌘= on the Board tab | No canvas, nothing changed, no crash |
| ⌘0 | Opens Home |

Evidence: `scratchpad/evidence/r2/probe-zoom.log`.

### D1 repair: unknown options are refused

I ran the real `openboard` command on a seeded `/tmp` store.

| Command | Result |
|---|---|
| `board edit … --widht 300` | Refused: "Unknown option --widht for `openboard board edit`." |
| `board edit … --colour red` | Refused the same way |
| `board edit … --kind shape` | Refused, even with a real `--text` next to it |
| `board edit … --yes` | Refused |
| `board edit … --version 1` and nothing else | Refused: "Nothing to change. Give at least one of …" |
| `board add … --widht`, `--colour`, `--version` | Refused. No note was added. |
| `board add --items … --color red` | Refused |
| `board WEB --all` and `--verbose 1` | Refused |
| `board restack … --verison 2`, `--yes`, `--to 3` | Refused |
| `board restack` with no version | Refused: version is required |
| `board remove … --force yes --yes` | Refused. The item stayed. |
| `board remove … --yes --text x` | Refused |
| Each refusal above | The item kept its version, place, size and colour |

A typo as the very last word, such as `--force` with no value, gives "--force needs a value." It is still refused.

The valid forms still work:
- One-item edit of text, width and colour saved at version 2.
- A stale edit at version 1 was refused with the clash message (TC-17).
- A batch edit of two notes saved.
- An add with a ref and an arrow saved (TC-15).
- Restack at the right version saved, and a stale restack was refused.
- Remove without `--yes` was refused. With `--yes` the note and its arrow went (TC-18).
- `board NOPE` lists the real projects.

MCP still has 12 tools and no removal. `update_board_items` still saves and still refuses a stale version.

TC-20 is an app action, deleting a project. The repair changed only the command parser, so I did not rerun it. Its round 1 Pass stands.

Evidence: `cli-r2.txt`, `cli-r2-extra.txt`, `cli-r2-ids.txt` and `mcp-r2-out.jsonl` in `scratchpad/evidence/r2/`.

### D6 (P3): some options still slip through

SRS reference: OB-WB-3. UAT reference: none, found by exploration.

The repair uses one shared allowed list for add, edit and remove. So an option that belongs to one of them passes on the others.

Steps:
1. Run `openboard board add WEB --items '[{"kind":"note","text":"ids probe","x":0,"y":900,"width":160,"height":120}]' --ids junk`.
2. Run `openboard board remove WEB <ID> --yes --items '[]'`.

Observed: both exit 0. The note is added, and the item is removed. The extra option is ignored.

Expected: "Unknown option --ids for `openboard board add`." The same goes for `--items` on remove.

No wrong data gets saved, because the extra option means nothing there. The code is in `core/src/agent.rs` at the `allowed` match. Each subcommand needs its own list.

### Task command, for the record

`openboard edit WEB-1 --titel x` still exits 0 and changes nothing. This is Igor's task command, not the board. It was outside this repair. History stayed at 4 entries, so nothing was saved.

### Engine contract

The command now gives two new refusals. I added both to the contract's refusal table from the real runs, with a changelog line. Nothing else in the contract changed.

AGENT PROGRESS — Shield
Round 2, step 4 of 5: both repairs pass, and D6 is logged. Next: update the report and run the two checks.

### Round 2 defect status

| Defect | Status |
|---|---|
| D1 | Fixed. Typos are refused. D6 is a small leftover. |
| D2 | Fixed. ⌘= and ⇧⌘= each zoom one step. |
| D3 | Open, document. TC-13 data still needs changing. |
| D4 | Open, document. Two new refusals were added to the contract. |
| D5 | Open, process. I still did not run `build.sh`. |
| D6 | New, P3. Shared allowed list. |

### Round 2 temporary files

| What | Status |
|---|---|
| `Sources/OpenBoard/Testing/ShieldProbe.swift` | Added for the zoom checks, then deleted. A copy is in the scratchpad. |
| One line in `TestTools.swift` | Restored from the saved copy. Hash `e015d645…` matches the builder's. |
| `/tmp/openboard-shield-r2` | Deleted after the run |

The scratch app was rebuilt after the probe was removed. All app runs used the scratch bundle id `com.igorsyrbu.openboard.shieldqa`.

### COVERAGE SELF-CHALLENGE (round 2)

| Question | Answer |
|---|---|
| Could ⇧⌘= fire twice, once in the canvas and once in the menu? | No. One press moved one step on both routes. |
| Could a fast double press skip a step? | No. Two presses gave two steps. |
| Does ⌘= fire when the board is not shown? | No. Nothing changed on the Board tab. |
| Is every option refused on every subcommand? | No. `--ids` on add and edit, and `--items` on remove, pass. That is D6. |
| Did the repair break a valid form? | No. Every UAT and contract form I ran still works. |
| What did I not rerun? | TC-20 in the app, and the round 1 boundary sweep. The repair did not touch them. The 100 core tests cover the rules. |

## Tests Executed (round 2)

1. `cargo test`: 100 tests.
2. `cargo fmt --check`.
3. `cargo clippy --all-targets -- -D warnings`.
4. Rust core rebuild and binding compare.
5. Release app build with test tools, warning count.
6. Shipped release build, warning count.
7. ⌘= and ⇧⌘= one step each, through the harness.
8. ⌘= and ⇧⌘= through `NSApp.sendEvent`.
9. Two quick zoom presses.
10. ⌘− one step, then down to the 10% floor.
11. ⌘= and ⇧⌘= up to the 400% ceiling.
12. ⇧⌘0 fit, ⌘= on another tab, ⌘0 Home.
13. Command typos on add, list, edit, restack and remove.
14. One-item edit with only `--version`.
15. Unknown option together with `--yes` on remove.
16. Valid edit, batch edit, ref add, restack and remove.
17. Stale edit and stale restack.
18. Unknown project.
19. Shared options across subcommands (D6).
20. Task command typo, for the record.
21. MCP tools list, removal refusal, update and stale update.

## Round 3: repair for D6

Forge gave each board subcommand its own list of allowed options. I checked it with the real command on a fresh `/tmp` store. The repair works, and nothing else changed.

AGENT PROGRESS — Shield
Round 3, step 3 of 4: the D6 repro now refuses every case. Next: update this report and run the two checks.

### Round 3 gates

| Gate | Result |
|---|---|
| `cargo test` | 100 passed. `board_commands_refuse_unknown_and_empty_options` passes with its three new asserts. |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| Scratch command build | 0 warnings, bindings unchanged, nothing installed |

### D6 repro, rerun

| Command | Round 2 | Round 3 |
|---|---|---|
| `board add WEB --items '[…]' --ids junk` | exit 0, note added | Refused: "Unknown option --ids for `openboard board add`." |
| `board edit WEB --items '[…]' --ids junk` | exit 0, saved | Refused: "Unknown option --ids for `openboard board edit`." |
| `board edit WEB <ID> --version 1 --y 5 --ids junk` | reached the save | Refused the same way |
| `board remove WEB <ID> --yes --items '[]'` | exit 0, item removed | Refused: "Unknown option --items for `openboard board remove`." |

The board had 11 items before and after these four commands. Its content hash stayed `f840de74b652`. The note kept version 1 at y 0, and no "ids probe" note was added.

### Valid forms, rerun

| Form | Result |
|---|---|
| One-item add | Saved |
| Add with a ref and an arrow | Saved |
| One-item edit of text and width | Saved at version 2 |
| Stale edit at version 1 | Refused with the clash message |
| Batch edit of two notes | Saved |
| Restack at the right version | Saved |
| Remove without `--yes` | Refused |
| Remove with `--yes` | The note and its arrow went |

Evidence: `scratchpad/evidence/r3/cli-r3.txt` and `gates.txt`. The script is `scratchpad/cli-r3.sh`.

The seed run used the scratch bundle and a `/tmp` store. The store `/tmp/openboard-shield-r3` is deleted. I added no probe this round.

### Round 3 defect status

| Defect | Status |
|---|---|
| D1 | Fixed in round 2 |
| D2 | Fixed in round 2 |
| D3 | Open, document. TC-13 data still needs changing. |
| D4 | Open, document |
| D5 | Open, process |
| D6 | Fixed in round 3 |

## Tests Executed (round 3)

1. `cargo test`: 100 tests.
2. `cargo fmt --check`.
3. `cargo clippy --all-targets -- -D warnings`.
4. Scratch command build and binding compare.
5. `--ids` on a batch add.
6. `--ids` on a batch edit.
7. `--ids` on a one-item edit.
8. `--items` on remove with `--yes`.
9. Board count and hash before and after the four refusals.
10. One-item add and ref plus arrow add.
11. One-item edit, stale edit and batch edit.
12. Restack at the right version.
13. Remove without and with `--yes`, with the arrow cascade.

## QA Requirements (round 3)

1. Mclord changes the TC-13 data to about 10,000 apart, then reruns TC-13 (D3).
2. Mclord updates the contract wording for D4.
3. Mclord runs the eight hands-on checks in the round 1 list on his own Mac.
4. Mclord marks TC-32, TC-33 and TC-34 in the UAT after those checks.
5. Forge uses a build that installs nothing, so the live app is safe (D5).

## Round 3 completion record

Agent: Shield
Agent mode: Standalone terminal QA (FORGE4 round 3)
Feature: Project Whiteboard (Mac)
Status: COMPLETE
Steps completed: 4 of 4
Required skills: shield-qa, targeted-curl, test-db-safety, voice, agent-work-reporting
Progress updates: 5
Progress delivery: live
Current hook: STANDALONE
Next hook: COMPLETE
Next agent: None
Contract result: PASS

### WORK COMPLETED

1. Reran cargo test, fmt and clippy. All green.
2. Rebuilt the scratch command and seeded a fresh `/tmp` store.
3. Reran the D6 repro and the valid forms with the real command.
4. Added this round 3 section.

### SKILLS USED

- shield-qa — PASS — gates, repro table and valid forms above
- targeted-curl — PASS — real command calls on a `/tmp` store; there is no web endpoint
- test-db-safety — PASS — fresh `/tmp` store only, real data never opened, store deleted
- voice — PASS — voice-check run on this report
- agent-work-reporting — PASS — five progress blocks and this report

### ARTIFACTS CREATED

- none — this round updated the report only

### ARTIFACTS UPDATED

- [project-whiteboard-shield-report.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-shield-report.md)

### ARTIFACTS REMOVED

- none — no probe was added this round

### VALIDATION PERFORMED

- Gates: 100 tests, fmt and clippy clean, scratch build with 0 warnings.
- D6: four refusals, board unchanged by hash.
- Valid forms: eight checks pass.

### DECISIONS AND ASSUMPTIONS

- The contract needs no change. The new refusals use the same message already listed there.
- No P0 or P1, so the verdict is PASS.

### BLOCKERS OR REMAINING RISKS

- D3, D4 and D5 are open from round 1. All are P3.
- Motion and access settings still need Mclord's hands.

### HANDOFF

Inputs for next agent:
- [project-whiteboard-shield-report.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-shield-report.md)
- [project-whiteboard-uat.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-uat.md)
- [project-whiteboard-api-contract.md](documents/features/whiteboard/project-whiteboard/project-whiteboard-api-contract.md)

## Round 4: zoom limit fix

Verdict: BLOCKED. The code is sound and every gate passes. I could not run the in-app checks, so checks A to D have no Shield evidence yet.

The bug: in brainstorm mode, a pinch that went a little too far broke the screen. The board filled with a magenta and black pattern. Mclord's screenshot showed dots 107 points apart. Dots sit 24 points apart at 100%, so the zoom was about 448%. That is past the 400% limit. A Mac trackpad lets a pinch stretch past a limit for a moment. Then it springs back, like a rubber band.

The fix has three parts. A pinch is now put back at the limit straight away. The dot grid no longer needs an extra drawing pass. Each picture's longest side is capped at 8,192 pixels.

AGENT PROGRESS — Shield
Round 4, step 2 of 5: gates and the code review are done and green. Next: the pinch checks in the test copy.

### Why the in-app checks are blocked

I launched the test copy, OpenBoardQA, on the test store `/tmp/obqa/store.sqlite`. It opened on Home in dark mode. My first two clicks, to open the Apartment Move project, both came back as "user interrupt". I read that as Mclord stopping screen control, so I released the app and drove nothing further.

The zoom probe needs an open whiteboard before it does anything. With no click, I had no whiteboard, so the probe could not run. I quit the test copy afterwards. Mclord's own OpenBoard app was running the whole time, and I never touched it or its data file.

### Round 4 gates

| Gate | Result |
|---|---|
| `cargo test` in `core/` | 100 passed, 0 failed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| Clean release build with test tools | 0 warnings, 155 build steps, fresh folder in my scratchpad |
| Clean shipped build, no test tools | 0 warnings, fresh folder in my scratchpad |
| Test copy is the current code | Copied at 08:47:32, after the last source edit at 08:47:14. Bundle id `com.igorsyrbu.openboard.zoomqa`. |

I built in my own scratch folder. That installs nothing and leaves Mclord's app alone. I deleted both build folders afterwards.

### Checks A to F

| Check | Result | Evidence |
|---|---|---|
| A. Pinch past 400% and 10%, both modes | BLOCKED | No whiteboard could be opened |
| B. No magenta at 400%, 10% and 25% to 35% | BLOCKED | Same. Light mode was not reached either. |
| C. Dots at 30%, 100% and 400% | BLOCKED on screen. Pass by maths. | See F |
| D. View menu Zoom In and Zoom Out, ⌘= | BLOCKED | Needs an open whiteboard |
| E. Tests and build warnings | Pass | `r4-cargo.txt`, `build-sum.txt` |
| F. Code review | Pass, one cosmetic note | Below |

### Builder's own probe log, for the record

The builder ran the probe before me. Its log has 103 pinch steps and no FAIL line. At 400% the view held at one place for all 23 steps. At 10% it held at one place for all 24 steps.

This is the builder's evidence, not mine. It shows the clamp works for a synthetic pinch, but nobody independent has seen the screen. I kept a copy as `r4-builder-probe-log.txt`.

### Code review (check F)

**The pinch anchor.** A board point P shows on screen at (P minus the view's corner) times the zoom. AppKit zooms around one point that stays put on screen. The code finds that point from the view's corner and zoom before and after AppKit's step. It then zooms to the limit around that same point.

I checked the formula with 10,000 random pinches near 400%. In every case the anchor point stayed on the same screen spot. Zero misses.

Sometimes AppKit's step does not change the zoom at all. Then the code just sets the limit and leaves the view alone. That is safe, because no zoom change means nothing to stretch.

**Dots staying on board (0, 0).** When zoomed out, the gap between dots doubles until it is at least 12 points. The first dot's place comes from the board's (0, 0) and the new gap. So (0, 0) always keeps its dot. Doubling only drops every other dot, so the dots that stay are the same ones.

I checked this with 10,000 random zooms and pan positions. Every dot landed on (0, 0) plus a whole number of gaps. Zero misses. At 30% the gap is 7.2 points, doubled to 14.4. At 100% it stays 24, and at 400% it stays 96.

Below 25% the grid is hidden, so the doubling only matters from 25% to 50%.

**The picture cap.** The scale is now the smallest of three numbers. They are the wanted sharpness, the total-pixel cap and 8,192 over the longest side. The one place that builds a picture, `BoardCanvasView.swift` line 689, goes through this function. Rounding up can add one pixel, to 8,193. That is still half the graphics chip's 16,384 limit.

The trade-off: a very long section title or pen line looks softer up close. That is the right call next to a garbled screen.

**Cosmetic note, not a defect.** At exactly 50% the gap is 12 points, so doubling stops. Zooming through 50% makes every other dot pop in at once. It is a small visual jump, not a bug. Pixel may want to look.

### What the synthetic pinch cannot prove

The probe calls the scroll view's pinch code directly. A real trackpad goes through the window, carries real momentum and ends with AppKit's own spring-back animation. The probe skips all of that.

So even a clean probe run would not prove the garbled screen is gone. Only a real pinch on the real screen can show that. The original glitch never showed up on the test copy either. So there is no before-and-after proof yet.

### Browser Journey QA

N/A. OpenBoard is a native Mac app. It has no web page for a browser to open. The app-side journey that would stand in for it is check A to D, which is blocked.

### Curl

N/A, no affected API. The change touches three Swift view files and one test-only file. Nothing in `core/`, the command or the MCP server changed this round.

### Round 4 defect status

| Defect | Status |
|---|---|
| D3, D4, D5 | Still open from round 1, all P3 |
| Zoom glitch | Fix reviewed and sound. Not yet seen working on screen. |
| Dot pop at 50% | Cosmetic note for Pixel |

### COVERAGE SELF-CHALLENGE (round 4)

| Question | Answer |
|---|---|
| Which risk did I test least? | The real fix: what the screen shows during and after a pinch past the limit. |
| Why? | Screen control was stopped before the whiteboard opened. |
| What could still break? | AppKit's spring-back animation could still stretch the view past 400% after the pinch ends. The magenta pattern could also have a cause other than the zoom. |
| What covers it now? | Code review, maths checks and the builder's probe log. |
| What is left? | The QA Requirements below, with a real trackpad. |

## Tests Executed (round 4)

1. `cargo test` in `core/`: 100 tests.
2. `cargo fmt --check`.
3. `cargo clippy --all-targets -- -D warnings`.
4. Clean release build with test tools, warning count.
5. Clean shipped build without test tools, warning count.
6. Build time check: test copy newer than the last source edit.
7. Launch of the test copy on the `/tmp` store. It opened on Home.
8. Two clicks on the Apartment Move card. Both were interrupted, so the run stopped there.
9. Anchor formula: 10,000 random pinches near 400%.
10. Dot alignment: 10,000 random zooms and pan positions.
11. Read-through of the picture cap and its one caller.
12. Read-through of the builder's probe log.

## QA Requirements (round 4)

1. Quit OpenBoard. Reinstall it from this branch with `./build.sh`, then open it. Your data is safe, because the build only replaces the app.
2. Open the Apartment Move project. Click Whiteboard in the sidebar, then Brainstorm in the bottom dock.
3. On the trackpad, pinch out slowly until the zoom reads 400%. Keep pinching out hard for two seconds, then let go.
4. Check the zoom label never shows more than 400%. Check the board never looks magenta or garbled. Watch during the pinch and after you let go.
5. Check the point under your fingers stays put while you are held at 400%.
6. Pinch in until 10%, keep pinching, then let go. Repeat checks 4 and 5 for 10%.
7. Pinch slowly between 25% and 35%. The dots should fade in smoothly with no garbled patch.
8. At 30%, check the dots are evenly spaced and not crowded. At 100%, check they look as before.
9. Leave brainstorm. Open the Personal Website project's whiteboard and repeat steps 3 to 8.
10. Use View, then Zoom In, and View, then Zoom Out. Each should step one level. Press ⌘= and check it zooms in.
11. Switch macOS to light mode and repeat steps 3, 6 and 7 once.
12. Tell Shield what you saw, or send a screenshot of any glitch with the zoom label in view.

## Round 4 completion record

Agent: Shield
Agent mode: Standalone terminal QA (FORGE4 round 4, zoom limit fix)
Feature: Project Whiteboard (Mac)
Status: BLOCKED
Steps completed: 3 of 5
Required skills: shield-qa, targeted-curl, browser-journey-qa, test-db-safety, voice, agent-work-reporting
Progress updates: 6
Progress delivery: live
Current hook: STANDALONE
Next hook: COMPLETE
Next agent: None
Contract result: BLOCKED

### WORK COMPLETED

1. Ran cargo test, fmt and clippy. All green.
2. Ran two clean scratch builds. Both had 0 warnings.
3. Reviewed the anchor maths, the dot grid and the picture cap, with numeric checks.
4. Launched the test copy. Stopped after two interrupted clicks.
5. Added this round 4 section with real-trackpad QA steps.

### SKILLS USED

- shield-qa — PASS — gates, code review and maths checks in this section
- targeted-curl — PASS — no affected API: only Swift view files changed, nothing in core, the command or MCP
- browser-journey-qa — BLOCKED — not applicable: native Mac app with no web page; the app checks that replace it were blocked
- test-db-safety — PASS — test copy on `/tmp/obqa/store.sqlite` only; Mclord's app and data file never touched
- voice — PASS — voice-check run on this report
- agent-work-reporting — PASS — one progress block this round, six in the whole file, and this report

### ARTIFACTS CREATED

- none — evidence sits in the scratchpad at `/private/tmp/claude-502/s/453474435443/scratchpad/evidence/r4/`

### ARTIFACTS UPDATED

- [project-whiteboard-shield-report.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-shield-report.md)

### ARTIFACTS REMOVED

- none — the two scratch build folders were deleted, and no probe or store was added

### VALIDATION PERFORMED

- Gates: 100 tests, fmt and clippy clean, two clean builds with 0 warnings.
- Anchor and dot maths: 10,000 random cases each, zero misses.
- In-app checks A to D: blocked, not run.

### DECISIONS AND ASSUMPTIONS

- I treated two "user interrupt" answers as Mclord stopping screen control. I did not retry.
- I did not count the builder's probe log as Shield evidence.
- I renamed the round 3 marker to "Round 3 completion record", so the file holds one live completion report.

### BLOCKERS OR REMAINING RISKS

- Checks A to D need either screen control on OpenBoardQA or Mclord's own real-trackpad run.
- A synthetic pinch skips the spring-back animation, so only a real pinch can close the bug.
- D3, D4 and D5 are still open from round 1. All are P3.

### HANDOFF

Inputs for next agent:
- [project-whiteboard-shield-report.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-shield-report.md)
- [BoardCanvasView.swift](Sources/OpenBoard/AppKit/BoardCanvasView.swift)
- [BoardPainter.swift](Sources/OpenBoard/AppKit/BoardPainter.swift)

## Round 5: mind map and title bar batch

Verdict: FAILED. OB-WB-12-FE breaks its own contrast rule on strongly themed boards (defect F1). Most of the mind map works, and I could prove it. Eleven cases stay BLOCKED, because I could not drive the app by hand.

This round checks ticket OB-WB-12-FE, the mind map brainstorm. The title bar ticket, OB-WIN-1-FE, has its own report in `documents/features/app-window/title-bar-zoom/shield/`. Both tickets sit together, uncommitted, on `feature/whiteboard-mindmap`.

AGENT PROGRESS — Shield
Round 5, step 2 of 5: gates are green and the probes ran. Next: theme contrast and the unbuilt items.

### How I tested, and why I trust the probe

I built a QA copy with the bundle id `com.igorsyrbu.openboard.shieldqa`. It ran only on stores in `/tmp/obshield`. Mclord's app and his data file were never opened.

Screen control on the QA copy was granted. But both of my first clicks came back as "user interrupt". I took that as Mclord using his screen, so I stopped clicking. Every app check below uses the builder's test tools instead.

A probe is only useful if it can fail. I proved that for the mind map probe in two ways.

1. Its first run had a real FAIL line. The check for a glide right after Return failed (probe defect P1).
2. I flipped one saved flag with the `openboard` command, so Mobile was no longer collapsed. The probe's restart run then printed "FAIL collapsed survives a restart". It also caught 2 overlapping cards.

The probe sends real key events through the window. It clicks the toggle with mouse events, through the same path as a real click. So its checks reach the same code a person would.

I also checked the saved map by hand. I took the places from `openboard board KM` and worked out the layout myself. Every card sat where R-WB-13 puts it. For example, Frontend's band is 145 points tall, so Frontend sits at y 108.

### Round 5 gates

| Gate | Result |
|---|---|
| `cargo test` in `core/` | 122 passed, 0 failed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0, run fresh after touching a source file |
| Build with test tools, scratch folder `/tmp/obshield/build` | 0 warnings |
| FrameMeter, 800 items, 120 Hz screen frames | pan 98.3%, zoom 99.2%, drag 100% kept. Open in 81 ms. |
| Mind map probe, run 1 and the restart run | 44 pass and 1 fail, then 5 pass. The one fail is the probe's own timing (P1). |
| Snapshot harness: brainstorm and Tidy Up | 13 BOARD PASS lines, 0 FAIL |
| Synthetic pinch past 400% and 10% | held at exactly 4.0 and 0.1, no FAIL line |

### Defects

#### F1 (P3, fails AC 28, 32 and 34): line tones drop below 3 to 1 on strong themes

The rule says every curve and underline keeps 3 to 1 on the board in both modes. That holds on the default board. On my measure the lowest was 4.07 to 1.

It fails when a project has a strong theme. The theme tints the board, and a dark tint lowers the contrast of dark lines.

What I did: I gave the probe's project a near-black theme (`#1A237E` and `#000000`), at intensity 100 and grain 100. Then I measured the board in the light shot. Then I tried a white and yellow theme in dark mode.

| Board | Board colour | Tone | Contrast |
|---|---|---|---|
| Light, near-black theme | `#bfbfc0` | yellow and green lines, agent ring `#8a6500` | 2.90 to 1 |
| Light, near-black theme | `#bfbfc0` | peach line `#a8501a` | 2.99 to 1 |
| Dark, white and yellow theme | `#545452` | selection ring `#5ea2ff` | 2.92 to 1 |

Correct looks like this: every line tone, underline and ring clears 3 to 1 on any theme the app allows. The Design Brief flagged this risk and asked Forge to re-measure. The builder said it was not done. One fix is to cap the wash under the board, or darken the light tones on dark washes.

#### F2 (P3, Design Brief): the fold toggle takes no keyboard focus, and Space does nothing

The brief says the toggle gets a focus ring, and Space on a focused toggle folds it. The code has no focusable toggle. A keyboard user can still press ⌘/ or use the Whiteboard menu. VoiceOver can press the toggle too, because it is an accessibility button. So the harm is small, but the brief is not met.

#### F3 (P3, Design Brief): collapse is a fade, not a shrink into the toggle

The brief says hidden cards shrink into the toggle and fade, and grow back out on expand. The code only fades their opacity over 0.2 seconds. The other cards do glide to close the gap. Correct looks like the brief's motion.

#### P1 (P3, test tool): one probe check reads too late

The probe checks for a card glide 400 ms after Return. The glide lasts 200 ms, so on a real screen it has already ended. That check will fail on any fast Mac. It is a fault in `Testing/MindMapProbe.swift`, not in the app. A glide while a card grows did show up in the same run.

### What the builder said was not built or not tested

| Item | My verdict | Evidence |
|---|---|---|
| Keyboard focus on the toggle, Space to fold | Not built. Defect F2. | No focus code for the toggle. |
| Collapse motion | Fade only. Defect F3. | `foldLayer` in `BoardCanvasView.swift` animates opacity only. |
| Reduce Motion paths | BLOCKED | It is a Mac-wide setting. I may not change it without asking Mclord. The code has the jump branches, but reading code is not a pass. |
| Contrast on themed boards | Fails. Defect F1. | Measured on two extreme themes. |
| Board reload after a failed save | BLOCKED | No probe can force a failed save while a card grows. The code calls `dropPendingPlaces` on a failed save. |
| 0.15 second look cross-fade | BLOCKED | Looks change and nothing moves (probe restart run). The fade time is in the code, but I could not time it on screen. |

### Earlier cases I ran again

- Tidy Up (TC-29, TC-30, TC-37): the harness passed all three.
- Arrows: an arrow with an empty shape stayed straight with a head. The Tidy Up shots show it.
- Notes outside a map: a note with no curve kept its 160 by 120 size after typing.
- Zoom limits: the synthetic pinch held exactly at 400% and 10%. A real trackpad is still needed.
- Brainstorm keys (TC-25 to TC-28, TC-36): the harness passed them all.

### Browser Journey QA

N/A. OpenBoard is a native Mac app with no web page. The probes above stand in for the journey.

### Curl

N/A. The app has no HTTP endpoints. I checked the engine through the `openboard` command and its MCP server instead. Both accept "curve" and the collapsed flag, and both refuse bad values.

### Keeping Mclord's data safe

Every store sat under `/tmp/obshield`. The QA copy had its own bundle id, so its settings never touched Mclord's. I checked his data file's date before and after. It still reads 7 December, 20:48. I deleted `/tmp/obshield` at the end.

AGENT PROGRESS — Shield
Round 5, step 4 of 5: the UAT and this report are written. Next: run the checks on both files and hand off.

### COVERAGE SELF-CHALLENGE (round 5)

| Question | Answer |
|---|---|
| Which risk did I test least? | Anything that needs a person at the screen: VoiceOver, pinch, Reduce Motion and typing at 799 items. |
| Why? | Screen control was interrupted, and Reduce Motion is a system setting. |
| What could still break? | A real pinch could still spring past 400%. Reduce Motion could still glide. A failed save could leave cards in the wrong place. |
| What covers it now? | Probes for the main paths, Rust tests for the rules, and code reading for the rest. |
| What is left? | The QA Requirements below. |

## Commands run (round 5)

```text
cd core && cargo test && cargo fmt --check && cargo clippy --all-targets -- -D warnings
OB_SCRATCH=/tmp/obshield/build zsh build-only.sh
APP_STORE=/tmp/obshield/mm.sqlite APP_MINDMAP=/tmp/obshield/shots OpenBoard        # run 1, then again for the restart run
APP_STORE=/tmp/obshield/mm-bad.sqlite APP_MINDMAP=... OpenBoard                    # failure proof
APP_STORE=/tmp/obshield/fm.sqlite APP_SEED=1 APP_FRAMES=1 OpenBoard
APP_STORE=/tmp/obshield/snap.sqlite APP_SEED=1 APP_SNAPSHOT=/tmp/obshield/snaps OpenBoard
APP_ZOOM_PROBE=/tmp/obshield/zoom.txt with "pinch 0.2 40" and "pinch -0.2 60"
openboard board add WEB --items '[{"kind":"arrow",...,"shape":"zigzag"}]'
openboard board edit WEB --items '[{"id":"<arrow>","version":1,"collapsed":true}]'
```

## Results (round 5)

| Area | Result |
|---|---|
| Gates | 122 tests pass. fmt and clippy are clean. The build has 0 warnings. |
| Mind map probe | 49 of 50 checks pass. The one fail is probe defect P1. |
| UAT | 56 pass, 1 fail (TC-13, round 1), 11 blocked. |
| Theme contrast | Fails. Three tones drop to 2.90 to 1 (F1). |
| Frame meter | 98.3%, 99.2% and 100% of frames kept. |

## Tests Executed (round 5)

1. `cargo test` in `core/`: 122 tests. Then the filters `board_map_looks`, `board_branch_tone`, `the_older_curve_is_the_parent`, `curve` and `collapsed`.
2. `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`.
3. Build with test tools into `/tmp/obshield/build`, then count warnings.
4. Mind map probe run 1 on `/tmp/obshield/mm.sqlite`: 45 checks.
5. Mind map probe restart run: 5 checks.
6. Probe failure proof: a copy with Mobile opened by the command, then the restart run.
7. Two theme stores, then the restart run's light and dark shots, then pixel contrast sums.
8. `openboard board add` with shapes curve, zigzag, and a note with a shape.
9. `openboard board edit` with collapsed on a note, then on an arrow.
10. MCP `tools/list`, to check the add and update tools name curve and collapsed.
11. Snapshot harness: brainstorm and Tidy Up, 13 checks.
12. FrameMeter on 800 items.
13. Synthetic pinch past both zoom limits.
14. Two clicks on the QA copy. Both were interrupted.

## QA Requirements (round 5)

1. Build this branch with `./build.sh` and open OpenBoard. Your data is safe: the build only replaces the app.
2. Make a test project. Open its Whiteboard and press ⌘. to start brainstorm mode.
3. Type "Keyhub", press Tab, type "Backend". Press Return, type "Mobile". Press Return, type "Frontend". Press Tab, type "Authentication". Press Esc.
4. Check Keyhub is a yellow note. Backend, Mobile and Frontend should be peach, pink and green pills with white words. Authentication should be plain words on a green line.
5. Click the small circle right of Frontend. Authentication should fade away, and the circle should show 1. Click it again to bring it back.
6. Tab to the circle with the keyboard and press Space. Today nothing happens (F2). Tell Shield if it ever works.
7. Pinch out past 400% and in past 10% with your fingers. The zoom label must never pass either limit, even after you let go.
8. Turn on Reduce Motion in System Settings, Accessibility, Display. Fold and unfold Frontend. Cards should jump, with a short fade and no gliding. Turn it off again.
9. Turn VoiceOver on with ⌘F5. Move to the circle on Frontend. It should say "Collapse Frontend, 1 card". Turn VoiceOver off.
10. Give the project a dark theme at full strength in its theme settings. Look at the yellow and green lines in light mode. They may look faint (F1).
11. Delete Keyhub. The other cards should change look in a short fade, and none should move.
12. Tell Shield what you saw for steps 6 to 11.

## Round 5 completion record

Agent: Shield
Agent mode: Standalone terminal QA (FORGE4 round 5, BATCH4 mind map batch)
Feature: Project Whiteboard, OB-WB-12-FE mind map brainstorm (Mac)
Status: FAILED
Steps completed: 4 of 5
Required skills: shield-qa, targeted-curl, browser-journey-qa, test-db-safety, voice, agent-work-reporting
Progress updates: 8
Progress delivery: live
Current hook: STANDALONE
Next hook: COMPLETE
Next agent: None
Contract result: BLOCKED

### WORK COMPLETED

1. Ran the Rust gates and a clean test-tool build. All green, 0 warnings.
2. Proved the mind map probe can fail, then ran it twice.
3. Checked the saved map's layout by hand against R-WB-13.
4. Measured line contrast on the default board and on two extreme themes.
5. Ran the engine checks through the command and MCP.
6. Re-ran Tidy Up, brainstorm keys, the frame meter and the zoom limits.
7. Filled 36 cases in the UAT, from TC-26 to TC-68.

### SKILLS USED

- shield-qa — PASS — gates, probe proof, defects F1 to F3 and P1, UAT filled
- targeted-curl — PASS — N/A: the Mac app has no HTTP endpoints; the command and MCP were checked instead
- browser-journey-qa — PASS — N/A: native Mac app with no web page; the probes drove the journeys
- test-db-safety — PASS — every store under /tmp/obshield; QA bundle id com.igorsyrbu.openboard.shieldqa; Mclord's data file unchanged
- voice — PASS — voice-check run with --strict on every file I changed
- agent-work-reporting — PASS — two progress blocks this round and this report

### ARTIFACTS CREATED

- none — screenshots and logs sit in the session scratchpad, folder evidence/shield-r5

### ARTIFACTS UPDATED

- [project-whiteboard-shield-report.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-shield-report.md)
- [project-whiteboard-uat.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-uat.md)

### ARTIFACTS REMOVED

- `/tmp/obshield` — the QA build, QA copy and test stores, deleted after the run

### VALIDATION PERFORMED

- 122 Rust tests, fmt and clippy clean, 0 build warnings.
- Mind map probe: 49 of 50 checks passed. The one fail is the probe's timing.
- Theme contrast: three tones fall to 2.90 to 1 on a near-black theme.
- validate-artifact.py and voice-check.py pass on the UAT and this report.

### DECISIONS AND ASSUMPTIONS

- I stopped clicking after two interrupts, as round 4 did.
- I counted probe results as evidence only after proving the probe can fail.
- I rated F1 as P3, because it shows only on very strong themes. It still fails the rule, so the ticket fails.
- I did not change Reduce Motion, because it is Mclord's system setting.

### BLOCKERS OR REMAINING RISKS

- Eleven UAT cases are BLOCKED. They need real clicks, a trackpad, VoiceOver or Reduce Motion.
- The failed-save reload and the 0.15 second fade are untested on screen.
- D3, D4 and D5 from round 1 are still open. All are P3.

### HANDOFF

Inputs for next agent:
- [project-whiteboard-shield-report.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-shield-report.md)
- [project-whiteboard-uat.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-uat.md)
- [BoardCanvasView.swift](Sources/OpenBoard/AppKit/BoardCanvasView.swift)
- [AppModel+Whiteboard.swift](Sources/OpenBoard/AppModel+Whiteboard.swift)

## Round 6: repair round 1 check

Verdict: BLOCKED. The F1, F2, F3 and P1 repairs hold. I found no new defect in OB-WB-12-FE. Eleven cases stay BLOCKED, because screen control stopped on the first click again.

AGENT PROGRESS — Shield
Round 6, step 2 of 5: gates are green, the probes can still fail, and they pass. Next: my own contrast reads from screenshots.

### Round 6 gates

| Gate | Result |
|---|---|
| `cargo test` | 127 pass, 0 fail. Five tests are new, including the `board_tones` tests. |
| `cargo fmt --check` | Clean. |
| `cargo clippy --all-targets -- -D warnings` | Clean, after a touch to force a fresh run. |
| Build with test tools | 0 warnings. |
| Frame meter, 800 items | Pan kept 98.3%, zoom 98.1% and drag 97.8%, at 120 Hz with screen frames. |
| Snapshot harness | 13 BOARD checks pass, 0 fail. |
| Mind map probe | Run 1: 58 of 58 pass. Restart run: 5 of 5 pass. |

### The probe can still fail

I copied a finished run 1 store and set Mobile's collapsed flag to false with sqlite. The restart run then failed two checks and exited 1. One said "Mobile collapsed false". The other found 7 cards off their place. The new F2 and F3 checks cannot be broken without a code change. So I also read their code and watched the focus shot.

### F1: theme contrast, measured by me

The canvas now picks each tone with the engine's `board_tones`. A tone keeps its design colour when it reads on every board colour the theme can make. Otherwise it steps darker in light mode, or lighter in dark mode. It stops once it clears 3 to 1, or 4.5 to 1 for words.

I set the two extreme themes in a store copy myself, at intensity 100 and grain 100. Then I read pixels from the real window shots. Each board figure is the darkest of about a thousand patches away from the map and the dock.

| Board | Darkest board | Weakest drawn line | Design tone that would fail | Tone the app used |
|---|---|---|---|---|
| Near-black theme, light | `#bebebf` | green 3.12, peach 3.20 | yellow and agent `#8a6500` at 2.87, green `#267a3c` at 2.88 | `#825f00` at 3.15 |
| Near-black theme, dark | `#2f2f2f` | 6.55 | none | design tones |
| White and yellow theme, light | `#e3e1cf` | 4.00 | none | design tones |
| White and yellow theme, dark | `#4e4c3c` | 4.28 | selection `#5ea2ff` at 3.02 | `#8bbcff` at 4.00 |

The light near-black board matches my round 5 read, `#bfbfc0`, so this is the same worst case. A drawn line pixel is softened by its edge, so the true tone reads a little higher. Plain words read 6.6 to 1 or more on every board. Default boards keep the exact design colours.

### F2, F3 and P1

- **F2 is fixed.** Tab from Frontend lands on its toggle with a 2-point ring in `#0a5fd1`. The focus shot shows the ring. Space folds and unfolds, and focus stays. Shift-Tab goes back to the card. ⌘/ still works. Focus on a toggle posts a focus change for VoiceOver.
- **F3 is fixed.** A collapse runs 0.2 seconds and shrinks the cards to 5% onto the toggle. An expand grows them back from the same point.
- **Reduce Motion.** The probe turned on the canvas's own Reduce Motion flag. The fold then only fades, over 0.15 seconds. The real system setting is still untested, because it is Mclord's.
- **P1 is fixed.** The probe now looks 60 ms after Return, and it saw the glide. In round 5 the same check failed when it looked at 400 ms.

### The two things the builder flagged

- **Plain items keep fixed inks.** Text items, straight arrows and pen lines do not step on themed boards. AC 28, 32 and 34 cover map curves, plain map cards and their rings only. No AC in this ticket sets a contrast bar for other items, so this breaks none.
- **The 0.35-second board read.** Before that read, the canvas already uses tones worked out from the theme's colours. On all six boards, the measured board fell inside that worked-out set. So the delay leaves no moment with a failing tone.

### Observation, not a defect

- **O6 (P4, wording):** AC 32 and AC 34 name exact colours. On the two extreme boards, the app uses a darker or lighter tone. That keeps 3 to 1. That follows the contrast part of the same ACs. The SRS could say the named colours are the default, stepped only when a board needs it.

### Screen control

Access to the QA copy was granted, and a screenshot worked. The first click came back "user interrupt" again, so I stopped, as the coordinator asked.

### Keeping Mclord's data safe

Every store sat under `/tmp/obshield`. The snapshot harness saved one Settings window frame in the QA copy's own settings. I deleted that domain afterwards. I deleted `/tmp/obshield` at the end. Mclord's data file still reads 7 December, 20:48.

AGENT PROGRESS — Shield
Round 6, step 4 of 5: the UAT and this report are written. Next: run the checks on both files and hand off.

### COVERAGE SELF-CHALLENGE (round 6)

| Question | Answer |
|---|---|
| Which risk did I test least? | A real Tab, Space and pinch from a person, and the system Reduce Motion setting. |
| Why? | Screen control stopped on the first click, and Reduce Motion belongs to Mclord. |
| What could still break? | Focus could behave differently with VoiceOver on. A themed board with a gradient I did not try could sit outside the worked-out colours. |
| What covers it now? | The probes with real key events, the Rust `board_tones` tests, and my pixel reads on the two worst themes. |
| What is left? | The Round 6 QA Requirements below. |

## Commands run (round 6)

```text
cd core && cargo test && cargo fmt --check && cargo clippy --all-targets -- -D warnings
OB_SCRATCH=/tmp/obshield/build zsh build-only.sh
APP_STORE=/tmp/obshield/mm.sqlite APP_MINDMAP=/tmp/obshield/shots OpenBoard        # run 1, then the restart run
sqlite3 tamper.sqlite "update board_item set collapsed=0 where text='Mobile'"      # failure proof
sqlite3 th-navy.sqlite "update project set theme_colors='#1A237E,#000000', theme_intensity=100, theme_grain=100"
sqlite3 th-sun.sqlite "update project set theme_colors='#FFFFFF,#FFEB3B', theme_intensity=100, theme_grain=100"
python3 -I r6contrast.py and r6own.py on the theme shots
APP_STORE=/tmp/obshield/fm.sqlite APP_SEED=1 APP_FRAMES=1 OpenBoard
APP_STORE=/tmp/obshield/sn.sqlite APP_SEED=1 APP_SNAPSHOT=/tmp/obshield/snap OpenBoard
APP_ZOOM_PROBE=/tmp/obshield/zoom.txt with "pinch 0.2 40"
```

## Results (round 6)

| Area | Result |
|---|---|
| Gates | 127 tests pass. fmt and clippy are clean. The build has 0 warnings. |
| Mind map probe | 58 of 58 and 5 of 5 pass. The tampered store fails, as it should. |
| Theme contrast | Passes. The weakest drawn line reads 3.12 to 1 on the worst board. |
| Toggle focus and fold motion | Pass in the probe and the focus shot. |
| UAT | 56 pass, 1 fail (TC-13, round 1, another ticket), 11 blocked. |
| Frame meter | 98.3%, 98.1% and 97.8% of frames kept. |

## Tests Executed (round 6)

1. `cargo test` in `core/`: 127 tests, with fmt and clippy.
2. Build with test tools into `/tmp/obshield/build`, then count warnings.
3. Mind map probe run 1 on a fresh store: 58 checks.
4. Restart run: 5 checks.
5. Failure proof: a store copy with Mobile opened, then the restart run.
6. Two theme stores set by me, then the restart run's light and dark shots.
7. Pixel contrast reads on those four shots and the probe's six theme shots.
8. Snapshot harness: brainstorm and Tidy Up, 13 checks.
9. FrameMeter on 800 items.
10. Synthetic pinch to the 400% limit.
11. One screenshot and one click on the QA copy. The click was interrupted.

## QA Requirements

1. Build this branch with `./build.sh` and open OpenBoard. Your data is safe: the build only replaces the app.
2. Make a test project. Open its Whiteboard and press ⌘. to start brainstorm mode.
3. Type "Keyhub", press Tab, type "Backend". Press Return, type "Mobile". Press Return, type "Frontend". Press Tab, type "Authentication". Press Esc.
4. Click Frontend, then press Tab. A blue ring should circle the small circle right of Frontend. Press Space. Authentication should shrink into the circle. Press Space again to bring it back.
5. Press Shift-Tab. The ring should leave the circle and Frontend should stay chosen.
6. Pinch out past 400% and in past 10% with your fingers. The zoom label must never pass either limit.
7. Turn on Reduce Motion in System Settings, Accessibility, Display. Fold and unfold Frontend. Cards should only fade, with no shrink. Turn it off again.
8. Turn VoiceOver on with ⌘F5. Tab to the circle on Frontend. It should say "Collapse Frontend, 1 card". Turn VoiceOver off.
9. Give the project a near-black theme at full strength and full grain. In light mode, check every line is easy to see.
10. Delete Keyhub. The other cards should change look in a short fade, and none should move.
11. Tell Shield what you saw for steps 4 to 10.

## AGENT COMPLETION REPORT

Agent: Shield
Agent mode: Standalone terminal QA (FORGE4 round 6, BATCH4 mind map batch)
Feature: Project Whiteboard, OB-WB-12-FE mind map brainstorm (Mac)
Status: BLOCKED
Steps completed: 4 of 5
Required skills: shield-qa, targeted-curl, browser-journey-qa, test-db-safety, voice, agent-work-reporting
Progress updates: 10
Progress delivery: live
Current hook: STANDALONE
Next hook: COMPLETE
Next agent: None
Contract result: BLOCKED

### WORK COMPLETED

1. Ran the Rust gates and a clean test-tool build. All green, 0 warnings.
2. Proved the mind map probe can still fail, then ran it twice.
3. Set two extreme themes myself and read contrast from the real shots.
4. Checked toggle focus, Space, Shift-Tab, ⌘/ and the fold motion.
5. Re-ran the frame meter, the snapshot harness and the zoom limit.
6. Updated TC-54, TC-56, TC-58, TC-63 and TC-64 in the UAT.

### SKILLS USED

- shield-qa — PASS — gates, probe proof, F1 to F3 and P1 checked, UAT updated
- targeted-curl — PASS — N/A: the Mac app has no HTTP endpoints; no engine contract changed beyond board_tones, which has Rust tests
- browser-journey-qa — PASS — N/A: native Mac app with no web page; the probes drove the journeys
- test-db-safety — PASS — every store under /tmp/obshield; QA bundle id com.igorsyrbu.openboard.shieldqa; Mclord's data file unchanged
- voice — PASS — voice-check run with --strict on every file I changed
- agent-work-reporting — PASS — two progress blocks this round and this report

### ARTIFACTS CREATED

- none — screenshots and logs sit in the session scratchpad, folder evidence/shield-r6

### ARTIFACTS UPDATED

- [project-whiteboard-shield-report.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-shield-report.md)
- [project-whiteboard-uat.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-uat.md)

### ARTIFACTS REMOVED

- `/tmp/obshield` — the QA build, QA copy and test stores, deleted after the run

### VALIDATION PERFORMED

- 127 Rust tests, fmt and clippy clean, 0 build warnings.
- Mind map probe: 63 of 63 checks passed, and the tampered store failed.
- Theme contrast: the weakest drawn line reads 3.12 to 1 on the worst board.
- validate-artifact.py and voice-check.py pass on the UAT and this report.

### DECISIONS AND ASSUMPTIONS

- Fixed inks on plain items break no AC in this ticket, so I did not raise them.
- I counted the stepped ring tones as meeting AC 34, because they keep its contrast bar.
- I stopped clicking after the interrupt, as the coordinator asked.
- I did not change Reduce Motion, because it is Mclord's system setting.

### BLOCKERS OR REMAINING RISKS

- Eleven UAT cases are BLOCKED. They need real clicks, a trackpad, VoiceOver or Reduce Motion.
- D3, D4 and D5 from round 1 are still open. All are P3.

### HANDOFF

Inputs for next agent:
- [project-whiteboard-shield-report.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-shield-report.md)
- [project-whiteboard-uat.md](documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-uat.md)
- [BoardCanvasView.swift](Sources/OpenBoard/AppKit/BoardCanvasView.swift)
- [AppModel+Whiteboard.swift](Sources/OpenBoard/AppModel+Whiteboard.swift)
