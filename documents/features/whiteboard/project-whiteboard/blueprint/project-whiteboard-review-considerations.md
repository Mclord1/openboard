ARTIFACT
--------
Type: Review Considerations
Feature: Project Whiteboard
Spec ID: OB-WB-001
Module: Whiteboard
Produced by: Flash (SPEC4, standalone)
Execution mode: standalone
Input artifacts: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md, documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-uat.md, documents/features/whiteboard/project-whiteboard/pixel/project-whiteboard-design-brief.md, documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-architecture.md, documents/features/product-journeys/plan-a-project-on-the-whiteboard.md, SRS ticket OB-WB-12-FE of 08/12/2026, Mclord's answers to Q9 to Q11 and his collapse request on 08/12/2026, Mclord's card look decision of 08/12/2026 (option B, SRS R-WB-16)
Status: READY
Next gate: Mclord approval (approve: yes)
Evidence: core/src/db.rs, core/src/store.rs, core/src/agent.rs, core/src/transfer.rs, Sources/OpenBoard/AppModel.swift, Sources/OpenBoard/ContentView.swift, core/src/whiteboard.rs, Sources/OpenBoard/AppKit/BoardCanvasView.swift
Scope: full-stack (Rust engine, agent command, Mac app)
Related docs: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md, documents/features/whiteboard/project-whiteboard/shield/project-whiteboard-uat.md

REQUIRED SKILLS USED
--------------------
- voice — PASS — voice-check.py run on this file, 0 blocking findings
- context-node-gate — N/A (standalone SPEC4, no Jax context tree: read documents/PROJECT_MAP.md and the code files under Evidence)
- review-considerations — PASS — items: 39 (COR/SEC/PERF/SCAL), statuses: ⬜ ⚠️ N/A

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone (no RunState run id); write authorization: standalone write on branch feature/project-docs; input artifacts checked: SRS, UAT, Design Brief; template contract: templates/REVIEW-CONSIDERATIONS-TEMPLATE.md + skills/review-considerations.md; required output: Review Considerations at blueprint/project-whiteboard-review-considerations.md; forbidden output: implementation or verification records written before the build
EXIT: PASS — run: standalone; output checked: blueprint/project-whiteboard-review-considerations.md; ownership boundaries: intent records only; every item has planned verification: PASS; voice check: PASS (0 blocking findings); DA entry: N/A in standalone; DA exit: N/A in standalone; next-stage eligibility: Mclord approval

---

## 1. Code Review

### COR-001 — Every rule edge has a defined result
- **Consideration:** Each number and name in R-WB-01 to R-WB-08 has a tested result at its edge.
- **Why it matters:** Most spec gaps sit at the edges, like a width of 23 or a title of 81 characters.
- **Expected implementation behavior:** One check function per rule, used by every writer.
- **Planned verification:** Rust tests for each edge in UAT TC-19, plus the 4,000 character case in TC-07.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-002 — No silent save failures in the app
- **Consideration:** The app often calls the engine with `try?`, which throws the error away.
- **Why it matters:** A lost save would look fine on screen but be gone after a restart.
- **Expected implementation behavior:** Every board save shows the OB-WB-6-FE message on failure and puts the item back.
- **Planned verification:** Search the new Swift files for `try?` on writes. Force a failure with a read-only /tmp store.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-003 — Rules live in the engine, not in Swift
- **Consideration:** The app, the command, MCP and import all pass through the same engine checks.
- **Why it matters:** A rule kept only in Swift lets an agent write bad data.
- **Expected implementation behavior:** Swift only limits typing for comfort. The engine refuses bad values.
- **Planned verification:** Send each bad value in TC-19 through the command, not the app.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-004 — New code sits in its own files
- **Consideration:** The fork must keep pulling Igor's updates.
- **Why it matters:** Edits spread across Igor's files cause merge clashes on every upstream pull.
- **Expected implementation behavior:** Engine code in its own file. Swift in new Whiteboard files. Small hooks in shared files.
- **Planned verification:** `git diff --stat develop` shows small changes to Igor's files.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-005 — One check shared by all writers
- **Consideration:** Store, agent tools and import must not each write their own copy of the rules.
- **Why it matters:** Copies drift apart, and one door ends up looser than the others.
- **Expected implementation behavior:** One check function, called from all three.
- **Planned verification:** Code read of the call sites, plus `cargo clippy` clean.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-006 — Tests for every acceptance criterion
- **Consideration:** Each BE acceptance criterion has a Rust test on a /tmp store.
- **Why it matters:** The repo counts a change as done only when `cargo test` passes.
- **Expected implementation behavior:** Tests for storage, version clash, batches, agent tools and export.
- **Planned verification:** `cd core && cargo test`, record the pass count.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-007 — Upgrading the data file stays safe
- **Consideration:** Upgrades are a numbered list in `core/src/db.rs`. Igor may add his own step 9 later.
- **Why it matters:** Two different step 9s would leave some files half upgraded, or refused.
- **Expected implementation behavior:** Follow the Architecture Plan's guard for upstream step numbers. Import must still read version 8 files.
- **Planned verification:** Test that opens a version 8 store, then TC-22. Check upstream `MIGRATIONS` before every merge.
- **Intent owner:** Lens P1
- **Status:** ⚠️
- **Evidence:** core/src/db.rs lines 13-22 and 50-55 show the numbered list and the newer-file refusal.

