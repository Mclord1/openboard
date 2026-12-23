//! The tools that set up a project (our fork): the project itself, its modules, labels, and lanes, and
//! the `openboard project|module|label|lane` commands. The rules are in `crate::setup`.

use std::sync::Arc;

use serde_json::{Map, Value, json};

use super::{Args, Command, Context, Tool, batch, flag, project_by_key, words};
use crate::error::CoreError;
use crate::model::{Lane, Module, NewProject, Project, TaskLabel, TaskStatus, required_text};
use crate::setup::{
    COLORS, DEFAULT_LABEL_COLOR, LabelChange, LaneChange, LanePlace, ModuleChange, NewLabel, NewModule, find_named,
    known_color, status_word,
};
use crate::store::ProjectStore;

fn project_property() -> Value {
    json!({ "type": "string", "description": "Project key, like WEB" })
}

fn lane_status_property() -> Value {
    json!({ "type": "string", "enum": ["todo", "doing", "done"], "description": "What the lane means" })
}

/// `project` plus up to 50 `items` of this shape.
fn batch_schema(properties: Value, required: Value) -> Value {
    json!({
        "type": "object",
        "properties": {
            "project": project_property(),
            "items": {
                "type": "array", "minItems": 1, "maxItems": 50,
                "items": { "type": "object", "properties": properties, "required": required }
            }
        },
        "required": ["project", "items"]
    })
}

fn names_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "project": project_property(),
            "names": { "type": "array", "items": { "type": "string" }, "minItems": 1, "maxItems": 50 }
        },
        "required": ["project", "names"]
    })
}

pub(super) const TOOLS: &[Tool] = &[
    Tool {
        name: "get_project",
        description: "Get one project's setup: name, notes, color, icon, lanes with task counts, labels with colors, and modules with descriptions.",
        schema: || json!({ "type": "object", "properties": { "project": project_property() }, "required": ["project"] }),
    },
    Tool {
        name: "create_project",
        description: "Create a project with the lanes Backlog, To Do, In Progress, and Done. Without a key it gets one from its name.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "key": { "type": "string", "description": "1 to 5 letters or digits, starting with a letter: WEB in WEB-12" },
                    "color": { "type": "string", "enum": COLORS },
                    "icon": { "type": "string", "description": "An emoji or an SF Symbol name, like folder" },
                    "notes": { "type": "string" }
                },
                "required": ["name"]
            })
        },
    },
    Tool {
        name: "update_project",
        description: "Change a project's details. Only the fields given change. A new key renames every task id in the project (WEB-12 becomes SITE-12). archived hides or brings back the project with all its tasks.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "project": project_property(),
                    "name": { "type": "string" },
                    "key": { "type": "string", "description": "1 to 5 letters or digits, starting with a letter" },
                    "color": { "type": "string", "enum": COLORS },
                    "icon": { "type": "string", "description": "An emoji or an SF Symbol name; empty for none" },
                    "notes": { "type": "string" },
                    "archived": { "type": "boolean" }
                },
                "required": ["project"]
            })
        },
    },
    Tool {
        name: "delete_project",
        description: "Delete a project for good, with all its tasks, history, lanes, labels, modules, and whiteboard. It can't be undone. Only when the user asked; otherwise archive it with update_project.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "project": { "type": "string", "description": "The project's exact key, like WEB. Its name is not accepted." } },
                "required": ["project"]
            })
        },
    },
    Tool {
        name: "create_modules",
        description: "Add up to 50 modules to a project, all or none. A module groups tasks, like an epic. Names must be new to the project.",
        schema: || {
            batch_schema(json!({ "name": { "type": "string" }, "description": { "type": "string" } }), json!(["name"]))
        },
    },
    Tool {
        name: "update_modules",
        description: "Rename up to 50 modules or change their descriptions, all or none. Only the fields given change.",
        schema: || {
            batch_schema(
                json!({
                    "module": { "type": "string", "description": "The name it has now" },
                    "name": { "type": "string", "description": "The new name" },
                    "description": { "type": "string" }
                }),
                json!(["module"]),
            )
        },
    },
    Tool {
        name: "delete_modules",
        description: "Delete modules by name for good, all or none. Their tasks stay, without a module. Only when the user asked.",
        schema: names_schema,
    },
    Tool {
        name: "create_labels",
        description: "Add up to 50 labels to a project, all or none. Names must be new to the project. Without a color a label is blue.",
        schema: || {
            batch_schema(
                json!({ "name": { "type": "string" }, "color": { "type": "string", "enum": COLORS } }),
                json!(["name"]),
            )
        },
    },
    Tool {
        name: "update_labels",
        description: "Rename or recolor up to 50 labels, all or none. Only the fields given change. Tasks keep their labels.",
        schema: || {
            batch_schema(
                json!({
                    "label": { "type": "string", "description": "The name it has now" },
                    "name": { "type": "string", "description": "The new name" },
                    "color": { "type": "string", "enum": COLORS }
                }),
                json!(["label"]),
            )
        },
    },
    Tool {
        name: "delete_labels",
        description: "Delete labels by name for good, all or none. Their tasks stay, without the label. Only when the user asked.",
        schema: names_schema,
    },
    Tool {
        name: "create_lane",
        description: "Add a lane to a project's board, before or after another lane. Without a place, a done lane goes last and any other goes in front of the first done lane. Returns the lanes in order.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "project": project_property(),
                    "name": { "type": "string" },
                    "status": lane_status_property(),
                    "before": { "type": "string", "description": "Name of the lane it goes in front of" },
                    "after": { "type": "string", "description": "Name of the lane it follows; not together with before" }
                },
                "required": ["project", "name", "status"]
            })
        },
    },
    Tool {
        name: "update_lane",
        description: "Rename a lane, move it, or change its status. Only the fields given change. A new status changes every task in the lane: a lane set to done completes them all. Returns the lanes in order.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "project": project_property(),
                    "lane": { "type": "string", "description": "The name it has now" },
                    "name": { "type": "string", "description": "The new name" },
                    "status": lane_status_property(),
                    "before": { "type": "string", "description": "Name of the lane it goes in front of" },
                    "after": { "type": "string", "description": "Name of the lane it follows; not together with before" }
                },
                "required": ["project", "lane"]
            })
        },
    },
    Tool {
        name: "delete_lane",
        description: "Delete a lane for good. Its tasks, archived ones included, move to the end of move_tasks_to, which is needed when the lane has any. The backlog can't be deleted. Only when the user asked.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "project": project_property(),
                    "lane": { "type": "string" },
                    "move_tasks_to": { "type": "string", "description": "Name of the lane that takes its tasks" }
                },
                "required": ["project", "lane"]
            })
        },
    },
];

