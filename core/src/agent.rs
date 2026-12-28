//! What agents use: the `openboard` command and its MCP server (`openboard mcp`) both call `call`
//! with a tool name and JSON arguments, and get JSON back. Everything goes through `ProjectStore`, so
//! agents follow the same rules as the app and every edit lands in the task's history.
//!
//! Agents name things the way people see them: projects by key (`WEB`), tasks by id (`WEB-12`), lanes
//! by name or status ("In Progress", "doing"), labels and modules by name.

use std::sync::Arc;

use serde_json::{Map, Value, json};

use crate::error::CoreError;
use crate::model::{Lane, Module, Priority, Project, TaskItem, TaskKind, TaskLabel, TaskStatus};
use crate::setup::status_word;
use crate::store::ProjectStore;
use crate::whiteboard::{self, BoardItem, BoardItemChange, BoardItemKind, BoardPoint, NewBoardItem};

mod setup;

const AGENTS_MD: &str = include_str!("../../AGENTS.md");
/// Where the guide ends in `AGENTS.md`; what follows is for people and agents changing OpenBoard's code.
const GUIDE_END: &str = "<!-- The app's built-in guide";

/// The guide for agents, shown by `openboard help` and sent to MCP clients when they connect: the
/// first part of `AGENTS.md`, up to its marker line.
pub fn guide() -> &'static str {
    AGENTS_MD.split(GUIDE_END).next().unwrap_or(AGENTS_MD).trim_end()
}

/// One tool: its name, what it does, and its JSON Schema, for `tools/list`.
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: fn() -> Value,
}

/// The tools for tasks and the whiteboard. `tools` adds the ones that set up projects. Mclord decided
/// (December 2026) that agents may delete over MCP too; the command still asks for `--yes`.
const TOOLS: &[Tool] = &[
    Tool {
        name: "list_projects",
        description: "List the projects with their keys (WEB in WEB-12), task counts, lanes, labels, and modules.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "archived": { "type": "boolean", "description": "List the archived projects instead" } }
            })
        },
    },
    Tool {
        name: "list_tasks",
        description: "List a project's work items, optionally only one status or lane, label, or module. Done items are left out unless include_done is true.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Project key, like WEB" },
                    "status": { "type": "string", "description": "Lane name or status: backlog, todo, doing, done" },
                    "label": { "type": "string" },
                    "module": { "type": "string" },
                    "include_done": { "type": "boolean" },
                    "archived": { "type": "boolean", "description": "List the archived work items instead" }
                },
                "required": ["project"]
            })
        },
    },
    Tool {
        name: "get_task",
        description: "Get one work item by id (WEB-12), with its notes and its change history.",
        schema: || json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] }),
    },
    Tool {
        name: "search_tasks",
        description: "Search work items in every project. Every word must match the title, notes, id, labels, module, or project.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "query": { "type": "string" }, "limit": { "type": "integer" } },
                "required": ["query"]
            })
        },
    },
    Tool {
        name: "create_task",
        description: "Create a work item. Lands in the first To Do lane unless status names another lane.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Project key, like WEB" },
                    "title": { "type": "string" },
                    "notes": { "type": "string" },
                    "status": { "type": "string", "description": "Lane name or status: backlog, todo, doing, done" },
                    "priority": { "type": "string", "enum": ["none", "low", "medium", "high", "urgent"] },
                    "type": { "type": "string", "enum": ["task", "bug", "feature", "improvement"] },
                    "due": { "type": "string", "description": "YYYY-MM-DD" },
                    "labels": { "type": "array", "items": { "type": "string" } },
                    "module": { "type": "string" },
                    "top": { "type": "boolean", "description": "Put it at the top of the lane" }
                },
                "required": ["project", "title"]
            })
        },
    },
    Tool {
        name: "update_task",
        description: "Change a work item. Only the fields given change. due or module set to an empty string clears them. labels replaces all labels; add_labels and remove_labels change some. append_notes adds a paragraph to the notes.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "Task id, like WEB-12" },
                    "title": { "type": "string" },
                    "notes": { "type": "string" },
                    "append_notes": { "type": "string" },
                    "status": { "type": "string", "description": "Lane name or status: backlog, todo, doing, done" },
                    "priority": { "type": "string", "enum": ["none", "low", "medium", "high", "urgent"] },
                    "type": { "type": "string", "enum": ["task", "bug", "feature", "improvement"] },
                    "due": { "type": "string", "description": "YYYY-MM-DD, or empty to clear" },
                    "labels": { "type": "array", "items": { "type": "string" } },
                    "add_labels": { "type": "array", "items": { "type": "string" } },
                    "remove_labels": { "type": "array", "items": { "type": "string" } },
                    "module": { "type": "string", "description": "Module name, or empty to clear" }
                },
                "required": ["id"]
            })
        },
    },
    Tool {
        name: "archive_task",
        description: "Archive a work item: it leaves the board, lists, and search but is kept, with its history, until restored. Use this instead of deleting duplicates or dropped work.",
        schema: || json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] }),
    },
    Tool {
        name: "restore_task",
        description: "Bring an archived work item back to the board, in the lane it left.",
        schema: || json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] }),
    },
    Tool {
        name: "list_board",
        description: "List every item on a project's whiteboard, back to front, with its id and version.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "project": { "type": "string", "description": "Project key, like WEB" } },
                "required": ["project"]
            })
        },
    },
    Tool {
        name: "add_board_items",
        description: "Add up to 50 items to a project's whiteboard, all or none. Arrows may join items in the same call by their ref. Read the board first: adds have no version, so sending the same add twice makes two copies.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Project key, like WEB" },
                    "items": {
                        "type": "array",
                        "maxItems": 50,
                        "items": {
                            "type": "object",
                            "properties": {
                                "ref": { "type": "string", "description": "Short name other items in this call can point at" },
                                "kind": { "type": "string", "enum": ["note", "shape", "text", "section", "arrow", "pen"] },
                                "x": { "type": "integer" },
                                "y": { "type": "integer" },
                                "width": { "type": "integer", "description": "24 to 4,000, or to 20,000 for a section. Not for arrows." },
                                "height": { "type": "integer", "description": "24 to 4,000, or to 20,000 for a section. Not for arrows." },
                                "text": { "type": "string", "description": "Words, a section title, or an arrow label" },
                                "color": {
                                    "type": "string",
                                    "enum": ["yellow", "peach", "pink", "green", "blue", "purple", "white", "ink", "black", "red", "orange", "teal"],
                                    "description": "Notes, shapes and sections take yellow to white. Text, arrows and pen lines take ink, black, white, red, orange, yellow, green, blue, purple, pink or teal."
                                },
                                "shape": {
                                    "type": "string",
                                    "enum": ["box", "rounded", "circle", "diamond", "curve", "curved-arrow", "thin", "medium", "thick",
                                        "system:14", "system:18", "system:24", "system:32", "system:48",
                                        "serif:14", "serif:18", "serif:24", "serif:32", "serif:48",
                                        "mono:14", "mono:18", "mono:24", "mono:32", "mono:48",
                                        "rounded:14", "rounded:18", "rounded:24", "rounded:32", "rounded:48"],
                                    "description": "Shapes take box, rounded, circle or diamond. Arrows take no shape for straight, curved-arrow for a curved arrowhead, or curve for a mind map link. Pen takes thin, medium or thick. Text takes a font and size such as serif:24."
                                },
                                "collapsed": { "type": "boolean", "description": "Notes only: hide the mind map cards under this one" },
                                "points": {
                                    "type": "array",
                                    "description": "Pen lines only: 2 to 4,000 [x, y] pairs inside the line's box",
                                    "items": { "type": "array", "items": { "type": "integer" }, "minItems": 2, "maxItems": 2 }
                                },
                                "from": { "type": "string", "description": "Arrow start: an item id or a ref" },
                                "to": { "type": "string", "description": "Arrow end: an item id or a ref" }
                            },
                            "required": ["kind"]
                        }
                    }
                },
                "required": ["project", "items"]
            })
        },
    },
    Tool {
        name: "update_board_items",
        description: "Change up to 50 whiteboard items, all or none. Each needs the version you last read; a newer saved version refuses the whole call. Only the fields given change.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Project key, like WEB" },
                    "items": {
                        "type": "array",
                        "maxItems": 50,
                        "items": {
                            "type": "object",
                            "properties": {
                                "id": { "type": "string" },
                                "version": { "type": "integer" },
                                "x": { "type": "integer" },
                                "y": { "type": "integer" },
                                "width": { "type": "integer" },
                                "height": { "type": "integer" },
                                "text": { "type": "string" },
                                "color": { "type": "string" },
                                "shape": { "type": "string", "description": "Shapes: box, rounded, circle or diamond. Arrows: empty, curved-arrow or curve. Pen: empty, thin, medium or thick. Text: empty or font:size." },
                                "collapsed": { "type": "boolean", "description": "Notes only: hide the mind map cards under this one" },
                                "points": { "type": "array", "items": { "type": "array", "items": { "type": "integer" } } }
                            },
                            "required": ["id", "version"]
                        }
                    }
                },
                "required": ["project", "items"]
            })
        },
    },
    Tool {
        name: "restack_board_item",
        description: "Move one whiteboard item in the stack. Index 0 is the back. Sections stay behind other items.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "string" },
                    "version": { "type": "integer" },
                    "index": { "type": "integer" }
                },
                "required": ["id", "version", "index"]
            })
        },
    },
    Tool {
        name: "delete_task",
        description: "Delete a work item and its history for good. It can't be undone. Prefer archive_task unless the user asked to delete.",
        schema: || json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] }),
    },
    Tool {
        name: "remove_board_items",
        description: "Delete whiteboard items for good, with the arrows joined to them. It can't be undone. Only when the user asked.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Project key, like WEB" },
                    "ids": { "type": "array", "items": { "type": "string" }, "minItems": 1 }
                },
                "required": ["project", "ids"]
            })
        },
    },
];

