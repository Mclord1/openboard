use std::collections::HashSet;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::db;
use crate::error::CoreError;
use crate::model::{
    Cycle, DEFAULT_PROJECT_ICON, Lane, Module, PROJECT_COLORS, Pin, PinKind, Project, TaskChange, TaskItem, TaskLabel,
    normalized_key, normalized_theme_colors, required_text, suggested_key, validate_cycle_dates, validate_date,
};
use crate::whiteboard::{self, BoardItem};

const FORMAT: &str = "openboard";
/// Version 2 added lanes, version 3 project keys, task numbers, labels, and five priorities,
/// version 4 task types, cycles, and modules, version 5 project themes, version 6 sidebar pins, version 7 task history, version 8 archived tasks,
/// version 9 whiteboards, version 10 whiteboard tool styles and ink colours.
/// Older files still import:
/// tasks land in lanes by status and get keys and numbers on the way in, and projects get the
/// default theme.
const VERSION: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ImportMode {
    /// Deletes everything in the store, then loads the file.
    Replace,
    /// Adds items from the file and overwrites items that have the same id.
    Merge,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ImportSummary {
    pub projects: u32,
    pub tasks: u32,
    /// Whiteboard items saved.
    pub board_items: u32,
    /// Whiteboard items left out: an arrow with a missing end, or an item whose project is missing.
    pub dropped_board_items: u32,
}

#[derive(Serialize, Deserialize)]
struct ExportFile {
    format: String,
    version: u32,
    exported_at: i64,
    projects: Vec<Project>,
    #[serde(default)]
    lanes: Vec<Lane>,
    #[serde(default)]
    labels: Vec<TaskLabel>,
    #[serde(default)]
    cycles: Vec<Cycle>,
    #[serde(default)]
    modules: Vec<Module>,
    tasks: Vec<TaskItem>,
    #[serde(default)]
    pins: Vec<Pin>,
    #[serde(default)]
    history: Vec<TaskChange>,
    /// Version 9 and later. Older files read as empty boards.
    #[serde(default)]
    board_items: Vec<BoardItem>,
}

pub(crate) fn export(connection: &Connection) -> Result<String, CoreError> {
    export_projects(connection, None)
}

/// Writes the same file shape with only `project_id` in it, so it imports like any other export.
pub(crate) fn export_project(connection: &Connection, project_id: &str) -> Result<String, CoreError> {
    db::project(connection, project_id)?;
    export_projects(connection, Some(project_id))
}

pub(crate) fn stable_workspace(connection: &Connection) -> Result<String, CoreError> {
    stable_export(&export(connection)?)
}

pub(crate) fn stable_project(connection: &Connection, id: &str) -> Result<String, CoreError> {
    stable_export(&export_project(connection, id)?)
}

fn stable_export(document: &str) -> Result<String, CoreError> {
    let mut file: ExportFile = serde_json::from_str(document).map_err(|error| CoreError::import(error.to_string()))?;
    file.exported_at = 0;
    serde_json::to_string(&file).map_err(|error| CoreError::import(error.to_string()))
}

fn export_projects(connection: &Connection, only: Option<&str>) -> Result<String, CoreError> {
    let keep = |id: &str| only.is_none_or(|only| only == id);
    let file = ExportFile {
        format: FORMAT.into(),
        version: VERSION,
        exported_at: db::now_millis(),
        projects: db::projects(connection, true)?.into_iter().filter(|p| keep(&p.id)).collect(),
        lanes: db::all_lanes(connection)?.into_iter().filter(|l| keep(&l.project_id)).collect(),
        labels: db::all_labels(connection)?.into_iter().filter(|l| keep(&l.project_id)).collect(),
        cycles: db::cycles(connection, only)?,
        modules: db::modules(connection, only)?,
        tasks: db::all_tasks(connection)?.into_iter().filter(|t| keep(&t.project_id)).collect(),
        pins: db::pins(connection, only)?,
        history: {
            let tasks: HashSet<String> =
                db::all_tasks(connection)?.into_iter().filter(|t| keep(&t.project_id)).map(|t| t.id).collect();
            db::task_changes(connection, None)?.into_iter().filter(|c| tasks.contains(&c.task_id)).collect()
        },
        board_items: whiteboard::export_items(connection, only)?,
    };
    serde_json::to_string_pretty(&file).map_err(|error| CoreError::Storage { message: error.to_string() })
}

pub(crate) fn import(connection: &mut Connection, json: &str, mode: ImportMode) -> Result<ImportSummary, CoreError> {
    let transaction = connection.transaction()?;
    let result = import_into(&transaction, json, mode)?;
    transaction.commit()?;
    Ok(result)
}

/// Keep task identities and numbering stable when an import replaces existing project rows.
pub(crate) fn import_linked(connection: &Connection, json: &str, mode: ImportMode) -> Result<ImportSummary, CoreError> {
    let mut file: ExportFile = serde_json::from_str(json)
        .map_err(|error| CoreError::import(format!("This is not an OpenBoard export file ({error}).")))?;
    normalize_linked_ids(&mut file);
    validate(&file)?;
    let mut counters = db::project_counters(connection)?;
    let existing: std::collections::HashMap<_, _> =
        db::all_tasks(connection)?.into_iter().map(|task| (task.id.clone(), task)).collect();
    // Allocate in proposed number order so a server can preserve numbers from a current replica.
    let mut tasks: Vec<_> = file.tasks.iter_mut().collect();
    tasks.sort_by(|a, b| a.project_id.cmp(&b.project_id).then(a.number.cmp(&b.number)));
    for task in tasks {
        if let Some(saved) = existing.get(&task.id) {
            if saved.project_id != task.project_id {
                return Err(CoreError::import("An existing task cannot change projects through a linked import."));
            }
            task.number = saved.number;
        } else {
            let next = counters.entry(task.project_id.clone()).or_insert(1);
            task.number = task.number.max(*next);
            *next = task.number.checked_add(1).ok_or_else(|| CoreError::import("Task numbers are exhausted."))?;
        }
    }
    let normalized = serde_json::to_string(&file).map_err(|error| CoreError::import(error.to_string()))?;
    let summary = import_into(connection, &normalized, mode)?;
    for (id, number) in counters {
        connection
            .execute("UPDATE project SET next_number=MAX(next_number,?2) WHERE id=?1", rusqlite::params![id, number])?;
    }
    Ok(summary)
}

// Older exports can contain namespaced string identities instead of UUIDs. Keep the mapping stable
// across devices and repeated merge imports, and update relationships before writing any rows.
fn normalize_linked_ids(file: &mut ExportFile) {
    const NAMESPACE: uuid::Uuid = uuid::Uuid::from_u128(0x2699db42_a953_4fea_bfe5_02039e9a38e6);
    let normalize = |kind: &str, id: &mut String| {
        if uuid::Uuid::parse_str(id).is_err() {
            *id = uuid::Uuid::new_v5(&NAMESPACE, format!("{kind}:{id}").as_bytes()).to_string();
        }
    };
    for project in &mut file.projects {
        normalize("project", &mut project.id);
    }
    for lane in &mut file.lanes {
        normalize("lane", &mut lane.id);
        normalize("project", &mut lane.project_id);
    }
    for label in &mut file.labels {
        normalize("label", &mut label.id);
        normalize("project", &mut label.project_id);
    }
    for cycle in &mut file.cycles {
        normalize("cycle", &mut cycle.id);
        normalize("project", &mut cycle.project_id);
    }
    for module in &mut file.modules {
        normalize("module", &mut module.id);
        normalize("project", &mut module.project_id);
    }
    for task in &mut file.tasks {
        normalize("task", &mut task.id);
        normalize("project", &mut task.project_id);
        normalize("lane", &mut task.lane_id);
        if let Some(id) = &mut task.cycle_id {
            normalize("cycle", id);
        }
        if let Some(id) = &mut task.module_id {
            normalize("module", id);
        }
        for id in &mut task.label_ids {
            normalize("label", id);
        }
    }
    for pin in &mut file.pins {
        normalize("pin", &mut pin.id);
        normalize("project", &mut pin.project_id);
        let kind = match pin.kind {
            PinKind::Task => "task",
            PinKind::Cycle => "cycle",
            PinKind::Module => "module",
        };
        normalize(kind, &mut pin.item_id);
    }
    for change in &mut file.history {
        normalize("task", &mut change.task_id);
    }
    for item in &mut file.board_items {
        normalize("board", &mut item.id);
        normalize("project", &mut item.project_id);
        for id in [&mut item.from_id, &mut item.to_id].into_iter().flatten() {
            normalize("board", id);
        }
    }
}

#[cfg(feature = "sync-server")]
pub(crate) fn workspace_identities(
    connection: &Connection,
) -> Result<std::collections::BTreeMap<&'static str, HashSet<String>>, CoreError> {
    let mut result = std::collections::BTreeMap::new();
    for (kind, table) in [("task", "task"), ("project", "project"), ("board", "board_item")] {
        let mut query = connection.prepare(&format!("SELECT id FROM {table}"))?;
        result.insert(kind, query.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?);
    }
    Ok(result)
}

