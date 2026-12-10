ARTIFACT
--------
Type: Design Brief
Feature: Project Whiteboard
Spec ID: OB-WB-001
Produced by: Pixel
Execution mode: standalone
Input artifacts: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md (11 tickets, rules R-WB-01 to R-WB-09), documents/features/product-journeys/plan-a-project-on-the-whiteboard.md, documents/PROJECT_MAP.md
Status: PENDING APPROVAL
Next gate: Mclord approval of the SPEC4 bundle (approve: yes)
Evidence: Sources/OpenBoard/ProjectView.swift, Sources/OpenBoard/SidebarView.swift, Sources/OpenBoard/AppCommands.swift, Sources/OpenBoard/AppModel.swift, Sources/OpenBoard/Theme.swift, Sources/OpenBoard/SpaceTheme.swift, Sources/OpenBoard/SpacePager.swift, Sources/OpenBoard/ContentView.swift, Sources/OpenBoard/AppKit/PlainTextField.swift, tools/snap.sh screenshot set in /tmp/OpenBoard-shots/, preview canvas https://claude.ai/artifact/HmyN5vbkVbhwpR9DncnMx2

REQUIRED SKILLS USED
--------------------
- agent-work-reporting — PASS — milestones reported in the hand-back to Flash
- voice — PASS — voice-check.py run on this file, 0 blocking findings
- context-node-gate — PASS — mode: fallback, nodes read: documents/PROJECT_MAP.md, CLAUDE.md, AGENTS.md
- standalone-agent-mode — PASS — mode: standalone, current hook: STANDALONE, output: this brief only
- ux-precheck — PASS — checks complete: 7/7, evidence rows: 7
- ux-planning — PASS — personas: 3, journey screens: 6, edge cases: 14
- ux-psychology — PASS — 8/8 questions answered; principles applied: 8
- visual-research — PASS — references cited: 5
- pixel-art-direction — N/A — standard design ambition
- visual-concepting — N/A — standard design ambition
- motion-direction — N/A — standard design ambition; motion timings sit in LAYOUT RECOMMENDATION
- impeccable — PASS — craft-floor read; dominant: canvas; type ratio: 18:11; contrast: #1d1c21 on #dad6df = 11.82:1
- accessibility-check — PASS — 200 pairs checked, 0 FAIL, 0 UNKNOWN; worst 5.24:1. Focus, semantics, type, colour and targets all PASS
- copy-check — PASS — 14 findings, 0 unresolved; concept ban list from "A quiet surface fills the window, and one small floating dock carries every control."; register and voice checked via impeccable/clarify
- design-brief — PASS — saved: pixel/project-whiteboard-design-brief.md
- visual-grounding — PASS — grounded seven artboards from the Board tab baseline at 1500 × 900
- design (Claude Code) — PASS — rendered seven artboards on a Claude Design canvas

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone SPEC4 revision 2 (no Jax run id); write authorization: standalone write to pixel/ on branch feature/project-docs, no code edits; input artifacts checked: SRS OB-WB-001 with tickets 9 to 11, Product Journey JRN-001, PROJECT_MAP.md; required skills loaded: 13/13; template contract: templates/DESIGN-BRIEF-TEMPLATE.md + skills/design-brief.md; required output: Design Brief at pixel/project-whiteboard-design-brief.md; forbidden output: SRS, Architecture, QA or Build output, code changes, commits; DA entry: N/A in standalone
EXIT: PASS — run: standalone; output checked: pixel/project-whiteboard-design-brief.md; template sections checked: validate-artifact.py run; required-skill evidence checked: 13/13; ownership checked: PASS; voice check: PASS; DA exit: N/A in standalone; next-stage eligibility: Mclord approval with the SPEC4 bundle
VISUAL_PREVIEW: PASS — Claude Design rendered OpenBoard Project Whiteboard preview from Sources/OpenBoard/ProjectView.swift Board tab; grounding: VISUAL GROUNDING complete; baseline: /private/tmp/claude-502/s/453474435443/scratchpad/baseline/kanban-light-1500.png at 1500 × 900; fidelity check: PASS; artifact: https://claude.ai/artifact/HmyN5vbkVbhwpR9DncnMx2