/// Every tool MCP clients see.
pub fn tools() -> impl Iterator<Item = &'static Tool> {
    TOOLS.iter().chain(setup::TOOLS)
}

/// What a client may do without asking its user, in MCP's own words.
fn annotations(tool: &str) -> Value {
    let starts = |words: &[&str]| words.iter().any(|word| tool.starts_with(word));
    if starts(&["list_", "get_", "search_"]) {
        json!({ "readOnlyHint": true })
    } else {
        json!({ "readOnlyHint": false, "destructiveHint": starts(&["delete_", "remove_"]) })
    }
}

/// Runs one tool.
pub fn call(store: &Arc<ProjectStore>, tool: &str, args: &Value) -> Result<Value, CoreError> {
    let args = Args(args.as_object().cloned().unwrap_or_default());
    match tool {
        "list_projects" => list_projects(store, &args),
        "list_tasks" => list_tasks(store, &args),
        "get_task" => get_task(store, &args),
        "search_tasks" => search_tasks(store, &args),
        "create_task" => create_task(store, &args),
        "update_task" => update_task(store, &args),
        "archive_task" => archive_task(store, &args),
        "restore_task" => restore_task(store, &args),
        "delete_task" => delete_task(store, &args),
        "list_board" => list_board(store, &args),
        "add_board_items" => add_board_items(store, &args),
        "update_board_items" => update_board_items(store, &args),
        "restack_board_item" => restack_board_item(store, &args),
        "remove_board_items" => remove_board_items(store, &args),
        other => setup::call(store, other, &args)
            .unwrap_or_else(|| Err(CoreError::invalid(format!("Unknown tool '{other}'.")))),
    }
}

struct Args(Map<String, Value>);

impl Args {
    fn text(&self, key: &str) -> Option<String> {
        match self.0.get(key)? {
            Value::String(text) => Some(text.clone()),
            Value::Null => Some(String::new()),
            other => Some(other.to_string()),
        }
    }

    fn required(&self, key: &str) -> Result<String, CoreError> {
        self.text(key)
            .filter(|text| !text.trim().is_empty())
            .ok_or_else(|| CoreError::invalid(format!("'{key}' is required.")))
    }

    fn flag(&self, key: &str) -> bool {
        self.0.get(key).and_then(Value::as_bool).unwrap_or(false)
    }

    fn list(&self, key: &str) -> Option<Vec<String>> {
        match self.0.get(key)? {
            Value::Array(items) => Some(items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect()),
            Value::String(text) => {
                Some(text.split(',').map(|part| part.trim().to_string()).filter(|p| !p.is_empty()).collect())
            }
            _ => None,
        }
    }
}

/// A project with what's needed to read its tasks.
struct Context {
    project: Project,
    lanes: Vec<Lane>,
    labels: Vec<TaskLabel>,
    modules: Vec<Module>,
}

impl Context {
    fn load(store: &ProjectStore, project: Project) -> Result<Self, CoreError> {
        Ok(Context {
            lanes: store.lanes(project.id.clone())?,
            labels: store.labels(project.id.clone())?,
            modules: store.modules(project.id.clone())?,
            project,
        })
    }

    fn task_json(&self, task: &TaskItem, full: bool) -> Value {
        let lane = self.lanes.iter().find(|lane| lane.id == task.lane_id);
        let mut value = json!({
            "id": format!("{}-{}", self.project.key, task.number),
            "title": task.title,
            "status": lane.map(|lane| lane.status.as_str()).unwrap_or(task.status.as_str()),
            "lane": lane.map(|lane| lane.name.as_str()).unwrap_or(""),
            "type": task.kind.as_str(),
            "priority": task.priority.as_str(),
            "due": task.due_date,
            "labels": task.label_ids.iter()
                .filter_map(|id| self.labels.iter().find(|label| &label.id == id).map(|label| label.name.clone()))
                .collect::<Vec<_>>(),
            "module": task.module_id.as_ref()
                .and_then(|id| self.modules.iter().find(|module| &module.id == id).map(|module| module.name.clone())),
        });
        if task.number == 0 {
            value["id"] = json!(format!("task:{}", task.id));
            value["display_id"] = Value::Null;
            value["sync_state"] = json!("pending");
        }
        if task.archived_at.is_some() {
            value["archived"] = json!(true);
        }
        if full {
            value["project"] = json!(self.project.name);
            value["notes"] = json!(task.notes);
            value["created_at"] = json!(task.created_at);
            value["completed_at"] = json!(task.completed_at);
        } else if !task.notes.is_empty() {
            value["has_notes"] = json!(true);
        }
        value
    }

    /// A lane by name ("In Progress") or status word ("doing", "to do", "done").
    fn lane(&self, wanted: &str) -> Result<&Lane, CoreError> {
        let wanted = wanted.trim().to_lowercase();
        if let Some(lane) = self.lanes.iter().find(|lane| lane.name.to_lowercase() == wanted) {
            return Ok(lane);
        }
        status_word(&wanted).and_then(|status| self.lanes.iter().find(|lane| lane.status == status)).ok_or_else(|| {
            let names: Vec<&str> = self.lanes.iter().map(|lane| lane.name.as_str()).collect();
            CoreError::invalid(format!("No lane '{wanted}' in {}. Lanes: {}.", self.project.key, names.join(", ")))
        })
    }

    /// For filtering: the lane with this name, or every lane with this status ("doing" is In Progress
    /// and Review).
    fn lanes_matching(&self, wanted: &str) -> Result<Vec<String>, CoreError> {
        let lane = self.lane(wanted)?;
        if lane.name.eq_ignore_ascii_case(wanted.trim()) {
            return Ok(vec![lane.id.clone()]);
        }
        Ok(self.lanes.iter().filter(|other| other.status == lane.status).map(|other| other.id.clone()).collect())
    }

    fn label_ids(&self, names: &[String]) -> Result<Vec<String>, CoreError> {
        names
            .iter()
            .map(|name| {
                self.labels
                    .iter()
                    .find(|label| label.name.eq_ignore_ascii_case(name.trim()))
                    .map(|label| label.id.clone())
                    .ok_or_else(|| {
                        let known: Vec<&str> = self.labels.iter().map(|label| label.name.as_str()).collect();
                        CoreError::invalid(format!(
                            "No label '{name}' in {}. Labels: {}.",
                            self.project.key,
                            if known.is_empty() { "none yet".to_string() } else { known.join(", ") }
                        ))
                    })
            })
            .collect()
    }

    fn module_id(&self, name: &str) -> Result<Option<String>, CoreError> {
        if name.trim().is_empty() {
            return Ok(None);
        }
        self.modules
            .iter()
            .find(|module| module.name.eq_ignore_ascii_case(name.trim()))
            .map(|module| Some(module.id.clone()))
            .ok_or_else(|| {
                let known: Vec<&str> = self.modules.iter().map(|module| module.name.as_str()).collect();
                CoreError::invalid(format!(
                    "No module '{name}' in {}. Modules: {}.",
                    self.project.key,
                    if known.is_empty() { "none yet".to_string() } else { known.join(", ") }
                ))
            })
    }
}

fn project_by_key(store: &ProjectStore, key: &str) -> Result<Project, CoreError> {
    let projects = store.projects(true)?;
    projects
        .iter()
        .find(|project| project.key.eq_ignore_ascii_case(key.trim()))
        .or_else(|| projects.iter().find(|project| project.name.eq_ignore_ascii_case(key.trim())))
        .cloned()
        .ok_or_else(|| {
            let keys: Vec<String> =
                projects.iter().filter(|p| !p.archived).map(|p| format!("{} ({})", p.key, p.name)).collect();
            let known = if keys.is_empty() { "none yet".to_string() } else { keys.join(", ") };
            CoreError::invalid(format!("No project '{key}'. Projects: {known}."))
        })
}

/// `WEB-12` → the project's context and the task.
fn find_task(store: &ProjectStore, id: &str) -> Result<(Context, TaskItem), CoreError> {
    let id = id.trim();
    if let Some(uuid) = id.strip_prefix("task:") {
        let uuid = uuid::Uuid::parse_str(uuid).map_err(|_| CoreError::invalid("Invalid task reference."))?;
        let task = crate::db::task(&store.connection(), &uuid.to_string())?;
        let project = crate::db::project(&store.connection(), &task.project_id)?;
        return Ok((Context::load(store, project)?, task));
    }
    let (key, number) = id
        .rsplit_once('-')
        .and_then(|(key, number)| number.parse::<i64>().ok().filter(|number| *number > 0).map(|number| (key, number)))
        .ok_or_else(|| CoreError::invalid(format!("'{id}' is not a task id. Ids look like WEB-12.")))?;
    let context = Context::load(store, project_by_key(store, key)?)?;
    let task = store
        .tasks(context.project.id.clone())?
        .into_iter()
        .chain(store.archived_tasks(context.project.id.clone())?)
        .find(|task| task.number == number)
        .ok_or_else(|| CoreError::invalid(format!("No task {id}.")))?;
    Ok((context, task))
}

fn parse_priority(text: &str) -> Result<Priority, CoreError> {
    let text = text.trim().to_lowercase();
    let text = if text == "no priority" || text.is_empty() { "none".to_string() } else { text };
    Priority::parse(&text)
        .ok_or_else(|| CoreError::invalid(format!("Priority '{text}' is not one of none, low, medium, high, urgent.")))
}

fn parse_kind(text: &str) -> Result<TaskKind, CoreError> {
    let text = text.trim().to_lowercase();
    TaskKind::parse(&text)
        .ok_or_else(|| CoreError::invalid(format!("Type '{text}' is not one of task, bug, feature, improvement.")))
}

