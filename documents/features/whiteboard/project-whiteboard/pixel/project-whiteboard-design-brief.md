ARTIFACT
--------
Type: Design Brief
Feature: Project Whiteboard
Spec ID: OB-WB-001
Produced by: Pixel
Execution mode: standalone
Input artifacts: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md (11 tickets, rules R-WB-01 to R-WB-09), documents/features/product-journeys/plan-a-project-on-the-whiteboard.md, documents/PROJECT_MAP.md, Mclord's brainstorm change request of 08/12/2026 (MindMeister feel, items A to F), Mclord's seven decisions of 08/12/2026 on G22 to G28 and his MindMeister picture, Mclord's card look decision of 08/12/2026 (option B, the MindMeister look)
Status: PENDING APPROVAL
Next gate: Mclord approval of revision 5 with the SPEC4 bundle (approve: yes)
Evidence: Sources/OpenBoard/ProjectView.swift, Sources/OpenBoard/SidebarView.swift, Sources/OpenBoard/AppCommands.swift, Sources/OpenBoard/AppModel.swift, Sources/OpenBoard/Theme.swift, Sources/OpenBoard/SpaceTheme.swift, Sources/OpenBoard/SpacePager.swift, Sources/OpenBoard/ContentView.swift, Sources/OpenBoard/AppKit/PlainTextField.swift, Sources/OpenBoard/WhiteboardView.swift, Sources/OpenBoard/AppModel+Whiteboard.swift, tools/snap.sh screenshot set in /tmp/OpenBoard-shots/, preview canvas https://claude.ai/artifact/HmyN5vbkVbhwpR9DncnMx2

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
- accessibility-check — PASS — 200 pairs checked, 0 FAIL, 0 UNKNOWN; worst 5.24:1. Focus, semantics, type, colour and targets all PASS. Revision 3: 44 more pairs, 0 FAIL, 0 UNKNOWN; worst line 3.31:1. Revision 4: 38 more pairs, 0 FAIL, 0 UNKNOWN. Worst line 3.31:1, worst count 4.74:1. Revision 5: 47 more pairs, 0 FAIL, 0 UNKNOWN. Worst white words on a pill 5.33:1, worst line or underline 3.72:1
- copy-check — PASS — 14 findings, 0 unresolved; concept ban list from "A quiet surface fills the window, and one small floating dock carries every control."; register and voice checked via impeccable/clarify. Revision 3 hints: 1 finding, accepted with reason. Revision 4 toggle copy: 4 findings, accepted with reason. Revision 5 adds no screen words: 0 findings on the card look artboards
- design-brief — PASS — saved: pixel/project-whiteboard-design-brief.md
- visual-grounding — PASS — grounded seven artboards from the Board tab baseline at 1500 × 900. Revisions 3, 4 and 5 add no artboard, at Mclord's request
- design (Claude Code) — PASS — rendered seven artboards on a Claude Design canvas

CONTRACT CHECK
--------------
ENTRY: PASS — run: standalone SPEC4 revision 4 (no Jax run id); write authorization: standalone write to pixel/ on branch feature/whiteboard, no code edits; input artifacts checked: SRS OB-WB-001 with tickets 9 to 11, Product Journey JRN-001, PROJECT_MAP.md; required skills loaded: 13/13; template contract: templates/DESIGN-BRIEF-TEMPLATE.md + skills/design-brief.md; required output: Design Brief at pixel/project-whiteboard-design-brief.md; forbidden output: SRS, Architecture, QA or Build output, code changes, commits; DA entry: N/A in standalone
EXIT: PASS — run: standalone; output checked: pixel/project-whiteboard-design-brief.md; template sections checked: validate-artifact.py run; required-skill evidence checked: 13/13; ownership checked: PASS; voice check: PASS; DA exit: N/A in standalone; next-stage eligibility: Mclord approval with the SPEC4 bundle
Revision 3 note: no new preview. Mclord asked for the design in the docs first. The canvas still shows revision 2.
Revision 4 note: the visual preview is skipped again, at Mclord's request. The canvas still shows revision 2.
Revision 5 note: the visual preview is skipped this round. Mclord saw a chat drawing of both card looks and picked option B. The canvas still shows revision 2.
VISUAL_PREVIEW: PASS — Claude Design rendered OpenBoard Project Whiteboard preview from Sources/OpenBoard/ProjectView.swift Board tab; grounding: VISUAL GROUNDING complete; baseline: /private/tmp/claude-502/s/453474435443/scratchpad/baseline/kanban-light-1500.png at 1500 × 900; fidelity check: PASS; artifact: https://claude.ai/artifact/HmyN5vbkVbhwpR9DncnMx2

PIXEL DESIGN BRIEF
==================

Feature: Project Whiteboard | Spec ID: OB-WB-001
Date: 08/12/2026 (revision 5)
Status: PENDING APPROVAL
Design ambition: standard
UI impact: YES - adds a fifth project tab, a canvas, a floating toolbar, brainstorm mode and Tidy Up