pub(crate) fn import_into(connection: &Connection, json: &str, mode: ImportMode) -> Result<ImportSummary, CoreError> {
    let file: ExportFile = serde_json::from_str(json)
        .map_err(|error| CoreError::import(format!("This is not an OpenBoard export file ({error}).")))?;
    validate(&file)?;

    if mode == ImportMode::Replace {
        connection.execute_batch(
            "DELETE FROM board_item; DELETE FROM task_change; DELETE FROM pin; DELETE FROM task; DELETE FROM label; DELETE FROM cycle; DELETE FROM module; \
             DELETE FROM lane; DELETE FROM project;",
        )?;
    }
    for (index, project) in file.projects.iter().enumerate() {
        let wanted = normalized_key(&project.key).unwrap_or_else(|_| suggested_key(&project.name));
        let placed = Project {
            key: db::unique_key(connection, &wanted, &project.id)?,
            // Version 8 files can mean no icon by an empty one; older ones never left it empty on purpose.
            icon: if file.version >= 8 {
                project.icon.trim().to_string()
            } else {
                non_empty_or(&project.icon, DEFAULT_PROJECT_ICON)
            },
            color: non_empty_or(&project.color, PROJECT_COLORS[index % PROJECT_COLORS.len()]),
            theme_colors: normalized_theme_colors(&project.theme_colors)
                .map_err(|_| CoreError::import(format!("Project '{}' has an invalid theme.", project.name)))?,
            theme_intensity: project.theme_intensity.clamp(0, 100),
            theme_grain: project.theme_grain.clamp(0, 100),
            ..project.clone()
        };
        db::upsert_project(connection, &placed)?;
    }
    for lane in &file.lanes {
        if !db::project_exists(connection, &lane.project_id)? {
            return Err(CoreError::import(format!(
                "Lane '{}' belongs to a project that is not in the file.",
                lane.name
            )));
        }
        db::upsert_lane(connection, lane)?;
    }
    for label in &file.labels {
        if !db::project_exists(connection, &label.project_id)? {
            return Err(CoreError::import(format!(
                "Label '{}' belongs to a project that is not in the file.",
                label.name
            )));
        }
        db::upsert_label(connection, label)?;
    }
    for cycle in &file.cycles {
        if !db::project_exists(connection, &cycle.project_id)? {
            return Err(CoreError::import(format!(
                "Cycle '{}' belongs to a project that is not in the file.",
                cycle.name
            )));
        }
        db::upsert_cycle(connection, cycle)?;
    }
    for module in &file.modules {
        if !db::project_exists(connection, &module.project_id)? {
            return Err(CoreError::import(format!(
                "Module '{}' belongs to a project that is not in the file.",
                module.name
            )));
        }
        db::upsert_module(connection, module)?;
    }
    for project in &file.projects {
        if db::lanes(connection, &project.id)?.is_empty() {
            db::insert_default_lanes(connection, &project.id)?;
        }
    }

    // Numbered tasks first, so tasks from older files get numbers above every number already in use.
    let (numbered, unnumbered): (Vec<&TaskItem>, Vec<&TaskItem>) = file.tasks.iter().partition(|t| t.number > 0);
    for task in &numbered {
        place_task(connection, task, task.number)?;
    }
    let project_ids: HashSet<&str> = file.tasks.iter().map(|task| task.project_id.as_str()).collect();
    for project_id in &project_ids {
        db::sync_next_number(connection, project_id)?;
    }
    for task in &unnumbered {
        let number = db::take_task_number(connection, &task.project_id)?;
        place_task(connection, task, number)?;
    }
    // History of tasks in the file replaces what the store had for them.
    let with_history: HashSet<&str> = file.history.iter().map(|change| change.task_id.as_str()).collect();
    for task_id in &with_history {
        if db::task(connection, task_id).is_ok() {
            connection.execute("DELETE FROM task_change WHERE task_id = ?1", [task_id])?;
        }
    }
    for change in &file.history {
        if with_history.contains(change.task_id.as_str()) && db::task(connection, &change.task_id).is_ok() {
            db::record_change(connection, change)?;
        }
    }
    // A pin whose item is missing or in another project is dropped, not an error. A pin for an item
    // that already has one replaces it.
    for pin in &file.pins {
        if db::project_of_item(connection, pin.kind, &pin.item_id).is_ok_and(|project| project == pin.project_id) {
            if let Some(existing) = db::pin_for_item(connection, pin.kind, &pin.item_id)?
                && existing.id != pin.id
            {
                db::delete_pin_for_item(connection, pin.kind, &pin.item_id)?;
            }
            db::upsert_pin(connection, pin)?;
        }
    }
    let (board_items, dropped_board_items) = whiteboard::import_items(connection, &file.board_items)?;

    Ok(ImportSummary {
        projects: file.projects.len() as u32,
        tasks: file.tasks.len() as u32,
        board_items,
        dropped_board_items,
    })
}