/// Runs one of these tools, or answers `None` for a name that isn't here.
pub(super) fn call(store: &Arc<ProjectStore>, tool: &str, args: &Args) -> Option<Result<Value, CoreError>> {
    Some(match tool {
        "get_project" => get_project(store, args),
        "create_project" => create_project(store, args),
        "update_project" => update_project(store, args),
        "delete_project" => delete_project(store, args),
        "create_modules" => create_modules(store, args),
        "update_modules" => update_modules(store, args),
        "delete_modules" => delete_modules(store, args),
        "create_labels" => create_labels(store, args),
        "update_labels" => update_labels(store, args),
        "delete_labels" => delete_labels(store, args),
        "create_lane" => create_lane(store, args),
        "update_lane" => update_lane(store, args),
        "delete_lane" => delete_lane(store, args),
        _ => return None,
    })
}

/// A misspelt field would otherwise pass as saved.
fn only(fields: &Map<String, Value>, allowed: &[&str]) -> Result<(), CoreError> {
    match fields.keys().find(|key| !allowed.contains(&key.as_str())) {
        Some(unknown) => {
            Err(CoreError::invalid(format!("Unknown field '{unknown}'. The fields are: {}.", allowed.join(", "))))
        }
        None => Ok(()),
    }
}

/// Like `only`, for a change: `allowed` starts with what is being changed (`fixed` fields), and at
/// least one of the others must be there.
fn only_changes(fields: &Map<String, Value>, allowed: &[&str], fixed: usize) -> Result<(), CoreError> {
    only(fields, allowed)?;
    if allowed[fixed..].iter().any(|key| fields.get(*key).is_some_and(|value| !value.is_null())) {
        Ok(())
    } else {
        Err(CoreError::invalid(format!("Nothing to change. Give at least one of: {}.", allowed[fixed..].join(", "))))
    }
}