### COR-008 — A brainstorm note and its curve save together
- **Consideration:** Return and Tab each add a note and a curve in one step.
- **Why it matters:** A saved arrow with no note, or a note with a lost arrow, breaks the idea map.
- **Expected implementation behavior:** One add call with temporary names, all or none (OB-WB-9-FE AC 5).
- **Planned verification:** UAT TC-27, TC-28, TC-39 and TC-50, plus a Rust test of an add with a ref that fails half way.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-009 — The new map rules live in the engine, with tests
- **Consideration:** OB-WB-12-FE adds seven rules. They are the arrow shapes, the collapsed check, the parent lookup, the branch colour and the layout. The card looks and branch tones came on 08/12/2026.
- **Why it matters:** The project rule puts rules in `core/` with a test. Swift has no test target, so a rule left there goes untested.
- **Expected implementation behavior:** `check`, `board_map_parents`, `board_branch_color` and `board_map_layout` in `core/src/whiteboard.rs`. Swift only passes sizes, flags and colours in. It measures words, draws, and glides cards.
- **Planned verification:** The new Rust tests in the Architecture Plan's Testing Plan. `cd core && cargo test` passes.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-010 — Parent lookup moves into the engine
- **Consideration:** Mclord moved the parent lookup into the Rust core on 08/12/2026. The older curve wins when two end on one card (SRS Q9).
- **Why it matters:** A wrong parent puts a new card in the wrong column, with the wrong colour.
- **Expected implementation behavior:** `board_map_parents` in `core/src/whiteboard.rs`. It skips straight arrows and picks the curve with the lowest stack place. No parent logic stays in Swift.
- **Planned verification:** Rust tests `the_older_curve_is_the_parent` and `straight_arrows_make_no_parent`. UAT TC-59 and TC-48 on the built app.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-011 — Retest the brainstorm cases whose expected results changed
- **Consideration:** UAT TC-26 and TC-27 passed in round 1 against the old rule.
- **Why it matters:** An old pass says nothing about the new curves and gaps.
- **Expected implementation behavior:** Both cases went back to Not Tested on 08/12/2026, with new expected results.
- **Planned verification:** Shield reruns TC-26, TC-27 and TC-38 to TC-68 after the build. Six of them changed again on 08/12/2026 for the map layout. They are TC-38, 39, 41, 43, 47 and 48. Eight changed for the card looks. They are TC-38 to TC-41, TC-43, TC-45, TC-46 and TC-53.
- **Intent owner:** Shield
- **Status:** ⬜