fn place_task(connection: &Connection, task: &TaskItem, number: i64) -> Result<(), CoreError> {
    if !db::project_exists(connection, &task.project_id)? {
        return Err(CoreError::import(format!(
            "Task '{}' belongs to a project that is not in the file or the store.",
            task.title
        )));
    }
    let lane = lane_for(connection, task)?;
    let in_project = |project_id: &str| project_id == task.project_id;
    let cycle_id =
        task.cycle_id.clone().filter(|id| db::cycle(connection, id).is_ok_and(|c| in_project(&c.project_id)));
    let module_id =
        task.module_id.clone().filter(|id| db::module(connection, id).is_ok_and(|m| in_project(&m.project_id)));
    let placed = TaskItem { lane_id: lane.id, number, cycle_id, module_id, ..task.clone() }.with_status(lane.status);
    db::upsert_task(connection, &placed)?;
    let label_ids: Vec<String> = task
        .label_ids
        .iter()
        .filter(|id| db::label(connection, id).is_ok_and(|label| label.project_id == task.project_id))
        .cloned()
        .collect();
    db::set_task_labels(connection, &task.id, &label_ids)
}

fn non_empty_or(value: &str, fallback: &str) -> String {
    if value.trim().is_empty() { fallback.to_string() } else { value.to_string() }
}

/// The task's own lane when it exists in the same project, else the first lane with the task's status.
fn lane_for(connection: &Connection, task: &TaskItem) -> Result<Lane, CoreError> {
    if let Ok(lane) = db::lane(connection, &task.lane_id)
        && lane.project_id == task.project_id
    {
        return Ok(lane);
    }
    if let Some(lane) = db::first_lane_with_status(connection, &task.project_id, task.status)? {
        return Ok(lane);
    }
    let lanes = match db::lanes(connection, &task.project_id)? {
        lanes if lanes.is_empty() => db::insert_default_lanes(connection, &task.project_id)?,
        lanes => lanes,
    };
    let fallback = lanes.iter().find(|lane| lane.status == task.status).unwrap_or(&lanes[0]);
    Ok(fallback.clone())
}