fn list_projects(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let mut projects = Vec::new();
    let archived = args.flag("archived");
    for project in store.projects(archived)?.into_iter().filter(|project| project.archived == archived) {
        let context = Context::load(store, project)?;
        let tasks = store.tasks(context.project.id.clone())?;
        let open = tasks.iter().filter(|task| task.status != TaskStatus::Done).count();
        projects.push(json!({
            "key": context.project.key,
            "name": context.project.name,
            "open_tasks": open,
            "done_tasks": tasks.len() - open,
            "lanes": context.lanes.iter().map(|lane| json!({ "name": lane.name, "status": lane.status.as_str() })).collect::<Vec<_>>(),
            "labels": context.labels.iter().map(|label| label.name.clone()).collect::<Vec<_>>(),
            "modules": context.modules.iter().map(|module| module.name.clone()).collect::<Vec<_>>(),
        }));
    }
    Ok(json!(projects))
}

fn list_tasks(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let context = Context::load(store, project_by_key(store, &args.required("project")?)?)?;
    let lanes = args.text("status").filter(|s| !s.is_empty()).map(|s| context.lanes_matching(&s)).transpose()?;
    // The command sends `labels` (from --label); MCP sends `label`.
    let label_names = args.text("label").filter(|s| !s.is_empty()).map(|s| vec![s]).or_else(|| args.list("labels"));
    let label = label_names.filter(|names| !names.is_empty()).map(|names| context.label_ids(&names)).transpose()?;
    let module = args.text("module").filter(|s| !s.is_empty()).map(|s| context.module_id(&s)).transpose()?.flatten();
    let include_done = args.flag("include_done")
        || lanes.as_ref().is_some_and(|ids| {
            context.lanes.iter().any(|lane| ids.contains(&lane.id) && lane.status == TaskStatus::Done)
        });
    if args.flag("archived") {
        let archived = store.archived_tasks(context.project.id.clone())?;
        return Ok(json!(archived.iter().map(|task| context.task_json(task, false)).collect::<Vec<_>>()));
    }
    // Board order: lane by lane, then each lane's order.
    let mut tasks = store.tasks(context.project.id.clone())?;
    tasks.sort_by_key(|task| {
        (context.lanes.iter().position(|lane| lane.id == task.lane_id).unwrap_or(usize::MAX), task.sort_order)
    });
    let listed: Vec<Value> = tasks
        .iter()
        .filter(|task| include_done || task.status != TaskStatus::Done)
        .filter(|task| lanes.as_ref().is_none_or(|ids| ids.contains(&task.lane_id)))
        .filter(|task| label.as_ref().is_none_or(|ids| ids.iter().all(|id| task.label_ids.contains(id))))
        .filter(|task| module.as_ref().is_none_or(|id| task.module_id.as_ref() == Some(id)))
        .map(|task| context.task_json(task, false))
        .collect();
    Ok(json!(listed))
}

fn get_task(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let (context, task) = find_task(store, &args.required("id")?)?;
    let mut value = context.task_json(&task, true);
    value["history"] = json!(
        store
            .task_history(task.id.clone())?
            .into_iter()
            .map(|change| json!({ "at": change.at, "field": change.field, "from": change.old_value, "to": change.new_value }))
            .collect::<Vec<_>>()
    );
    Ok(value)
}

fn search_tasks(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let limit = args.0.get("limit").and_then(Value::as_u64).unwrap_or(20).min(100) as u32;
    let found = store.search(args.required("query")?, limit)?;
    let projects = store.projects(false)?;
    let mut results = Vec::new();
    for task in found.tasks {
        if let Some(project) = projects.iter().find(|project| project.id == task.project_id) {
            results.push(Context::load(store, project.clone())?.task_json(&task, false));
        }
    }
    Ok(json!(results))
}

fn create_task(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let context = Context::load(store, project_by_key(store, &args.required("project")?)?)?;
    let lane = match args.text("status").filter(|s| !s.is_empty()) {
        Some(status) => context.lane(&status)?.clone(),
        None => context.lane("todo").or_else(|_| context.lane("backlog"))?.clone(),
    };
    // Check everything before creating, so a bad label leaves no half-made task behind.
    let labels = args.list("labels").map(|names| context.label_ids(&names)).transpose()?;
    let module = args.text("module").map(|name| context.module_id(&name)).transpose()?.flatten();
    let priority = args.text("priority").map(|p| parse_priority(&p)).transpose()?;
    let kind = args.text("type").map(|k| parse_kind(&k)).transpose()?;
    let due = args.text("due").filter(|d| !d.trim().is_empty());
    if let Some(due) = &due {
        crate::model::validate_date(due)?;
    }

    if store.is_sync_pilot()? {
        let fields = crate::sync::TaskFields {
            title: args.required("title")?,
            notes: args.text("notes").unwrap_or_default(),
            kind: kind.unwrap_or(TaskKind::Task),
            priority: priority.unwrap_or(Priority::NoPriority),
            due_date: due,
        };
        let labels = labels.unwrap_or_default();
        let task = if labels.is_empty() && module.is_none() {
            store.sync_pilot_create_task(lane.id, args.flag("top"), fields)?
        } else {
            store.create_configured_task(lane.id, args.flag("top"), fields, module, labels)?
        };
        return Ok(context.task_json(&task, true));
    }

    let created = store.create_task(lane.id.clone(), args.required("title")?, args.flag("top"))?;
    let task = TaskItem {
        notes: args.text("notes").unwrap_or_default(),
        priority: priority.unwrap_or(created.priority),
        kind: kind.unwrap_or(created.kind),
        due_date: due,
        module_id: module,
        ..created.clone()
    };
    let mut task = if task != created { store.update_task(task)? } else { task };
    if let Some(labels) = labels.filter(|labels| !labels.is_empty()) {
        task = store.set_task_labels(task.id.clone(), labels)?;
    }
    Ok(context.task_json(&task, true))
}

fn update_task(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let (context, saved) = find_task(store, &args.required("id")?)?;
    let mut task = saved.clone();
    if let Some(title) = args.text("title") {
        task.title = title;
    }
    if let Some(notes) = args.text("notes") {
        task.notes = notes;
    }
    if let Some(more) = args.text("append_notes").filter(|text| !text.trim().is_empty()) {
        task.notes = if task.notes.trim().is_empty() { more } else { format!("{}\n\n{}", task.notes.trim_end(), more) };
    }
    if let Some(priority) = args.text("priority") {
        task.priority = parse_priority(&priority)?;
    }
    if let Some(kind) = args.text("type") {
        task.kind = parse_kind(&kind)?;
    }
    if let Some(due) = args.text("due") {
        task.due_date = if due.trim().is_empty() { None } else { Some(due.trim().to_string()) };
    }
    if let Some(module) = args.text("module") {
        task.module_id = context.module_id(&module)?;
    }
    let mut labels = task.label_ids.clone();
    if let Some(names) = args.list("labels") {
        labels = context.label_ids(&names)?;
    }
    for id in args.list("add_labels").map(|names| context.label_ids(&names)).transpose()?.unwrap_or_default() {
        if !labels.contains(&id) {
            labels.push(id);
        }
    }
    let removed = args.list("remove_labels").map(|names| context.label_ids(&names)).transpose()?.unwrap_or_default();
    labels.retain(|id| !removed.contains(id));
    let lane =
        args.text("status").filter(|s| !s.is_empty()).map(|status| context.lane(&status).cloned()).transpose()?;

    let mut sorted_old = saved.label_ids.clone();
    sorted_old.sort();
    let mut sorted_new = labels.clone();
    sorted_new.sort();
    if store.is_sync_pilot()?
        && (sorted_old != sorted_new
            || task.module_id != saved.module_id
            || (task != saved && lane.as_ref().is_some_and(|lane| lane.id != saved.lane_id)))
    {
        let task = store.edit_configured_task(task, labels, lane.map(|lane| lane.id))?;
        return Ok(context.task_json(&task, true));
    }
    if task != saved {
        task = store.update_task(task)?;
    }
    if sorted_old != sorted_new {
        task = store.set_task_labels(task.id.clone(), labels)?;
    }
    if let Some(lane) = lane.filter(|lane| lane.id != task.lane_id) {
        task = store.move_task(task.id.clone(), lane.id, 0)?;
    }
    Ok(context.task_json(&task, true))
}

fn archive_task(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let (context, task) = find_task(store, &args.required("id")?)?;
    Ok(context.task_json(&store.archive_task(task.id)?, true))
}

fn restore_task(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let (context, task) = find_task(store, &args.required("id")?)?;
    Ok(context.task_json(&store.restore_task(task.id)?, true))
}

fn delete_task(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let (context, task) = find_task(store, &args.required("id")?)?;
    let id = format!("{}-{}", context.project.key, task.number);
    store.delete_task(task.id)?;
    Ok(json!({ "deleted": id }))
}

// MARK: Whiteboard

/// The most items one agent call may add or change. The app has no such cap, so it can move a section
/// holding many items in one step.
const MAX_BATCH: usize = 50;
const BOARD_USAGE: &str = "board <PROJECT> | board add <PROJECT> <KIND> [--text …] [--x …] [--y …] [--width …] [--height …] \
     [--color …] | board add <PROJECT> --items '<JSON>' | board edit <PROJECT> <ID> --version <N> [--text …] … | \
     board edit <PROJECT> --items '<JSON>' | board restack <ID> <INDEX> --version <N> | board remove <PROJECT> <ID>… --yes";