### COR-012 — The collapsed flag is saved safely
- **Consideration:** Collapse needs a new saved field on each note (R-WB-15).
- **Why it matters:** A bad upgrade could lose boards. A loose check would let agents collapse arrows.
- **Expected implementation behavior:** A `collapsed` column added by upgrade step 2, under the `fork_schema` counter. `check` allows it on notes only. Export and import carry it, with a default of false.
- **Planned verification:** Rust tests `step_two_adds_collapsed_to_an_old_board`, `only_notes_can_be_collapsed` and `collapsed_cards_round_trip`. UAT TC-55 and TC-60.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-013 — Moved places save with their cause, and the app never fights an agent
- **Consideration:** Auto layout moves many cards after one change.
- **Why it matters:** Saving moves alone could leave half a map moved. Laying out on every reload would rewrite an agent's work.
- **Expected implementation behavior:** Moved places save in the same `update_board_items` call as the words, size or collapse change. The app lays out only after the person's own change.
- **Planned verification:** UAT TC-52 and TC-60. A clash test with the command during typing shows the saved places after reload.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-014 — Collapse works without a mouse
- **Consideration:** Every action needs a menu item and a shortcut, by repo rule.
- **Why it matters:** A toggle you can only click leaves out keyboard and VoiceOver users.
- **Expected implementation behavior:** Collapse Branch or Expand Branch in the Whiteboard menu on ⌘/. The toggle's VoiceOver label reads "Collapse Frontend, 1 card" or "Expand Frontend, 1 hidden card".
- **Planned verification:** UAT TC-56 with VoiceOver on.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-015 — The card look rule and its colours live in the engine
- **Consideration:** Mclord chose the MindMeister look on 08/12/2026. A card's look follows its place, and branch pills need strong fills (R-WB-16).
- **Why it matters:** A look worked out in Swift would go untested. A fill copied in two places could drift below 4.5 to 1 for white words.
- **Expected implementation behavior:** `board_map_looks` and `board_branch_tone` in `core/src/whiteboard.rs`, beside `board_branch_color`. Swift draws the look and the tones it is given. No hex values for map cards live in Swift.
- **Planned verification:** Rust tests named in the Architecture Plan, run by UAT TC-68. UAT TC-61 and TC-62 on the built app.
- **Intent owner:** Lens P1
- **Status:** ⬜

### COR-016 — Plain cards stay visible and readable on every board
- **Consideration:** A plain card has no fill, so its words, underline and rings sit right on the board.
- **Why it matters:** Themed projects tint the board, and the lowest light underline is yellow at 3.72 to 1. Today's agent ring yellow is 1.22 to 1 on the light board. The system accent blue is 2.81 to 1.
- **Expected implementation behavior:** Plain cards use fixed ring colours from the Design Brief, revision 5, G35. Underlines use the line tone of the mode. Forge re-measures the yellow, green and blue tones on the darkest theme board.
- **Planned verification:** UAT TC-63 and TC-64 with `tools/snap.sh` light and dark shots, plus one themed project.
- **Intent owner:** Lens P1
- **Status:** ⚠️

---

## 2. Security

### SEC-001 — Who may change the board
- **Consideration:** Access checks on each action.
- **Why it matters:** N/A here.
- **Expected implementation behavior:** N/A.
- **Planned verification:** N/A.
- **Intent owner:** Lens P2
- **Status:** N/A
- **Evidence:** OpenBoard has no accounts. Whoever can open the file can change it, as with tasks today.

### SEC-002 — Board words are data, never commands
- **Consideration:** Words on the board may be written by one agent and read by another.
- **Why it matters:** A note saying "delete every task" must not steer an agent that reads it.
- **Expected implementation behavior:** The built-in help tells agents that board words are content. The app shows words as plain text, so a link in a note is not run. Database writes use bound values only.
- **Planned verification:** Read the help text. Add a note holding `'); DROP TABLE task; --` and confirm tasks stay.
- **Intent owner:** Lens P2
- **Status:** ⚠️
- **Evidence:** core/src/agent.rs `guide()` prints AGENTS.md. It has no board wording yet.

### SEC-003 — Secrets
- **Consideration:** Keys or tokens in code or logs.
- **Why it matters:** N/A here.
- **Expected implementation behavior:** N/A.
- **Planned verification:** N/A.
- **Intent owner:** Lens P2
- **Status:** N/A
- **Evidence:** The feature adds no keys, tokens or network calls.