fn validate(file: &ExportFile) -> Result<(), CoreError> {
    // Files exported under the app's previous name still import.
    if file.format != FORMAT && file.format != crate::previous::EXPORT_FORMAT {
        return Err(CoreError::import(format!("Unknown file format '{}'.", file.format)));
    }
    if file.version > VERSION {
        return Err(CoreError::import(format!(
            "This file was exported by a newer OpenBoard (format version {}).",
            file.version
        )));
    }
    let mut project_ids = HashSet::new();
    for project in &file.projects {
        required_text(&project.name, "Project name").map_err(as_import_error)?;
        if !project_ids.insert(project.id.as_str()) {
            return Err(CoreError::import(format!("Project id {} appears twice.", project.id)));
        }
    }
    let mut lane_ids = HashSet::new();
    for lane in &file.lanes {
        required_text(&lane.name, "Lane name").map_err(as_import_error)?;
        if !lane_ids.insert(lane.id.as_str()) {
            return Err(CoreError::import(format!("Lane id {} appears twice.", lane.id)));
        }
    }
    let mut label_ids = HashSet::new();
    for label in &file.labels {
        required_text(&label.name, "Label name").map_err(as_import_error)?;
        if !label_ids.insert(label.id.as_str()) {
            return Err(CoreError::import(format!("Label id {} appears twice.", label.id)));
        }
    }
    for cycle in &file.cycles {
        required_text(&cycle.name, "Cycle name").map_err(as_import_error)?;
        validate_cycle_dates(&cycle.start_date, &cycle.end_date).map_err(as_import_error)?;
    }
    for module in &file.modules {
        required_text(&module.name, "Module name").map_err(as_import_error)?;
    }
    let mut task_ids = HashSet::new();
    for task in &file.tasks {
        required_text(&task.title, "Task title").map_err(as_import_error)?;
        if let Some(due_date) = &task.due_date {
            validate_date(due_date).map_err(as_import_error)?;
        }
        if !task_ids.insert(task.id.as_str()) {
            return Err(CoreError::import(format!("Task id {} appears twice.", task.id)));
        }
    }
    whiteboard::check_file(&file.board_items)
}

fn as_import_error(error: CoreError) -> CoreError {
    CoreError::import(error.to_string())
}

#[cfg(test)]
mod tests {
    use crate::model::{Priority, TaskStatus};
    use crate::store::{IN_MEMORY, ProjectStore};
    use crate::whiteboard::{BoardItemKind, BoardPoint, NewBoardItem};

    use super::*;

    fn lane(store: &ProjectStore, project_id: &str, status: TaskStatus) -> Lane {
        store.lanes(project_id.into()).unwrap().into_iter().find(|lane| lane.status == status).unwrap()
    }

    fn seeded_store() -> std::sync::Arc<ProjectStore> {
        let store = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let website = store.create_project("Website".into()).unwrap();
        let book = store.create_project("Book".into()).unwrap();
        let review = store.create_lane(website.id.clone(), "Review".into(), TaskStatus::Doing).unwrap();
        let task = store.create_task(review.id, "Draft homepage".into(), true).unwrap();
        let label = store.create_label(website.id.clone(), "Design".into(), "pink".into()).unwrap();
        let task = store.set_task_labels(task.id, vec![label.id]).unwrap();
        store
            .update_task(TaskItem {
                notes: "Hero and pricing".into(),
                priority: Priority::High,
                due_date: Some("2026-11-20".into()),
                ..task
            })
            .unwrap();
        let cycle = store
            .create_cycle(website.id.clone(), "Sprint 1".into(), "2026-11-16".into(), "2026-11-29".into())
            .unwrap();
        let module = store.create_module(website.id.clone(), "Launch".into(), "First release".into()).unwrap();
        let homepage = store.tasks(website.id.clone()).unwrap().remove(0);
        store.update_task(TaskItem { cycle_id: Some(cycle.id), module_id: Some(module.id), ..homepage }).unwrap();
        store.create_task(lane(&store, &book.id, TaskStatus::Done).id, "Outline".into(), true).unwrap();
        store.set_project_archived(book.id, true).unwrap();
        store
    }

    type Snapshot = (Vec<Project>, Vec<Lane>, Vec<TaskLabel>, Vec<Cycle>, Vec<Module>, Vec<TaskItem>);

    fn snapshot(store: &ProjectStore) -> Snapshot {
        let projects = store.projects(true).unwrap();
        let ids: Vec<String> = projects.iter().map(|project| project.id.clone()).collect();
        let lanes = ids.iter().flat_map(|id| store.lanes(id.clone()).unwrap()).collect();
        let labels = ids.iter().flat_map(|id| store.labels(id.clone()).unwrap()).collect();
        let cycles = ids.iter().flat_map(|id| store.cycles(id.clone()).unwrap()).collect();
        let modules = ids.iter().flat_map(|id| store.modules(id.clone()).unwrap()).collect();
        let tasks = ids.iter().flat_map(|id| store.tasks(id.clone()).unwrap()).collect();
        (projects, lanes, labels, cycles, modules, tasks)
    }

