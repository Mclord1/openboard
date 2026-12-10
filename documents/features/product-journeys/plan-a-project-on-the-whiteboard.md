# PRODUCT JOURNEY — Plan a project on its whiteboard

Journey ID: JRN-001
Owner: Flash (standalone)
Status: DRAFT
Actor: The person who owns the OpenBoard data file, and the AI agents they let use the `openboard` command
Goal: Lay out ideas for one project on a board, then keep it in step with an agent's changes
Entry point: A project's Whiteboard tab (⌘5), or the agent tool `list_board`
Completion signal: The board shows the person's and the agent's items, saved in the data file

## RELATIONSHIP MAP

Sidebar project → Whiteboard tab → items saved in the engine.

Agent writes → app shows changes → export and daily backup.

## JOURNEY STAGES

| # | Feature / surface | User intent | Action | State received | State produced | Success signal | Failure and recovery |
|---|---|---|---|---|---|---|---|
| 1 | Sidebar and project tabs | Open a project's board | Pick the project, then Whiteboard | Project chosen | Board read from the engine | Items or the empty hint show | Load fails: Try Again reads it again |
| 2 | Whiteboard canvas | Add and arrange ideas | Use the toolbar, drag, type | Board items with versions | New or changed items, versions raised | Items stay after a restart | Save fails: item goes back |
| 3 | Brainstorm mode | Get ideas down fast | Press ⌘., type, press Return or Tab | Board items, current note | New notes, and arrows for Tab | Notes keep coming with no clicks | Board full: nothing added, message shows |
| 4 | Tidy Up | Line up messy notes | Choose notes, press ⌃⌥T | Chosen items with versions | New places saved in one batch | Notes glide into a grid | Clash: nothing moves, newest version shows |
| 5 | `openboard` agent tools | Ask Claude to lay out a plan | Agent calls `add_board_items` | Board read by the agent | New items saved | Items show in the app within 2 seconds | Version clash: agent reads again |
| 6 | Whiteboard canvas | Keep working while the agent writes | Edit an item the agent also changed | Item at an old version | Saved version wins | Message names the clash | Person redoes the change |
| 7 | Project menu | Remove a finished project | Delete the project | Project with a board | Project and board gone | Warning names the whiteboard | Daily backup restores it |
| 8 | Export and daily backup | Keep a copy | Export, or wait for the daily backup | All boards | File version 9 holding boards | Import gives back the same boards | Bad file: nothing is imported |

## SHARED STATE AND INVARIANTS

- Board items — each belongs to exactly one project and carries a version — Source: documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md
- Arrows — never point at a missing item — Source: the same SRS, R-WB-08
- Data file — the app and agents share it, and the app checks it once a second — Source: documents/PROJECT_MAP.md

## ALTERNATE AND RECOVERY PATHS

- An agent changes the item the person is changing. The saved version wins and a message shows. The person redoes their change.
- An agent deletes the open project. The app goes back to Home.
- An import file is bad. Nothing changes and the message names the item.

## ROLES AND PERMISSIONS

- Person in the app: every stage. No stage is denied.
- AI agent through MCP: stages 3 and 4. It cannot remove items or delete projects.
- AI agent through the command: stages 3 and 4. It can remove items only with `--yes`.

## CHANGE IMPACT

- Current features affected: project tabs, project delete warning, export and import, daily backup, agent tools.
- Upstream effect: none. Tasks, lanes and labels do not change.
- Downstream effect: export files move to version 9. Older builds still open the file, but leave boards out of exports (if Q3 is approved).
- Cross-feature acceptance criteria: OB-WB-1-BE AC 4, OB-WB-4-BE AC 5, OB-WB-8-FE AC 1.

## EVIDENCE

- documents/features/whiteboard/project-whiteboard/blueprint/project-whiteboard-srs.md — the rules for every stage
- Sources/OpenBoard/AppModel.swift line 206 — the once-a-second file check that makes stage 3 show up

## CHANGELOG

- 07/12/2026 — First draft from the SPEC4 SRS for OB-WB-001.
- 07/12/2026 — Added brainstorm mode and Tidy Up as stages 3 and 4.