This brief covers the Mac screens only. It follows the SRS and changes none of its rules.
Revision 2 follows the SRS change to a floating toolbar (Ticket 10, criterion 1).
That reverses the first draft, which put the tools in the project header.
Revision 3 makes brainstorm feel like MindMeister, at Mclord's request.
It adds curved lines, cards that fit their words, branch colours and a new Return key.
It also fixes zoom so it stops hard at 10% and 400%.
Revision 3 has no new preview. Mclord asked for the design in the docs first.
Revision 4 closes gaps G22 to G28 with Mclord's decisions of 08/12/2026.
It adds auto layout, a collapse toggle on each parent card, and dark mode line shades.
Revision 4 skips the visual preview again, at Mclord's request.
Revision 5 makes Mclord's choice of 08/12/2026: map cards take the MindMeister look, option B.
The centre card keeps its note fill. Its children become strong pills, and deeper cards become underlined words.
Revision 5 skips the visual preview too. Mclord saw a chat drawing of both looks and picked B.
Some screens still need a rule the SRS does not give. Each one is a numbered gap, G1 to G38.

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
8. Revision 3 research: Mclord compared our brainstorm with MindMeister. Its cards fit their words, and curved lines join them.
   MindMeister also colours each main branch. Return adds a sister idea, and Tab adds a child idea.
9. Revision 4 research: Mclord shared a MindMeister picture. Each parent has a small round toggle at its right edge.
   Child lines fan out from that toggle. Main branches are filled pills with white words. Deeper ideas are plain words.
10. Revision 5 research: in that picture, each plain idea sits on a thin line in its branch colour.
   The curve from its parent flows into that line, and the toggle sits at the line's far end.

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

Revision 3 check: two scratch artboards, BrainstormLight.dc.html and BrainstormDark.dc.html.
They hold the brainstorm colours only, as test input for the script. They are not a preview.
Contrast: 44 pairs - 44 PASS, 0 FAIL, 0 UNKNOWN.
Card words: #1d1c21 on all seven fills. The worst is purple #dcccff at 11.39:1.
The fills are the same in light and dark, so these ratios hold in both.
Branch lines, light, on the default wash #dad6df: worst green #2b8343 at 3.31:1. Lines need 3:1.
Branch lines, dark, on the default wash #3e3b42: worst blue #74abff at 4.72:1.
Dock hints: #55525c on #f7f6f9 is 7.1:1 light. #b8b5bf on #2c2b30 is 6.95:1 dark.
Caution: themed projects tint the wash. A light line must still clear 3:1 on the darkest theme wash.
Colour not sole signal: PASS - the line itself shows who is joined. Branch colour only groups ideas.
Type size floor: FLAG - the key caps "Return", "Tab" and "Esc" are 11px today. We recommend 12px instead (G27).
Focus and semantics: these do not change. Cards keep the note's spoken name and add who they join (G26).

Revision 4 check: two new scratch artboards, Rev4Light.dc.html and Rev4Dark.dc.html.
They hold the line, ring and toggle count colours only, as script input. They are not a preview.
Contrast: 38 pairs - 38 PASS, 0 FAIL, 0 UNKNOWN.
Light lines and rings, on #dad6df: yellow 3.72, peach 3.83, pink 4.69.
Then green 3.31, blue 4.06 and purple 4.32.
Dark lines and rings, on #3e3b42: yellow 7.93, peach 6.05, pink 5.17.
Then green 5.94, blue 4.72 and purple 4.93.
Centre card ring: #55525c on light is 5.34:1. #b8b5bf on dark is 5.45:1.
Toggle count, light: white on the six line tones. The worst is green #2b8343 at 4.74:1.
Toggle count, dark: #1d1c21 on the six dark tones. The worst is blue #74abff at 7.27:1.
Option B pills (point 5): white words on the light tones, worst 4.74:1. They pass, but only just.
Type size floor: PASS - the count is 12px semibold. The key caps now use 12px too (G27).
Targets: PASS - the toggle draws at 12 points but takes clicks over 28 by 28 points.
Focus: PASS - the toggle gets the same 2-point accent ring with a 2-point gap.
Semantics: PASS - the toggle is a real button with a spoken name and an expanded state.
Colour not sole signal: PASS - a collapsed toggle shows a number, and an open one is hollow.

Revision 5 check: two new scratch artboards, Rev5Light.dc.html and Rev5Dark.dc.html.
They hold the card look colours only, as script input. They are not a preview.
Each line or ring colour is set as 24px text. So the script holds it to the 3:1 rule.
Contrast: 47 pairs - 47 PASS, 0 FAIL, 0 UNKNOWN. Script self-test: 10 of 10.
White pill words, light and dark: yellow 5.33, peach 5.49, pink 6.71.
Then green 5.34, blue 5.82, purple 6.18 and the white card's grey 7.64.
Green fill moves from #2b8343 to #267a3c. That lifts the worst pill from 4.74:1 to 5.33:1.
Plain words: #1d1c21 on #dad6df is 11.82:1. #ecebef on #3e3b42 is 9.27:1.
Light underlines, on #dad6df: yellow 3.72, peach 3.83 and pink 4.69.
Then green 3.73, blue 4.06 and purple 4.32.
Dark underlines, on #3e3b42: yellow 7.93, peach 6.05 and pink 5.17.
Then green 5.94, blue 4.72 and purple 4.93.
Plain card selection ring: #0a5fd1 on light is 4.11:1. #5ea2ff on dark is 4.24:1.
Agent ring on every item: #8a6500 on light is 3.72:1. #ffd63b on dark is 7.82:1.
Toggle count, light: white on the strong fills. The worst is now yellow at 5.33:1.
Finding: today's agent ring yellow #f2bd00 reads 1.22:1 on the light board (G35).
Finding: the system accent blue reads 2.81:1 on the light board, so it can't mark a plain card (G35).
Pill edge in dark mode: 1.64:1 to 2.06:1 on the board. The words name the card, so the edge carries no meaning.
Type size floor: PASS - card words stay 14px. The count stays 12px semibold.
Focus: PASS - keyboard focus chooses the card, so the selection ring shows it.
Colour not sole signal: PASS - the look follows the card's place, and the curve shows who is joined.

