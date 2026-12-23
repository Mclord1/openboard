# OpenBoard: Project Map

This is the map of the whole project. Read it before you change anything.

## What this project is

OpenBoard is a small task board app for one person. It runs on a Mac, with a Linux version too.

It has no accounts and no server. All data sits in one file on your computer.

This copy is a fork. That means it is our own copy of Igor Syrbu's project on GitHub. We build on it here.

## How the parts fit together

The app has two layers. Think of a car: the engine and the dashboard.

1. The **engine** is the Rust core in `core/`. It holds every rule and saves the data.
2. The **dashboard** is the window you see. On a Mac it is SwiftUI, in `Sources/OpenBoard/`. On Linux it is GTK 4, in `linux/`.
3. A tool called UniFFI writes the "wiring" between them. It turns Rust functions into Swift code. `build.sh` runs it every build.
4. The data is a SQLite file. SQLite is a small database that lives in a single file.
5. The `openboard` command lets AI agents read and change tasks. They can also set up projects. It is the same program as the app, started under another name.

So a click in the window calls Swift. Swift calls the Rust engine. The engine checks the rules and writes the file. The window then reloads.

The app also checks the file once a second. If an agent changed it, the window updates by itself.

## What lives where

| Path | What it is |
|---|---|
| `documents/` | Our own docs. Everything we write goes here. |
| `documents/PROJECT_MAP.md` | This file. |
| `documents/features/{module}/{sub-feature}/` | Feature docs: specs, tests and design notes for each feature we add. |
| `CLAUDE.md` | Rules for AI sessions in this repo. It points here. |
| `AGENTS.md` | Igor's guide. The top half is the help text built into the `openboard` command. The bottom half explains the code. |
| `README.md`, `CONTRIBUTING.md`, `LICENSE` | Igor's readme, contribution rules and MIT licence. |
| `build.sh` | Builds everything and installs the app to `~/Applications/OpenBoard.app`. |
| `Package.swift` | The Swift build file. It has three parts: the wiring, the generated Swift layer and the app. |
| `Info.plist.in` | The app's settings file. `build.sh` fills in the version and icon. |
| `core/` | The Rust engine. See "The engine" below. |
| `Sources/OpenBoard/` | The Mac app's screens and state. See "The Mac app" below. |
| `Sources/OpenBoardCore/`, `Sources/OpenBoardCoreFFI/include/` | Made by `build.sh`. Never edit them. Git ignores them. |
| `Sources/OpenBoardCoreFFI/OpenBoardCoreFFI.c` | A small stub so Swift can link the Rust library. |
| `linux/` | The Linux app. It uses the same engine. |
| `samples/sample-data.json` | Test data: 5 projects. A Rust test imports it, so keep it in step with the export format. |
| `site/` | The website. Plain HTML, CSS and JavaScript, no build step. |
| `site/shared/facts.js` | The size and speed numbers shown on the website. |
| `tools/make_icon.swift` | Draws the app icon. |
| `tools/snap.sh` | Takes light and dark screenshots of every screen into `/tmp/OpenBoard-shots/`. |
| `tools/stress.sh` | Repeats actions to check memory does not keep growing. |
| `.github/workflows/ci.yml` | Checks and tests the Rust code on each push to `main` and each pull request. |
| `.github/workflows/release.yml`, `pages.yml` | Igor's release and website jobs. They do not run on a fork unless we turn on Actions. |

## The engine (`core/`)

| File | Job |
|---|---|
| `src/store.rs` | The main object Swift talks to. Each task edit saves a history entry. |
| `src/db.rs` | The database tables and queries. New fields need a step added to `MIGRATIONS`. |
| `src/model.rs` | The shapes of the data: projects, tasks, lanes, labels, modules. |
| `src/transfer.rs` | Export and import as JSON. |
| `src/search.rs` | The ⌘K search. Every word must match somewhere. |
| `src/agent.rs` | The tools agents use, the MCP server and the command parser. |
| `src/agent/setup.rs` | The agent tools and commands for projects, modules, labels and lanes. |
| `src/setup.rs` | The rules behind them: all or none, no repeated names, known colours. |
| `src/cli.rs` | Runs the `openboard` command. |
| `src/previous.rs` | Reads older data so nothing is lost. |
| `src/error.rs` | The error types. |
| `src/whiteboard.rs` | Our project whiteboard: its table, rules, version check and layout helpers. It keeps its own upgrade counter in `fork_schema`, so it never adds a step to `MIGRATIONS`. |
| `src/bin/openboard.rs` | The command, for `cargo run` and tests. |
| `src/bin/uniffi-bindgen.rs` | The tool that writes the Swift wiring. |

MCP means Model Context Protocol. It is a standard way for AI tools to call an app's actions.

## The Mac app (`Sources/OpenBoard/`)