fn needed(fields: &Map<String, Value>, key: &str) -> Result<String, CoreError> {
    words(fields, key)?
        .filter(|text| !text.trim().is_empty())
        .ok_or_else(|| CoreError::invalid(format!("'{key}' is required.")))
}

fn project_of(store: &ProjectStore, args: &Args) -> Result<Project, CoreError> {
    project_by_key(store, &args.required("project")?)
}

// MARK: Projects

fn project_json(store: &ProjectStore, project: Project) -> Result<Value, CoreError> {
    let context = Context::load(store, project)?;
    let tasks = store.tasks(context.project.id.clone())?;
    let project = &context.project;
    let lanes: Vec<Value> = context
        .lanes
        .iter()
        .map(|lane| {
            json!({
                "name": lane.name, "status": lane.status.as_str(),
                "tasks": tasks.iter().filter(|task| task.lane_id == lane.id).count(),
            })
        })
        .collect();
    Ok(json!({
        "key": project.key, "name": project.name, "notes": project.notes, "color": project.color,
        "icon": project.icon, "archived": project.archived, "lanes": lanes,
        "labels": labels_json(&context.labels), "modules": modules_json(&context.modules),
    }))
}

fn get_project(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    only(&args.0, &["project"])?;
    project_json(store, project_of(store, args)?)
}

/// Agents may name a project instead of giving its key, so its name must be its own.
fn free_project_name(store: &ProjectStore, name: &str, own_id: &str) -> Result<String, CoreError> {
    let name = required_text(name, "Project name")?;
    let taken = store
        .projects(true)?
        .into_iter()
        .find(|other| other.id != own_id && other.name.trim().to_lowercase() == name.to_lowercase());
    match taken {
        Some(other) => Err(CoreError::invalid(format!(
            "A project named '{}' already exists ({}{}). Pick another name.",
            other.name,
            other.key,
            if other.archived { ", archived" } else { "" }
        ))),
        None => Ok(name),
    }
}

fn create_project(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let fields = &args.0;
    only(fields, &["name", "key", "color", "icon", "notes"])?;
    // Everything is checked before the project is made, so a bad field leaves nothing behind.
    let name = free_project_name(store, &needed(fields, "name")?, "")?;
    let notes = words(fields, "notes")?.unwrap_or_default();
    let draft = NewProject {
        key: words(fields, "key")?.unwrap_or_default(),
        color: words(fields, "color")?.map(|color| known_color(&color)).transpose()?.unwrap_or_default(),
        icon: words(fields, "icon")?.unwrap_or_default(),
        ..NewProject::named(name)
    };
    let mut project = store.create_project_from(draft)?;
    if !notes.trim().is_empty() {
        project = store.update_project(Project { notes, ..project })?;
    }
    project_json(store, project)
}

fn update_project(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let fields = &args.0;
    only_changes(fields, &["project", "name", "key", "color", "icon", "notes", "archived"], 1)?;
    let mut project = project_of(store, args)?;
    if let Some(name) = words(fields, "name")? {
        project.name = free_project_name(store, &name, &project.id)?;
    }
    if let Some(key) = words(fields, "key")? {
        project.key = key;
    }
    if let Some(color) = words(fields, "color")? {
        project.color = known_color(&color)?;
    }
    if let Some(icon) = words(fields, "icon")? {
        project.icon = icon;
    }
    if let Some(notes) = words(fields, "notes")? {
        project.notes = notes;
    }
    let archived = flag(fields, "archived")?;
    let mut project = store.update_project(project)?;
    if let Some(archived) = archived.filter(|archived| *archived != project.archived) {
        project = store.set_project_archived(project.id, archived)?;
    }
    project_json(store, project)
}

fn delete_project(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    only(&args.0, &["project"])?;
    let key = needed(&args.0, "project")?;
    let project = project_by_key(store, &key)?;
    // A name could match a project nobody meant. Deleting takes the key.
    if !project.key.eq_ignore_ascii_case(key.trim()) {
        return Err(CoreError::invalid(format!(
            "Deleting needs the project's key: {} for '{}'.",
            project.key, project.name
        )));
    }
    let tasks = store.tasks(project.id.clone())?.len() + store.archived_tasks(project.id.clone())?.len();
    store.delete_project(project.id)?;
    Ok(json!({ "deleted": project.key, "name": project.name, "tasks_deleted": tasks }))
}