COPY CHECK
----------
Design concept (ban list source): "A quiet surface fills the window, and one small floating dock carries every control."
Mechanical findings: 14 - em-dash 0, parallel-clauses 0, clipped-cadence 0, action-label 14, concept-leak 0
Fixed: page titles lost the word "floating". "Done brainstorming" became "Leave brainstorm", which starts with a verb.
Accepted with reason: "100%" is a zoom reading, not a command. Its spoken name is "Choose a zoom level".
Accepted with reason: "Brainstorm", "Leave brainstorm" and "Tidy Up" each start with a verb. The checker's word list lacks them.
Register (clarify): PASS | Sounds like a person: PASS - the dock hints read as short spoken lines

Revision 3 copy: the four new dock hints and "Leave brainstorm", run through copy-check.py.
Mechanical findings: 1 - action-label 1, every other check 0.
Accepted with reason: "Leave brainstorm" starts with a verb, as in revision 2.
Mclord's sample hint was too long for the dock. "Joined to the same parent" is now the spoken name only.
Register (clarify): PASS | Sounds like a person: PASS - each hint is a key, then what it does

Revision 4 copy: the toggle names and tooltips, run through copy-check.py with this brief's concept.
Mechanical findings: 4 - action-label 4, every other check 0.
Accepted with reason: the toggle shows a circle or a number, not words.
Its spoken name starts with a verb, such as "Collapse Frontend, 1 card".
Brainstorm copy now says "card" everywhere. The dock tool keeps the name "Note".
Register (clarify): PASS | Sounds like a person: PASS - "Expand Frontend, 1 hidden card" reads aloud as plain speech

Revision 5 copy: the card looks add no screen words and no spoken names.
Plain cards keep the card's spoken name from G26. VoiceOver never calls one a text item.
The script copy-check.py ran on Rev5Light.dc.html and Rev5Dark.dc.html with this brief's concept: 0 findings.
Register (clarify): PASS | Sounds like a person: PASS - nothing new to read aloud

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
  Brainstorm → type ideas fast → press ⌘-period, then use Tab and Return
  Tidy Up → line notes up → choose notes and press ⌃⌥T to get a saved grid
  Canvas with agent → watch changes → new items show within 2 seconds, with a ring
  Clash or error → understand and redo → read the banner just above the dock

Behavior Edge Cases:
  1. Person double-clicks fast with the Note tool. Only one note is added (SRS 6 edge 2).
  2. Person presses Delete while typing. One letter is deleted, not the note (SRS 6 edge 4).
  3. Agent removes the note being typed in. Typing ends and the banner says so.
  4. Person drags a note while an agent moves it. The drag ends, the save clashes, and the newest version shows.
  5. Person presses Return twice in brainstorm. The second card is empty, so it and its line go away.
  6. The spot below the lowest sister card is taken. The new card moves down until it finds a free spot.
  7. Board has 799 items and the person presses Tab. Nothing is added, and the full-board banner shows.
  8. Person presses ⌃1 to ⌃9 in brainstorm. Brainstorm ends first, then the project changes.
  9. A dragged note sits near two guides. The closer one wins (SRS 10 edge 1).
  10. Person holds ⌘ while dragging. No guides show and nothing snaps.
  11. Person chooses one note and a section, then Tidy Up. Only one item can move, so Tidy Up is greyed out.
  12. An agent moves a chosen note during the Tidy Up glide. The save clashes and every note glides back.
  13. Board is at 10% zoom with 800 items. Notes draw as plain blocks, and the dots are gone.
  14. Reduce Motion is on. New items appear at once, and Tidy Up jumps instead of gliding.
  15. Person presses Return on the centre card. It acts like Tab and adds a child to the right.
  16. Person presses Return on any card with no parent. It acts like Tab and adds a child (G22, closed).
  17. A card grows a second line while typing. The other cards glide to keep their gaps (G23, closed).
  21. Person collapses a card with three cards under it. They hide, and the toggle shows "3".
  22. Person presses Tab on a collapsed card. The branch opens first, then the new child appears.
  23. Person deletes a collapsed card. A prompt names the hidden cards first (G31).
  24. Person drags a child card in a map. It glides back to its place on drop (G29).
  18. Person types one very long word. It breaks across lines at 240 points, so the card never grows wider.
  19. Person recolours a branch card to white. Its pill turns grey #55525c, and its line uses the plain ink colour.
  20. Person pinches past 400%. The zoom stops at 400% and does not stretch or spring back.
  25. Person removes a centre card. Its children become centre cards with a note fill. Their children become pills (G37).
  26. An agent adds a curve into a centre card. That card turns into a pill or plain words, with no move (G37).
  27. Person leaves brainstorm mode. Every card keeps its look, as every curve stays curved (G37).
  28. Person makes a Text item next to a plain card. The Text item has no underline and no curve (G36).