PIXEL DESIGN BRIEF
==================

Feature: Project Whiteboard | Spec ID: OB-WB-001
Date: 07/12/2026 (revision 2)
Status: PENDING APPROVAL
Design ambition: standard
UI impact: YES - adds a fifth project tab, a canvas, a floating toolbar, brainstorm mode and Tidy Up

This brief covers the Mac screens only. It follows the SRS and changes none of its rules.
Revision 2 follows the SRS change to a floating toolbar (Ticket 10, criterion 1).
That reverses the first draft, which put the tools in the project header.
Some screens still need a rule the SRS does not give. Each one is a numbered gap, G1 to G21.

PRE-CHECK EVIDENCE
------------------
1. Screens read: Sources/OpenBoard/ProjectView.swift lines 1-110 hold the tabs and header. Sources/OpenBoard/SidebarView.swift lines 160-260 hold the tab rows. Sources/OpenBoard/AppCommands.swift lines 1-150 hold menus and keys. Sources/OpenBoard/Theme.swift lines 260-380 hold glass buttons. Sources/OpenBoard/SpaceTheme.swift holds the theme colours.
2. Deprecated frontend checked: none found. This is not a NIPOST project.
3. API contracts loaded: not available. The SRS says documents/features/whiteboard/project-whiteboard/project-whiteboard-api-contract.md is written during the BE build. Screens map to SRS field names for now.
4. Sibling screens checked: Sources/OpenBoard/ProjectView.swift Board tab. Its header, glass buttons and theme wash are reused.
5. UX pattern research: infinite canvas whiteboard. FigJam floats its tools in a dock at the bottom of the board: https://help.figma.com/hc/en-us/articles/1500004362321
6. Visual inspiration research: MindMeister uses Tab for a joined idea and Return for the next one. https://support.mindmeister.com/hc/en-us/articles/207447409 | FigJam Tidy up lines up chosen items. https://help.figma.com/hc/en-us/articles/360040450133
7. Stock pattern refused: a left tool rail, its own top bar, a corner zoom box and a minimap.
   Replaced by: one small dock at the bottom, with zoom kept in the project header.

STOCK PATTERN REJECTION
-----------------------
Stock pattern: Whiteboard app skeleton with a floating left tool rail, its own top bar, a bottom-right zoom box and a minimap.
Replaced by: One small floating dock at the bottom centre holds the tools, colour and Brainstorm. Zoom stays in the project header with the other tab actions. There is no minimap and no second top bar.
Design concept: A quiet surface fills the window, and one small floating dock carries every control.
Dominant section: The canvas. It fills 1232px by 835px of a 1500px by 900px window, and all of it in brainstorm mode.

Why: FigJam people expect the dock at the bottom, and Mclord chose it after comparing.
Keeping zoom in the header means the dock holds only what makes things.

ACCESSIBILITY CHECK
-------------------
Artboards checked: Main.dc.html, Dark.dc.html, Brainstorm.dc.html, TidyBefore.dc.html, TidyAfter.dc.html, Empty.dc.html, LoadFailed.dc.html at 1500 × 900
Contrast: 200 pairs - 200 PASS, 0 FAIL, 0 UNKNOWN | Worst: 5.24:1 - #f2f2f5 on #6a5c96 (chosen sidebar row, dark)
Unresolved: none. Page titles that are only for screen readers now have a painted background.
Non-text: the tool highlight is #0a5fd1 light and #2b72d6 dark, so its white icon reads at 5.88:1 and 4.69:1.
Snap guide: #c2185b on light reads at 4.1:1, and #ff4fa3 on dark reads at 3.61:1.
Dot grid: 1.46:1 light and 1.6:1 dark. It is decoration only, so it may stay faint.
Focus states: PASS - every button gets a 2px accent ring with a 2px gap | Control semantics: PASS - the dock is a toolbar of real buttons with aria-pressed
Type size floor: PASS - smallest 11px. Only sidebar group names use it, as today.
Colour not sole signal: PASS - a chosen tool gets a filled thumb. A chosen swatch gets a ring. A chosen item gets handles.
Tap targets: PASS - smallest 22px colour swatches, each with a 30px hit area. Dock buttons are 36px.