// MARK: Modules and labels

fn modules_json(modules: &[Module]) -> Value {
    json!(
        modules
            .iter()
            .map(|module| json!({ "name": module.name, "description": module.description }))
            .collect::<Vec<_>>()
    )
}

fn labels_json(labels: &[TaskLabel]) -> Value {
    json!(labels.iter().map(|label| json!({ "name": label.name, "color": label.color })).collect::<Vec<_>>())
}

fn create_modules(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    only(&args.0, &["project", "items"])?;
    let project = project_of(store, args)?;
    let new = batch(args, "[{\"name\": \"Launch\"}]")?
        .iter()
        .map(|item| {
            only(item, &["name", "description"])?;
            Ok(NewModule {
                name: words(item, "name")?.unwrap_or_default(),
                description: words(item, "description")?.unwrap_or_default(),
            })
        })
        .collect::<Result<Vec<_>, CoreError>>()?;
    Ok(modules_json(&store.add_modules(&project.id, new)?))
}

fn update_modules(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    only(&args.0, &["project", "items"])?;
    let project = project_of(store, args)?;
    let changes = batch(args, "[{\"module\": \"Launch\", \"name\": \"Go live\"}]")?
        .iter()
        .map(|item| {
            only_changes(item, &["module", "name", "description"], 1)?;
            Ok(ModuleChange {
                module: needed(item, "module")?,
                name: words(item, "name")?,
                description: words(item, "description")?,
            })
        })
        .collect::<Result<Vec<_>, CoreError>>()?;
    Ok(modules_json(&store.change_modules(&project.id, changes)?))
}

/// The `names` of a delete. Every one must be text: a skipped one would look deleted.
fn names(args: &Args) -> Result<Vec<String>, CoreError> {
    only(&args.0, &["project", "names"])?;
    let bad = || CoreError::invalid("'names' must be a list of 1 to 50 names, like [\"Launch\"].");
    let names = args.0.get("names").and_then(Value::as_array).ok_or_else(bad)?;
    if names.is_empty() || names.len() > super::MAX_BATCH {
        return Err(bad());
    }
    names.iter().map(|name| name.as_str().map(str::to_string).ok_or_else(bad)).collect()
}

fn delete_modules(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let names = names(args)?;
    let deleted = store.remove_modules(&project_of(store, args)?.id, &names)?;
    Ok(json!({ "deleted": deleted.iter().map(|module| module.name.as_str()).collect::<Vec<_>>() }))
}

fn create_labels(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    only(&args.0, &["project", "items"])?;
    let project = project_of(store, args)?;
    let new = batch(args, "[{\"name\": \"Bug\", \"color\": \"red\"}]")?
        .iter()
        .map(|item| {
            only(item, &["name", "color"])?;
            Ok(NewLabel {
                name: words(item, "name")?.unwrap_or_default(),
                color: words(item, "color")?.unwrap_or_else(|| DEFAULT_LABEL_COLOR.to_string()),
            })
        })
        .collect::<Result<Vec<_>, CoreError>>()?;
    Ok(labels_json(&store.add_labels(&project.id, new)?))
}

fn update_labels(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    only(&args.0, &["project", "items"])?;
    let project = project_of(store, args)?;
    let changes = batch(args, "[{\"label\": \"Bug\", \"color\": \"red\"}]")?
        .iter()
        .map(|item| {
            only_changes(item, &["label", "name", "color"], 1)?;
            Ok(LabelChange { label: needed(item, "label")?, name: words(item, "name")?, color: words(item, "color")? })
        })
        .collect::<Result<Vec<_>, CoreError>>()?;
    Ok(labels_json(&store.change_labels(&project.id, changes)?))
}

fn delete_labels(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let names = names(args)?;
    let deleted = store.remove_labels(&project_of(store, args)?.id, &names)?;
    Ok(json!({ "deleted": deleted.iter().map(|label| label.name.as_str()).collect::<Vec<_>>() }))
}

// MARK: Lanes

fn lanes_json(lanes: &[Lane]) -> Value {
    json!(lanes.iter().map(|lane| json!({ "name": lane.name, "status": lane.status.as_str() })).collect::<Vec<_>>())
}