UX States Required:
  Whiteboard canvas:
    - Empty: a whiteboard icon and the hint in the middle, with the dock below (see G12 for the wording).
    - Loading: the dotted canvas and the dock show at once with no spinner. Items appear when read.
    - Error: a centred card says "The whiteboard couldn't be opened. Your other work is safe." with Try Again. The dock hides.
    - Success: items draw in stack order. Place and zoom come back as the person left them.
  Brainstorm mode:
    - Empty: with no card chosen, a new card opens in the middle of the view with a caret.
    - Loading: none. Each note saves when typing moves on.
    - Error: "Your change couldn't be saved. Try again." The words stay on screen.
    - Success: the next card grows in below its sisters, or to the right as a child. Its curved line draws with it. The view glides to keep it in sight.
  Collapse toggle:
    - Empty: a card with no children shows no toggle.
    - Loading: none. Collapse and expand draw at once, then save.
    - Error: "Your change couldn't be saved. Try again." The branch stays as the person left it.
    - Success: the branch hides or shows, and the other cards glide to close or open the gap.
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
4. Must remember: nothing. In brainstorm, the dock shows the four keys and what each one does.
5. System carries: each new card's spot, size and branch colour. It also works out the Tidy Up grid and snap lines.
6. Hesitation: "Will Tidy Up wreck my layout?" It only touches chosen items, and sections and arrows stay put.
7. After acting: the new card grows in under the caret. The view glides so it never leaves the screen.
8. Recovery: Esc ends typing, and ⌘-period leaves brainstorm. An empty new note removes itself. Version 1 has no undo (SRS Q1).
Principles applied: Jakob's law - the dock and Tab and Return keys match FigJam and MindMeister. Fitts's law - the colour bar opens above the chosen item. Gestalt grouping - Tidy Up spaces items 24 points apart. Goal-gradient - each Return makes the next idea one key away. Tesler's law - the app finds free spots, not the person. Control and autonomy - agent changes get a ring. Context over navigation - Tidy Up sits on the selection bar. Peak-end - the grid glides into place. Progressive disclosure - a collapse toggle hides a branch until it is needed.
Ethics: PASS - no dark patterns. Nothing nudges, rushes or hides a cost.

VISUAL DIRECTION
----------------
Tone: Calm and light, like FigJam with OpenBoard's own theme colours. The notes bring the colour.
Key visual references:
  - FigJam - a small dock at the bottom, rounded notes, soft shadows - https://help.figma.com/hc/en-us/articles/1500004362321
  - MindMeister - Tab adds a child idea, Return adds a sister idea - https://support.mindmeister.com/hc/en-us/articles/207447409
  - MindMeister - cards fit their words, and curved lines in branch colours join them (Mclord's comparison, revision 3)
  - MindMeister - a round toggle at each parent's right edge, where child lines fan out (Mclord's picture)
  - FigJam - Tidy up lines up chosen items in a grid - https://help.figma.com/hc/en-us/articles/360040450133
  - Apple HIG - motion and Reduce Motion - https://developer.apple.com/design/human-interface-guidelines/motion
  - OpenBoard Board tab - the real baseline - /private/tmp/claude-502/s/453474435443/scratchpad/baseline/kanban-light-1500.png
Layout density: spacious. The canvas is open space. The dock is 5 points of padding around 36-point buttons.
Typography priority: note words at 14px lead. Section titles are 13px bold. A text item can be 18px or larger.
Color role: note fills from R-WB-03, the same in light and dark. Map cards use a strong fill or an underline by their place (revision 5). Blue marks what is chosen. Yellow marks an agent change. Pink marks a snap guide. The dots take the project's theme colour.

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
- Arrows: 1.8-point straight line with an open head. Labels sit in a small pill at the middle.
- Brainstorm lines are curved and have no head. See Brainstorm mode below.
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
- The dock shrinks: tools hide, because the mouse breaks the flow. It shows the colour button and four key hints, then a Leave brainstorm button.
- Key hints read: "Return adds a card below", "Tab adds a card to the right", "⇧ Return starts a new line" and "Esc stops typing".
- On any card with no parent, the Return hint reads "adds a card to the right", because Return acts like Tab there.
- VoiceOver reads a longer name for each hint. For Return, it says the new card joins the same parent card. For Tab, it says the new card joins this one.
- Wording: every brainstorm hint, name and message says "card". The dock tool keeps its name "Note", with the tooltip "Note (N)".
- Key caps such as "Return", "Tab" and "Esc" are 12px semibold, up from 11px (G27). The dock still fits all four hints at 1500 points wide.