COPY CHECK
----------
Design concept (ban list source): "A quiet surface fills the window, and one small floating dock carries every control."
Mechanical findings: 14 - em-dash 0, parallel-clauses 0, clipped-cadence 0, action-label 14, concept-leak 0
Fixed: page titles lost the word "floating". "Done brainstorming" became "Leave brainstorm", which starts with a verb.
Accepted with reason: "100%" is a zoom reading, not a command. Its spoken name is "Choose a zoom level".
Accepted with reason: "Brainstorm", "Leave brainstorm" and "Tidy Up" each start with a verb. The checker's word list lacks them.
Register (clarify): PASS | Sounds like a person: PASS - the dock hints read as short spoken lines

ILLUSTRATIVE CONTENT
--------------------
- Project "Personal Website" and its sidebar items come from the app's own sample data in the baseline.
- "Call Sam Smith about the launch" comes from SRS seed case 2.
- Every other note, section title and arrow label on the canvas is made up for the preview.
- The brainstorm notes ("Ask readers what they want" and the rest) and the seven Tidy Up notes are made up too.

UX PLAN
-------
User Goal: Get ideas out fast, arrange them, and keep them in step with what an agent adds.
Primary User: One person who owns the data file and lets Claude use the openboard command.
Mental Model: People know FigJam's bottom dock and MindMeister's Tab and Return keys. The board matches both on purpose.

Personas:
- Rushed: Ada has ten minutes before a call. She presses ⌘-period and types twelve ideas without touching the mouse.
- New: Tunde has never used a whiteboard. He sees the empty board and needs to find the tools.
- Agent user: Mclord asks Claude to lay out a plan. He watches notes appear, then tidies them.
What this means: the keyboard path must never stop for the mouse. The empty board must point at the dock. Tidy Up must be one key away.

Multi-Screen Journey:
  Sidebar or ⌘5 → open the board → the canvas shows its items, or the hint
  Canvas → add and arrange → pick a tool in the dock, then click, type and drag
  Brainstorm → type ideas fast → press ⌘-period, then use Return and Tab
  Tidy Up → line notes up → choose notes and press ⌃⌥T to get a saved grid
  Canvas with agent → watch changes → new items show within 2 seconds, with a ring
  Clash or error → understand and redo → read the banner just above the dock

Behavior Edge Cases:
  1. Person double-clicks fast with the Note tool. Only one note is added (SRS 6 edge 2).
  2. Person presses Delete while typing. One letter is deleted, not the note (SRS 6 edge 4).
  3. Agent removes the note being typed in. Typing ends and the banner says so.
  4. Person drags a note while an agent moves it. The drag ends, the save clashes, and the newest version shows.
  5. Person presses Return twice in brainstorm. The second note is empty, so it goes away when typing ends.
  6. The spot below is taken in brainstorm. The note moves down until it finds a free spot (R-WB-09).
  7. Board has 799 items and the person presses Tab. Nothing is added, and the full-board banner shows.
  8. Person presses ⌃1 to ⌃9 in brainstorm. Brainstorm ends first, then the project changes.
  9. A dragged note sits near two guides. The closer one wins (SRS 10 edge 1).
  10. Person holds ⌘ while dragging. No guides show and nothing snaps.
  11. Person chooses one note and a section, then Tidy Up. Only one item can move, so Tidy Up is greyed out.
  12. An agent moves a chosen note during the Tidy Up glide. The save clashes and every note glides back.
  13. Board is at 10% zoom with 800 items. Notes draw as plain blocks, and the dots are gone.
  14. Reduce Motion is on. New items appear at once, and Tidy Up jumps instead of gliding.

