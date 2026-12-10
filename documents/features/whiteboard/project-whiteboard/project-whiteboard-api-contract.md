# Engine Contract: Project Whiteboard

**Spec ID:** OB-WB-001
**Covers:** OB-WB-1-BE to OB-WB-4-BE
**Source:** real runs on 2026-12-07. They used the `openboard` command, its MCP server, and the engine's export and import. All runs used a throwaway store in `/tmp/openboard-uat-engine/`, deleted afterwards. Ids below are from those runs.

OpenBoard has no web server. This file lists the engine calls the Mac app makes. It also lists the command forms and MCP tools agents use, and what each returns. The FE tickets build on it.

## How a writer talks to the board

There are three ways in, and all three reach the same rules in `core/src/whiteboard.rs`.

1. The Mac app calls the engine through the generated Swift layer.
2. An agent runs `openboard board …` in a shell.
3. An agent calls the MCP server, `openboard mcp`.

## Engine calls for the Mac app

These were checked in the generated Swift layer after `./build.sh`. Swift sees them as methods on `ProjectStore`.

| Swift call | Does | Returns |
|---|---|---|
| `boardItems(projectId:)` | Reads one board, back to front. Sections come first. | `[BoardItem]` |
| `addBoardItems(projectId:items:)` | Adds items at version 1, all or none. | The saved items, in the order sent |
| `updateBoardItems(changes:)` | Saves changes, all or none, with the version check. | The saved items with new versions |
| `restackBoardItem(id:version:index:)` | Moves one item in its stack. Index 0 is the back. | The whole board |
| `removeBoardItems(ids:)` | Removes items and the arrows joined to them. | Every removed id, arrows included |
| `boardFreeSpot(boxes:from:direction:)` | Finds brainstorm mode's next spot. Saves nothing. | `BoardBox` |
| `boardTidyUp(boxes:)` | Lines boxes up in a grid. Saves nothing. | `[BoardBox]` in reading order |

The last two were checked by `cargo test` only. No command calls them.

The types Swift gets are `BoardItem`, `NewBoardItem`, `BoardItemChange`, `BoardBox`, `BoardPoint`, `BoardItemKind` and `BoardDirection`. `CoreError` gains the case `Conflict(id:version:)`. The `version` in it is the saved version.

## Item shape

This is one item as the export file holds it, copied from the run.

```json
{
  "color": "blue",
  "from_id": null,
  "height": 440,
  "id": "db42bad2-0f34-4a4f-8c7f-57a3ac743afe",
  "kind": "section",
  "points": [],
  "project_id": "p-web",
  "shape": "",
  "text": "Launch week",
  "to_id": null,
  "version": 1,
  "width": 760,
  "x": -40,
  "y": -60,
  "z": 0
}
```

- `text` holds a note's words, a section's title or an arrow's label.
- `shape` is set only for shapes. `points` is set only for pen lines, as `[x, y]` pairs from the line's top-left corner.
- `from_id` and `to_id` are set only for arrows. Arrows keep 0 for place and size.
- Sections and the other kinds have separate stacks. So a section and a note can both have `z` 0.

The agent tools show a shorter shape. They leave out `project_id` and use `from` and `to` for arrow ends. They also drop the fields a kind never uses. An add echoes back the `ref` it was sent.

## Command forms

Every command prints JSON and exits 0. A refusal prints `openboard: <message>` on stderr and exits 1.

| Command | Tool it runs |
|---|---|
| `openboard board WEB` or `openboard board list WEB` | `list_board` |
| `openboard board add WEB <KIND> --text … --x … --y … --width … --height … [--color …] [--shape …] [--points '<JSON>'] [--from …] [--to …] [--ref …]` | `add_board_items` with one item |
| `openboard board add WEB --items '<JSON array>'` | `add_board_items` |
| `openboard board edit WEB <ID> --version <N> [--text …] [--x …] …` | `update_board_items` with one change |
| `openboard board edit WEB --items '<JSON array>'` | `update_board_items` |
| `openboard board restack <ID> <INDEX> --version <N>` | `restack_board_item` |
| `openboard board remove WEB <ID>… --yes` | `remove_board_items`, command only |

### Seen in the runs

Add one note.

```
$ openboard board add WEB note --text "Book venue" --x 0 --y 0 --width 160 --height 120
[
  {
    "color": "yellow",
    "height": 120,
    "id": "75ddc9e7-34f4-4e9c-b9f2-5508deb5ac7b",
    "kind": "note",
    "text": "Book venue",
    "version": 1,
    "width": 160,
    "x": 0,
    "y": 0,
    "z": 0
  }
]
exit 0
```

Add a note, a section and an arrow in one call. The arrow names the others by `ref`. The reply turns refs into ids.

```
$ openboard board add WEB --items '[{"ref":"invites","kind":"note","text":"Send invites","x":224,"y":0,"width":160,"height":120,"color":"pink"},{"ref":"week","kind":"section","text":"Launch week","x":-40,"y":-60,"width":760,"height":440,"color":"blue"},{"kind":"arrow","from":"invites","to":"week","text":"then"}]'
```

The arrow in the reply was:

```json
{
  "color": "ink",
  "from": "87697c55-d445-436b-94b8-f603b5870e3d",
  "id": "0e5fd899-96c4-4874-bac2-d43ee8dbb612",
  "kind": "arrow",
  "text": "then",
  "to": "db42bad2-0f34-4a4f-8c7f-57a3ac743afe",
  "version": 1,
  "z": 2
}
```