Brainstorm keys (revision 4)
- Tab makes a child of the card being typed in. It sits to the right, joined by a curved line.
- Return makes a sister card. It joins the same parent and sits below the lowest sister.
- On any card with no parent, Return acts like Tab. The first card is one of these, but so is any other loose card (G22).
- Shift-Return adds a line break inside the card.
- Both Tab and Return save the new card and its line together, or not at all.
- Tab or Return on a collapsed card opens its branch first. Then the new card appears where everyone can see it.

Auto layout (revision 4)
- A parent's children stand in one column. The column's left edge sits 48 points right of the parent's right edge.
- Sister cards sit 12 points apart, top to bottom, in the order they were made. Their left edges line up.
- The column is centred up and down on the parent's middle, as in MindMeister.
- Each card owns a band as tall as its whole open branch. Bands stack 12 points apart, so branches never overlap.
- A band's height is the larger of two things. One is the card's own height. The other is its open children's bands, plus the gaps.
- Each card sits centred up and down in its own band. A collapsed card's band is just the card.
- The card with no parent never moves. The whole map lays out from it.
- Layout runs when a card grows or shrinks. It also runs when any card is added or removed.
- Collapsing or opening a branch runs it too.
- The other cards then glide to their new places, so every gap stays the same.
- Glide: 0.2 seconds with an ease-in-out curve, so a card starts and stops gently. Lines follow every frame.
- A new change in the middle of a glide picks up from where each card is now. It never jumps back to restart.
- Reduce Motion: the cards jump straight to their new places. Nothing glides.
- Saving: new places save in one batch with the card's words and size, when typing ends. Collapse and expand save at once.
- Layout moves only cards in the map. Loose notes, shapes and sections stay put, and a map may cover them.

Brainstorm cards (revision 4)
- A new card starts about 40 points tall, with room for one line.
- Width grows with the words, from 120 to 240 points. Past 240 the words wrap and the card grows taller.
- Height always matches the words. It grows and shrinks line by line, with no blank space left over.
- Words are 14px medium, with 12 points of padding on every side.
- Words are centred across the card and down it. A one-line card shows its words in the exact middle.
- The centre card has 10-point corners and a note's shadow. Branch and plain cards follow Card looks below.
- The card resizes live with each key. The size is saved when typing ends.
- Older notes keep their size. So do notes made outside brainstorm.

Brainstorm lines (revision 4)
- Each line joins a parent to a child. All of a parent's lines start at one point, the right side of its toggle.
- From there they fan out. Each line curves to the middle of its child's left edge.
- A plain child is the exception. Its line ends at the left end of its underline, so the two read as one stroke.
- It is a smooth S-curve. Both ends leave flat, then bend toward each other halfway.
- No arrowhead. The line is 1.8 points wide, or 2.4 with Increase Contrast on.
- Lines stay curved after leaving brainstorm, because the line saves a "curve" style (G24, closed).
- Plain arrows made with the Arrow tool stay straight, with a head.
- Light mode tones, on the light board #dad6df: yellow #8a6500, peach #a8501a, pink #a8285e.
- Then green #267a3c, blue #2160cc and purple #7446c2. Green was #2b8343 until revision 5.
- Dark mode uses a lighter shade of each branch colour. A dark line would vanish on the dark board (G25, closed).
- Dark mode shades, on the dark board #3e3b42: yellow #ffd75e, peach #ffae73, pink #ff8fb8.
- Then green #66d487, blue #74abff and purple #bf9cff.
- Every shade clears the 3:1 line rule. The worst is yellow at 3.72:1 in light, and blue at 4.72:1 in dark.
- A white card's line uses the plain ink: #1d1c21 light and #ecebef dark.
- Caution: themed projects tint the board. Forge should re-measure the yellow, green and blue lines on the darkest theme board.