UX States Required:
  Whiteboard canvas:
    - Empty: a whiteboard icon and the hint in the middle, with the dock below (see G12 for the wording).
    - Loading: the dotted canvas and the dock show at once with no spinner. Items appear when read.
    - Error: a centred card says "The whiteboard couldn't be opened. Your other work is safe." with Try Again. The dock hides.
    - Success: items draw in stack order. Place and zoom come back as the person left them.
  Brainstorm mode:
    - Empty: with no note chosen, a new note opens in the middle of the view with a caret.
    - Loading: none. Each note saves when typing moves on.
    - Error: "Your change couldn't be saved. Try again." The words stay on screen.
    - Success: the next note grows in below or to the right. The view glides to keep it in sight.
  Tidy Up:
    - Empty: with fewer than two movable items, the button and menu item are greyed out.
    - Loading: the glide itself, 0.3 seconds.
    - Error: a clash shows the clash banner, and the items glide back.
    - Success: the grid stays. No message, because the grid is the proof.
  Live change from an agent:
    - Empty: nothing changes on screen.
    - Loading: none. The once-a-second check is silent.
    - Error: "This item was just changed somewhere else. It now shows the newest version."
    - Success: the changed item shows a yellow ring for two seconds (G8).

PSYCHOLOGY PASS
---------------
1. Goal: Get ideas out of the head quickly, then put them in order.
2. Notice first: the notes. They are the only strong colour, and the dock is small and pale.
3. Decision asked: which tool to use. Seven tools sit in one dock, with Select as the default.
4. Must remember: nothing. In brainstorm, the dock shows the three keys and what each one does.
5. System carries: each new note's spot and colour. It also works out the Tidy Up grid and snap lines.
6. Hesitation: "Will Tidy Up wreck my layout?" It only touches chosen items, and sections and arrows stay put.
7. After acting: the new note grows in under the caret. The view glides so it never leaves the screen.
8. Recovery: Esc ends typing, and ⌘-period leaves brainstorm. An empty new note removes itself. Version 1 has no undo (SRS Q1).
Principles applied: Jakob's law - the dock and Tab and Return keys match FigJam and MindMeister. Fitts's law - the colour bar opens above the chosen item. Gestalt grouping - Tidy Up spaces items 24 points apart. Goal-gradient - each Return makes the next idea one key away. Tesler's law - the app finds free spots, not the person. Control and autonomy - agent changes get a ring. Context over navigation - Tidy Up sits on the selection bar. Peak-end - the grid glides into place.
Ethics: PASS - no dark patterns. Nothing nudges, rushes or hides a cost.

VISUAL DIRECTION
----------------
Tone: Calm and light, like FigJam with OpenBoard's own theme colours. The notes bring the colour.
Key visual references:
  - FigJam - a small dock at the bottom, rounded notes, soft shadows - https://help.figma.com/hc/en-us/articles/1500004362321
  - MindMeister - Tab adds a joined idea, Return adds the next one - https://support.mindmeister.com/hc/en-us/articles/207447409
  - FigJam - Tidy up lines up chosen items in a grid - https://help.figma.com/hc/en-us/articles/360040450133
  - Apple HIG - motion and Reduce Motion - https://developer.apple.com/design/human-interface-guidelines/motion
  - OpenBoard Board tab - the real baseline - /private/tmp/claude-502/s/453474435443/scratchpad/baseline/kanban-light-1500.png
Layout density: spacious. The canvas is open space. The dock is 5 points of padding around 36-point buttons.
Typography priority: note words at 14px lead. Section titles are 13px bold. A text item can be 18px or larger.
Color role: note fills from R-WB-03, the same in light and dark. Blue marks what is chosen. Yellow marks an agent change. Pink marks a snap guide. The dots take the project's theme colour.