Change the note at version 1. It comes back at version 2.

```
$ openboard board edit WEB 75ddc9e7-34f4-4e9c-b9f2-5508deb5ac7b --version 1 --text "Book venue by Friday"
… "text": "Book venue by Friday", "version": 2 …
exit 0
```

Send the old version again. Nothing is saved.

```
$ openboard board edit WEB 75ddc9e7-34f4-4e9c-b9f2-5508deb5ac7b --version 1 --x 400
openboard: Item 75ddc9e7-34f4-4e9c-b9f2-5508deb5ac7b changed since you read it. Read the board again.
exit 1
```

Restack "Send invites" to the back of its stack. Only its version rose, from 1 to 2. The reply was the whole board.

Remove without and with `--yes`. The joined arrow went too.

```
$ openboard board remove WEB 75ddc9e7-34f4-4e9c-b9f2-5508deb5ac7b
openboard: Removing items needs --yes.
exit 1

$ openboard board remove WEB 75ddc9e7-34f4-4e9c-b9f2-5508deb5ac7b --yes
{
  "removed": [
    "75ddc9e7-34f4-4e9c-b9f2-5508deb5ac7b",
    "6e30dfbf-43b1-478b-9b31-72c320261f67"
  ]
}
exit 0
```

## MCP tools

`tools/list` returned these names, in this order:

`list_projects`, `list_tasks`, `get_task`, `search_tasks`, `create_task`, `update_task`, `archive_task`, `restore_task`, `list_board`, `add_board_items`, `update_board_items`, `restack_board_item`.

There is no removal tool. Calling `remove_board_items` through MCP answered `isError: true` with "Unknown tool 'remove_board_items'."

| Tool | Arguments |
|---|---|
| `list_board` | `project` |
| `add_board_items` | `project`, `items`: up to 50 of `{ref, kind, x, y, width, height, text, color, shape, points, from, to}`. `kind` is required. Width and height are required except for arrows. |
| `update_board_items` | `project`, `items`: up to 50 of `{id, version, x, y, width, height, text, color, shape, points}` |
| `restack_board_item` | `id`, `version`, `index` |

Seen in the run: an `add_board_items` call with a note, a diamond shape and an arrow between them by ref. It answered `isError: false` with all three at version 1. The `initialize` answer carries the guide, and the guide has a Whiteboard part.

## Refusals seen

Each line is a real message from the runs. The code is the SRS name for it. The engine never sends the code.

| Code | Kind | Sent | Message |
|---|---|---|---|
| wb_version_clash | Conflict | an edit at version 1 after version 2 was saved | Item {id} changed since you read it. Read the board again. |
| wb_bad_size | InvalidInput | width 23, width 4,001, width 160.5 | Sizes must be whole numbers from 24 to 4,000. |
| wb_out_of_range | InvalidInput | x 100,001 | Positions must be whole numbers from -100,000 to 100,000. |
| wb_bad_colour | InvalidInput | colour orange on a note | 'orange' is not a board colour. Use one of: yellow, peach, pink, green, blue, purple, white. |
| wb_name_too_long | InvalidInput | a section title of 81 characters | A title or label can be at most 80 characters. |
| wb_bad_size (points) | InvalidInput | a pen line of 1 point | A pen line needs 2 to 4,000 points. |
| wb_too_many | InvalidInput | 51 items in one add | Send at most 50 items in one call. |
| wb_remove_unconfirmed | refused by the command | remove without `--yes` | Removing items needs --yes. |
| (command only) | refused by the command | `board edit WEB <ID> --version 1 --widht 300`, also `--colour`, `--kind` and `--yes` on edit, `--version` on add, `--verison` on restack, `--all` on list | Unknown option --widht for `openboard board edit`. Run `openboard help`. |
| (command only) | refused by the command | `board edit WEB <ID> --version 1` with no change | Nothing to change. Give at least one of --x, --y, --width, --height, --text, --color, --shape or --points. |
| wb_item_missing | NotFound | an edit of `no-such-item` | Nothing found with id no-such-item. |
| wb_project_missing | InvalidInput | `openboard board NOPE` | No project 'NOPE'. Projects: WEB (Website Launch). |
| wb_import_bad_item | Import | an export with one note set to orange | Item {id} in the file breaks a board rule: 'orange' is not a board colour. Use one of: yellow, peach, pink, green, blue, purple, white. |

Width 24 and width 4,000 were both saved. After every refusal the board held the same items as before.

## Export and import

- Export files are now version 9. They carry a `board_items` list. The run exported 8 items.
- A Replace import into a fresh store gave `ImportSummary { projects: 1, tasks: 0, board_items: 8, dropped_board_items: 0 }`. The board matched the original, ids and versions included.
- A one-project export held 1 project and its 8 board items.
- A version 8 file with no `board_items` imported, and the board read as 0 items.
- A file with one extra arrow pointing at a missing item imported with `board_items: 8, dropped_board_items: 1`.
- The Merge import with the orange note was refused, and the store did not change.

`ImportSummary` gains `boardItems` and `droppedBoardItems` in Swift. The app's import message does not show them yet. That belongs to the FE work.

## Upgrade of an existing file

On first open, the command added the board table to an empty store. Then `fork_schema` held `whiteboard|1` and `PRAGMA user_version` stayed 8. Igor's own counter is never touched.

## Changelog

| Date | Change |
|---|---|
| 2026-12-07 | Written from the slice 1 engine runs. |
| 2026-12-08 | Shield round 2 added two command refusals from real runs: unknown options and an edit with nothing to change. |