Collapse toggle (revision 4)
- Purpose: hide a whole branch, then show it again, as in MindMeister.
- Who gets one: every card with at least one child. A card with no children shows none.
- Place: centred up and down on the card, with its centre 14 points right of the card's right edge.
- On a plain card, the toggle sits at the underline's height instead. The underline runs on to meet its ring.
- Open look: a hollow circle 12 points wide. Its ring is 2 points thick. Its middle shows the board colour.
- Ring colour: the branch's line tone, in light or dark. The centre card's children have many colours, so its ring is grey.
- Centre card ring: #55525c on light and #b8b5bf on dark.
- Collapsed look: a filled pill 20 points tall and at least 20 wide, in the ring colour. It shows how many cards are hidden.
- The count is 12px semibold. It is white in light mode and #1d1c21 in dark mode. Past 99 it reads "99+".
- White counts clear 5.33:1 on every light ring colour. Dark counts clear 7.27:1.
- The count covers every hidden card under it, including cards in branches that were already collapsed.
- Hit target: 28 by 28 points, centred on the toggle. It stays inside the 48-point gap, so it never covers a child card.
- Hover: the open circle fills with its ring colour at 20%, and the pointer becomes a hand. A collapsed pill darkens by 10%.
- Tooltip: "Collapse branch (⌘/)" when open and "Expand branch (⌘/)" when collapsed.
- Pressed: the fill rises to 35% for as long as the click is held.
- Focus: the same 2-point accent ring as every other button, with a 2-point gap. Blue #0a5fd1 light and #2b72d6 dark.
- Built note: #2b72d6 reads 2.35:1 on the dark board, so the engine steps it lighter until it clears 3:1.
- Keys: with a card chosen and no typing, Command-Slash collapses its branch, or opens it when it is collapsed.
- The Whiteboard menu holds the same action, named Collapse Branch or Expand Branch. Space on the focused toggle switches it.
- VoiceOver: the toggle is a button that follows its card. It reads "Collapse Frontend, 1 card" while open.
- It reads "Expand Frontend, 1 hidden card" while collapsed. Counts above one say "cards" and "hidden cards".
- The name uses the card's first five words, as the card's own spoken name does.
- Collapse motion: the hidden cards and their lines shrink into the toggle and fade, over 0.2 seconds, ease-in-out.
- At the same time, the ring fills and the count fades in. The other cards glide to close the gap.
- Expand motion: the same in reverse. The cards grow out of the toggle along their lines.
- Reduce Motion: the branch cross-fades over 0.15 seconds with no movement. The other cards jump into place.
- Hidden cards can't be chosen. ⌘A and Tidy Up skip them. Search still finds them, and opening a result opens its branch.