    #[test]
    fn export_then_replace_import_round_trips_everything() {
        let source = seeded_store();
        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        target.create_project("Will be replaced".into()).unwrap();

        let summary = target.import_json(source.export_json().unwrap(), ImportMode::Replace).unwrap();

        assert_eq!(summary, ImportSummary { projects: 2, tasks: 2, board_items: 0, dropped_board_items: 0 });
        assert_eq!(snapshot(&target), snapshot(&source));
    }

    #[test]
    fn merge_overwrites_same_ids_and_keeps_the_rest() {
        let source = seeded_store();
        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let local = target.create_project("Local only".into()).unwrap();
        target.import_json(source.export_json().unwrap(), ImportMode::Merge).unwrap();

        let website = source.projects(false).unwrap().remove(0);
        source.rename_project(website.id.clone(), "Website v2".into()).unwrap();
        target.import_json(source.export_json().unwrap(), ImportMode::Merge).unwrap();

        let names: Vec<_> = target.projects(true).unwrap().into_iter().map(|p| p.name).collect();
        assert_eq!(names.len(), 3);
        assert!(names.contains(&local.name));
        assert!(names.contains(&"Website v2".to_string()));
        assert!(!names.contains(&"Website".to_string()));
    }

    #[test]
    fn bundled_sample_data_imports() {
        let store = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let json = include_str!("../../samples/sample-data.json");
        let summary = store.import_json(json.into(), ImportMode::Replace).unwrap();
        assert_eq!(summary, ImportSummary { projects: 5, tasks: 56, board_items: 8, dropped_board_items: 0 });
        let keys: Vec<_> = store.projects(false).unwrap().into_iter().map(|p| p.key).collect();
        assert_eq!(keys, ["OB", "WEB", "HOME", "JP"]);
        let app = store.projects(false).unwrap().remove(0);
        let lane_names: Vec<_> = store.lanes(app.id.clone()).unwrap().into_iter().map(|l| l.name).collect();
        assert_eq!(lane_names, ["Backlog", "To Do", "In Progress", "Review", "Done"]);
        assert_eq!(store.labels(app.id.clone()).unwrap().len(), 5);
        assert_eq!(store.cycles(app.id.clone()).unwrap().len(), 3);
        assert_eq!(store.modules(app.id.clone()).unwrap().len(), 3);
        let tasks = store.tasks(app.id.clone()).unwrap();
        assert!(tasks.iter().any(|t| t.kind == crate::model::TaskKind::Bug));
        assert!(tasks.iter().filter(|t| t.cycle_id.is_some()).count() >= 5);
        let next = store.create_task(store.lanes(app.id).unwrap()[1].id.clone(), "New".into(), true).unwrap();
        assert_eq!(next.number, 23);
        let website = store.projects(false).unwrap().remove(1);
        let board = store.board_items(website.id).unwrap();
        assert_eq!(board.len(), 8);
        assert_eq!(board[0].text, "Launch week");
        assert_eq!(board.iter().filter(|item| item.kind == BoardItemKind::Arrow).count(), 2);
    }

    #[test]
    fn files_exported_under_the_previous_name_import() {
        let source = ProjectStore::open(IN_MEMORY.into()).unwrap();
        source.import_json(include_str!("../../samples/sample-data.json").into(), ImportMode::Replace).unwrap();
        let json = source.export_json().unwrap().replacen("\"openboard\"", "\"openagile\"", 1);
        assert!(json.contains("\"format\": \"openagile\""));
        let store = ProjectStore::open(IN_MEMORY.into()).unwrap();
        assert_eq!(store.import_json(json, ImportMode::Replace).unwrap().projects, 5);

        let other = source.export_json().unwrap().replacen("\"openboard\"", "\"somethingelse\"", 1);
        assert!(store.import_json(other, ImportMode::Replace).is_err());
    }

    #[test]
    fn version_one_files_import_into_lanes_by_status() {
        let json = r#"{
            "format": "openboard", "version": 1, "exported_at": 1,
            "projects": [{"id": "p1", "name": "Old", "sort_order": 1, "created_at": 1}],
            "tasks": [
                {"id": "t1", "project_id": "p1", "title": "Build", "status": "doing", "priority": "high",
                 "sort_order": 1, "created_at": 1},
                {"id": "t2", "project_id": "p1", "title": "Ship", "status": "done", "priority": "normal",
                 "sort_order": 2, "created_at": 1, "completed_at": 7}
            ]
        }"#;
        let store = ProjectStore::open(IN_MEMORY.into()).unwrap();
        store.import_json(json.into(), ImportMode::Replace).unwrap();