fn board_item_json(item: &BoardItem) -> Value {
    let mut value = json!({ "id": item.id, "kind": item.kind.as_str() });
    if item.kind != BoardItemKind::Arrow {
        value["x"] = json!(item.x);
        value["y"] = json!(item.y);
        value["width"] = json!(item.width);
        value["height"] = json!(item.height);
    }
    if item.kind != BoardItemKind::Pen {
        value["text"] = json!(item.text);
    }
    value["color"] = json!(item.color);
    match item.kind {
        BoardItemKind::Shape => value["shape"] = json!(item.shape),
        BoardItemKind::Pen => value["points"] = json!(item.points),
        BoardItemKind::Arrow => {
            value["from"] = json!(item.from_id);
            value["to"] = json!(item.to_id);
            value["shape"] = json!(item.shape);
        }
        BoardItemKind::Note => value["collapsed"] = json!(item.collapsed),
        _ => {}
    }
    value["z"] = json!(item.z);
    value["version"] = json!(item.version);
    value
}

fn board_json(items: &[BoardItem]) -> Value {
    json!(items.iter().map(board_item_json).collect::<Vec<_>>())
}

fn board_batch(args: &Args) -> Result<Vec<Map<String, Value>>, CoreError> {
    batch(args, "[{\"kind\": \"note\", …}]")
}

/// The `items` list of a call: a JSON array, or a string holding one (from `--items`).
fn batch(args: &Args, example: &str) -> Result<Vec<Map<String, Value>>, CoreError> {
    let not_a_list = || CoreError::invalid(format!("'items' must be a JSON array of items, like {example}."));
    let items = match args.0.get("items") {
        None => return Err(CoreError::invalid("'items' is required.")),
        Some(Value::Array(items)) => items.clone(),
        Some(Value::String(text)) => match serde_json::from_str(text) {
            Ok(Value::Array(items)) => items,
            _ => return Err(not_a_list()),
        },
        Some(_) => return Err(not_a_list()),
    };
    if items.is_empty() {
        return Err(CoreError::invalid("'items' needs at least one item."));
    }
    if items.len() > MAX_BATCH {
        return Err(CoreError::invalid("Send at most 50 items in one call."));
    }
    items
        .into_iter()
        .map(|item| match item {
            Value::Object(item) => Ok(item),
            _ => Err(CoreError::invalid("Each item must be a JSON object.")),
        })
        .collect()
}

/// A whole number. A decimal like 12.5, or anything else, gets the rule's own message.
fn whole(item: &Map<String, Value>, key: &str, message: &str) -> Result<Option<i64>, CoreError> {
    match item.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => number.as_i64().map(Some).ok_or_else(|| CoreError::invalid(message)),
        Some(Value::String(text)) => text.trim().parse().map(Some).map_err(|_| CoreError::invalid(message)),
        Some(_) => Err(CoreError::invalid(message)),
    }
}

/// True or false, as JSON or as the words "true" and "false" (from `--collapsed`).
fn flag(item: &Map<String, Value>, key: &str) -> Result<Option<bool>, CoreError> {
    match item.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(value)) => Ok(Some(*value)),
        Some(Value::String(text)) => match text.trim().to_lowercase().as_str() {
            "true" => Ok(Some(true)),
            "false" => Ok(Some(false)),
            _ => Err(CoreError::invalid(format!("'{key}' must be true or false."))),
        },
        Some(_) => Err(CoreError::invalid(format!("'{key}' must be true or false."))),
    }
}

fn words(item: &Map<String, Value>, key: &str) -> Result<Option<String>, CoreError> {
    match item.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(CoreError::invalid(format!("'{key}' must be text."))),
    }
}

/// Pen points: `[[x, y], …]` of whole numbers, as JSON or a string holding it (from `--points`).
fn board_points(item: &Map<String, Value>) -> Result<Option<Vec<BoardPoint>>, CoreError> {
    let bad = || CoreError::invalid("Points must be pairs of whole numbers, like [[0, 0], [10, 4]].");
    let value = match item.get("points") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(text)) => serde_json::from_str(text).map_err(|_| bad())?,
        Some(value) => value.clone(),
    };
    serde_json::from_value::<Vec<(i64, i64)>>(value)
        .map(|pairs| Some(pairs.into_iter().map(BoardPoint::from).collect()))
        .map_err(|_| bad())
}

fn list_board(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let project = project_by_key(store, &args.required("project")?)?;
    Ok(board_json(&store.board_items(project.id)?))
}

fn add_board_items(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let project = project_by_key(store, &args.required("project")?)?;
    let mut new = Vec::new();
    for item in board_batch(args)? {
        let named = words(&item, "kind")?.unwrap_or_default().trim().to_lowercase();
        let kind = BoardItemKind::parse(&named).ok_or_else(|| {
            CoreError::invalid(format!(
                "'{named}' is not a board item kind. Use one of: note, shape, text, section, arrow, pen."
            ))
        })?;
        let size_message =
            if kind == BoardItemKind::Section { whiteboard::BAD_SECTION_SIZE } else { whiteboard::BAD_SIZE };
        let width = whole(&item, "width", size_message)?;
        let height = whole(&item, "height", size_message)?;
        let (width, height) = match (kind, width, height) {
            (BoardItemKind::Arrow, width, height) => (width.unwrap_or(0), height.unwrap_or(0)),
            (_, Some(width), Some(height)) => (width, height),
            _ => return Err(CoreError::invalid("Width and height are required for every kind except arrow.")),
        };
        new.push(NewBoardItem {
            ref_name: words(&item, "ref")?,
            kind,
            x: whole(&item, "x", whiteboard::OUT_OF_RANGE)?.unwrap_or(0),
            y: whole(&item, "y", whiteboard::OUT_OF_RANGE)?.unwrap_or(0),
            width,
            height,
            text: words(&item, "text")?.unwrap_or_default(),
            color: words(&item, "color")?.unwrap_or_default().to_lowercase(),
            shape: words(&item, "shape")?.unwrap_or_default().to_lowercase(),
            points: board_points(&item)?.unwrap_or_default(),
            from: words(&item, "from")?,
            to: words(&item, "to")?,
            collapsed: flag(&item, "collapsed")?.unwrap_or(false),
        });
    }
    let refs: Vec<Option<String>> = new.iter().map(|item| item.ref_name.clone()).collect();
    let added = store.add_board_items(project.id, new)?;
    let mut listed = Vec::with_capacity(added.len());
    for (item, name) in added.iter().zip(refs) {
        let mut value = board_item_json(item);
        if let Some(name) = name.filter(|name| !name.trim().is_empty()) {
            value["ref"] = json!(name);
        }
        listed.push(value);
    }
    Ok(json!(listed))
}

fn update_board_items(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let project = project_by_key(store, &args.required("project")?)?;
    let items = board_batch(args)?;
    let on_board: Vec<String> = store.board_items(project.id)?.into_iter().map(|item| item.id).collect();
    let mut changes = Vec::with_capacity(items.len());
    for item in items {
        if ["kind", "from", "to"].iter().any(|key| item.contains_key(*key)) {
            return Err(CoreError::invalid(
                "An item's kind and an arrow's ends can't change. Remove it and add a new one.",
            ));
        }
        let need = "Each change needs the item's 'id' and the 'version' you last read.";
        let id = words(&item, "id")?.filter(|id| !id.trim().is_empty()).ok_or_else(|| CoreError::invalid(need))?;
        let version =
            whole(&item, "version", "'version' must be a whole number.")?.ok_or_else(|| CoreError::invalid(need))?;
        // An id from another board reads as missing.
        if !on_board.contains(&id) {
            return Err(CoreError::not_found(&id));
        }
        changes.push(BoardItemChange {
            id,
            version,
            x: whole(&item, "x", whiteboard::OUT_OF_RANGE)?,
            y: whole(&item, "y", whiteboard::OUT_OF_RANGE)?,
            width: whole(&item, "width", whiteboard::BAD_SIZE)?,
            height: whole(&item, "height", whiteboard::BAD_SIZE)?,
            text: words(&item, "text")?,
            color: words(&item, "color")?.map(|color| color.to_lowercase()),
            shape: words(&item, "shape")?.map(|shape| shape.to_lowercase()),
            points: board_points(&item)?,
            collapsed: flag(&item, "collapsed")?,
        });
    }
    Ok(board_json(&store.update_board_items(changes)?))
}

fn restack_board_item(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let id = args.required("id")?;
    let version = whole(&args.0, "version", "'version' must be a whole number.")?
        .ok_or_else(|| CoreError::invalid("'version' is required: the version you last read."))?;
    let index = whole(&args.0, "index", "'index' must be a whole number from 0.")?
        .and_then(|index| u32::try_from(index).ok())
        .ok_or_else(|| CoreError::invalid("'index' must be a whole number from 0."))?;
    Ok(board_json(&store.restack_board_item(id, version, index)?))
}

fn remove_board_items(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let project = project_by_key(store, &args.required("project")?)?;
    let ids = args.list("ids").filter(|ids| !ids.is_empty()).ok_or_else(|| CoreError::invalid("'ids' is required."))?;
    let on_board: Vec<String> = store.board_items(project.id)?.into_iter().map(|item| item.id).collect();
    if let Some(missing) = ids.iter().find(|id| !on_board.contains(id)) {
        return Err(CoreError::not_found(missing));
    }
    Ok(json!({ "removed": store.remove_board_items(ids)? }))
}