Card looks (revision 5, Mclord's choice of 08/12/2026)
- Mclord chose option B, the MindMeister look. Option A kept every card filled, and it is set aside.
- Data does not change. Every map card is still a note with a pastel colour name.
- Only the drawing changes. Each card's look follows its place in the map (G38).
- Centre card: any map card with no parent. It keeps the note look.
- That means its pastel fill, #1d1c21 words, 10-point corners and a note's shadow.
- Branch card: a child of a centre card. It is a pill in the strong fill of its colour.
- Its words are white, 14px weight 500, centred across and down.
- Pill corners are half the card's height, up to 20 points. A one-line pill is a full capsule.
- A taller pill keeps 20-point corners, so it never looks like a blob. Pills keep a note's shadow.
- Plain card: any card below a branch card. It has no fill and no shadow.
- Its words are #1d1c21 in light mode and #ecebef in dark mode, at 14px weight 500.
- Its underline runs along the bottom of the card, from the left edge to the right edge.
- The underline is 1.8 points thick, like a curve. With Increase Contrast on, it is 2.4.
- The underline takes the branch line tone, the same colour as the curve into the card (G34).
- The words sit centred across. The last line sits 6 points above the underline.
- A card with children has a longer underline. It runs 8 more points right, to meet the toggle's ring.
- All three looks use the same size from R-WB-11. So a change of look never moves a card (G37).
- A white card is the exception. Its pill uses the strong grey #55525c, and its underline uses the plain ink.

Strong fills and line tones (G33). Each fill holds the same white words in light and dark mode.

| Colour | Strong fill | White words | Light line on #dad6df | Dark line on #3e3b42 |
|---|---|---|---|---|
| yellow | #8a6500 | 5.33:1 | #8a6500, 3.72:1 | #ffd75e, 7.93:1 |
| peach | #a8501a | 5.49:1 | #a8501a, 3.83:1 | #ffae73, 6.05:1 |
| pink | #a8285e | 6.71:1 | #a8285e, 4.69:1 | #ff8fb8, 5.17:1 |
| green | #267a3c | 5.34:1 | #267a3c, 3.73:1 | #66d487, 5.94:1 |
| blue | #2160cc | 5.82:1 | #2160cc, 4.06:1 | #74abff, 4.72:1 |
| purple | #7446c2 | 6.18:1 | #7446c2, 4.32:1 | #bf9cff, 4.93:1 |
| white | #55525c | 7.64:1 | #1d1c21, 11.82:1 | #ecebef, 9.27:1 |

- The strong fill is the light line tone, so the app learns one new colour only: the grey.
- Green moves from #2b8343 to #267a3c. Small white words at weight 500 look thinner than the maths says, so the margin helps.
- Pills keep the same fill in dark mode. A dark-mode pill sits on the board at about 2:1. Its words name it, so that is fine.
- The underline and curve use the line tone of the mode. Lines and underlines all clear 3:1 on both boards.

Highlight box for a plain card (G35)
- A plain card has no edge, so its rings draw round a highlight box.
- The box spans the card's width. It runs from 10 points below the card's top to its bottom.
- That leaves 6 points above the words and takes in the underline. Its corners are 8 points.
- Clicks: the whole card counts, not only the words.
- Selection: a 2-point ring, 3 points outside the box, or 3 points thick with Increase Contrast on.
- Selection colour: #0a5fd1 light, at 4.11:1, and #5ea2ff dark, at 4.24:1.
- These blues are fixed. The system accent blue reads only 2.81:1 on the light board.
- No resize handles show. A map card sizes itself to its words (R-WB-11).
- Hover: the box fills with #1d1c21 at 6% in light mode and with white at 8% in dark mode.
- Keyboard focus: Tab chooses the next item (G11). So the selection ring is the focus mark, with no second ring.
- Agent ring: a 3-point ring, 4 points outside the box, for 2 seconds.
- Agent ring colour: #8a6500 light, at 3.72:1, and #ffd63b dark, at 7.82:1.
- The toggle wins any click where its 28-point target meets a card below.

Telling a plain card from a Text item (G36)
- A plain card always has an underline in its branch colour and a curve into it.
- A Text item never has an underline. It defaults to 18px bold ink, and a plain card uses 14px medium.
- VoiceOver reads a plain card as a card joined to its parent (G26). A Text item reads as text.
- A plain card that loses its parent stops being plain, so it never stands alone (G37).

When a card's look changes (G37)
- The look follows the card's place every time the board draws.
- A removed parent turns each child into a centre card, with a note fill. Their children become pills.
- An agent's curve into a centre card turns that card into a pill or plain words.
- A card in a curve loop with no centre card keeps the note look.
- A look change cross-fades over 0.15 seconds. Size and place stay put, so nothing glides.
- Reduce Motion keeps that cross-fade, because it has no movement.
- Leaving brainstorm mode keeps every look, just as it keeps the curves. So does a restart.
- Why it stays: the map is still the same map. A look that flipped with the mode would mean reading it twice.

Where the look rule lives (G38)
- `board_map_looks` in core/src/whiteboard.rs gives each map card its look: centre, branch or plain.
- It reads the curves through `board_map_parents`. It runs on every board load, not only after a layout.
- `board_branch_tone` gives a colour name's strong fill, light line tone and dark line tone.
- Both sit beside `board_branch_color`, with Rust tests.
- One test works out WCAG contrast. It checks white words at 4.5:1 on every fill.
- It also checks each line tone at 3:1 on its board. So a later colour tweak can't slip under the rule.
- Swift only draws. The Linux app gets the same colours when it gains a whiteboard.

Option A, set aside (revision 4's advice)
- Every card kept its pastel fill. It needed no new colours, but the map looked busier.
- Mclord saw a chat drawing of both looks on 08/12/2026 and chose B.

Branch colours (revision 3)
- Each child of the centre card takes the next fill in order. The order is yellow, peach, pink, green, blue, purple.
- The order skips the centre card's own colour. After purple it starts again at yellow.
- Deeper cards take their parent's colour, so a whole branch shares one colour.
- Recolouring a card changes the colour its new children take. Children it already has keep theirs.
- The dock's colour button shows the card being typed in. Picking a colour recolours that card.
- Glide: when a new card would land within 96 points of an edge or the dock, the view glides 0.25 seconds to show it.
- Leave: Esc ends typing, then Esc again, ⌘-period or the button leaves. The sidebar and header slide back.

Tidy Up
- Purpose: line up a messy pile of chosen items.
- Entry points: the Tidy Up button on the selection bar, a Whiteboard menu item, the right-click menu, and ⌃⌥T.
- Why ⌃⌥T: it is free in this app. FigJam and Figma use it for the same action. ⌥⌘T is Show Toolbar in many Mac apps.
- Motion: items glide together over 0.3 seconds. Arrows follow every frame. A failed save glides them back.
- Layout: reading order, columns equal to the square root of the count rounded up, 24 points apart (SRS 11).

Motion timings (SRS 10 says these come from this brief)
- New item: grows from 92% to full size and fades in, over 0.15 seconds, easing out.
- Pinch: follows the fingers, centred on the pointer. It stops hard at 10% and 400%, with no stretch past either end (revision 3 bug fix).
- ⌘+ and ⌘−: step through 10, 25, 50, 75, 100, 150, 200, 300 and 400%, over 0.2 seconds.
- Pan: uses the Mac's own trackpad momentum, so it glides and slows like any scroll view.
- Agent ring: shows for 2 seconds, and fades out over the last 0.5.
- Auto layout glide: 0.2 seconds, ease-in-out. Collapse and expand: 0.2 seconds, ease-in-out.
- Reduce Motion: no grow-in, no app glides, no slides. Brainstorm chrome cross-fades over 0.15 seconds. Tidy Up and auto layout jump into place, and snapping still works.
- Reduce Motion for collapse: the branch cross-fades over 0.15 seconds, with no movement.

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
- Brainstorm lines need a saved flag. The SRS calls it the "curve" shape on an arrow. Then a map stays curved after leaving brainstorm (G24).
- Collapse needs a saved "collapsed" flag on a card. Then a collapsed branch stays hidden after a restart and for agents (G32).
- Auto layout moves cards that are already placed. It needs the Tidy Up batch move. Then every moved card saves together, or none do.
- The SRS still says nothing already placed moves (Q11, R-WB-13). Mclord's decision 3 reverses that. The SRS agent is updating it.
- The engine must allow a card 40 points tall and 120 wide. R-WB-04 allows sizes from 24, so this already fits.
- Return now saves a card and a line, just like Tab. It needs the same two free places and the same one-call save.
- Hidden counts, bands and toggle places are worked out on screen. The engine only stores the collapsed flag.
- Branch colour is worked out on screen from the line's parent. No new engine field is needed for it.
- Revision 5: each map card's look (centre, branch or plain) comes from a new `board_map_looks` in the engine (G38).
- Revision 5: the strong fills and line tones come from a new `board_branch_tone` in the engine, with a contrast test (G38).
- Revision 5: no new saved field. The look is worked out from the curves on every load.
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

New gaps in revision 3, all closed in revision 4 by Mclord's decisions of 08/12/2026:
G22. A card with no parent that is not the first card had no rule for Return.
    Closed: Return on any card with no parent acts like Tab.
G23. A card that grows taller could crowd the cards below it.
    Closed: auto layout. The other cards glide 0.2 seconds to keep every gap, and branches never overlap.
G24. Should lines stay curved after leaving brainstorm?
    Closed: yes. The line saves a "curve" style. Plain arrows stay straight.
G25. A "darker" line vanishes on the dark board.
    Closed: each dark line uses a lighter shade of its branch colour. All six clear 3:1, at 4.72:1 or more.
G26. VoiceOver needs to say how cards join.
    Closed in this brief: each card says its words, then "joined to" and its parent's first words. Toggles say "Collapse" or "Expand" with the count.
G27. The key caps were 11px, under the 12px floor.
    Closed in this brief: they are 12px now.
G28. The SRS still had the old brainstorm rules.
    Handed over: the SRS agent is updating it now, with Mclord's same seven decisions.

New gaps in revision 4:
G29. Auto layout places every map card, so a dragged child would fight it.
    Recommend: dragging the card with no parent moves the whole map. A dragged child glides back on drop.
G30. An agent may move a map card, then the next layout moves it back.
    Recommend: draw agent moves where the agent put them. Lay out the map again only when the person changes it.
G31. Deleting a collapsed card would turn its hidden children into loose cards, out of sight.
    Recommend: ask first, and name the count, as in "Delete Frontend and its 3 hidden cards?" Delete removes them all.
G32. The collapsed state needs to last after a restart.
    Recommend: save a "collapsed" flag on the card. Agents see it in list_board.

New gaps in revision 5, opened by Mclord's choice of option B:
G33. Branch pills need six strong fills with white words at 4.5:1 or better.
    Recommend: the light line tones, with green darkened to #267a3c. The worst is yellow at 5.33:1. White cards use grey #55525c.
G34. Plain cards need an underline colour that clears 3:1 on both boards.
    Recommend: the branch line tone, as the curve uses. Worst 3.72:1 light and 4.72:1 dark. A neutral grey would drop the branch colour.
G35. A plain card has no edge for selection, hover, focus and the agent ring.
    Recommend: a highlight box as wide as the card, from 10 points below its top, with 8-point corners. Fixed blues and a darker agent yellow.
    Finding for every item: today's agent yellow is 1.22:1 on the light board. Recommend #8a6500 for all items there.
G36. A plain card could pass for a Text item.
    Recommend: a plain card always has an underline and a curve. A Text item never has an underline.
G37. A card can change level, and brainstorm mode can end.
    Recommend: the look follows the card's place, with a 0.15-second cross-fade and no move. Looks stay after brainstorm mode.
G38. The look rule and the strong fills need a home.
    Recommend: Rust, as `board_map_looks` and `board_branch_tone` beside `board_branch_color`. A test checks every ratio.

## Changelog

| Date | Change |
|---|---|
| 08/12/2026 | Repair round 1 build notes: on a tinted board every line, ring and focus tone steps darker or lighter until it clears 3:1, and plain words 4.5:1. The dark focus blue steps lighter even on the plain board. |
| 08/12/2026 | Revision 5 build notes: the collapse key is ⌘/ for both ways, with a Whiteboard menu item. The agent ring is #8a6500 light and #ffd63b dark on every item. |
| 07/12/2026 | First draft for SPEC4, with a grounded preview canvas and gaps G1 to G11. |
| 08/12/2026 | Revision 5: Mclord chose option B, the MindMeister look. The centre card keeps its note fill. Branch cards are strong pills with white words. Deeper cards are words on a branch-coloured underline. Added strong fills, a plain card highlight box, look changes and the Rust home for the rule. Green tone moved to #267a3c. Gaps G33 to G38 added. Visual preview skipped, since Mclord picked B from a chat drawing. |
| 08/12/2026 | Revision 4: closed G22 to G28 with Mclord's seven decisions. Added auto layout with a 0.2-second glide, a collapse toggle, and checked dark line shades. Brainstorm copy says "card". Recommended keeping every card filled. Gaps G29 to G32 added. Visual preview skipped again, at Mclord's request. |
| 08/12/2026 | Revision 3: brainstorm now feels like MindMeister. It has curved lines, cards that fit their words, branch colours, and Return for a sister card. Children sit 48 points right and 12 apart. Zoom stops hard at 10% and 400%. No new preview, at Mclord's request. Gaps G22 to G28 added. |
| 07/12/2026 | Revision 2: tools moved to a floating dock (SRS 10 AC 1). Added brainstorm mode, Tidy Up on ⌃⌥T, the motion timings and snap guides. Canvas has seven artboards now. Gaps G12 to G21 added, and G1 to G11 marked where the SRS took them up. |