VISUAL GROUNDING
----------------
Target: new surface - closest sibling: Sources/OpenBoard/ProjectView.swift Board tab
Surface: desktop at 1500 × 900
Baseline: /private/tmp/claude-502/s/453474435443/scratchpad/baseline/kanban-light-1500.png at 1500 × 900 - Board tab, light mode, Personal Website project, taken by tools/snap.sh; the dark pair is kanban-dark-1500.png
Baseline role: closest sibling - Claude Design reference
Shell: Sources/OpenBoard/SidebarView.swift and ContentView.swift - sidebar rows "Overview", "Board", "Modules", "Labels" then "Pinned", "Modules", "Labels" groups; the new "Whiteboard" row is fifth and active; brainstorm hides the sidebar and header
Layout facts: window width 1500px; sidebar column 258px; content panel starts at 259px with an 8px inset and 12px corner radius; header region 48px high with 20px side padding; canvas region 1232px by 835px; dock 20px above the bottom edge, centred
Tokens: Sources/OpenBoard/SpaceTheme.swift and Theme.swift - measured light sidebar #b2a0e6, header #e1dee9, canvas wash #dad6df, divider #c9c6d0; dark sidebar #54467e, header #37363d, canvas #3e3b42, divider #4b494f; tool highlight #0a5fd1 light and #2b72d6 dark; note radius 12px; dock radius 15px
Typography: font family SF Pro (system); project title 15px/20px weight 600; breadcrumb 13px/16px weight 400; sidebar rows 13px/16px weight 400; note words 14px/19px weight 500; dock labels 13px/16px weight 600
Components: Theme.swift GlassCapsule and glassButton(circle:) for zoom; GlassTabs accent thumb for the chosen tool; SidebarRow for the new tab row; ProjectTitle breadcrumb unchanged
Content facts: "Personal Website", "Overview", "Board", "Modules", "Labels", "Contact page copy", "WEB-10" observed in baseline kanban-light-1500.png; "This board is full. It holds at most 800 items." from project-whiteboard-srs.md; board items are illustrative
Preserve: traffic lights, sidebar width and rows, project title and chevron, panel corners, header height and divider
Change only: the breadcrumb tab name, the zoom controls on the right of the header, the fifth sidebar row, the canvas and the dock
States: light board with a chosen note and the clash banner; dark board with a note snapping; brainstorm mid-flow; Tidy Up before and after; empty board; could-not-open card

Fidelity: the light board was rendered at 1500 × 900 and laid beside the baseline. The shell matches it.
Two things still differ. The real sidebar has a gradient, and the real glass uses Liquid Glass. The preview uses flat colours of the same value, as tools/snap.sh does.

LAYOUT RECOMMENDATION
---------------------
Sidebar tab row
- Purpose: open the board from the place people already switch tabs.
- Data shown: the label "Whiteboard" and an icon, from a new ProjectTab case. No engine data.
- Component pattern: SidebarRow, fifth after Labels. The SF Symbol "scribble.variable" fits.
- UX states: chosen row sits on the pill, like the other four.
- Notes: also in the View menu and the ⌘K palette as "Go to Whiteboard" with ⌘5.

Header tab actions
- Purpose: hold the zoom controls, like other tabs hold their actions.
- Data shown: the zoom percent, from the screen's own state.
- Component pattern: a glass capsule with minus, the percent and plus, then a Zoom to Fit circle (⇧⌘0, SRS Q4).
- UX states: the percent opens a menu with 50%, 100%, 200% and Zoom to Fit.
- Notes: the header holds nothing else now. The tools moved to the dock.

Floating dock
- Purpose: hold every tool that makes something, close to the work.
- Data shown: the chosen tool and the colour for new items. No engine data.
- Component pattern: one glass panel at the bottom centre, 20 points above the edge. It has 15-point corners, 5 points of padding and a soft shadow.
- Contents, left to right: seven 36-point tool buttons, then a colour button. Last comes a Brainstorm button with a light bulb icon. Thin dividers sit between the groups.
- Tools: Select, Note, Shape, Text, Section, Pen and Arrow. The chosen one sits on the accent thumb.
- UX states: always shown on the board. Hidden on the could-not-open card. While an item is dragged under it, it fades to 40% so the item stays visible.
- Notes: each button has a tooltip with its name and key, such as "Note (N)". The dock never moves (G13).