/// `openboard board …` as a tool call. A lowercase word after `board` is a sub-command; anything else
/// is a project key.
fn parse_board_command(positional: &[String], options: &mut Map<String, Value>) -> Result<Command, CoreError> {
    let need = |count: usize| -> Result<(), CoreError> {
        if positional.len() < count {
            Err(CoreError::invalid(format!("Usage: openboard {BOARD_USAGE}")))
        } else {
            Ok(())
        }
    };
    need(1)?;
    // Moves the given options into one item, for the one-item forms of add and edit.
    let one_item = |options: &mut Map<String, Value>, item: &mut Map<String, Value>, keys: &[&str]| {
        for key in keys {
            if let Some(value) = options.remove(*key) {
                item.insert((*key).to_string(), value);
            }
        }
    };
    let mut empty_edit = false;
    let tool = match positional[0].as_str() {
        "add" => {
            need(2)?;
            options.insert("project".into(), json!(positional[1]));
            if !options.contains_key("items") {
                need(3)?;
                let mut item = Map::new();
                item.insert("kind".into(), json!(positional[2]));
                let keys =
                    ["ref", "x", "y", "width", "height", "text", "color", "shape", "points", "from", "to", "collapsed"];
                one_item(options, &mut item, &keys);
                options.insert("items".into(), json!([item]));
            }
            "add_board_items"
        }
        "edit" => {
            need(2)?;
            options.insert("project".into(), json!(positional[1]));
            if !options.contains_key("items") {
                need(3)?;
                let mut item = Map::new();
                item.insert("id".into(), json!(positional[2]));
                let keys = ["version", "x", "y", "width", "height", "text", "color", "shape", "points", "collapsed"];
                one_item(options, &mut item, &keys);
                // An edit that names no change would only raise the version. Refused below,
                // after any misspelt option, so the typo gets named first.
                empty_edit = !keys[1..].iter().any(|key| item.contains_key(*key));
                options.insert("items".into(), json!([item]));
            }
            "update_board_items"
        }
        "restack" => {
            need(3)?;
            options.insert("id".into(), json!(positional[1]));
            options.insert("index".into(), json!(positional[2]));
            "restack_board_item"
        }
        "remove" => {
            need(3)?;
            if options.remove("yes").is_none() {
                return Ok(Command::Refused("Removing items needs --yes.".into()));
            }
            options.insert("project".into(), json!(positional[1]));
            options.insert("ids".into(), json!(positional[2..]));
            "remove_board_items"
        }
        "list" => {
            need(2)?;
            options.insert("project".into(), json!(positional[1]));
            "list_board"
        }
        key => {
            options.insert("project".into(), json!(key));
            "list_board"
        }
    };
    // Anything left over was misspelt or does not belong to this command. Refuse it, so a typo
    // never passes as a saved change.
    let allowed: &[&str] = match tool {
        "add_board_items" | "update_board_items" => &["project", "items"],
        "remove_board_items" => &["project", "ids"],
        "restack_board_item" => &["id", "index", "version"],
        _ => &["project"],
    };
    if let Some(unknown) = options.keys().find(|key| !allowed.contains(&key.as_str())) {
        return Err(CoreError::invalid(format!(
            "Unknown option --{unknown} for `openboard board {}`. Run `openboard help`.",
            positional[0]
        )));
    }
    if empty_edit {
        return Err(CoreError::invalid(
            "Nothing to change. Give at least one of --x, --y, --width, --height, --text, --color, --shape, --points or --collapsed.",
        ));
    }
    Ok(Command::Tool(tool, Value::Object(std::mem::take(options))))
}

// MARK: MCP

/// Answers one MCP (JSON-RPC 2.0) message. Notifications get no answer.
pub fn handle_mcp(store: &Arc<ProjectStore>, message: &Value) -> Option<Value> {
    let id = message.get("id").cloned();
    let method = message.get("method").and_then(Value::as_str).unwrap_or("");
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or("2025-06-18"),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "openboard", "version": env!("CARGO_PKG_VERSION") },
            "instructions": guide(),
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({
            "tools": tools().map(|tool| json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": (tool.schema)(),
                "annotations": annotations(tool.name),
            })).collect::<Vec<_>>()
        })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            // Tool errors are answers the agent can read and fix, not protocol errors.
            let (text, is_error) = if tools().any(|tool| tool.name == name) {
                match call(store, name, &args) {
                    Ok(value) => (serde_json::to_string_pretty(&value).unwrap_or_default(), false),
                    Err(error) => (error.to_string(), true),
                }
            } else {
                (format!("Unknown tool '{name}'."), true)
            };
            Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": is_error }))
        }
        _ if id.is_none() => return None,
        _ => Err(json!({ "code": -32601, "message": format!("Method not found: {method}") })),
    };
    let id = id?;
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(error) => json!({ "jsonrpc": "2.0", "id": id, "error": error }),
    })
}

// MARK: Command line

/// What a command line asks for.
#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Mcp,
    Tool(&'static str, Value),
    /// Delete needs `--yes`; without it the command explains instead.
    Refused(String),
}