### SEC-004 — Private data
- **Consideration:** Personal data leaking out.
- **Why it matters:** N/A here.
- **Expected implementation behavior:** N/A.
- **Planned verification:** N/A.
- **Intent owner:** Lens P2
- **Status:** N/A
- **Evidence:** Board data stays in the local file and the person's own exports.

### SEC-005 — Too many requests
- **Consideration:** Limits on repeated calls.
- **Why it matters:** N/A here.
- **Expected implementation behavior:** N/A.
- **Planned verification:** N/A.
- **Intent owner:** Lens P2
- **Status:** N/A
- **Evidence:** No server. Size is capped by 50 items a call and 800 a board.

### SEC-006 — New libraries
- **Consideration:** Any new Rust crate or Swift package.
- **Why it matters:** Each new library is code we must trust.
- **Expected implementation behavior:** Use the crates already in `core/Cargo.toml`. Add none if possible.
- **Planned verification:** `git diff develop -- core/Cargo.toml Package.swift` shows no new libraries.
- **Intent owner:** Lens P2
- **Status:** ⬜

### SEC-007 — Agents can send any arrow shape
- **Consideration:** An agent can now send a shape on an arrow.
- **Why it matters:** A loose check would let odd values into the file and break drawing.
- **Expected implementation behavior:** Arrows take only an empty shape or "curve". Anything else is refused with a plain message and nothing saves. No other security change is material.
- **Planned verification:** The Rust test `arrows_take_no_shape_or_a_curve` and UAT TC-49 cover it.
- **Intent owner:** Lens P2
- **Status:** ⬜

---

## 3. Performance

### PERF-001 — One read per board
- **Consideration:** Loading a board must not run one query per item.
- **Why it matters:** 800 items would mean 800 queries on every reload.
- **Expected implementation behavior:** One query returns every item of the project.
- **Planned verification:** Code read of the board read path.
- **Intent owner:** Lens P3
- **Status:** ⬜

### PERF-002 — Index on project and stack order
- **Consideration:** The board read filters by project and sorts by stack order.
- **Why it matters:** Without an index, each read scans every board in the file.
- **Expected implementation behavior:** An index on project id and stack order.
- **Planned verification:** `EXPLAIN QUERY PLAN` on the read shows the index.
- **Intent owner:** Lens P3
- **Status:** ⬜

### PERF-003 — Bounded boards
- **Consideration:** A board read returns at most 800 items.
- **Why it matters:** An unbounded board would slow every reload.
- **Expected implementation behavior:** The 800 limit (R-WB-05) holds for every writer and for import.
- **Planned verification:** TC-24 and the import test with 801 items.
- **Intent owner:** Lens P3
- **Status:** ⬜

### PERF-004 — Reload only when needed
- **Consideration:** The app checks the file once a second.
- **Why it matters:** Reading the board on every tick wastes power.
- **Expected implementation behavior:** Read the board only when the file changed and the Whiteboard tab is open.
- **Planned verification:** Log reads during a quiet minute: zero reads expected.
- **Intent owner:** Lens P3
- **Status:** ⬜

### PERF-005 — Save on let go, not on every move
- **Consideration:** Dragging fires many small moves each second.
- **Why it matters:** A write per move would flood the file and the agents' reads.
- **Expected implementation behavior:** One save when the mouse is let go.
- **Planned verification:** Count writes for one drag: exactly one.
- **Intent owner:** Lens P3
- **Status:** ⬜

### PERF-006 — An 800 item board opens fast
- **Consideration:** Drawing cost grows with items and pen points.
- **Why it matters:** A slow tab feels broken.
- **Expected implementation behavior:** Open in under one second on an M1 Mac.
- **Planned verification:** TC-24 timing, plus `tools/stress.sh` for memory growth.
- **Intent owner:** Lens P3
- **Status:** ⬜

### PERF-007 — Smooth drawing at 120 frames a second
- **Consideration:** Pinch, pan and drag must keep up with the screen on an 800 item board (OB-WB-10-FE AC 8).
- **Why it matters:** Stutter is the first thing that makes a board feel cheap, next to FigJam.
- **Expected implementation behavior:** Each item is a Core Animation layer inside an AppKit scroll view. A pan or zoom moves one layer on the graphics chip, with no repainting. Below 25% zoom, items draw as plain blocks. Forge builds this first and measures it before other screen work.
- **Planned verification:** Instruments frame timing in UAT TC-33. At least 95% of frames on time.
- **Intent owner:** Lens P3
- **Status:** ⚠️
- **Evidence:** Nothing is built. The Architecture Plan dropped the single SwiftUI Canvas, because it redraws all 800 items on every pan frame. The fallbacks, in order, are fewer shadows, coarser pen lines, then Metal.