Canvas
- Purpose: show and edit the board. It is the dominant region.
- Data shown: every item from list_board (SRS 1 AC 3).
- Component pattern: the canvas wash with a 24-point dot grid. Dots are 2.6 points wide.
- Dot colour: the project's first theme colour, at 34% in light and 30% in dark (G21).
- Dot fade: full from 35% zoom, fading to none at 25% (SRS 10 AC 2).
- UX states: empty hint, quiet load, error card and items.
- Notes: the project swipe only listens in the sidebar (SpacePager.swift line 120), so two-finger panning never clashes with it.

Items
- Notes: 12-point corners, 14-point padding, 14px words in #1d1c21 on every fill.
- Note shadow, light: 0 1 2 at 10% black, plus 0 6 16 at 10% black.
- Note shadow, dark: 0 1 2 at 40% black, plus 0 8 20 at 35% black.
- Shapes: 1.5-point outline in ink. Boxes use 16-point corners. Diamonds keep their words level.
- Text: no box. Ink colour, 18px bold by default.
- Sections: 16-point corners, a 1-point border at 3.24:1, and the title inside at the top left.
- Arrows: 1.8-point line with an open head. Labels sit in a small pill at the middle.
- Pen lines: 2.4 points, round ends, in the chosen ink.
- Below 20% zoom: notes draw as plain coloured blocks without words (SRS 10 edge 3).

Selection bar
- Purpose: change the chosen items in place.
- Data shown: the colour of the chosen items.
- Component pattern: a glass bar 12 points above the selection, with seven 22-point swatches.
- With two or more movable items chosen, a "Tidy Up" button joins the bar after a divider.
- UX states: the chosen swatch has an accent ring. The bar moves below the selection when there is no room above.

Snap guides
- Purpose: show that a dragged item lines up with another.
- Component pattern: a 1-point dashed line through both items' shared edge or centre.
- Colour: #c2185b on light, #ff4fa3 on dark.
- Behaviour: the guide shows within 6 points and the item jumps onto it. It fades 0.1 seconds after the drop. Holding ⌘ turns it off.

Brainstorm mode
- Purpose: type ideas one after another with no mouse.
- Enter: ⌘-period or the Brainstorm button. The sidebar slides left, and the header slides up, over 0.25 seconds.
- What stays: the canvas, the traffic lights and the dock. The board point in the middle of the view stays put, so nothing jumps.
- The dock shrinks: tools hide, because the mouse breaks the flow. It shows the colour button and three key hints, then a Leave brainstorm button.
- Key hints read: "Return adds a note below", "Tab adds a joined note to the right" and "Esc stops typing".
- New notes: Return puts one 24 points below. Tab puts one 64 points to the right, with an arrow (R-WB-09).
- Glide: when a new note would land within 96 points of an edge or the dock, the view glides 0.25 seconds to show it.
- Leave: Esc ends typing, then Esc again, ⌘-period or the button leaves. The sidebar and header slide back.

Tidy Up
- Purpose: line up a messy pile of chosen items.
- Entry points: the Tidy Up button on the selection bar, a Whiteboard menu item, the right-click menu, and ⌃⌥T.
- Why ⌃⌥T: it is free in this app. FigJam and Figma use it for the same action. ⌥⌘T is Show Toolbar in many Mac apps.
- Motion: items glide together over 0.3 seconds. Arrows follow every frame. A failed save glides them back.
- Layout: reading order, columns equal to the square root of the count rounded up, 24 points apart (SRS 11).

Motion timings (SRS 10 says these come from this brief)
- New item: grows from 92% to full size and fades in, over 0.15 seconds, easing out.
- Pinch: follows the fingers, centred on the pointer. Past 10% or 400% it springs back over 0.2 seconds.
- ⌘+ and ⌘−: step through 10, 25, 50, 75, 100, 150, 200, 300 and 400%, over 0.2 seconds.
- Pan: uses the Mac's own trackpad momentum, so it glides and slows like any scroll view.
- Agent ring: shows for 2 seconds, and fades out over the last 0.5.
- Reduce Motion: no grow-in, no app glides, no slides. Brainstorm chrome cross-fades over 0.15 seconds. Tidy Up jumps into place, and snapping still works.