/// Turns `openboard edit WEB-12 --title X --add-label Bug` into a tool and its arguments. `--store`
/// is taken out before this.
pub fn parse_command(args: &[String]) -> Result<Command, CoreError> {
    let Some((command, rest)) = args.split_first() else { return Ok(Command::Help) };
    let mut positional = Vec::new();
    let mut options = Map::new();
    let mut index = 0;
    while index < rest.len() {
        let arg = &rest[index];
        if let Some(name) = arg.strip_prefix("--") {
            let key = name.replace('-', "_");
            match key.as_str() {
                "all" | "top" | "yes" | "archived" => {
                    options.insert(key, json!(true));
                }
                "no_due" => {
                    options.insert("due".into(), json!(""));
                }
                "no_module" => {
                    options.insert("module".into(), json!(""));
                }
                _ => {
                    let value =
                        rest.get(index + 1).ok_or_else(|| CoreError::invalid(format!("--{name} needs a value.")))?;
                    index += 1;
                    let key = match key.as_str() {
                        "label" => "labels".to_string(),
                        "add_label" => "add_labels".to_string(),
                        "remove_label" => "remove_labels".to_string(),
                        _ => key,
                    };
                    if key.ends_with("labels") {
                        let list = options.entry(key).or_insert_with(|| json!([]));
                        if let Some(items) = list.as_array_mut() {
                            items.extend(value.split(',').map(|part| json!(part.trim())));
                        }
                    } else if key == "limit" {
                        options.insert(
                            key,
                            json!(value.parse::<u64>().map_err(|_| CoreError::invalid("--limit takes a number."))?),
                        );
                    } else {
                        options.insert(key, json!(value));
                    }
                }
            }
        } else {
            positional.push(arg.clone());
        }
        index += 1;
    }
    let need = |count: usize, usage: &str| -> Result<(), CoreError> {
        if positional.len() < count { Err(CoreError::invalid(format!("Usage: openboard {usage}"))) } else { Ok(()) }
    };
    let tool = match command.as_str() {
        "help" | "--help" | "-h" => return Ok(Command::Help),
        "mcp" => return Ok(Command::Mcp),
        "projects" => "list_projects",
        "tasks" => {
            need(1, "tasks <PROJECT> [--status S] [--label L] [--module M] [--all]")?;
            options.insert("project".into(), json!(positional[0]));
            if options.remove("all").is_some() {
                options.insert("include_done".into(), json!(true));
            }
            "list_tasks"
        }
        "show" | "history" => {
            need(1, "show <ID>")?;
            options.insert("id".into(), json!(positional[0]));
            "get_task"
        }
        "search" => {
            need(1, "search <WORDS> [--limit N]")?;
            options.insert("query".into(), json!(positional.join(" ")));
            "search_tasks"
        }
        "add" => {
            need(
                2,
                "add <PROJECT> <TITLE> [--notes …] [--status …] [--priority …] [--type …] [--due …] [--label …] [--module …]",
            )?;
            options.insert("project".into(), json!(positional[0]));
            options.insert("title".into(), json!(positional[1..].join(" ")));
            "create_task"
        }
        "edit" => {
            need(1, "edit <ID> [--title …] [--notes …] [--append-notes …] [--status …] [--priority …] [--label …] …")?;
            options.insert("id".into(), json!(positional[0]));
            "update_task"
        }
        "move" => {
            need(2, "move <ID> <LANE OR STATUS>")?;
            options.insert("id".into(), json!(positional[0]));
            options.insert("status".into(), json!(positional[1..].join(" ")));
            "update_task"
        }
        "done" => {
            need(1, "done <ID>")?;
            options.insert("id".into(), json!(positional[0]));
            options.insert("status".into(), json!("done"));
            "update_task"
        }
        "archive" | "restore" => {
            need(1, &format!("{command} <ID>"))?;
            options.insert("id".into(), json!(positional[0]));
            if command == "archive" { "archive_task" } else { "restore_task" }
        }
        "delete" => {
            need(1, "delete <ID> --yes")?;
            if options.remove("yes").is_none() {
                return Ok(Command::Refused(format!(
                    "Deleting {} can't be undone. Run `openboard delete {} --yes` to confirm.",
                    positional[0], positional[0]
                )));
            }
            options.insert("id".into(), json!(positional[0]));
            "delete_task"
        }
        "board" => return parse_board_command(&positional, &mut options),
        "project" | "module" | "label" | "lane" => return setup::parse(command, &positional, &mut options),
        other => return Err(CoreError::invalid(format!("Unknown command '{other}'. Run `openboard help`."))),
    };
    Ok(Command::Tool(tool, Value::Object(options)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_built_in_guide_stops_before_the_notes_for_code_changes() {
        let guide = super::guide();
        assert!(guide.starts_with("# Working with OpenBoard tasks"));
        assert!(guide.contains("## Where the data is"));
        assert!(!guide.contains("Working on OpenBoard's code"));
        assert!(!guide.contains("<!--"));
    }

    use super::*;
    use crate::store::IN_MEMORY;

    fn store() -> Arc<ProjectStore> {
        let store = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let project = store.create_project("Website".into()).unwrap();
        let project = store.update_project(Project { key: "WEB".into(), ..project }).unwrap();
        store.create_label(project.id.clone(), "Bug".into(), "red".into()).unwrap();
        store.create_label(project.id.clone(), "Design".into(), "pink".into()).unwrap();
        store.create_module(project.id.clone(), "Launch".into(), String::new()).unwrap();
        store
    }

    fn run(store: &Arc<ProjectStore>, tool: &str, args: Value) -> Result<Value, CoreError> {
        call(store, tool, &args)
    }

    #[test]
    fn agents_create_edit_and_move_tasks_by_names() {
        let store = store();
        let created = run(
            &store,
            "create_task",
            json!({
                "project": "web", "title": "Fix the header", "priority": "high", "type": "bug",
                "labels": ["bug"], "module": "launch", "due": "2026-12-01", "notes": "Repro on Safari."
            }),
        )
        .unwrap();
        assert_eq!(created["id"], "WEB-1");
        assert_eq!((created["status"].as_str(), created["lane"].as_str()), (Some("todo"), Some("To Do")));
        assert_eq!((created["priority"].as_str(), created["type"].as_str()), (Some("high"), Some("bug")));
        assert_eq!(created["labels"], json!(["Bug"]));
        assert_eq!(created["module"], "Launch");

        let updated = run(
            &store,
            "update_task",
            json!({
                "id": "web-1", "title": "Fix the sticky header", "append_notes": "Also on Chrome.",
                "add_labels": ["Design"], "remove_labels": ["Bug"], "status": "In Progress", "due": ""
            }),
        )
        .unwrap();
        assert_eq!(updated["title"], "Fix the sticky header");
        assert_eq!(updated["notes"], "Repro on Safari.\n\nAlso on Chrome.");
        assert_eq!(updated["labels"], json!(["Design"]));
        assert_eq!(updated["status"], "doing");
        assert_eq!(updated["due"], Value::Null);

        let task = run(&store, "get_task", json!({ "id": "WEB-1" })).unwrap();
        let fields: Vec<&str> =
            task["history"].as_array().unwrap().iter().filter_map(|c| c["field"].as_str()).collect();
        for field in ["created", "title", "notes", "labels", "status", "due date", "priority", "type", "module"] {
            assert!(fields.contains(&field), "history has no {field}: {fields:?}");
        }

        let web = store.projects(false).unwrap().remove(0);
        store.create_lane(web.id.clone(), "Review".into(), TaskStatus::Doing).unwrap();
        run(
            &store,
            "create_task",
            json!({ "project": "WEB", "title": "In review", "status": "Review", "labels": "Bug" }),
        )
        .unwrap();
        let doing = run(&store, "list_tasks", json!({ "project": "WEB", "status": "doing" })).unwrap();
        assert_eq!(doing.as_array().unwrap().len(), 2, "doing covers In Progress and Review: {doing}");
        assert_eq!(
            run(&store, "list_tasks", json!({ "project": "WEB", "status": "review" }))
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            run(&store, "list_tasks", json!({ "project": "WEB", "labels": ["Bug"] })).unwrap()[0]["id"],
            "WEB-2"
        );
        assert!(run(&store, "list_tasks", json!({ "project": "WEB", "label": "Nope" })).is_err());
        run(&store, "delete_task", json!({ "id": "WEB-2" })).unwrap();

        run(&store, "update_task", json!({ "id": "WEB-1", "status": "done" })).unwrap();
        assert_eq!(run(&store, "list_tasks", json!({ "project": "WEB" })).unwrap(), json!([]));
        assert_eq!(
            run(&store, "list_tasks", json!({ "project": "WEB", "include_done": true }))
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            run(&store, "list_tasks", json!({ "project": "WEB", "status": "done" })).unwrap().as_array().unwrap().len(),
            1
        );
        assert_eq!(run(&store, "search_tasks", json!({ "query": "sticky" })).unwrap()[0]["id"], "WEB-1");
        assert_eq!(run(&store, "list_projects", json!({})).unwrap()[0]["done_tasks"], 1);
    }

    #[test]
    fn bad_names_explain_what_exists_and_change_nothing() {
        let store = store();
        let error =
            run(&store, "create_task", json!({ "project": "WEB", "title": "X", "labels": ["Nope"] })).unwrap_err();
        assert!(error.to_string().contains("Labels: Bug, Design"), "{error}");
        assert!(
            run(&store, "list_tasks", json!({ "project": "WEB", "include_done": true }))
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty()
        );

        assert!(
            run(&store, "create_task", json!({ "project": "NOPE", "title": "X" }))
                .unwrap_err()
                .to_string()
                .contains("WEB (Website)")
        );
        assert!(run(&store, "get_task", json!({ "id": "WEB" })).unwrap_err().to_string().contains("look like WEB-12"));
        assert!(run(&store, "update_task", json!({ "id": "WEB-9" })).is_err());
        assert!(
            run(&store, "create_task", json!({ "project": "WEB", "title": "X", "status": "later" }))
                .unwrap_err()
                .to_string()
                .contains("Lanes:")
        );
        assert!(run(&store, "create_task", json!({ "project": "WEB", "title": "X", "priority": "huge" })).is_err());
        assert!(run(&store, "create_task", json!({ "project": "WEB", "title": "X", "due": "2026-13-01" })).is_err());
        assert!(run(&store, "create_task", json!({ "project": "WEB", "title": "  " })).is_err());
        assert!(
            run(&store, "list_tasks", json!({ "project": "WEB", "include_done": true }))
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty()
        );

        run(&store, "create_task", json!({ "project": "WEB", "title": "Keep" })).unwrap();
        // Archive hides it, get_task still finds it, restore brings it back.
        assert_eq!(run(&store, "archive_task", json!({ "id": "WEB-1" })).unwrap()["archived"], true);
        assert!(run(&store, "list_tasks", json!({ "project": "WEB" })).unwrap().as_array().unwrap().is_empty());
        assert_eq!(run(&store, "list_tasks", json!({ "project": "WEB", "archived": true })).unwrap()[0]["id"], "WEB-1");
        assert_eq!(run(&store, "get_task", json!({ "id": "WEB-1" })).unwrap()["archived"], true);
        assert!(run(&store, "restore_task", json!({ "id": "WEB-1" })).unwrap().get("archived").is_none());
        assert_eq!(run(&store, "list_tasks", json!({ "project": "WEB" })).unwrap().as_array().unwrap().len(), 1);
        assert_eq!(run(&store, "delete_task", json!({ "id": "WEB-1" })).unwrap()["deleted"], "WEB-1");
    }

    fn argv(line: &str) -> Vec<String> {
        line.split('|').map(str::to_string).collect()
    }

    #[test]
    fn command_lines_become_tool_calls() {
        assert_eq!(parse_command(&[]).unwrap(), Command::Help);
        assert_eq!(
            parse_command(&argv("add|WEB|Fix the header|--label|Bug,Design|--priority|high|--top")).unwrap(),
            Command::Tool(
                "create_task",
                json!({
                    "project": "WEB", "title": "Fix the header", "labels": ["Bug", "Design"], "priority": "high", "top": true
                })
            )
        );
        assert_eq!(
            parse_command(&argv("edit|WEB-1|--add-label|Bug|--add-label|Docs|--no-due|--append-notes|Done.")).unwrap(),
            Command::Tool(
                "update_task",
                json!({ "id": "WEB-1", "add_labels": ["Bug", "Docs"], "due": "", "append_notes": "Done." })
            )
        );
        assert_eq!(
            parse_command(&argv("move|WEB-1|In|Progress")).unwrap(),
            Command::Tool("update_task", json!({ "id": "WEB-1", "status": "In Progress" }))
        );
        assert_eq!(
            parse_command(&argv("tasks|WEB|--all")).unwrap(),
            Command::Tool("list_tasks", json!({ "project": "WEB", "include_done": true }))
        );
        assert!(matches!(parse_command(&argv("delete|WEB-1")).unwrap(), Command::Refused(_)));
        assert_eq!(
            parse_command(&argv("archive|WEB-1")).unwrap(),
            Command::Tool("archive_task", json!({ "id": "WEB-1" }))
        );
        assert_eq!(
            parse_command(&argv("restore|WEB-1")).unwrap(),
            Command::Tool("restore_task", json!({ "id": "WEB-1" }))
        );
        assert_eq!(
            parse_command(&argv("tasks|WEB|--archived")).unwrap(),
            Command::Tool("list_tasks", json!({ "project": "WEB", "archived": true }))
        );
        assert_eq!(
            parse_command(&argv("delete|WEB-1|--yes")).unwrap(),
            Command::Tool("delete_task", json!({ "id": "WEB-1" }))
        );
        assert!(parse_command(&argv("add|WEB")).is_err());
        assert!(parse_command(&argv("edit|WEB-1|--title")).is_err());
        assert!(parse_command(&argv("frobnicate")).is_err());
    }

    #[test]
    fn mcp_lists_tools_and_answers_calls() {
        let store = store();
        let init = handle_mcp(&store, &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18" } })).unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "openboard");
        assert!(init["result"]["instructions"].as_str().unwrap().contains("WEB-12"));
        assert!(handle_mcp(&store, &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());

        let list = handle_mcp(&store, &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" })).unwrap();
        let names: Vec<&str> =
            list["result"]["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(
            names,
            [
                "list_projects",
                "list_tasks",
                "get_task",
                "search_tasks",
                "create_task",
                "update_task",
                "archive_task",
                "restore_task",
                "list_board",
                "add_board_items",
                "update_board_items",
                "restack_board_item",
                "delete_task",
                "remove_board_items",
                "get_project",
                "create_project",
                "update_project",
                "delete_project",
                "create_modules",
                "update_modules",
                "delete_modules",
                "create_labels",
                "update_labels",
                "delete_labels",
                "create_lane",
                "update_lane",
                "delete_lane"
            ]
        );
        for name in &names {
            assert!(guide().contains(&format!("`{name}`")), "the guide doesn't name {name}");
        }
        // Clients ask their user before a call marked destructive.
        let hint = |name: &str, hint: &str| {
            let tools = list["result"]["tools"].as_array().unwrap();
            tools.iter().find(|tool| tool["name"] == name).unwrap()["annotations"][hint].clone()
        };
        assert_eq!(hint("list_tasks", "readOnlyHint"), true);
        assert_eq!(hint("get_project", "readOnlyHint"), true);
        for name in ["delete_task", "remove_board_items", "delete_project", "delete_lane"] {
            assert_eq!(hint(name, "destructiveHint"), true, "{name}");
        }
        assert_eq!(hint("create_labels", "destructiveHint"), false);

        let created = handle_mcp(
            &store,
            &json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": "create_task", "arguments": { "project": "WEB", "title": "From MCP" } } }),
        )
        .unwrap();
        assert_eq!(created["result"]["isError"], false);
        assert!(created["result"]["content"][0]["text"].as_str().unwrap().contains("WEB-1"));

        let bad = handle_mcp(
            &store,
            &json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call",
            "params": { "name": "update_task", "arguments": { "id": "WEB-1", "priority": "huge" } } }),
        )
        .unwrap();
        assert_eq!(bad["result"]["isError"], true);
        let deleted = handle_mcp(
            &store,
            &json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call",
            "params": { "name": "delete_task", "arguments": { "id": "WEB-1" } } }),
        )
        .unwrap();
        assert_eq!(deleted["result"]["isError"], false);
        assert!(run(&store, "get_task", json!({ "id": "WEB-1" })).is_err());
        let missing = handle_mcp(
            &store,
            &json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": "drop_everything" } }),
        )
        .unwrap();
        assert_eq!(missing["result"]["isError"], true);
        let unknown = handle_mcp(&store, &json!({ "jsonrpc": "2.0", "id": 6, "method": "resources/list" })).unwrap();
        assert_eq!(unknown["error"]["code"], -32601);
    }
    // MARK: Whiteboard (OB-WB-3-BE)

    fn mcp_call(store: &Arc<ProjectStore>, name: &str, arguments: Value) -> (bool, String) {
        let answer = handle_mcp(
            store,
            &json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": { "name": name, "arguments": arguments } }),
        )
        .unwrap();
        (
            answer["result"]["isError"].as_bool().unwrap(),
            answer["result"]["content"][0]["text"].as_str().unwrap().to_string(),
        )
    }

    #[test]
    fn mcp_lists_board_tools_and_removes_items() {
        let store = store();
        let list = handle_mcp(&store, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })).unwrap();
        let names: Vec<&str> =
            list["result"]["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
        for tool in ["list_board", "add_board_items", "update_board_items", "restack_board_item", "remove_board_items"]
        {
            assert!(names.contains(&tool), "{tool} is missing");
        }
        let added = run(
            &store,
            "add_board_items",
            json!({ "project": "WEB", "items": [{ "kind": "note", "text": "Book venue", "width": 160, "height": 120 }] }),
        )
        .unwrap();
        let id = added[0]["id"].as_str().unwrap();
        let (is_error, text) = mcp_call(&store, "remove_board_items", json!({ "project": "WEB", "ids": [id] }));
        assert!(!is_error, "{text}");
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap()["removed"], json!([id]));
        assert_eq!(run(&store, "list_board", json!({ "project": "WEB" })).unwrap(), json!([]));
    }

    fn tool_schema(store: &Arc<ProjectStore>, name: &str) -> Value {
        let list = handle_mcp(store, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })).unwrap();
        list["result"]["tools"].as_array().unwrap().iter().find(|tool| tool["name"] == name).unwrap().clone()
    }

    #[test]
    fn the_add_tool_lists_the_curve_shape() {
        let store = store();
        let add = tool_schema(&store, "add_board_items");
        let shape = &add["inputSchema"]["properties"]["items"]["items"]["properties"]["shape"];
        assert!(shape["enum"].as_array().unwrap().contains(&json!("curve")));
        assert!(shape["description"].as_str().unwrap().contains("Arrows take no shape"));
        assert!(guide().contains("`curve`"), "the help names the curve shape");
        // An agent's curve saves as one, and lists its shape back.
        let added = run(
            &store,
            "add_board_items",
            json!({ "project": "WEB", "items": [
                { "ref": "a", "kind": "note", "text": "Keyhub", "width": 160, "height": 120 },
                { "ref": "b", "kind": "note", "text": "Backend", "x": 208, "width": 120, "height": 40 },
                { "kind": "arrow", "from": "a", "to": "b", "shape": "Curve" }
            ] }),
        )
        .unwrap();
        assert_eq!(added[2]["shape"], "curve");
        assert_eq!(added[0]["collapsed"], false);
        let error = run(
            &store,
            "add_board_items",
            json!({ "project": "WEB", "items": [{ "kind": "arrow", "from": added[0]["id"], "to": added[1]["id"], "shape": "box" }] }),
        )
        .unwrap_err();
        assert_eq!(error.to_string(), crate::whiteboard::BAD_ARROW_SHAPE);
    }

    #[test]
    fn the_edit_tool_takes_collapsed() {
        let store = store();
        let edit = tool_schema(&store, "update_board_items");
        assert_eq!(edit["inputSchema"]["properties"]["items"]["items"]["properties"]["collapsed"]["type"], "boolean");
        assert!(guide().contains("`collapsed`"), "the help names the collapsed flag");
        let added = run(
            &store,
            "add_board_items",
            json!({ "project": "WEB", "items": [{ "kind": "note", "text": "Frontend", "width": 160, "height": 120 }] }),
        )
        .unwrap();
        let id = added[0]["id"].clone();
        let folded = run(
            &store,
            "update_board_items",
            json!({ "project": "WEB", "items": [{ "id": id, "version": 1, "collapsed": true }] }),
        )
        .unwrap();
        assert_eq!((folded[0]["collapsed"].clone(), folded[0]["version"].clone()), (json!(true), json!(2)));
        // The command sends the flag as words.
        let Command::Tool(tool, args) =
            parse_command(&argv(&format!("board|edit|WEB|{}|--version|2|--collapsed|false", id.as_str().unwrap())))
                .unwrap()
        else {
            panic!("expected a tool call")
        };
        let open = run(&store, tool, args).unwrap();
        assert_eq!(open[0]["collapsed"], false);
        let error = run(
            &store,
            "update_board_items",
            json!({ "project": "WEB", "items": [{ "id": id, "version": 3, "collapsed": "maybe" }] }),
        )
        .unwrap_err();
        assert!(error.to_string().contains("'collapsed' must be true or false"));
        let section = run(
            &store,
            "add_board_items",
            json!({ "project": "WEB", "items": [{ "kind": "section", "text": "Ideas", "width": 800, "height": 600, "collapsed": true }] }),
        )
        .unwrap_err();
        assert_eq!(section.to_string(), crate::whiteboard::BAD_COLLAPSE);
    }

    #[test]
    fn agents_add_items_joined_by_refs() {
        let store = store();
        // 40 notes and 10 arrows, the arrows naming notes n1 to n40 by ref.
        let mut items: Vec<Value> = (1..=40)
            .map(|n| {
                json!({ "ref": format!("n{n}"), "kind": "note", "text": format!("Idea {n}"),
                        "x": n * 200, "y": 0, "width": 160, "height": 120 })
            })
            .collect();
        items.extend(
            (1..=10).map(|n| json!({ "kind": "arrow", "from": format!("n{n}"), "to": format!("n{}", n + 10) })),
        );
        let (is_error, text) = mcp_call(&store, "add_board_items", json!({ "project": "WEB", "items": items }));
        assert!(!is_error, "{text}");
        let added: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(added.as_array().unwrap().len(), 50);
        assert_eq!(added[0]["ref"], "n1");
        let board = run(&store, "list_board", json!({ "project": "web" })).unwrap();
        let board = board.as_array().unwrap();
        assert_eq!(board.len(), 50);
        assert!(board.iter().all(|item| item["version"] == 1));
        let id_of = |text: &str| board.iter().find(|item| item["text"] == text).unwrap()["id"].clone();
        let first_arrow = board.iter().find(|item| item["kind"] == "arrow").unwrap();
        assert_eq!((first_arrow["from"].clone(), first_arrow["to"].clone()), (id_of("Idea 1"), id_of("Idea 11")));
        assert!(first_arrow.get("x").is_none(), "arrows have no place: {first_arrow}");

        // An arrow end that is neither a real id nor a ref in the call refuses the whole call.
        let before = board.len();
        let result = run(
            &store,
            "add_board_items",
            json!({ "project": "WEB", "items": [
                { "ref": "a", "kind": "note", "width": 160, "height": 120 },
                { "kind": "arrow", "from": "a", "to": "nobody" }
            ] }),
        );
        assert!(result.unwrap_err().to_string().contains("An arrow must join two different items"));
        assert_eq!(run(&store, "list_board", json!({ "project": "WEB" })).unwrap().as_array().unwrap().len(), before);
    }

    #[test]
    fn more_than_fifty_items_are_refused() {
        let store = store();
        let item = json!({ "kind": "note", "width": 160, "height": 120 });
        let fifty_one: Vec<Value> = (0..51).map(|_| item.clone()).collect();
        let error = run(&store, "add_board_items", json!({ "project": "WEB", "items": fifty_one })).unwrap_err();
        assert_eq!(error.to_string(), "Send at most 50 items in one call.");
        let fifty: Vec<Value> = (0..50).map(|_| item.clone()).collect();
        run(&store, "add_board_items", json!({ "project": "WEB", "items": fifty })).unwrap();
        let empty = run(&store, "add_board_items", json!({ "project": "WEB", "items": [] })).unwrap_err();
        assert!(empty.to_string().contains("at least one"));
        let changes: Vec<Value> = (0..51).map(|_| json!({ "id": "x", "version": 1 })).collect();
        let error = run(&store, "update_board_items", json!({ "project": "WEB", "items": changes })).unwrap_err();
        assert_eq!(error.to_string(), "Send at most 50 items in one call.");
    }

    #[test]
    fn agent_board_values_are_checked_and_clash_plainly() {
        let store = store();
        let add = |item: Value| run(&store, "add_board_items", json!({ "project": "WEB", "items": [item] }));
        // A decimal size gets the size rule, not a parse error.
        let error = add(json!({ "kind": "note", "width": 12.5, "height": 120 })).unwrap_err();
        assert_eq!(error.to_string(), crate::whiteboard::BAD_SIZE);
        let error = add(json!({ "kind": "note", "x": 0.5, "width": 160, "height": 120 })).unwrap_err();
        assert_eq!(error.to_string(), crate::whiteboard::OUT_OF_RANGE);
        assert!(add(json!({ "kind": "note" })).unwrap_err().to_string().contains("Width and height are required"));
        assert!(
            add(json!({ "kind": "sticker", "width": 160, "height": 120 }))
                .unwrap_err()
                .to_string()
                .contains("not a board item kind")
        );
        assert!(
            add(json!({ "kind": "pen", "width": 50, "height": 50, "points": [[0, 0]] }))
                .unwrap_err()
                .to_string()
                .contains("2 to 4,000 points")
        );
        assert!(
            add(json!({ "kind": "pen", "width": 50, "height": 50, "points": [[0, 0.5], [1, 1]] }))
                .unwrap_err()
                .to_string()
                .contains("pairs of whole numbers")
        );
        assert!(
            add(json!({ "kind": "note", "width": 160, "height": 120, "color": "orange" }))
                .unwrap_err()
                .to_string()
                .contains("'orange' is not a board colour")
        );
        assert!(
            run(&store, "list_board", json!({ "project": "NOPE" })).unwrap_err().to_string().contains("WEB (Website)")
        );

        // Colour names are not case sensitive, and the defaults fill in.
        let note =
            add(json!({ "kind": "note", "text": "Book venue", "width": 160, "height": 120, "color": "Pink" })).unwrap();
        assert_eq!(note[0]["color"], "pink");
        let id = note[0]["id"].as_str().unwrap().to_string();
        let edit = |version: Value, text: &str| {
            run(
                &store,
                "update_board_items",
                json!({ "project": "WEB", "items": [{ "id": id, "version": version, "text": text }] }),
            )
        };
        let changed = edit(json!(1), "Book venue by Friday").unwrap();
        assert_eq!(
            (changed[0]["text"].as_str(), changed[0]["version"].as_i64()),
            (Some("Book venue by Friday"), Some(2))
        );
        let clash = edit(json!(1), "Book the cheap venue").unwrap_err();
        assert_eq!(clash.to_string(), format!("Item {id} changed since you read it. Read the board again."));
        assert!(matches!(clash, CoreError::Conflict { version: 2, .. }));
        assert!(edit(json!("two"), "x").unwrap_err().to_string().contains("'version' must be a whole number"));
        let error = run(
            &store,
            "update_board_items",
            json!({ "project": "WEB", "items": [{ "id": id, "version": 2, "kind": "shape" }] }),
        )
        .unwrap_err();
        assert!(error.to_string().contains("can't change"));

        // An id from another board reads as missing.
        let other = store.create_project("Home".into()).unwrap();
        let other = store.update_project(Project { key: "HOME".into(), ..other }).unwrap();
        let home = store
            .add_board_items(
                other.id,
                vec![NewBoardItem {
                    ref_name: None,
                    kind: BoardItemKind::Note,
                    x: 0,
                    y: 0,
                    width: 160,
                    height: 120,
                    text: "Paint the hall".into(),
                    color: String::new(),
                    shape: String::new(),
                    points: Vec::new(),
                    from: None,
                    to: None,
                    collapsed: false,
                }],
            )
            .unwrap();
        let error = run(
            &store,
            "update_board_items",
            json!({ "project": "WEB", "items": [{ "id": home[0].id, "version": 1, "x": 5 }] }),
        )
        .unwrap_err();
        assert!(matches!(error, CoreError::NotFound { .. }));
        let error = run(&store, "remove_board_items", json!({ "project": "WEB", "ids": [home[0].id] })).unwrap_err();
        assert!(matches!(error, CoreError::NotFound { .. }));

        // Restack takes the version too.
        let board = run(&store, "restack_board_item", json!({ "id": id, "version": 2, "index": 0 })).unwrap();
        assert_eq!(board[0]["version"], 3);
        assert!(run(&store, "restack_board_item", json!({ "id": id, "version": 3, "index": -1 })).is_err());
    }

    #[test]
    fn board_command_lines_become_tool_calls() {
        assert_eq!(
            parse_command(&argv("board|WEB")).unwrap(),
            Command::Tool("list_board", json!({ "project": "WEB" }))
        );
        assert_eq!(
            parse_command(&argv("board|list|WEB")).unwrap(),
            Command::Tool("list_board", json!({ "project": "WEB" }))
        );
        assert_eq!(
            parse_command(&argv("board|add|WEB|note|--text|Book venue|--x|-40|--y|0|--width|160|--height|120"))
                .unwrap(),
            Command::Tool(
                "add_board_items",
                json!({ "project": "WEB", "items": [
                    { "kind": "note", "text": "Book venue", "x": "-40", "y": "0", "width": "160", "height": "120" }
                ] })
            )
        );
        assert_eq!(
            parse_command(&argv("board|add|WEB|--items|[{\"kind\":\"note\"}]")).unwrap(),
            Command::Tool("add_board_items", json!({ "project": "WEB", "items": "[{\"kind\":\"note\"}]" }))
        );
        assert_eq!(
            parse_command(&argv("board|edit|WEB|abc|--version|3|--text|Send invites")).unwrap(),
            Command::Tool(
                "update_board_items",
                json!({ "project": "WEB", "items": [{ "id": "abc", "version": "3", "text": "Send invites" }] })
            )
        );
        assert_eq!(
            parse_command(&argv("board|restack|abc|0|--version|2")).unwrap(),
            Command::Tool("restack_board_item", json!({ "id": "abc", "index": "0", "version": "2" }))
        );
        assert_eq!(
            parse_command(&argv("board|remove|WEB|abc|def")).unwrap(),
            Command::Refused("Removing items needs --yes.".into())
        );
        assert_eq!(
            parse_command(&argv("board|remove|WEB|abc|def|--yes")).unwrap(),
            Command::Tool("remove_board_items", json!({ "project": "WEB", "ids": ["abc", "def"] }))
        );
        assert!(parse_command(&argv("board")).is_err());
        assert!(parse_command(&argv("board|add|WEB")).is_err());
        assert!(parse_command(&argv("board|remove|WEB")).is_err());
        assert!(parse_command(&argv("board|restack|abc")).is_err());
    }

    #[test]
    fn board_commands_refuse_unknown_and_empty_options() {
        let message = |line: &str| match parse_command(&argv(line)) {
            Err(CoreError::InvalidInput { message }) => message,
            other => panic!("{line} was not refused: {other:?}"),
        };
        // A typo must never pass as a saved change.
        assert!(message("board|edit|WEB|abc|--version|1|--widht|200").contains("--widht"));
        assert!(message("board|edit|WEB|abc|--version|1|--text|Hi|--colour|blue").contains("--colour"));
        // The kind of an item can't change, so --kind is not an edit option.
        assert!(message("board|edit|WEB|abc|--version|1|--kind|shape").contains("--kind"));
        assert!(message("board|add|WEB|note|--text|Book venue|--colour|blue").contains("--colour"));
        assert!(message("board|list|WEB|--all").contains("--all"));
        assert!(message("board|remove|WEB|abc|--yes|--force").contains("--force"));
        // Each command takes only its own options.
        assert!(message("board|add|WEB|--items|[]|--ids|junk").contains("--ids"));
        assert!(message("board|edit|WEB|--items|[]|--ids|junk").contains("--ids"));
        assert!(message("board|remove|WEB|abc|--yes|--items|[]").contains("--items"));
        // An edit with only a version would raise the version and change nothing.
        assert!(message("board|edit|WEB|abc|--version|1").starts_with("Nothing to change"));
    }

    #[test]
    fn the_command_and_string_values_reach_the_board() {
        let store = store();
        let Command::Tool(tool, arguments) =
            parse_command(&argv("board|add|WEB|note|--text|Book venue|--x|-40|--y|0|--width|160|--height|120"))
                .unwrap()
        else {
            panic!("not a tool call")
        };
        let added = call(&store, tool, &arguments).unwrap();
        assert_eq!((added[0]["x"].as_i64(), added[0]["text"].as_str()), (Some(-40), Some("Book venue")));
        let line = format!("board|edit|WEB|{}|--version|1|--y|300", added[0]["id"].as_str().unwrap());
        let Command::Tool(tool, arguments) = parse_command(&argv(&line)).unwrap() else { panic!("not a tool call") };
        assert_eq!(call(&store, tool, &arguments).unwrap()[0]["y"], 300);
        let Command::Tool(tool, arguments) =
            parse_command(&argv("board|add|WEB|pen|--width|50|--height|50|--points|[[0,0],[50,50]]|--color|red"))
                .unwrap()
        else {
            panic!("not a tool call")
        };
        assert_eq!(call(&store, tool, &arguments).unwrap()[0]["points"], json!([[0, 0], [50, 50]]));
        let Command::Tool(tool, arguments) = parse_command(&argv("board|add|WEB|--items|not json")).unwrap() else {
            panic!("not a tool call")
        };
        assert!(call(&store, tool, &arguments).unwrap_err().to_string().contains("JSON array"));
    }

    #[test]
    fn the_guide_explains_the_board() {
        let guide = super::guide();
        assert!(guide.contains("## Whiteboard"));
        for words in [
            "openboard board WEB",
            "--version",
            "you last read",
            "Read the board before you add",
            "--yes",
            "list_board",
        ] {
            assert!(guide.contains(words), "the guide does not mention {words}");
        }
        assert!(!guide.contains('\u{2014}'), "no em dashes in the guide");
    }
}
