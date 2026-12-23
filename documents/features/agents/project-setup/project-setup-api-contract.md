# Agent Contract: Project Setup

**Source:** real runs on 2026-12-23. They used the MCP server over stdin and the `openboard` command. All runs used a throwaway data file, deleted afterwards.

MCP means Model Context Protocol. It is a standard way for AI tools to call an app's actions. OpenBoard has no web server, so this file lists those actions.

## What agents can do now

Mclord decided on 2026-12-23 that agents get full access, deletes included. The server now offers 27 tools. Before, it had 12.

| Tool | Inputs | Returns |
|---|---|---|
| `get_project` | `project` | The project with its lanes, labels and modules |
| `create_project` | `name`, `key`?, `color`?, `icon`?, `notes`? | The new project |
| `update_project` | `project`, then any of `name`, `key`, `color`, `icon`, `notes`, `archived` | The saved project |
| `delete_project` | `project` (the key only) | The key, the name and how many tasks went |
| `create_modules` | `project`, `items` of `name`, `description`? | The new modules |
| `update_modules` | `project`, `items` of `module`, then `name`?, `description`? | The saved modules |
| `delete_modules` | `project`, `names` | The deleted names |
| `create_labels` | `project`, `items` of `name`, `color`? | The new labels |
| `update_labels` | `project`, `items` of `label`, then `name`?, `color`? | The saved labels |
| `delete_labels` | `project`, `names` | The deleted names |
| `create_lane` | `project`, `name`, `status`, `before` or `after`? | All lanes in order |
| `update_lane` | `project`, `lane`, then `name`?, `status`?, `before` or `after`? | All lanes in order |
| `delete_lane` | `project`, `lane`, `move_tasks_to`? | The lane and how many tasks moved |
| `delete_task` | `id` | The deleted id |
| `remove_board_items` | `project`, `ids` | The deleted ids |

A `?` marks an input you can leave out. `list_projects` also takes `archived` now. It then lists only the archived projects.

The last two tools already worked in the command. MCP can now use them too.

## Rules

- A list holds 1 to 50 entries. All are saved, or none are.
- Two modules in one project can't share a name. The same goes for labels and lanes. Capitals don't count.
- The app itself still allows repeated names. If a name fits two things, the tool refuses to guess.
- Colours are `indigo`, `blue`, `teal`, `green`, `yellow`, `orange`, `red`, `pink`, `purple` and `gray`.
- A lane's status is `todo`, `doing` or `done`. Its tasks take on the same status.
- A lane name can't fight its status. A lane named "Done" must be `done`.
- A misspelt field is refused, so it never looks saved.
- MCP deletes work at once and can't be undone. The command needs `--yes`.
- Delete tools carry `destructiveHint`. That tells an AI app it may want to ask first.

## Refusals seen in the runs

| Tried | Message |
|---|---|
| Add a second "payroll" | `The project would have two modules named 'payroll'. Each needs its own name. Nothing was saved.` |
| Use the colour magenta | `'magenta' is not a color here. Use one of: indigo, blue, teal, green, yellow, orange, red, pink, purple, gray.` |
| Add a blank name | `Module name cannot be empty.` |
| Delete a project by its name | `Deleting needs the project's key: IH for 'INITS HR'.` |
| Delete a lane with a task in it | `'Review' holds 1 task(s), archived ones included. Say which lane takes them with move_tasks_to.` |

## Where the code is

The rules are in `core/src/setup.rs`. The tools and commands are in `core/src/agent/setup.rs`, with tests beside them. The database shape did not change.

## Changelog

| Date | Change |
|---|---|
| 2026-12-23 | Created. |