Messages
- Purpose: say what happened when a save fails or clashes.
- Component pattern: a pill banner centred 84 points above the bottom, just over the dock.
- UX states: one at a time. A newer one replaces the older (SRS Q7).

Project delete warning
- The text becomes "Its lanes, labels, modules, tasks and whiteboard are deleted too. You can't undo this." (SRS Note 2).

CROSS-FEATURE JOURNEY CONTEXT
-----------------------------
Product Journey: JRN-001, documents/features/product-journeys/plan-a-project-on-the-whiteboard.md
Entry context: The person has a project open in the sidebar. They may already have tasks on the Board tab.
Upstream state received: the project id, and the board items with versions from the engine.
Downstream handoff: saved items go to the data file, and from there to export and the daily backup.
Continuity rules: the tab name "Whiteboard" is the same in the sidebar, breadcrumb, menu and palette. ⌘1 to ⌘5 follow the sidebar order.
Fresh-eyes risk: a new user may not find brainstorm mode. The dock's Brainstorm button has a label, not just an icon.
Relationship sources: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md, documents/features/product-journeys/plan-a-project-on-the-whiteboard.md

SIDE NOTES (brief-required items not yet built)
-----------------------------------------------
These are things the screens need from the engine. Blueprint's plan should be checked against them.

Missing endpoint: list_board item shape (OB-WB-1-BE)
  Required by: OB-WB-5-FE AC 3 and OB-WB-7-FE AC 1
  Page section: Canvas and Items
  Expected fields:
    - id, kind, x, y, width, height, text, title or label, colour, version
    - shape_kind - box, rounded, circle or diamond
    - from_id and to_id - the two ends of an arrow
    - points - the pen line as whole-number pairs
    - stack - the place in the stacking order
  Component: Items on the canvas
  - Blueprint must design this endpoint to return the fields above.
  - Forge must match this response shape exactly.

Missing endpoint: change results return the saved items (OB-WB-2-BE)
  Required by: OB-WB-6-FE AC 3 and OB-WB-8-FE AC 4
  Page section: Canvas and Messages
  Expected fields:
    - items - each saved item with its new version
    - removed_ids - the items and joined arrows that a remove took away
    - on a clash, the whole stored item. Then the screen can redraw it at once.
    - error code - the wb_ code string, so the screen picks the right message
  Component: Banner and item redraw
  - Blueprint must design this endpoint to return the fields above.
  - Forge must match this response shape exactly.

Missing endpoint: add a note and its arrow in one call (OB-WB-2-BE, used by OB-WB-9-FE)
  Required by: OB-WB-9-FE AC 5 (Tab saves a note and arrow together)
  Page section: Brainstorm mode
  Expected fields:
    - temp names - the arrow names the new note by a short name in the same call
    - name map - the reply maps each short name to its real id. Then the next Tab can join from it.
    - count check - a note plus an arrow needs two free places, so 799 items refuse the whole call
  Component: The next note in a brainstorm chain
  - Blueprint must design this endpoint to return the fields above.
  - Forge must match this response shape exactly.

Missing endpoint: Tidy Up as one batch move (OB-WB-2-BE, used by OB-WB-11-FE)
  Required by: OB-WB-11-FE AC 5 (all items save together, or none)
  Page section: Tidy Up
  Expected fields:
    - moves - item id, version seen, new x and new y, for every item
    - on a clash, which item clashed and the stored places of all of them
    - range check - a grid past the edge limit is refused with wb_out_of_range
  Component: The glide into the grid, and the glide back on failure
  - Blueprint must design this endpoint to return the fields above.
  - Forge must match this response shape exactly.

Missing endpoint: who made the last change (optional, see G8)
  Required by: OB-WB-8-FE user story "so that I know what it did"
  Page section: Canvas, agent ring
  Expected fields:
    - changed_by - "app" or "agent"
  Component: an optional label such as "Added by an agent" next to the ring
  - Blueprint must design this endpoint to return the fields above.
  - Forge must match this response shape exactly.