fn lane_status(fields: &Map<String, Value>) -> Result<Option<TaskStatus>, CoreError> {
    words(fields, "status")?
        .map(|text| {
            status_word(&text).ok_or_else(|| {
                CoreError::invalid(format!("'{}' is not a lane status. Use todo, doing or done.", text.trim()))
            })
        })
        .transpose()
}

fn lane_place(fields: &Map<String, Value>) -> Result<Option<LanePlace>, CoreError> {
    match (words(fields, "before")?, words(fields, "after")?) {
        (Some(_), Some(_)) => Err(CoreError::invalid("Give 'before' or 'after', not both.")),
        (Some(lane), None) => Ok(Some(LanePlace::Before(lane))),
        (None, Some(lane)) => Ok(Some(LanePlace::After(lane))),
        (None, None) => Ok(None),
    }
}

fn create_lane(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let fields = &args.0;
    only(fields, &["project", "name", "status", "before", "after"])?;
    let project = project_of(store, args)?;
    let name = needed(fields, "name")?;
    let status =
        lane_status(fields)?.ok_or_else(|| CoreError::invalid("'status' is required: todo, doing or done."))?;
    Ok(lanes_json(&store.add_lane(&project.id, &name, status, lane_place(fields)?)?))
}

fn update_lane(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let fields = &args.0;
    only_changes(fields, &["project", "lane", "name", "status", "before", "after"], 2)?;
    let project = project_of(store, args)?;
    let change = LaneChange {
        lane: needed(fields, "lane")?,
        name: words(fields, "name")?,
        status: lane_status(fields)?,
        place: lane_place(fields)?,
    };
    Ok(lanes_json(&store.change_lane(&project.id, change)?))
}

fn delete_lane(store: &ProjectStore, args: &Args) -> Result<Value, CoreError> {
    let fields = &args.0;
    only(fields, &["project", "lane", "move_tasks_to"])?;
    let project = project_of(store, args)?;
    let lanes = store.lanes(project.id.clone())?;
    let lane = find_named(&lanes, &needed(fields, "lane")?)?;
    let target = words(fields, "move_tasks_to")?.map(|name| find_named(&lanes, &name)).transpose()?;
    let tasks = store
        .tasks(project.id.clone())?
        .into_iter()
        .chain(store.archived_tasks(project.id)?)
        .filter(|task| task.lane_id == lane.id)
        .count();
    let target = match target {
        Some(target) => target,
        None if tasks > 0 && lane.status != TaskStatus::Backlog => {
            return Err(CoreError::invalid(format!(
                "'{}' holds {tasks} task(s), archived ones included. Say which lane takes them with move_tasks_to.",
                lane.name
            )));
        }
        // Nothing to move, but the store wants a lane to move it to.
        None => lanes.iter().find(|other| other.id != lane.id).unwrap_or(lane),
    };
    store.delete_lane(lane.id.clone(), target.id.clone())?;
    let mut value = json!({ "deleted": lane.name, "tasks_moved": tasks });
    if tasks > 0 {
        value["moved_to"] = json!(target.name);
    }
    Ok(value)
}

// MARK: Command line

fn usage(command: &str) -> &'static str {
    match command {
        "project" => {
            "project <PROJECT> | project add <NAME> [--key …] [--color …] [--icon …] [--notes …] | \
             project edit <PROJECT> [--name …] [--key …] [--color …] [--icon …] [--notes …] | \
             project archive <PROJECT> | project restore <PROJECT> | project delete <PROJECT> --yes"
        }
        "module" => {
            "module add <PROJECT> <NAME> [--description …] | module add <PROJECT> --items '<JSON>' | \
             module edit <PROJECT> <NAME> [--name …] [--description …] | module edit <PROJECT> --items '<JSON>' | \
             module delete <PROJECT> <NAME>… --yes"
        }
        "label" => {
            "label add <PROJECT> <NAME> [--color …] | label add <PROJECT> --items '<JSON>' | \
             label edit <PROJECT> <NAME> [--name …] [--color …] | label edit <PROJECT> --items '<JSON>' | \
             label delete <PROJECT> <NAME>… --yes"
        }
        _ => {
            "lane add <PROJECT> <NAME> --status <todo|doing|done> [--before <LANE> | --after <LANE>] | \
             lane edit <PROJECT> <NAME> [--name …] [--status …] [--before <LANE> | --after <LANE>] | \
             lane delete <PROJECT> <NAME> [--move-tasks-to <LANE>] --yes"
        }
    }
}