### PERF-008 — Cards resize on every key press
- **Consideration:** A brainstorm card measures its words and resizes while the person types (R-WB-11). Each size change also runs the map layout.
- **Why it matters:** Measuring all cards, or saving on each key, would make typing lag.
- **Expected implementation behavior:** Measure only the card being typed in. Run the layout only when its size changes. Glide only the cards that moved. Save words, size and places once, when typing ends.
- **Planned verification:** Type 4,000 characters into a card on the 800 item seed board. Typing keeps up, and the card's version goes up by one. UAT TC-42 checks version 2.
- **Intent owner:** Lens P3
- **Status:** ⬜

### PERF-009 — Curves cost more to draw than straight lines
- **Consideration:** A map can hold up to 400 curves, since each card needs one.
- **Why it matters:** Curves redraw during drags, like arrows (OB-WB-10-FE AC 7).
- **Expected implementation behavior:** Each curve is one path with two control points. Hit tests stroke it 8 points wide. None material beyond PERF-007.
- **Planned verification:** Add curves to the 800 item seed board, then rerun the frame checks in UAT TC-33.
- **Intent owner:** Lens P3
- **Status:** ⬜

---

## 4. Scalability

### SCAL-001 — Many servers
- **Consideration:** Running more than one copy behind a load balancer.
- **Why it matters:** N/A here.
- **Expected implementation behavior:** N/A.
- **Planned verification:** N/A.
- **Intent owner:** Lens P3
- **Status:** N/A
- **Evidence:** A local app with one data file.

### SCAL-002 — Two writers at once
- **Consideration:** The app and an agent can change the same item at the same moment.
- **Why it matters:** Without a check, the later write wipes out the other with no warning.
- **Expected implementation behavior:** A save only goes through if the stored version still matches (R-WB-06).
- **Planned verification:** Rust test with two store handles on one /tmp file. Then TC-17 in the app.
- **Intent owner:** Lens P3
- **Status:** ⬜

### SCAL-003 — Sending the same add twice
- **Consideration:** Adds carry no version, so a repeated add makes two copies.
- **Why it matters:** An agent that retries after a timeout could double its notes.
- **Expected implementation behavior:** Accepted for version 1. The help text tells agents to read the board before retrying.
- **Planned verification:** Read the help text. Note the copies in TC-16 if the call is sent twice.
- **Intent owner:** Lens P3
- **Status:** ⚠️
- **Evidence:** SRS OB-WB-3-BE edge case 1 records this choice.

### SCAL-004 — Growth of the board table
- **Consideration:** Every project can hold a board.
- **Why it matters:** The table grows with projects.
- **Expected implementation behavior:** 800 items a board. Deleting a project removes its items.
- **Planned verification:** OB-WB-1-BE test for cascade delete.
- **Intent owner:** Lens P3
- **Status:** ⬜

### SCAL-005 — Queues
- **Consideration:** Work waiting in a queue.
- **Why it matters:** N/A here.
- **Expected implementation behavior:** N/A.
- **Planned verification:** N/A.
- **Intent owner:** Lens P3
- **Status:** N/A
- **Evidence:** No queues. Writers wait up to 5 seconds for each other (`busy_timeout` in core/src/db.rs line 46).

### SCAL-006 — Outside services
- **Consideration:** Limits of services we call.
- **Why it matters:** N/A here.
- **Expected implementation behavior:** N/A.
- **Planned verification:** N/A.
- **Intent owner:** Lens P3
- **Status:** N/A
- **Evidence:** The feature calls no outside service.