        let tasks = store.tasks("p1".into()).unwrap();
        let build = tasks.iter().find(|t| t.id == "t1").unwrap();
        let ship = tasks.iter().find(|t| t.id == "t2").unwrap();
        assert_eq!(build.lane_id, lane(&store, "p1", TaskStatus::Doing).id);
        assert_eq!((ship.status, ship.completed_at), (TaskStatus::Done, Some(7)));
        assert_eq!(store.lanes("p1".into()).unwrap().len(), 4);
        assert_eq!((build.number, ship.number), (1, 2));
        assert_eq!(ship.priority, Priority::NoPriority);
        assert_eq!(store.projects(false).unwrap()[0].key, "OLD");
        let project = store.projects(false).unwrap().remove(0);
        assert!(project.theme_colors.is_empty());
        assert_eq!(
            (project.theme_mode, project.theme_intensity, project.theme_grain),
            (crate::model::ThemeMode::Auto, 50, 0)
        );
    }

    #[test]
    fn rejected_files_change_nothing() {
        let store = seeded_store();
        let before = snapshot(&store);
        let exported = store.export_json().unwrap();
        let bad_files = [
            "not json".to_string(),
            exported.replace("\"openboard\"", "\"other\""),
            exported.replace(&format!("\"version\": {VERSION}"), "\"version\": 99"),
            exported.replace("2026-11-20", "2026-11-31"),
            exported.replace("\"Review\"", "\"  \""),
        ];
        for bad in bad_files {
            let result = store.import_json(bad, ImportMode::Replace);
            assert!(matches!(result, Err(CoreError::Import { .. })), "{result:?}");
            assert_eq!(snapshot(&store), before);
        }
    }

    #[test]
    fn task_with_unknown_project_rolls_back_the_whole_import() {
        let store = seeded_store();
        let before = snapshot(&store);
        let website_id = store.projects(true).unwrap()[0].id.clone();
        let orphaned = store.export_json().unwrap().replacen(&website_id, "missing-project", 1);
        let result = store.import_json(orphaned, ImportMode::Replace);
        assert!(matches!(result, Err(CoreError::Import { .. })), "{result:?}");
        assert_eq!(snapshot(&store), before);
    }

    #[test]
    fn one_project_exports_alone_and_imports_back() {
        let source = ProjectStore::open(IN_MEMORY.into()).unwrap();
        source.import_json(include_str!("../../samples/sample-data.json").into(), ImportMode::Replace).unwrap();
        let projects = source.projects(true).unwrap();
        let chosen = &projects[1];
        let json = source.export_project_json(chosen.id.clone()).unwrap();

        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let summary = target.import_json(json, ImportMode::Merge).unwrap();
        let imported = target.projects(true).unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!((imported[0].id.as_str(), imported[0].name.as_str()), (chosen.id.as_str(), chosen.name.as_str()));
        assert_eq!(target.tasks(chosen.id.clone()).unwrap().len(), source.tasks(chosen.id.clone()).unwrap().len());
        assert_eq!(target.lanes(chosen.id.clone()).unwrap().len(), source.lanes(chosen.id.clone()).unwrap().len());
        assert_eq!(summary.projects, 1);
        assert!(source.export_project_json("missing".into()).is_err());
    }
    // MARK: Whiteboards (OB-WB-4-BE)

    fn note(text: &str) -> NewBoardItem {
        NewBoardItem {
            ref_name: Some(text.into()),
            kind: BoardItemKind::Note,
            x: 0,
            y: 0,
            width: 160,
            height: 120,
            text: text.into(),
            color: "yellow".into(),
            shape: String::new(),
            points: Vec::new(),
            from: None,
            to: None,
            collapsed: false,
        }
    }

    fn arrow(from: &str, to: &str) -> NewBoardItem {
        NewBoardItem {
            ref_name: None,
            kind: BoardItemKind::Arrow,
            width: 0,
            height: 0,
            color: "ink".into(),
            from: Some(from.into()),
            to: Some(to.into()),
            ..note("")
        }
    }

    /// Website Launch with a small board, and Home with one note.
    fn store_with_boards() -> (std::sync::Arc<ProjectStore>, String, String) {
        let store = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let web = store.create_project("Website Launch".into()).unwrap().id;
        let home = store.create_project("Home".into()).unwrap().id;
        let added = store
            .add_board_items(
                web.clone(),
                vec![
                    note("Book venue"),
                    note("Send invites"),
                    arrow("Book venue", "Send invites"),
                    NewBoardItem {
                        ref_name: None,
                        kind: BoardItemKind::Pen,
                        width: 100,
                        height: 40,
                        color: "red".into(),
                        points: vec![BoardPoint { x: 0, y: 0 }, BoardPoint { x: 100, y: 40 }],
                        ..note("")
                    },
                ],
            )
            .unwrap();
        // One saved change, so versions above 1 are carried too.
        store
            .update_board_items(vec![crate::whiteboard::BoardItemChange {
                id: added[0].id.clone(),
                version: 1,
                text: Some("Book venue by Friday".into()),
                ..Default::default()
            }])
            .unwrap();
        store.add_board_items(home.clone(), vec![note("Paint the hall")]).unwrap();
        (store, web, home)
    }

    fn all_boards(store: &ProjectStore) -> Vec<BoardItem> {
        store.projects(true).unwrap().into_iter().flat_map(|p| store.board_items(p.id).unwrap()).collect()
    }

    #[test]
    fn curve_arrows_round_trip() {
        let source = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let web = source.create_project("Website Launch".into()).unwrap().id;
        source
            .add_board_items(
                web.clone(),
                vec![
                    note("Keyhub"),
                    note("Backend"),
                    NewBoardItem { shape: "curve".into(), ..arrow("Keyhub", "Backend") },
                ],
            )
            .unwrap();
        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        target.import_json(source.export_json().unwrap(), ImportMode::Replace).unwrap();
        assert_eq!(all_boards(&target), all_boards(&source));
        let curve = all_boards(&target).into_iter().find(|item| item.kind == BoardItemKind::Arrow).unwrap();
        assert_eq!(curve.shape, "curve");
        // A file with any other arrow shape is refused whole.
        let mut file: serde_json::Value = serde_json::from_str(&source.export_json().unwrap()).unwrap();
        for item in file["board_items"].as_array_mut().unwrap() {
            if item["kind"] == "arrow" {
                item["shape"] = "zigzag".into();
            }
        }
        let fresh = ProjectStore::open(IN_MEMORY.into()).unwrap();
        assert!(fresh.import_json(file.to_string(), ImportMode::Replace).is_err());
        assert!(all_boards(&fresh).is_empty());
    }

    #[test]
    fn collapsed_cards_round_trip() {
        let source = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let web = source.create_project("Website Launch".into()).unwrap().id;
        source
            .add_board_items(web.clone(), vec![NewBoardItem { collapsed: true, ..note("Frontend") }, note("Backend")])
            .unwrap();
        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        target.import_json(source.export_json().unwrap(), ImportMode::Replace).unwrap();
        let mut folded: Vec<(String, bool)> =
            all_boards(&target).into_iter().map(|item| (item.text, item.collapsed)).collect();
        folded.sort();
        assert_eq!(folded, vec![("Backend".to_string(), false), ("Frontend".to_string(), true)]);
        // A file from before the flag reads every card as open.
        let mut file: serde_json::Value = serde_json::from_str(&source.export_json().unwrap()).unwrap();
        for item in file["board_items"].as_array_mut().unwrap() {
            item.as_object_mut().unwrap().remove("collapsed");
        }
        let old = ProjectStore::open(IN_MEMORY.into()).unwrap();
        old.import_json(file.to_string(), ImportMode::Replace).unwrap();
        assert!(all_boards(&old).iter().all(|item| !item.collapsed));
        // Collapsed on a section is refused.
        let mut file: serde_json::Value = serde_json::from_str(&source.export_json().unwrap()).unwrap();
        for item in file["board_items"].as_array_mut().unwrap() {
            item["kind"] = "section".into();
        }
        assert!(
            ProjectStore::open(IN_MEMORY.into()).unwrap().import_json(file.to_string(), ImportMode::Replace).is_err()
        );
    }

    #[test]
    fn boards_round_trip_with_ids_and_versions() {
        let (source, web, _) = store_with_boards();
        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        target.create_project("Will be replaced".into()).unwrap();
        let summary = target.import_json(source.export_json().unwrap(), ImportMode::Replace).unwrap();
        assert_eq!((summary.board_items, summary.dropped_board_items), (5, 0));
        assert_eq!(all_boards(&target), all_boards(&source));
        assert_eq!(target.board_items(web.clone()).unwrap()[0].version, 2);
        // A Replace import clears boards the file doesn't have.
        let empty = ProjectStore::open(IN_MEMORY.into()).unwrap();
        empty.create_project("Fresh".into()).unwrap();
        source.import_json(empty.export_json().unwrap(), ImportMode::Replace).unwrap();
        let left: i64 = source.connection().query_row("SELECT COUNT(*) FROM board_item", [], |r| r.get(0)).unwrap();
        assert_eq!(left, 0);
    }

    #[test]
    fn one_project_exports_only_its_board() {
        let (source, web, home) = store_with_boards();
        let json = source.export_project_json(home.clone()).unwrap();
        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let summary = target.import_json(json, ImportMode::Merge).unwrap();
        assert_eq!(summary.board_items, 1);
        assert_eq!(target.board_items(home.clone()).unwrap(), source.board_items(home).unwrap());
        assert!(matches!(target.board_items(web), Err(CoreError::NotFound { .. })));
    }

    #[test]
    fn merge_overwrites_items_and_keeps_their_arrows() {
        let (source, web, _) = store_with_boards();
        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        target.import_json(source.export_json().unwrap(), ImportMode::Merge).unwrap();
        // The source changes a note the arrow points at, then merges again.
        let venue = source.board_items(web.clone()).unwrap().remove(0);
        source
            .update_board_items(vec![crate::whiteboard::BoardItemChange {
                id: venue.id.clone(),
                version: venue.version,
                x: Some(500),
                ..Default::default()
            }])
            .unwrap();
        // A local note only the target has stays.
        target.add_board_items(web.clone(), vec![note("Local idea")]).unwrap();
        let summary = target.import_json(source.export_json().unwrap(), ImportMode::Merge).unwrap();
        assert_eq!(summary.dropped_board_items, 0);
        let board = target.board_items(web).unwrap();
        assert_eq!(board.len(), 5);
        let moved = board.iter().find(|item| item.id == venue.id).unwrap();
        assert_eq!((moved.x, moved.version), (500, 3));
        // INSERT OR REPLACE would have deleted the note first, and its arrow with it.
        assert_eq!(board.iter().filter(|item| item.kind == BoardItemKind::Arrow).count(), 1);
        assert!(board.iter().any(|item| item.text == "Local idea"));
    }

    #[test]
    fn version_eight_files_import_with_empty_boards() {
        let (source, _, _) = store_with_boards();
        let mut file: serde_json::Value = serde_json::from_str(&source.export_json().unwrap()).unwrap();
        file["version"] = 8.into();
        file.as_object_mut().unwrap().remove("board_items");
        let store = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let summary = store.import_json(file.to_string(), ImportMode::Replace).unwrap();
        assert_eq!((summary.projects, summary.board_items), (2, 0));
        assert!(all_boards(&store).is_empty());

        // The sample file as it was before boards (version 7) still imports.
        let mut sample: serde_json::Value =
            serde_json::from_str(include_str!("../../samples/sample-data.json")).unwrap();
        sample["version"] = 7.into();
        sample.as_object_mut().unwrap().remove("board_items");
        let summary = store.import_json(sample.to_string(), ImportMode::Replace).unwrap();
        assert_eq!(summary, ImportSummary { projects: 5, tasks: 56, board_items: 0, dropped_board_items: 0 });
        assert!(all_boards(&store).is_empty());
    }

    #[test]
    fn dangling_arrows_are_dropped_and_counted() {
        let (source, web, home) = store_with_boards();
        let mut file: serde_json::Value = serde_json::from_str(&source.export_json().unwrap()).unwrap();
        let items = file["board_items"].as_array_mut().unwrap();
        let home_note = items.iter().find(|item| item["project_id"] == home.as_str()).unwrap()["id"].clone();
        let mut gone = items.iter().find(|item| item["kind"] == "arrow").unwrap().clone();
        gone["id"] = "arrow-to-nowhere".into();
        gone["to_id"] = "missing".into();
        let mut across = gone.clone();
        across["id"] = "arrow-across".into();
        across["to_id"] = home_note;
        let mut orphan = items[0].clone();
        orphan["id"] = "note-without-project".into();
        orphan["project_id"] = "no-such-project".into();
        orphan["kind"] = "note".into();
        orphan["color"] = "yellow".into();
        orphan["points"] = serde_json::json!([]);
        orphan["from_id"] = serde_json::Value::Null;
        orphan["to_id"] = serde_json::Value::Null;
        orphan["text"] = "Lost".into();
        orphan["width"] = 160.into();
        orphan["height"] = 120.into();
        orphan["x"] = 0.into();
        orphan["y"] = 0.into();
        items.extend([gone, across, orphan]);
        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        let summary = target.import_json(file.to_string(), ImportMode::Replace).unwrap();
        assert_eq!((summary.board_items, summary.dropped_board_items), (5, 3));
        let board = target.board_items(web).unwrap();
        assert!(board.iter().all(|item| !item.id.starts_with("arrow-")));
    }

    #[test]
    fn a_board_over_800_items_is_refused() {
        let (source, web, _) = store_with_boards();
        let before = all_boards(&source);
        let mut file: serde_json::Value = serde_json::from_str(&source.export_json().unwrap()).unwrap();
        let template = file["board_items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["project_id"] == web.as_str())
            .unwrap()
            .clone();
        let items = file["board_items"].as_array_mut().unwrap();
        for n in 0..797 {
            let mut copy = template.clone();
            copy["id"] = format!("copy-{n}").into();
            items.push(copy);
        }
        // 4 on the WEB board plus 797 copies is 801.
        let result = source.import_json(file.to_string(), ImportMode::Replace);
        match &result {
            Err(CoreError::Import { message }) => {
                assert!(message.contains("breaks a board rule: A board holds at most 800 items."), "{message}")
            }
            other => panic!("expected an import error, got {other:?}"),
        }
        assert_eq!(all_boards(&source), before);

        // A Merge that would push a board past 800 is refused whole too.
        let target = ProjectStore::open(IN_MEMORY.into()).unwrap();
        target.import_json(source.export_json().unwrap(), ImportMode::Merge).unwrap();
        let fill: Vec<NewBoardItem> =
            (0..796).map(|n| NewBoardItem { ref_name: None, ..note(&format!("Idea {n}")) }).collect();
        target.add_board_items(web.clone(), fill).unwrap();
        let mut extra: serde_json::Value = serde_json::from_str(&source.export_json().unwrap()).unwrap();
        let mut new_note = extra["board_items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["project_id"] == web.as_str())
            .unwrap()
            .clone();
        new_note["id"] = "one-too-many".into();
        extra["board_items"].as_array_mut().unwrap().push(new_note);
        let kept = all_boards(&target);
        let result = target.import_json(extra.to_string(), ImportMode::Merge);
        assert!(matches!(result, Err(CoreError::Import { .. })), "{result:?}");
        assert_eq!(all_boards(&target), kept);
    }

    #[test]
    fn a_bad_board_item_imports_nothing() {
        let (source, _, _) = store_with_boards();
        let before = all_boards(&source);
        let exported = source.export_json().unwrap();
        let file: serde_json::Value = serde_json::from_str(&exported).unwrap();
        let first_yellow =
            file["board_items"].as_array().unwrap().iter().find(|item| item["color"] == "yellow").unwrap();
        let first_yellow = first_yellow["id"].as_str().unwrap().to_string();
        let bad = exported.replacen("\"color\": \"yellow\"", "\"color\": \"orange\"", 1);
        let result = source.import_json(bad, ImportMode::Merge);
        match &result {
            Err(CoreError::Import { message }) => assert_eq!(
                message,
                &format!(
                    "Item {} in the file breaks a board rule: 'orange' is not a board colour. Use one of: yellow, peach, pink, green, blue, purple, white.",
                    first_yellow
                )
            ),
            other => panic!("expected an import error, got {other:?}"),
        }
        let newer = exported.replacen(&format!("\"version\": {VERSION},"), "\"version\": 99,", 1);
        assert!(matches!(source.import_json(newer, ImportMode::Merge), Err(CoreError::Import { .. })));
        assert_eq!(all_boards(&source), before);
    }
}