/// `openboard project|module|label|lane …` as a tool call.
pub(super) fn parse(
    command: &str,
    positional: &[String],
    options: &mut Map<String, Value>,
) -> Result<Command, CoreError> {
    let bad_usage = || CoreError::invalid(format!("Usage: openboard {}", usage(command)));
    let action = positional.first().ok_or_else(bad_usage)?.as_str();
    let rest = &positional[1..];
    let need = |count: usize| if rest.len() < count { Err(bad_usage()) } else { Ok(()) };

    if action == "delete" {
        need(if command == "project" { 1 } else { 2 })?;
        if options.remove("yes").is_none() {
            return Ok(Command::Refused(format!(
                "Deleting a {command} can't be undone. Add --yes to confirm: openboard {command} delete {} --yes",
                rest.iter().map(|word| format!("\"{word}\"")).collect::<Vec<_>>().join(" ")
            )));
        }
    }
    // The options each form takes. Any other is refused, so a typo never passes as a saved change.
    let (tool, allowed): (&'static str, &[&str]) = match (command, action) {
        ("project", "add") => {
            need(1)?;
            options.insert("name".into(), json!(rest.join(" ")));
            ("create_project", &["key", "color", "icon", "notes"])
        }
        ("project", "edit" | "archive" | "restore" | "delete") => {
            need(1)?;
            options.insert("project".into(), json!(rest[0]));
            match action {
                "edit" => ("update_project", &["name", "key", "color", "icon", "notes"]),
                "delete" => ("delete_project", &[]),
                _ => ("update_project", &[]),
            }
        }
        ("project", key) => {
            options.insert("project".into(), json!(key));
            ("get_project", &[])
        }
        ("module" | "label", "add" | "edit") => {
            need(1)?;
            let field = if command == "module" { "description" } else { "color" };
            let tool = match (command, action) {
                ("module", "add") => "create_modules",
                ("module", _) => "update_modules",
                (_, "add") => "create_labels",
                _ => "update_labels",
            };
            options.insert("project".into(), json!(rest[0]));
            if options.contains_key("items") {
                (tool, &["items"])
            } else {
                need(2)?;
                let mut item = Map::new();
                let named = if action == "add" { "name" } else { command };
                item.insert(named.into(), json!(rest[1..].join(" ")));
                let keys: &[&str] = if action == "add" { &[field] } else { &["name", field] };
                for key in keys {
                    if let Some(value) = options.remove(*key) {
                        item.insert((*key).into(), value);
                    }
                }
                options.insert("items".into(), json!([item]));
                (tool, &["items"])
            }
        }
        ("module" | "label", "delete") => {
            options.insert("project".into(), json!(rest[0]));
            options.insert("names".into(), json!(rest[1..]));
            (if command == "module" { "delete_modules" } else { "delete_labels" }, &["names"])
        }
        ("lane", "add" | "edit" | "delete") => {
            need(2)?;
            options.insert("project".into(), json!(rest[0]));
            let name = json!(rest[1..].join(" "));
            match action {
                "add" => {
                    options.insert("name".into(), name);
                    ("create_lane", &["name", "status", "before", "after"])
                }
                "edit" => {
                    options.insert("lane".into(), name);
                    ("update_lane", &["lane", "name", "status", "before", "after"])
                }
                _ => {
                    options.insert("lane".into(), name);
                    ("delete_lane", &["lane", "move_tasks_to"])
                }
            }
        }
        _ => return Err(bad_usage()),
    };
    let subject = if tool == "create_project" { "name" } else { "project" };
    if let Some(unknown) = options.keys().find(|key| *key != subject && !allowed.contains(&key.as_str())) {
        return Err(CoreError::invalid(format!(
            "Unknown option --{} for `openboard {command} {action}`. Run `openboard help`.",
            unknown.replace('_', "-")
        )));
    }
    if command == "project" && matches!(action, "archive" | "restore") {
        options.insert("archived".into(), json!(action == "archive"));
    }
    Ok(Command::Tool(tool, Value::Object(std::mem::take(options))))
}

#[cfg(test)]
mod tests;