### SCAL-007 — The map layout on a full board
- **Consideration:** The map layout places every card in a map after each change.
- **Why it matters:** A slow layout would make typing lag on a big map.
- **Expected implementation behavior:** Each card is placed once and each curve read once. At 800 cards that is a few thousand sums, so none material. Loops in the curves stop safely.
- **Planned verification:** Rust tests `a_layout_past_the_edge_is_refused` and `a_curve_loop_is_left_in_place`. The Numeric Oracles in the Architecture Plan show the cost.
- **Intent owner:** Lens P3
- **Status:** ⬜

---

## Summary

SPEC4 completeness check: NEEDS DECISION / EVIDENCE.
- Sources checked: `core/src/db.rs`, `core/src/error.rs`, `core/src/agent.rs` and `core/src/transfer.rs`. Also `AppCommands.swift` line 84, `Presentation.swift` lines 36-42 and `SpacePager.swift`.
- Corrected in the SRS: rules R-WB-01, R-WB-03, R-WB-04 and R-WB-05. Four tickets changed: the first, second, fourth and fifth.
- Corrected elsewhere: UAT TC-13 and the Product Journey's downstream effect.
- Design Brief side notes all map to the Architecture Plan. After a clash or a removal, the app reads the board again. So the engine can return less.
- Second check, after brainstorm, look and Tidy Up. Design Brief gaps G12 to G21 went into tickets 5, 9, 10 and 11. So did plan decisions D4 to D6. Four UAT cases changed: TC-01, TC-25, TC-31 and TC-34. TC-36 and TC-37 are new.
- The new side notes all map to the plan. The note and arrow go in one add call. Tidy Up saves in one batch, then glides.
- Third check, on 08/12/2026, for OB-WB-12-FE (mind-map brainstorm). It added COR-009 to COR-011, SEC-007, PERF-008, PERF-009 and SCAL-007. COR-008 now covers curves.
- Fourth check, on 08/12/2026, for Mclord's answers. Q9 to Q11 are decided. COR-010 moved into the engine and is no longer at risk. Added COR-012 to COR-014 for collapse and auto layout. SCAL-007 and PERF-008 now cover the layout.
- Fifth check, on 08/12/2026, for Mclord's card look choice, option B. Added COR-015 for the look rule in the engine. Added COR-016 for plain card contrast, marked at risk. COR-009 now counts seven rules.
- Remaining gaps: SRS questions Q1 to Q8, Q12 and Q13 wait for Mclord. Design Brief G8 and G10 now sit under Q6. No case is Met yet, because nothing is built.

| Dimension | ✅ Addressed | ⚠️ At risk | ⬜ Not addressed | N/A | Total |
|---|---|---|---|---|---|
| Code Review | 0 | 2 | 14 | 0 | 16 |
| Security | 0 | 1 | 2 | 4 | 7 |
| Performance | 0 | 1 | 8 | 0 | 9 |
| Scalability | 0 | 1 | 3 | 3 | 7 |
| **Total** | 0 | 5 | 27 | 7 | 39 |

**Outstanding risks:** COR-007 (an upstream step 9 clash), COR-016 (plain cards on themed boards and the faint agent yellow), PERF-007 (smooth drawing at 800 items), SEC-002 (board words read by agents), SCAL-003 (repeated adds make copies).
**Outcome:** NEEDS WORK — nothing is built yet, so every item waits for its check.

---

## Changelog

| Date | Change |
|---|---|
| 07/12/2026 | First draft for SPEC4. |
| 07/12/2026 | SPEC4 completeness check recorded in the Summary. |
| 07/12/2026 | Second completeness check, and PERF-007 updated with the drawing decision. |
| 08/12/2026 | Added OB-WB-12-FE concerns: COR-009 to COR-011, SEC-007, PERF-008, PERF-009 and SCAL-007. COR-008 now covers curves. Summary counts updated. |
| 08/12/2026 | Mclord's answers. COR-010 now puts the parent lookup in the engine. Added COR-012 to COR-014 for the collapsed flag, saving moved places, and keyboard collapse. SCAL-007 and PERF-008 now cover the map layout. Summary counts updated. |
| 08/12/2026 | Mclord chose the MindMeister card look, option B. Added COR-015 for the look rule and branch tones in the engine, and COR-016 for plain card contrast. COR-009 now counts seven rules. Summary counts updated. |