Also for Blueprint:
- Decide when a brainstorm note is first saved. SRS 9 AC 8 implies a save at creation. Saving when typing moves on would mean fewer writes.
- Free spots, snapping and the Tidy Up grid are worked out on screen. The engine only checks the rules.
- The dot tint reads the project's theme colours, which the app already has.

OPEN QUESTIONS FOR JAX
----------------------
Standalone run, so these go to Mclord with the bundle. None of them block the BE tickets.

Gaps from the first draft, with where they stand now:
G1. ⌘0 is already Home. Now SRS Q4. Recommend: ⇧⌘0 for Zoom to Fit.
G2. The tools need shortcuts. Now part of SRS Q6. Recommend: V, N, S, T, F, P and A. They work only when the canvas has focus and no one is typing.
G3. Shapes need a kind picker. Now part of SRS Q6. Recommend: the Shape tool adds a rounded box. The selection bar offers the other three kinds.
G4. Each kind needs fill or ink. Settled in R-WB-03. Recommend defaults: yellow notes, white shapes and sections, ink for the rest.
G5. New items need a size. Now part of SRS Q6. Recommend: note 160 by 120, shape 200 by 96, section 480 by 320. Text grows with its words.
G6. Messages need a place and a time. Now SRS Q7. Recommend: the banner sits just above the dock for six seconds, or until closed.
G7. Delete can remove many items with no undo. Now part of SRS Q6. Recommend: ask first above five items, and name the count.
G8. Agent changes need a way to show. Still open. Recommend: a two-second yellow ring on items another writer changed.
G9. Place and zoom may need to last after a restart. Now SRS Q8. Recommend: keep them, per project.
G10. The character count needs a start point. Still open. Recommend: from 3,800 characters.
G11. The board needs to work without a mouse. Now part of SRS Q6. Recommend: Tab moves through items, arrow keys nudge.

New gaps in revision 2:
G12. The SRS hint says "Pick a tool above", but the dock now sits below the board.
    Recommend: change it to "Pick a tool below, then click to add it." The preview shows this wording.
G13. The SRS does not say where the floating dock sits or whether it moves.
    Recommend: fixed at the bottom centre, 20 points up. It fades to 40% while an item is dragged under it.
G14. The SRS moves the tools but does not say where zoom goes.
    Recommend: keep zoom in the project header. In brainstorm, zoom works by pinch and ⌘+ and ⌘− only.
G15. Brainstorm says what happens with no note chosen, but not with one.
    Recommend: typing starts at the end of the chosen note's words.
G16. The SRS keeps the dock in brainstorm but does not say what it shows.
    Recommend: hide the tools and show the colour, three key hints and Leave brainstorm.
G17. ⌘-period is the Mac's own Cancel key in sheets and text fields (PlainTextField.swift line 100).
    Recommend: keep ⌘-period as the SRS says, as a menu item, so it wins over the text field. Test it while typing in a note.
G18. Tab makes a joined note in brainstorm, but G11 also uses Tab to move between items.
    Recommend: Tab makes a note only while typing in brainstorm. Everywhere else it moves between items.
G19. Tidy Up needs a shortcut, and ⌥⌘T clashes with Show Toolbar in many Mac apps.
    Recommend: ⌃⌥T, which is free here and matches FigJam and Figma. Also offer the selection bar button, a menu item and the right-click menu.
G20. Reduce Motion says the view must not glide. The SRS does not say if that covers trackpad momentum.
    Recommend: keep the Mac's own momentum, which the person causes. Stop only the glides the app starts.
G21. The dot tint follows the theme, but a project with no theme colours is not covered.
    Recommend: use the project colour, as SpaceTheme.swift already does. With Increase Contrast on, make the dots twice as dark.

## Changelog

| Date | Change |
|---|---|
| 07/12/2026 | First draft for SPEC4, with a grounded preview canvas and gaps G1 to G11. |
| 07/12/2026 | Revision 2: tools moved to a floating dock (SRS 10 AC 1). Added brainstorm mode, Tidy Up on ⌃⌥T, the motion timings and snap guides. Canvas has seven artboards now. Gaps G12 to G21 added, and G1 to G11 marked where the SRS took them up. |