| Area | Files |
|---|---|
| Start | `Entry.swift` starts the app, or the command when the name is `openboard`. `OpenBoardApp.swift` sets up the app. |
| State | `AppModel.swift` holds all state and calls the engine. `AppModel+Projects.swift` and `AppModel+Tasks.swift` split it up. Views stay thin. |
| Window | `ContentView.swift`, `AppKit/MainWindow.swift` |
| Sidebar and projects | `SidebarView.swift`, `SpacePager.swift` (swipe between projects), `SpaceBar.swift`, `SpaceTheme.swift`, `ThemeEditor.swift`, `NewProjectPage.swift`, `ProjectMenu.swift`, `ProjectList.swift`, `ManageProjectsView.swift`, `Pins.swift` |
| Board and tasks | `BoardView.swift`, `BoardDrag.swift`, `ProjectView.swift`, `PlanningViews.swift`, `TaskDetailView.swift`, `NewTaskSheet.swift`, `TaskParts.swift`, `ArchivedTasksView.swift` |
| Whiteboard | `WhiteboardView.swift` holds the dock, selection bar and messages. `AppModel+Whiteboard.swift` holds the board actions, brainstorm mode and Tidy Up. `AppKit/BoardCanvasView.swift` draws and moves the items. `AppKit/BoardPainter.swift` paints their words off the main thread. |
| Home | `HomeView.swift` shows overdue, due this week and in progress tasks. |
| Search | `SearchPalette.swift`, `PaletteCommands.swift` |
| Notes | `Markdown.swift` is the notes editor. |
| Menus and shortcuts | `AppCommands.swift`. Every action needs a menu item and a shortcut. |
| Settings | `Settings.swift`, `SettingsView.swift`, `ProjectSettingsView.swift` |
| Look | `Theme.swift`, `IconPicker.swift`, `AppIconArt.swift`, `DockIcon.swift` |
| Data | `DataTransfer.swift` (export, import), `Backups.swift` (daily backup) |
| Helpers | `ViewState.swift`, `Presentation.swift`, `AppKit/` (popover, text field, menu fallback) |
| Test tools | `Testing/`. Built only with `TEST_TOOLS`, never in a shipped app. `Testing/FrameMeter.swift` counts frames on an 800-item board. |

## Where the data is

The real data is `~/Library/Application Support/OpenBoard/OpenBoard.sqlite` on a Mac.

Never test against it. Use `--store` or `OPENBOARD_STORE` with a copy in `/tmp`.

## How to build and check

1. Rust tests: `cd core && cargo test`.
2. Format and lint checks: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` in `core/`.
3. Build and run: `./build.sh --open`.
4. After a screen change: run `tools/snap.sh` and look at the light and dark shots.

Rust lives at `/opt/homebrew/opt/rustup/bin`. `build.sh` adds it to the path for you.

## Branches and remotes

| Name | Meaning |
|---|---|
| `origin` | Our fork, `Mclord1/openboard`. We push here. |
| `upstream` | Igor's original, `igorsyrbu/openboard`. We only pull from it. |
| `main` | Matches upstream. We never work on it directly. |
| `develop` | Where finished feature branches come together. |
| `feature/...`, `bugfix/...`, `chore/...`, `docs/...` | One branch per piece of work, cut from `develop`. |

To bring in Igor's new work: `git fetch upstream`, then merge `upstream/main` into `main`, then into `develop`.

## Watch out for

- Igor's `.gitignore` hides `/docs/`, `/CLAUDE.local.md` and `/.claude/`. That is why our folder is `documents/`, not `docs/`.
- Keep our changes small and in their own files when we can. That makes pulling Igor's updates easier.
- The engine holds the rules. Put new rules in `core/` with a test, not in Swift.

## Planned modules

Each new feature gets a row here and a folder in `documents/features/`.

| Module | Folder | State |
|---|---|---|
| Project whiteboard | `documents/features/whiteboard/project-whiteboard/` | The engine and the Mac screens are built: the canvas, the dock, brainstorm mode and Tidy Up. Linux has no whiteboard yet. |
| Agents: project setup | `documents/features/agents/project-setup/` | Built, tested and installed as 0.1.4. |
| App window: title bar double-click | `documents/features/app-window/title-bar-zoom/` | Spec approved and built on `feature/title-bar-zoom`, waiting for Shield. A double-click on the top strip follows the Mac title bar setting. The code is in `AppKit/MainWindow.swift`. |

## Changelog

| Date | Change |
|---|---|
| 2026-12-07 | Created. Forked to `Mclord1/openboard`, added `develop`, `documents/` and this map. |
| 2026-12-07 | Added the whiteboard engine file and the whiteboard module row. |
| 2026-12-07 | Added the whiteboard's Mac files, with brainstorm mode and Tidy Up, and updated the module row. |
| 2026-12-08 | Added the app window module row for the title bar double-click spec. |
| 2026-12-08 | Built the title bar double-click and updated its module row. |
| 2026-12-23 | Added the agent tools for project setup and deleting. |
