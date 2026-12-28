//! A disposable linked store. Unsupported writes are rejected before they
//! touch task tables. The main app must not attach an existing personal store here.

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

use crate::{
    BoardItem, CoreError, ImportMode, Lane, Project, ProjectStore, TaskItem, db, store,
    sync::{Changes, Delta, Mutation, Outcome, Receipt, Snapshot, TaskAction, TaskFields},
    transfer, whiteboard,
};

pub(crate) const PILOT_SCHEMA_VERSION: i64 = 900003;
pub(crate) const STRUCTURAL_PILOT_SCHEMA_VERSION: i64 = 900002;
const WORKSPACE_SCOPE: &str = "workspace:configuration";
const WORKSPACE_DRAFT: &str = "CREATE TABLE IF NOT EXISTS replica_workspace_base
    (singleton INTEGER PRIMARY KEY CHECK(singleton=1), snapshot TEXT NOT NULL, sealed INTEGER NOT NULL);";
pub(crate) const PREVIOUS_PILOT_SCHEMA_VERSION: i64 = 900001;

#[derive(Serialize)]
pub(crate) struct State {
    generation: Uuid,
    cursor: i64,
}

#[derive(Serialize)]
struct Pending {
    mutation: Mutation,
    conflict: Option<Outcome>,
}

#[derive(Deserialize)]
struct Completion {
    mutation_id: Uuid,
    receipt: Receipt,
}

#[derive(Deserialize)]
struct Resolution {
    mutation_id: Uuid,
    use_local: bool,
    merged_notes: Option<String>,
    expected: TaskFields,
}

fn encode(value: &impl Serialize) -> Result<String, CoreError> {
    serde_json::to_string(value).map_err(|e| CoreError::Storage { message: e.to_string() })
}

fn decode<T: DeserializeOwned>(json: &str) -> Result<T, CoreError> {
    serde_json::from_str(json).map_err(|_| CoreError::invalid("Invalid task sync data."))
}

pub(crate) fn state(connection: &Connection) -> Result<Option<State>, CoreError> {
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version != PILOT_SCHEMA_VERSION {
        return Ok(None);
    }
    let (generation, cursor): (String, i64) =
        connection.query_row("SELECT generation, cursor FROM replica_state WHERE singleton=1", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    Ok(Some(State { generation: uuid(&generation)?, cursor }))
}

fn uuid(value: &str) -> Result<Uuid, CoreError> {
    Uuid::parse_str(value).map_err(|_| CoreError::invalid("Invalid task sync identifier."))
}

fn linked(connection: &Connection) -> Result<State, CoreError> {
    state(connection)?.ok_or_else(|| CoreError::invalid("This store is not linked to the sync pilot."))
}

/// Trigger permission lives in the same SQLite transaction as each supported write.
/// An older executable refuses the schema marker. Other mutations fail at the database boundary.
fn writer(connection: &Connection, open: bool) -> Result<(), CoreError> {
    connection.execute("UPDATE replica_state SET writable=?1 WHERE singleton=1", [open])?;
    Ok(())
}

fn add_guards(connection: &Connection) -> Result<(), CoreError> {
    for table in
        ["project", "task", "lane", "label", "task_label", "cycle", "module", "pin", "task_change", "board_item"]
    {
        for operation in ["INSERT", "UPDATE", "DELETE"] {
            connection.execute_batch(&format!(
                "CREATE TRIGGER replica_guard_{table}_{operation} BEFORE {operation} ON {table}
                 WHEN (SELECT writable FROM replica_state WHERE singleton=1)=0
                 BEGIN SELECT raise(ABORT, 'This change is not supported in a linked pilot store.'); END;"
            ))?;
        }
    }
    Ok(())
}

fn enqueue(connection: &Connection, state: State, task_id: Uuid, action: TaskAction) -> Result<(), CoreError> {
    enqueue_scope(connection, state, &task_id.to_string(), action)
}

fn enqueue_scope(connection: &Connection, state: State, scope: &str, action: TaskAction) -> Result<(), CoreError> {
    let mutation = Mutation { id: Uuid::new_v4(), generation: state.generation, action };
    let body = mutation_body(&mutation)?;
    connection.execute(
        "INSERT INTO replica_outbox (id, task_id, mutation) VALUES (?1, ?2, ?3)",
        params![mutation.id.to_string(), scope, body],
    )?;
    Ok(())
}

pub(crate) fn ensure_no_workspace_draft(connection: &Connection) -> Result<(), CoreError> {
    if connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM replica_outbox WHERE task_id=?1)",
        [WORKSPACE_SCOPE],
        |row| row.get::<_, bool>(0),
    )? {
        return Err(CoreError::invalid("Sync the pending workspace configuration before making this change."));
    }
    Ok(())
}

pub(crate) fn workspace_edit<T>(
    connection: &Connection,
    change: impl FnOnce(&Connection) -> Result<T, CoreError>,
) -> Result<T, CoreError> {
    let Some(state) = state(connection)? else { return change(connection) };
    connection.execute_batch(WORKSPACE_DRAFT)?;
    let base: Option<(String, bool)> = connection
        .query_row("SELECT snapshot, sealed FROM replica_workspace_base WHERE singleton=1", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?;
    if base.as_ref().is_some_and(|(_, sealed)| *sealed) {
        return Err(CoreError::invalid("Wait for the current workspace update to sync or review its saved draft."));
    }
    if base.is_none()
        && connection.query_row("SELECT EXISTS(SELECT 1 FROM replica_outbox)", [], |row| row.get::<_, bool>(0))?
    {
        return Err(CoreError::invalid("Sync or review pending changes before editing workspace configuration."));
    }
    let before = transfer::stable_workspace(connection)?;
    if base.is_none() {
        let snapshot = Snapshot {
            generation: state.generation,
            cursor: state.cursor,
            document: before.clone(),
            next_task_numbers: db::project_counters(connection)?,
        };
        connection.execute("INSERT INTO replica_workspace_base VALUES (1, ?1, 0)", [encode(&snapshot)?])?;
    }
    writer(connection, true)?;
    let result = change(connection)?;
    let document = transfer::stable_workspace(connection)?;
    if before != document {
        connection.execute("DELETE FROM replica_outbox WHERE task_id=?1", [WORKSPACE_SCOPE])?;
        enqueue_scope(
            connection,
            State { generation: state.generation, cursor: state.cursor },
            WORKSPACE_SCOPE,
            TaskAction::Workspace { base_cursor: state.cursor, document },
        )?;
    } else if base.is_none() {
        connection.execute("DELETE FROM replica_workspace_base", [])?;
    }
    writer(connection, false)?;
    Ok(result)
}

fn mutation_body(mutation: &Mutation) -> Result<String, CoreError> {
    let body = encode(mutation)?;
    let maximum = if matches!(
        mutation.action,
        TaskAction::Board { .. } | TaskAction::DeleteProject { .. } | TaskAction::Workspace { .. }
    ) {
        16 * 1024 * 1024
    } else {
        256 * 1024
    };
    if body.len() > maximum {
        return Err(CoreError::invalid("This edit is too large for the sync pilot. Shorten the work item content."));
    }
    Ok(body)
}

pub(crate) fn create_task(
    connection: &Connection,
    state: State,
    lane_id: &str,
    title: &str,
    at_top: bool,
) -> Result<TaskItem, CoreError> {
    create_with_fields(connection, state, lane_id, title, at_top, None)
}

fn create_with_fields(
    connection: &Connection,
    state: State,
    lane_id: &str,
    title: &str,
    at_top: bool,
    fields: Option<TaskFields>,
) -> Result<TaskItem, CoreError> {
    let task_id = Uuid::new_v4();
    ensure_no_workspace_draft(connection)?;
    writer(connection, true)?;
    let mut task = store::create_numbered_task(connection, task_id.to_string(), lane_id, title, at_top, false)?;
    let fields = if let Some(fields) = fields {
        task = store::update_task_in(
            connection,
            TaskItem {
                notes: fields.notes,
                kind: fields.kind,
                priority: fields.priority,
                due_date: fields.due_date,
                ..task
            },
        )?;
        Some(TaskFields::from(&task))
    } else {
        None
    };
    enqueue(
        connection,
        state,
        task_id,
        TaskAction::Create { task_id, lane_id: uuid(lane_id)?, title: task.title.clone(), at_top, fields },
    )?;
    writer(connection, false)?;
    Ok(task)
}

pub(crate) fn allow_write(connection: &Connection, state: Option<&State>) -> Result<(), CoreError> {
    if state.is_some() {
        ensure_no_workspace_draft(connection)?;
        writer(connection, true)?;
    }
    Ok(())
}

fn reject_conflict(connection: &Connection, scope: &str) -> Result<(), CoreError> {
    let conflict: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM replica_outbox WHERE task_id=?1 AND conflict IS NOT NULL)",
        [scope],
        |row| row.get(0),
    )?;
    if conflict {
        return Err(CoreError::invalid("Review the saved sync conflict before changing this item."));
    }
    Ok(())
}

pub(crate) fn move_task(
    connection: &Connection,
    state: State,
    id: &str,
    lane_id: &str,
    index: u32,
) -> Result<TaskItem, CoreError> {
    reject_conflict(connection, id)?;
    let task = db::task(connection, id)?;
    let from = db::lane(connection, &task.lane_id)?;
    let to = db::lane(connection, lane_id)?;
    let source_order = db::task_ids_in_lane(connection, &from.id)?;
    let destination_order = db::task_ids_in_lane(connection, &to.id)?;
    ensure_no_workspace_draft(connection)?;
    writer(connection, true)?;
    let moved = store::move_task(connection, id, lane_id, index)?;
    if moved != task {
        let task_id = uuid(id)?;
        enqueue(
            connection,
            state,
            task_id,
            TaskAction::Move { task_id, from, to, source_order, destination_order, index },
        )?;
    }
    writer(connection, false)?;
    Ok(moved)
}

pub(crate) fn delete_task(connection: &Connection, state: State, id: &str) -> Result<(), CoreError> {
    let waiting: bool =
        connection.query_row("SELECT EXISTS(SELECT 1 FROM replica_outbox WHERE task_id=?1)", [id], |row| row.get(0))?;
    if waiting {
        return Err(CoreError::invalid("Sync this task's pending changes before deleting it."));
    }
    let task = db::task(connection, id)?;
    let pin = db::pin_for_item(connection, crate::PinKind::Task, id)?;
    let history = db::task_changes(connection, Some(id))?;
    ensure_no_workspace_draft(connection)?;
    writer(connection, true)?;
    // Hide immediately but retain children until the checked server delete is accepted.
    connection
        .execute("UPDATE task SET archived_at=COALESCE(archived_at,?2) WHERE id=?1", params![id, db::now_millis()])?;
    enqueue(connection, state, uuid(id)?, TaskAction::DeleteTask { task: Box::new(task), history, pin })?;
    writer(connection, false)
}

pub(crate) fn record_project(
    connection: &Connection,
    state: State,
    original: Option<Project>,
    proposed: Project,
    lanes: Vec<Lane>,
) -> Result<(), CoreError> {
    if original.as_ref() != Some(&proposed) {
        let key = format!("project:{}", proposed.id);
        reject_conflict(connection, &key)?;
        enqueue_scope(connection, state, &key, TaskAction::Project { original, proposed, lanes })?;
    }
    writer(connection, false)
}

pub(crate) fn save_project(connection: &Connection, original: Project, proposed: &Project) -> Result<(), CoreError> {
    let current = state(connection)?;
    allow_write(connection, current.as_ref())?;
    db::upsert_project(connection, proposed)?;
    if let Some(state) = current {
        record_project(connection, state, Some(original), proposed.clone(), Vec::new())?;
    }
    Ok(())
}

pub(crate) fn reorder_projects(
    connection: &Connection,
    original: Vec<String>,
    proposed: Vec<String>,
) -> Result<(), CoreError> {
    let current = state(connection)?;
    allow_write(connection, current.as_ref())?;
    db::set_project_order(connection, &proposed)?;
    if let Some(state) = current {
        reject_conflict(connection, "project-order")?;
        if original != proposed {
            enqueue_scope(connection, state, "project-order", TaskAction::ReorderProjects { original, proposed })?;
        }
        writer(connection, false)?;
    }
    Ok(())
}

pub(crate) fn delete_project(connection: &Connection, state: State, id: &str) -> Result<(), CoreError> {
    if connection.query_row("SELECT EXISTS(SELECT 1 FROM replica_outbox)", [], |row| row.get::<_, bool>(0))? {
        return Err(CoreError::invalid("Sync pending changes before deleting a project."));
    }
    let original = transfer::stable_project(connection, id)?;
    let next_task_number = db::project_next_number(connection, id)?;
    ensure_no_workspace_draft(connection)?;
    writer(connection, true)?;
    connection.execute("UPDATE project SET archived=1 WHERE id=?1", [id])?;
    enqueue_scope(
        connection,
        state,
        &format!("project:{id}"),
        TaskAction::DeleteProject { project_id: uuid(id)?, original, next_task_number },
    )?;
    writer(connection, false)
}

pub(crate) struct BoardDraft {
    state: State,
    project: String,
    original: Vec<BoardItem>,
}

pub(crate) fn begin_board<'a>(
    connection: &Connection,
    projects: impl IntoIterator<Item = &'a String>,
) -> Result<Option<BoardDraft>, CoreError> {
    let Some(state) = state(connection)? else {
        return Ok(None);
    };
    let mut projects = projects.into_iter();
    let Some(project) = projects.next() else {
        return Ok(None);
    };
    if projects.any(|other| other != project) {
        return Err(CoreError::invalid("Edit one synced whiteboard at a time."));
    }
    reject_conflict(connection, &format!("board:{project}"))?;
    let original = whiteboard::items_on_board(connection, project)?;
    ensure_no_workspace_draft(connection)?;
    writer(connection, true)?;
    Ok(Some(BoardDraft { state, project: project.clone(), original }))
}

pub(crate) fn begin_board_items<'a>(
    connection: &Connection,
    ids: impl IntoIterator<Item = &'a String>,
) -> Result<Option<BoardDraft>, CoreError> {
    if state(connection)?.is_none() {
        return Ok(None);
    }
    let projects = ids
        .into_iter()
        .map(|id| whiteboard::board_item(connection, id).map(|item| item.project_id))
        .collect::<Result<Vec<_>, _>>()?;
    begin_board(connection, &projects)
}

pub(crate) fn finish_board(connection: &Connection, draft: Option<BoardDraft>) -> Result<(), CoreError> {
    let Some(draft) = draft else {
        return Ok(());
    };
    let proposed = whiteboard::items_on_board(connection, &draft.project)?;
    if proposed != draft.original {
        enqueue_scope(
            connection,
            draft.state,
            &format!("board:{}", draft.project),
            TaskAction::Board { project_id: uuid(&draft.project)?, original: draft.original, proposed },
        )?;
    }
    writer(connection, false)
}

pub(crate) fn edit_task(connection: &Connection, state: State, task: TaskItem) -> Result<TaskItem, CoreError> {
    edit_with_text_base(connection, state, task, None)
}

fn edit_with_text_base(
    connection: &Connection,
    state: State,
    task: TaskItem,
    text_base: Option<TaskItem>,
) -> Result<TaskItem, CoreError> {
    let existing = db::task(connection, &task.id)?;
    if task.cycle_id != existing.cycle_id || task.module_id != existing.module_id {
        return Err(CoreError::invalid("Module and cycle changes are not supported in a linked pilot store."));
    }
    let conflict: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM replica_outbox WHERE task_id=?1 AND conflict IS NOT NULL)",
        [&task.id],
        |row| row.get(0),
    )?;
    if conflict {
        return Err(CoreError::invalid("Review this task's sync conflict before editing it again."));
    }
    ensure_no_workspace_draft(connection)?;
    writer(connection, true)?;
    let task = store::update_task_in(connection, task)?;
    let mut original = TaskFields::from(&existing);
    if let Some(base) = text_base {
        if base.id != existing.id {
            return Err(CoreError::invalid("The editor belongs to a different task."));
        }
        if base.title != task.title {
            original.title = base.title;
        }
        if base.notes != task.notes {
            original.notes = base.notes;
        }
    }
    let proposed = TaskFields::from(&task);
    if original != proposed {
        let task_id = uuid(&task.id)?;
        enqueue(connection, state, task_id, TaskAction::Edit { task_id, original, proposed })?;
    }
    writer(connection, false)?;
    Ok(task)
}

fn put_base(connection: &Connection, task: &TaskItem) -> Result<(), CoreError> {
    connection.execute(
        "INSERT INTO replica_base (id, task) VALUES (?1, ?2) ON CONFLICT(id) DO UPDATE SET task=excluded.task",
        params![task.id, encode(task)?],
    )?;
    Ok(())
}

fn base_task(connection: &Connection, id: &str) -> Result<Option<TaskItem>, CoreError> {
    let value: Option<String> =
        connection.query_row("SELECT task FROM replica_base WHERE id=?1", [id], |row| row.get(0)).optional()?;
    value.map(|json| decode(&json)).transpose()
}

fn fields_into(task: &mut TaskItem, original: &TaskFields, proposed: &TaskFields) {
    if original.title != proposed.title {
        task.title = proposed.title.clone();
    }
    if original.notes != proposed.notes {
        task.notes = proposed.notes.clone();
    }
    if original.kind != proposed.kind {
        task.kind = proposed.kind;
    }
    if original.priority != proposed.priority {
        task.priority = proposed.priority;
    }
    if original.due_date != proposed.due_date {
        task.due_date = proposed.due_date.clone();
    }
}

fn materialize(connection: &Connection, id: &str) -> Result<(), CoreError> {
    let Some(mut task) = base_task(connection, id)? else {
        return Ok(());
    };
    let mut query = connection.prepare(
        "SELECT mutation FROM replica_outbox WHERE task_id=?1 AND acknowledged IS NULL
         AND (conflict IS NULL OR json_extract(conflict, '$.status') <> 'workspace_replaced') ORDER BY seq",
    )?;
    let mut rows = query.query([id])?;
    while let Some(row) = rows.next()? {
        let mutation: Mutation = decode(&row.get::<_, String>(0)?)?;
        match mutation.action {
            TaskAction::Edit { original, proposed, .. } => fields_into(&mut task, &original, &proposed),
            TaskAction::Move { to, index, .. } => {
                task.lane_id = to.id;
                task.sort_order = i64::from(index);
                task = task.with_status(to.status);
            }
            TaskAction::DeleteTask { .. } => task.archived_at = Some(db::now_millis()),
            _ => {}
        }
    }
    db::upsert_task(connection, &task)
}

fn scope_for(delta: &Delta) -> Result<String, CoreError> {
    match delta {
        Delta::Board { board_project, .. } => Ok(format!("board:{board_project}")),
        Delta::Project { project, .. } => Ok(format!("project:{}", project.id)),
        Delta::DeleteProject { deleted_project } => Ok(format!("project:{deleted_project}")),
        Delta::ReorderProjects { .. } => Ok("project-order".into()),
        _ => Err(CoreError::invalid("Expected a project or board change.")),
    }
}

fn apply_structure_delta(connection: &Connection, delta: &Delta) -> Result<(), CoreError> {
    let scope = scope_for(delta)?;
    connection.execute(
        "INSERT INTO replica_structure_base (scope,delta) VALUES (?1,?2)
         ON CONFLICT(scope) DO UPDATE SET delta=excluded.delta",
        params![scope, encode(delta)?],
    )?;
    project_structure(connection, &scope)
}

fn project_structure(connection: &Connection, scope: &str) -> Result<(), CoreError> {
    let pending: Option<String> = connection
        .query_row(
            "SELECT mutation FROM replica_outbox WHERE task_id=?1 AND acknowledged IS NULL ORDER BY seq DESC LIMIT 1",
            [scope],
            |row| row.get(0),
        )
        .optional()?;
    if pending.is_some() {
        // The pending after-image is already present. Keep it until review or acknowledgement.
        return Ok(());
    }
    let value: Option<String> = connection
        .query_row("SELECT delta FROM replica_structure_base WHERE scope=?1", [scope], |row| row.get(0))
        .optional()?;
    if let Some(value) = value {
        write_structure(connection, &decode(&value)?)?;
    }
    Ok(())
}

fn restore_project_details(connection: &Connection, project: &Project) -> Result<(), CoreError> {
    let mut project = project.clone();
    if db::project_exists(connection, &project.id)? {
        // Reorder deltas own the position of projects that already exist locally.
        project.sort_order = db::project(connection, &project.id)?.sort_order;
    }
    db::upsert_project(connection, &project)
}

fn write_structure(connection: &Connection, delta: &Delta) -> Result<(), CoreError> {
    match delta {
        Delta::Board { board_project, items } => {
            if db::project_exists(connection, board_project)? {
                whiteboard::replace_synced_board(connection, board_project, items)?;
            }
        }
        Delta::Project { project, lanes } => {
            restore_project_details(connection, project)?;
            for lane in lanes {
                db::upsert_lane(connection, lane)?;
            }
        }
        Delta::ReorderProjects { project_order } => db::set_project_order(connection, project_order)?,
        Delta::DeleteProject { deleted_project } => {
            if connection.query_row("SELECT EXISTS(SELECT 1 FROM replica_outbox)", [], |row| row.get::<_, bool>(0))? {
                retain_recovery_copy(connection, &linked(connection)?)?;
            }
            for task in db::all_tasks(connection)?.into_iter().filter(|task| task.project_id == *deleted_project) {
                connection.execute("DELETE FROM replica_base WHERE id=?1", [&task.id])?;
                connection.execute(
                    "UPDATE replica_outbox SET conflict=?2 WHERE task_id=?1 AND acknowledged IS NULL",
                    params![task.id, encode(&Outcome::Deleted)?],
                )?;
            }
            connection.execute("DELETE FROM project WHERE id=?1", [deleted_project])?;
        }
        _ => return Err(CoreError::invalid("Expected a project or board change.")),
    }
    Ok(())
}

fn recovery_copy(connection: &Connection, state: &State) -> Result<String, CoreError> {
    let mut pending = connection.prepare("SELECT mutation,conflict,acknowledged FROM replica_outbox ORDER BY seq")?;
    let queue = pending
        .query_map([], |row| {
            Ok(serde_json::json!({
                "mutation_json":row.get::<_, String>(0)?,
                "conflict_json":row.get::<_, Option<String>>(1)?,
                "acknowledged_at_cursor":row.get::<_, Option<i64>>(2)?
            }))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    encode(&serde_json::json!({
        "format":"openboard-sync-recovery-v1",
        "position":state,
        "workspace_json":transfer::export(connection)?,
        "pending":queue
    }))
}

pub(crate) fn retain_recovery_copy(connection: &Connection, state: &State) -> Result<(), CoreError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS replica_recovery (id INTEGER PRIMARY KEY, saved_at INTEGER NOT NULL, document TEXT NOT NULL);"
    )?;
    connection.execute(
        "INSERT INTO replica_recovery (saved_at,document) VALUES (?1,?2)",
        params![db::now_millis(), recovery_copy(connection, state)?],
    )?;
    Ok(())
}

fn reset_snapshot(connection: &Connection, snapshot: &Snapshot) -> Result<(), CoreError> {
    if snapshot.cursor < 0 {
        return Err(CoreError::invalid("Invalid snapshot cursor."));
    }
    let summary = transfer::import_into(connection, &snapshot.document, ImportMode::Replace)?;
    if summary.dropped_board_items != 0 {
        return Err(CoreError::invalid("The snapshot has incomplete board links."));
    }
    for (id, number) in &snapshot.next_task_numbers {
        connection.execute("UPDATE project SET next_number=MAX(next_number,?2) WHERE id=?1", params![id, number])?;
    }
    connection.execute("DELETE FROM replica_base", [])?;
    for task in db::all_tasks(connection)? {
        put_base(connection, &task)?;
    }
    Ok(())
}

fn read_pending(connection: &Connection) -> Result<String, CoreError> {
    let mut statement = connection.prepare(
        "SELECT mutation, conflict, task_id FROM replica_outbox AS queued
         WHERE acknowledged IS NULL AND NOT EXISTS(
           SELECT 1 FROM replica_outbox AS earlier
           WHERE earlier.task_id=queued.task_id AND earlier.seq<queued.seq AND earlier.acknowledged IS NULL)
         ORDER BY seq LIMIT 100",
    )?;
    let mut rows = statement.query([])?;
    let mut pending = Vec::new();
    while let Some(row) = rows.next()? {
        let conflict: Option<Outcome> = row.get::<_, Option<String>>(1)?.map(|value| decode(&value)).transpose()?;
        let task_id: String = row.get(2)?;
        let conflict = match conflict {
            Some(Outcome::Conflict { fields, current }) => Some(Outcome::Conflict {
                fields,
                current: base_task(connection, &task_id)?.as_ref().map(TaskFields::from).unwrap_or(current),
            }),
            other => other,
        };
        pending.push(Pending { mutation: decode(&row.get::<_, String>(0)?)?, conflict });
    }
    encode(&pending)
}

#[uniffi::export]
impl ProjectStore {
    /// Install a server snapshot only into an empty, disposable pilot store.
    pub fn sync_pilot_link(&self, snapshot: String) -> Result<(), CoreError> {
        let snapshot: Snapshot = decode(&snapshot)?;
        let mut connection = self.connection();
        let path: String =
            connection.query_row("SELECT file FROM pragma_database_list WHERE name='main'", [], |row| row.get(0))?;
        let canonical = std::fs::canonicalize(path)?;
        if !canonical.starts_with("/private/tmp") && !canonical.starts_with("/tmp") {
            return Err(CoreError::invalid("Use a separate disposable store in /tmp for this pilot."));
        }
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if state(&tx)?.is_some() || db::project_count(&tx)? != 0 {
            return Err(CoreError::invalid("Open an empty pilot store before linking. Existing projects are kept."));
        }
        let report = transfer::import_into(&tx, &snapshot.document, ImportMode::Merge)?;
        if report.dropped_board_items != 0 {
            return Err(CoreError::invalid("The server snapshot contains incomplete board data."));
        }
        for (id, number) in snapshot.next_task_numbers {
            tx.execute("UPDATE project SET next_number=MAX(next_number,?2) WHERE id=?1", params![id, number])?;
        }
        tx.execute_batch(
            "CREATE TABLE replica_state (singleton INTEGER PRIMARY KEY CHECK(singleton=1),
                 generation TEXT NOT NULL, cursor INTEGER NOT NULL, writable INTEGER NOT NULL);
             CREATE TABLE replica_base (id TEXT PRIMARY KEY, task TEXT NOT NULL);
             CREATE TABLE replica_outbox (seq INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE,
                 task_id TEXT NOT NULL, mutation TEXT NOT NULL, acknowledged INTEGER, conflict TEXT);
             CREATE TABLE replica_structure_base (scope TEXT PRIMARY KEY, delta TEXT NOT NULL);
             CREATE INDEX replica_task_queue ON replica_outbox(task_id,seq);",
        )?;
        tx.execute(
            "INSERT INTO replica_state VALUES (1, ?1, ?2, 0)",
            params![snapshot.generation.to_string(), snapshot.cursor],
        )?;
        for task in db::all_tasks(&tx)? {
            put_base(&tx, &task)?;
        }
        add_guards(&tx)?;
        tx.pragma_update(None, "user_version", PILOT_SCHEMA_VERSION)?;
        tx.commit()?;
        Ok(())
    }

    /// Submit the starting text from a live editor so that an incoming sync while
    /// the user is typing cannot turn their stale draft into an unconditional edit.
    pub fn sync_pilot_update_draft(&self, draft: TaskItem, original: TaskItem) -> Result<TaskItem, CoreError> {
        let mut connection = self.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let state = linked(&tx)?;
        let current = db::task(&tx, &draft.id)?;
        let mut draft = draft;
        let mut original = original;
        if draft.title == original.title {
            draft.title = current.title.clone();
            original.title = current.title;
        }
        if draft.notes == original.notes {
            draft.notes = current.notes.clone();
            original.notes = current.notes;
        }
        let updated = edit_with_text_base(&tx, state, draft, Some(original))?;
        tx.commit()?;
        Ok(updated)
    }

    pub fn is_sync_pilot(&self) -> Result<bool, CoreError> {
        Ok(state(&self.connection())?.is_some())
    }

    /// A create form can queue initial fields and the creation in the same SQLite commit.
    pub fn sync_pilot_create_task(
        &self,
        lane_id: String,
        at_top: bool,
        fields: TaskFields,
    ) -> Result<TaskItem, CoreError> {
        let mut connection = self.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let title = fields.title.clone();
        let task = create_with_fields(&tx, linked(&tx)?, &lane_id, &title, at_top, Some(fields))?;
        tx.commit()?;
        Ok(task)
    }

    pub fn sync_pilot_state(&self) -> Result<String, CoreError> {
        encode(&state(&self.connection())?)
    }

    pub fn sync_pilot_pending(&self) -> Result<String, CoreError> {
        let connection = self.connection();
        linked(&connection)?;
        read_pending(&connection)
    }

    pub fn sync_pilot_pending_for_push(&self) -> Result<String, CoreError> {
        let mut connection = self.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        linked(&tx)?;
        tx.execute_batch(WORKSPACE_DRAFT)?;
        tx.execute(
            "UPDATE replica_workspace_base SET sealed=1 WHERE EXISTS (
                SELECT 1 FROM replica_outbox WHERE task_id=?1 AND conflict IS NULL
            )",
            [WORKSPACE_SCOPE],
        )?;
        let pending = read_pending(&tx)?;
        tx.commit()?;
        Ok(pending)
    }

    pub fn sync_pilot_pending_count(&self) -> Result<u32, CoreError> {
        let connection = self.connection();
        linked(&connection)?;
        Ok(connection.query_row("SELECT count(*) FROM replica_outbox", [], |row| row.get(0))?)
    }

    /// Keep a conflict draft or acknowledge a receipt. The cursor advances only when applying pull.
    pub fn sync_pilot_receipt(&self, completion: String) -> Result<(), CoreError> {
        let completion: Completion = decode(&completion)?;
        let connection = self.connection();
        linked(&connection)?;
        let id = completion.mutation_id.to_string();
        match completion.receipt.outcome {
            Outcome::Accepted { cursor, .. } | Outcome::Applied { cursor } => {
                connection.execute(
                    "UPDATE replica_outbox SET acknowledged=?2,conflict=NULL WHERE id=?1",
                    params![id, cursor],
                )?;
            }
            outcome => {
                connection.execute(
                    "UPDATE replica_outbox SET conflict=?2 WHERE id=?1 AND acknowledged IS NULL",
                    params![id, encode(&outcome)?],
                )?;
            }
        }
        Ok(())
    }

    pub fn sync_pilot_apply(&self, page: String) -> Result<(), CoreError> {
        let page: Changes = decode(&page)?;
        let mut connection = self.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let state = linked(&tx)?;
        if state.generation != page.generation || page.cursor < state.cursor {
            return Err(CoreError::invalid("The sync dataset changed. Your pending work is still saved."));
        }
        if page.changes.is_empty() && page.cursor == state.cursor {
            let has_receipts: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM replica_outbox WHERE acknowledged<=?1)",
                [state.cursor],
                |row| row.get(0),
            )?;
            if !has_receipts {
                return Ok(());
            }
        }
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS replica_structure_base (scope TEXT PRIMARY KEY, delta TEXT NOT NULL)",
        )?;
        tx.execute_batch(WORKSPACE_DRAFT)?;
        let workspace_base: Option<String> = tx
            .query_row("SELECT snapshot FROM replica_workspace_base WHERE singleton=1", [], |row| row.get(0))
            .optional()?;
        if let (Some(base), Some(first)) = (workspace_base, page.changes.iter().find(|c| c.cursor > state.cursor)) {
            let own = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM replica_outbox WHERE task_id=?1 AND id=?2)",
                params![WORKSPACE_SCOPE, first.mutation_id.to_string()],
                |row| row.get::<_, bool>(0),
            )?;
            if !own {
                retain_recovery_copy(&tx, &state)?;
                writer(&tx, true)?;
                reset_snapshot(&tx, &decode(&base)?)?;
                tx.execute(
                    "UPDATE replica_outbox SET conflict=?2 WHERE task_id=?1",
                    params![WORKSPACE_SCOPE, encode(&Outcome::StaleStructure {
                        message: "Shared workspace changed. Your configuration or import draft was saved in a recovery copy.".into()
                    })?],
                )?;
            }
            tx.execute("DELETE FROM replica_workspace_base", [])?;
        }
        let mut cursor = state.cursor;
        let mut touched = std::collections::HashSet::new();
        writer(&tx, true)?;
        for change in page.changes {
            if change.cursor <= state.cursor {
                continue;
            }
            if cursor.checked_add(1) != Some(change.cursor) {
                return Err(CoreError::invalid("The sync page has a missing change."));
            }
            cursor = change.cursor;
            tx.execute("DELETE FROM replica_outbox WHERE id=?1", [change.mutation_id.to_string()])?;
            match change.delta {
                Delta::Task(delta) => {
                    let task = delta.task;
                    let task_id = task.id.clone();
                    put_base(&tx, &task)?;
                    db::upsert_task(&tx, &task)?;
                    db::sync_next_number(&tx, &task.project_id)?;
                    tx.execute("DELETE FROM task_change WHERE task_id=?1", [&task_id])?;
                    for history in delta.history.into_iter().rev() {
                        if history.task_id != task_id {
                            return Err(CoreError::invalid("Invalid task history."));
                        }
                        db::record_change(&tx, &history)?;
                    }
                    for (rank, id) in delta.lane_order.iter().enumerate() {
                        if let Some(mut canonical) = base_task(&tx, id)? {
                            if canonical.lane_id != task.lane_id {
                                return Err(CoreError::invalid("A task order belongs to a different lane."));
                            }
                            canonical.sort_order = rank as i64 + 1;
                            put_base(&tx, &canonical)?;
                            touched.insert(id.clone());
                        }
                    }
                    touched.insert(task_id);
                }
                Delta::DeleteTask { deleted_task } => {
                    let pending: bool = tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM replica_outbox WHERE task_id=?1)",
                        [&deleted_task],
                        |row| row.get(0),
                    )?;
                    if pending {
                        retain_recovery_copy(&tx, &state)?;
                    }
                    tx.execute("DELETE FROM replica_base WHERE id=?1", [&deleted_task])?;
                    tx.execute("DELETE FROM task WHERE id=?1", [&deleted_task])?;
                    tx.execute(
                        "UPDATE replica_outbox SET conflict=?2 WHERE task_id=?1 AND acknowledged IS NULL",
                        params![deleted_task, encode(&Outcome::Deleted)?],
                    )?;
                }
                Delta::Workspace { workspace } => {
                    if workspace.generation != state.generation || workspace.cursor != cursor {
                        return Err(CoreError::invalid("The workspace update does not match the sync cursor."));
                    }
                    if tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM replica_outbox WHERE task_id<>?1)",
                        [WORKSPACE_SCOPE],
                        |row| row.get::<_, bool>(0),
                    )? {
                        retain_recovery_copy(&tx, &state)?;
                        tx.execute("UPDATE replica_outbox SET conflict=?2, acknowledged=NULL WHERE task_id<>?1",
                            params![WORKSPACE_SCOPE, encode(&Outcome::WorkspaceReplaced {
                                message: "The shared workspace changed. Your pending edits were saved in a recovery copy.".into()
                            })?])?;
                    }
                    reset_snapshot(&tx, &workspace)?;
                    tx.execute("DELETE FROM replica_structure_base", [])?;
                    touched.clear();
                }
                structure => apply_structure_delta(&tx, &structure)?,
            }
        }
        if cursor != page.cursor {
            return Err(CoreError::invalid("The sync page cursor does not match its changes."));
        }
        {
            let mut statement = tx.prepare("DELETE FROM replica_outbox WHERE acknowledged<=?1 RETURNING task_id")?;
            let ids = statement.query_map([cursor], |row| row.get::<_, String>(0))?;
            for id in ids {
                touched.insert(id?);
            }
        }
        for id in touched {
            if id.contains(':') || id == "project-order" {
                project_structure(&tx, &id)?;
            } else {
                materialize(&tx, &id)?;
            }
        }
        tx.execute("UPDATE replica_state SET cursor=?1,writable=0 WHERE singleton=1", [cursor])?;
        tx.commit()?;
        Ok(())
    }

    pub fn sync_pilot_recovery_copy(&self, saved: bool) -> Result<String, CoreError> {
        let connection = self.connection();
        let state = linked(&connection)?;
        if saved {
            connection.execute_batch(
                "CREATE TABLE IF NOT EXISTS replica_recovery (id INTEGER PRIMARY KEY, saved_at INTEGER NOT NULL, document TEXT NOT NULL);"
            )?;
            connection
                .query_row("SELECT document FROM replica_recovery ORDER BY id DESC LIMIT 1", [], |row| row.get(0))
                .optional()?
                .ok_or_else(|| CoreError::invalid("No saved sync recovery copy is available."))
        } else {
            recovery_copy(&connection, &state)
        }
    }

    pub fn sync_pilot_recover(&self, snapshot: String) -> Result<(), CoreError> {
        let snapshot: Snapshot = decode(&snapshot)?;
        let mut connection = self.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let state = linked(&tx)?;
        if state.generation == snapshot.generation {
            return Err(CoreError::invalid("The service has not published a replacement generation."));
        }
        retain_recovery_copy(&tx, &state)?;
        writer(&tx, true)?;
        tx.execute_batch(WORKSPACE_DRAFT)?;
        tx.execute("DELETE FROM replica_workspace_base", [])?;
        reset_snapshot(&tx, &snapshot)?;
        tx.execute_batch(
            "DELETE FROM replica_outbox;
             CREATE TABLE IF NOT EXISTS replica_structure_base (scope TEXT PRIMARY KEY, delta TEXT NOT NULL);
             DELETE FROM replica_structure_base;",
        )?;
        tx.execute(
            "UPDATE replica_state SET generation=?1,cursor=?2,writable=0 WHERE singleton=1",
            params![snapshot.generation.to_string(), snapshot.cursor],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Preserve the rejected actions in a recovery copy before adopting the shared structure.
    pub fn sync_pilot_keep_shared_structure(&self, mutation_id: String) -> Result<(), CoreError> {
        let mut connection = self.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let state = linked(&tx)?;
        let (scope, body): (String, String) = tx
            .query_row(
                "SELECT task_id,mutation FROM replica_outbox WHERE id=?1 AND conflict IS NOT NULL",
                [&mutation_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| CoreError::invalid("This change is no longer waiting for review."))?;
        let mutation: Mutation = decode(&body)?;
        writer(&tx, true)?;
        if scope == WORKSPACE_SCOPE {
            tx.execute_batch(WORKSPACE_DRAFT)?;
            let base: Option<String> = tx
                .query_row("DELETE FROM replica_workspace_base WHERE singleton=1 RETURNING snapshot", [], |row| {
                    row.get(0)
                })
                .optional()?;
            if let Some(base) = base {
                retain_recovery_copy(&tx, &state)?;
                reset_snapshot(&tx, &decode(&base)?)?;
            }
            tx.execute("DELETE FROM replica_outbox WHERE task_id=?1", [&scope])?;
            writer(&tx, false)?;
            tx.commit()?;
            return Ok(());
        }
        retain_recovery_copy(&tx, &state)?;
        tx.execute("DELETE FROM replica_outbox WHERE task_id=?1", [&scope])?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS replica_structure_base (scope TEXT PRIMARY KEY, delta TEXT NOT NULL)",
        )?;
        let latest: Option<String> = tx
            .query_row("SELECT delta FROM replica_structure_base WHERE scope=?1", [&scope], |row| row.get(0))
            .optional()?;
        if let Some(value) = latest {
            write_structure(&tx, &decode(&value)?)?;
        } else {
            match mutation.action {
                TaskAction::Workspace { .. } => return Err(CoreError::invalid("Invalid workspace draft scope.")),
                TaskAction::Move { .. }
                | TaskAction::DeleteTask { .. }
                | TaskAction::Edit { .. }
                | TaskAction::Create { .. } => {
                    if base_task(&tx, &scope)?.is_some() {
                        materialize(&tx, &scope)?;
                    } else {
                        tx.execute("DELETE FROM task WHERE id=?1", [&scope])?;
                    }
                }
                TaskAction::Board { project_id, original, .. } => {
                    let project = project_id.to_string();
                    if db::project_exists(&tx, &project)? {
                        whiteboard::replace_synced_board(&tx, &project, &original)?;
                    }
                }
                TaskAction::Project { original, proposed, .. } => {
                    if let Some(original) = original {
                        restore_project_details(&tx, &original)?;
                    } else {
                        tx.execute("DELETE FROM project WHERE id=?1", [&proposed.id])?;
                    }
                }
                TaskAction::ReorderProjects { original, .. } => db::set_project_order(&tx, &original)?,
                TaskAction::DeleteProject { original, .. } => {
                    let archive: serde_json::Value = decode(&original)?;
                    let project: Project = serde_json::from_value(archive["projects"][0].clone())
                        .map_err(|_| CoreError::invalid("The original project draft could not be read."))?;
                    restore_project_details(&tx, &project)?;
                }
            }
        }
        writer(&tx, false)?;
        tx.commit()?;
        Ok(())
    }

    pub fn sync_pilot_resolve(&self, resolution: String) -> Result<(), CoreError> {
        let resolution: Resolution = decode(&resolution)?;
        let mut connection = self.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let state = linked(&tx)?;
        let id = resolution.mutation_id.to_string();
        let (task_id, action, conflict): (String, String, String) = tx
            .query_row(
                "SELECT task_id, mutation, conflict FROM replica_outbox WHERE id=?1 AND conflict IS NOT NULL",
                [&id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?
            .ok_or_else(|| CoreError::invalid("This sync conflict has already been resolved."))?;
        let mutation: Mutation = decode(&action)?;
        let outcome: Outcome = decode(&conflict)?;
        let shared =
            base_task(&tx, &task_id)?.ok_or_else(|| CoreError::invalid("The shared task is no longer available."))?;
        let base = TaskFields::from(&shared);
        let Outcome::Conflict { .. } = outcome else {
            return Err(CoreError::invalid("This pilot can only resolve task field conflicts."));
        };
        if base != resolution.expected {
            return Err(CoreError::invalid("The shared task changed again. Sync before reviewing this conflict."));
        }
        let TaskAction::Edit { original, proposed, .. } = mutation.action else {
            return Err(CoreError::invalid("This pilot can only resolve task field conflicts."));
        };
        if resolution.use_local || resolution.merged_notes.is_some() {
            let mut next = shared;
            fields_into(&mut next, &original, &proposed);
            if let Some(notes) = resolution.merged_notes {
                next.notes = notes;
            }
            let new = TaskFields::from(&next);
            let task_id_uuid = uuid(&task_id)?;
            let replacement = Mutation {
                id: Uuid::new_v4(),
                generation: state.generation,
                action: TaskAction::Edit { task_id: task_id_uuid, original: base, proposed: new },
            };
            tx.execute(
                "UPDATE replica_outbox SET id=?2,mutation=?3,conflict=NULL WHERE id=?1",
                params![id, replacement.id.to_string(), mutation_body(&replacement)?],
            )?;
        } else {
            tx.execute("DELETE FROM replica_outbox WHERE id=?1", [&id])?;
        }
        writer(&tx, true)?;
        materialize(&tx, &task_id)?;
        writer(&tx, false)?;
        tx.commit()?;
        Ok(())
    }
}

#[cfg(all(test, feature = "sync-server"))]
mod tests {
    use super::*;
    use crate::sync::{Dataset, Seed};

    struct Temp(std::path::PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::path::Path::new("/tmp").join(format!("openboard-replica-{}", Uuid::new_v4()));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn store(&self, name: &str) -> String {
            self.0.join(name).to_str().unwrap().to_string()
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn advance(server: &Dataset, client: &ProjectStore) {
        let current: State = {
            #[derive(Deserialize)]
            struct Position {
                generation: Uuid,
                cursor: i64,
            }
            let position: Position = decode(&client.sync_pilot_state().unwrap()).unwrap();
            State { generation: position.generation, cursor: position.cursor }
        };
        let pull = server.pull(current.generation, current.cursor).unwrap().unwrap();
        client.sync_pilot_apply(encode(&pull).unwrap()).unwrap();
    }

    fn pending(client: &ProjectStore) -> Vec<(Mutation, Option<Outcome>)> {
        #[derive(Deserialize)]
        struct Queued {
            mutation: Mutation,
            conflict: Option<Outcome>,
        }
        decode::<Vec<Queued>>(&client.sync_pilot_pending().unwrap())
            .unwrap()
            .into_iter()
            .map(|row| (row.mutation, row.conflict))
            .collect()
    }

    fn send(server: &Dataset, client: &ProjectStore) {
        for (mutation, conflict) in pending(client) {
            if conflict.is_some() {
                continue;
            }
            let id = mutation.id;
            let receipt = server.push(mutation.clone()).unwrap().unwrap();
            assert!(!receipt.duplicate);
            assert!(server.push(mutation).unwrap().unwrap().duplicate);
            client.sync_pilot_receipt(serde_json::json!({"mutation_id":id,"receipt":receipt}).to_string()).unwrap();
        }
        advance(server, client);
    }

    #[test]
    fn two_sqlite_clients_reopen_offline_then_merge_and_resolve_conflicting_notes() {
        let files = Temp::new();
        let starter = ProjectStore::open(crate::store::IN_MEMORY.into()).unwrap();
        let project = starter.create_project("Filing".into()).unwrap();
        let lane = starter.lanes(project.id.clone()).unwrap()[0].id.clone();
        let api = Dataset::open(files.store("server")).unwrap();
        api.seed(Seed {
            id: Uuid::new_v4(),
            document: starter.export_json().unwrap(),
            next_task_numbers: [(project.id.clone(), 8)].into_iter().collect(),
        })
        .unwrap();
        let a = ProjectStore::open(files.store("a")).unwrap();
        let b = ProjectStore::open(files.store("b")).unwrap();
        for client in [&a, &b] {
            client.sync_pilot_link(encode(&api.snapshot().unwrap()).unwrap()).unwrap();
            assert!(client.connection().execute("DELETE FROM lane", []).is_err());
        }
        let task = a.create_task(lane.clone(), "File VAT".into(), true).unwrap();
        assert_eq!(task.number, 0);
        let other = b
            .sync_pilot_create_task(
                lane,
                true,
                TaskFields {
                    title: "Review receipts".into(),
                    notes: "Keep the first receipt.".into(),
                    kind: crate::TaskKind::Task,
                    priority: crate::Priority::Medium,
                    due_date: Some("2027-01-15".into()),
                },
            )
            .unwrap();
        assert_eq!(b.sync_pilot_pending_count().unwrap(), 1);
        assert_eq!(other.number, 0);
        drop(a);
        let a = ProjectStore::open(files.store("a")).unwrap();
        assert_eq!(a.sync_pilot_pending_count().unwrap(), 1);
        send(&api, &a);
        send(&api, &b);
        advance(&api, &a);
        let task_a = db::task(&a.connection(), &task.id).unwrap();
        let task_b = db::task(&b.connection(), &task.id).unwrap();
        assert_eq!(task_a.number, 8);
        let received = db::task(&a.connection(), &other.id).unwrap();
        assert_eq!(received.number, 9);
        assert_eq!(received.notes, "Keep the first receipt.");
        assert_eq!(received.due_date.as_deref(), Some("2027-01-15"));

        a.update_task(TaskItem { notes: "Send on Friday".into(), ..task_a }).unwrap();
        let unsaved = TaskItem { notes: "Send on Monday".into(), ..task_b.clone() };
        send(&api, &a);
        advance(&api, &b);
        b.sync_pilot_update_draft(unsaved, task_b).unwrap();
        send(&api, &b);
        let queue = pending(&b);
        let (id, shared) = match &queue[0] {
            (mutation, Some(Outcome::Conflict { current, .. })) => (mutation.id, current),
            _ => panic!("competing notes must remain in the outbox"),
        };
        assert_eq!(shared.notes, "Send on Friday");
        assert_eq!(db::task(&b.connection(), &task.id).unwrap().notes, "Send on Monday");
        b.sync_pilot_resolve(
            serde_json::json!({
                "mutation_id":id,"use_local":true,"merged_notes":"Prepare on Friday; send on Monday.","expected":shared
            })
            .to_string(),
        )
        .unwrap();
        send(&api, &b);
        advance(&api, &a);
        let one = db::task(&a.connection(), &task.id).unwrap();
        let two = db::task(&b.connection(), &task.id).unwrap();
        assert_eq!(one.notes, "Prepare on Friday; send on Monday.");
        assert_eq!(one, two);
        assert_eq!(b.sync_pilot_pending_count().unwrap(), 0);
    }

    #[test]
    fn workspace_configuration_and_import_sync_atomically_and_keep_stale_drafts() {
        let files = Temp::new();
        let local = ProjectStore::open(crate::store::IN_MEMORY.into()).unwrap();
        let project = local.create_project("Shared".into()).unwrap();
        let backlog = local.lanes(project.id.clone()).unwrap()[0].clone();
        let original = local.create_task(backlog.id.clone(), "Original".into(), false).unwrap();
        let api = Dataset::open(files.store("server")).unwrap();
        api.seed(Seed {
            id: Uuid::new_v4(),
            document: local.export_json().unwrap(),
            next_task_numbers: [(project.id.clone(), 7)].into_iter().collect(),
        })
        .unwrap();
        let a_path = files.store("a");
        let a = ProjectStore::open(a_path.clone()).unwrap();
        let b = ProjectStore::open(files.store("b")).unwrap();
        for client in [&a, &b] {
            client.sync_pilot_link(encode(&api.snapshot().unwrap()).unwrap()).unwrap();
        }

        let label = a.create_label(project.id.clone(), "Bug".into(), "blue".into()).unwrap();
        let module = a.create_module(project.id.clone(), "Client".into(), "".into()).unwrap();
        let cycle =
            a.create_cycle(project.id.clone(), "January".into(), "2027-01-01".into(), "2027-01-31".into()).unwrap();
        let lane = a.create_lane(project.id.clone(), "Ready".into(), crate::TaskStatus::Todo).unwrap();
        let task = a
            .edit_configured_task(
                TaskItem { module_id: Some(module.id.clone()), cycle_id: Some(cycle.id.clone()), ..original.clone() },
                vec![label.id.clone()],
                Some(lane.id.clone()),
            )
            .unwrap();
        let module_pin = a.pin_item(crate::PinKind::Module, module.id.clone()).unwrap();
        let cycle_pin = a.pin_item(crate::PinKind::Cycle, cycle.id.clone()).unwrap();
        a.move_pin(cycle_pin.id.clone(), 0).unwrap();
        a.set_lane_status(lane.id.clone(), crate::TaskStatus::Done).unwrap();
        assert_eq!(a.sync_pilot_pending_count().unwrap(), 1);
        assert!(b.labels(project.id.clone()).unwrap().is_empty());
        drop(a);
        let a = ProjectStore::open(a_path).unwrap();
        let request = a.sync_pilot_pending_for_push().unwrap();
        assert_eq!(request, a.sync_pilot_pending_for_push().unwrap());
        assert!(a.create_label(project.id.clone(), "Sealed".into(), "blue".into()).is_err());
        send(&api, &a);
        advance(&api, &b);
        let shared = db::task(&b.connection(), &task.id).unwrap();
        assert_eq!(shared.label_ids, std::slice::from_ref(&label.id));
        assert_eq!(shared.module_id.as_ref(), Some(&module.id));
        assert_eq!(shared.cycle_id.as_ref(), Some(&cycle.id));
        assert_eq!(shared.status, crate::TaskStatus::Done);
        assert_eq!(b.pins(project.id.clone()).unwrap()[0].id, cycle_pin.id);
        assert!(b.task_history(task.id.clone()).unwrap().iter().any(|change| change.field == "labels"));

        a.unpin_item(crate::PinKind::Module, module.id.clone()).unwrap();
        a.delete_label(label.id).unwrap();
        a.delete_module(module.id).unwrap();
        a.delete_cycle(cycle.id).unwrap();
        a.delete_lane(lane.id, backlog.id.clone()).unwrap();
        send(&api, &a);
        advance(&api, &b);
        let shared = db::task(&b.connection(), &task.id).unwrap();
        assert!(shared.label_ids.is_empty());
        assert!(shared.module_id.is_none() && shared.cycle_id.is_none());
        assert_eq!(shared.lane_id, backlog.id);
        assert!(b.pins(project.id.clone()).unwrap().iter().all(|pin| pin.id != module_pin.id));

        let imported = ProjectStore::open(crate::store::IN_MEMORY.into()).unwrap();
        let new_project = imported.create_project("Imported".into()).unwrap();
        let new_lane = imported.lanes(new_project.id.clone()).unwrap()[0].clone();
        imported.create_task(new_lane.id.clone(), "Imported task".into(), false).unwrap();
        let document = imported.export_json().unwrap();
        a.import_json(document.clone(), ImportMode::Merge).unwrap();
        assert_eq!(a.projects(false).unwrap().len(), 2);
        b.rename_project(project.id.clone(), "Remote rename".into()).unwrap();
        send(&api, &b);
        advance(&api, &a);
        let rejected = pending(&a);
        assert!(matches!(rejected[0].1, Some(Outcome::StaleStructure { .. })));
        assert!(a.sync_pilot_recovery_copy(true).unwrap().contains("Imported task"));
        assert_eq!(a.projects(false).unwrap().len(), 1);
        a.sync_pilot_keep_shared_structure(rejected[0].0.id.to_string()).unwrap();
        a.import_json(document.clone(), ImportMode::Merge).unwrap();
        send(&api, &a);
        advance(&api, &b);
        assert_eq!(b.projects(false).unwrap().len(), 2);

        a.import_json(document, ImportMode::Replace).unwrap();
        send(&api, &a);
        advance(&api, &b);
        assert_eq!(b.projects(false).unwrap()[0].id, new_project.id);
        assert!(!db::project_exists(&b.connection(), &project.id).unwrap());
        let manifest = api.recovery_checkpoint().unwrap();
        assert!(manifest.retired_projects.contains(&uuid(&project.id).unwrap()));
        assert!(manifest.retired_tasks.contains(&uuid(&original.id).unwrap()));
        let legacy = r#"{
            "format":"openboard", "version":1, "exported_at":1,
            "projects":[{"id":"old-project","name":"Legacy","sort_order":12,"created_at":1}],
            "tasks":[{"id":"old-task","project_id":"old-project","title":"Legacy task","status":"todo",
                      "priority":"normal","sort_order":1,"created_at":1}]
        }"#;
        a.import_json(legacy.into(), ImportMode::Merge).unwrap();
        send(&api, &a);
        advance(&api, &b);
        let legacy_project = b.projects(false).unwrap().into_iter().find(|project| project.name == "Legacy").unwrap();
        let first = b.tasks(legacy_project.id.clone()).unwrap().remove(0);
        assert!(uuid(&first.id).is_ok());
        b.import_json(legacy.into(), ImportMode::Merge).unwrap();
        send(&api, &b);
        advance(&api, &a);
        assert_eq!(a.tasks(legacy_project.id.clone()).unwrap()[0].id, first.id);
        assert!(a.move_task(first.id.clone(), first.lane_id, 0).is_ok());
        send(&api, &a);
        advance(&api, &b);
        let mut draft = db::task(&b.connection(), &first.id).unwrap();
        draft.notes = "Unsent peer notes".into();
        b.update_task(draft).unwrap();
        a.create_label(legacy_project.id.clone(), "Follow up".into(), "blue".into()).unwrap();
        send(&api, &a);
        advance(&api, &b);
        let quarantined = pending(&b);
        assert!(matches!(quarantined[0].1, Some(Outcome::WorkspaceReplaced { .. })));
        assert!(b.sync_pilot_recovery_copy(true).unwrap().contains("Unsent peer notes"));
        b.sync_pilot_keep_shared_structure(quarantined[0].0.id.to_string()).unwrap();
        assert!(db::task(&b.connection(), &first.id).unwrap().notes.is_empty());
    }

    #[test]
    fn syncs_moves_tombstones_project_and_board_then_recovers_without_replaying_old_actions() {
        let files = Temp::new();
        let source = ProjectStore::open(crate::store::IN_MEMORY.into()).unwrap();
        let project = source.create_project("Filing".into()).unwrap();
        let obsolete = source.create_project("Obsolete backup project".into()).unwrap();
        let lanes = source.lanes(project.id.clone()).unwrap();
        let original_task = source.create_task(lanes[0].id.clone(), "Original".into(), false).unwrap();
        let server_path = files.store("server");
        let api = Dataset::open(server_path.clone()).unwrap();
        let generation = api
            .seed(Seed {
                id: Uuid::new_v4(),
                document: source.export_json().unwrap(),
                next_task_numbers: [(project.id.clone(), 2), (obsolete.id.clone(), 1)].into_iter().collect(),
            })
            .unwrap();
        let backup = rusqlite::Connection::open(&server_path).unwrap();
        let restored_path = files.store("restore");
        backup.execute("VACUUM INTO ?1", [&restored_path]).unwrap();
        drop(backup);
        let a = ProjectStore::open(files.store("a")).unwrap();
        let b = ProjectStore::open(files.store("b")).unwrap();
        for peer in [&a, &b] {
            peer.sync_pilot_link(encode(&api.snapshot().unwrap()).unwrap()).unwrap();
        }

        let created = a.create_project("Kitchen".into()).unwrap();
        send(&api, &a);
        advance(&api, &b);
        assert_eq!(db::project(&b.connection(), &created.id).unwrap(), created);
        a.rename_project(created.id.clone(), "Kitchen and dining".into()).unwrap();
        send(&api, &a);
        advance(&api, &b);
        assert_eq!(db::project(&b.connection(), &created.id).unwrap().name, "Kitchen and dining");
        b.set_project_archived(created.id.clone(), true).unwrap();
        a.move_project(created.id.clone(), 0).unwrap();
        send(&api, &a);
        send(&api, &b);
        let pending_archive = pending(&b);
        assert!(matches!(pending_archive[0].1, Some(Outcome::StaleStructure { .. })));
        b.sync_pilot_keep_shared_structure(pending_archive[0].0.id.to_string()).unwrap();
        assert_eq!(b.projects(false).unwrap()[0].id, created.id);
        assert_eq!(
            db::project(&b.connection(), &created.id).unwrap().sort_order,
            db::project(&a.connection(), &created.id).unwrap().sort_order
        );
        b.set_project_archived(created.id.clone(), true).unwrap();
        send(&api, &b);
        assert!(pending(&b).is_empty());
        advance(&api, &a);
        advance(&api, &b);
        assert!(db::project(&b.connection(), &created.id).unwrap().archived);
        a.set_project_archived(created.id.clone(), false).unwrap();
        send(&api, &a);
        advance(&api, &b);
        assert!(!db::project(&b.connection(), &created.id).unwrap().archived);

        a.move_task(original_task.id.clone(), lanes[1].id.clone(), 0).unwrap();
        b.move_task(original_task.id.clone(), lanes[2].id.clone(), 0).unwrap();
        send(&api, &a);
        send(&api, &b);
        let pending_move = pending(&b);
        assert!(matches!(pending_move[0].1, Some(Outcome::StaleStructure { .. })));
        b.sync_pilot_keep_shared_structure(pending_move[0].0.id.to_string()).unwrap();
        assert_eq!(db::task(&b.connection(), &original_task.id).unwrap().lane_id, lanes[1].id);

        let note = |name: &str, x| crate::NewBoardItem {
            ref_name: Some(name.into()),
            kind: crate::BoardItemKind::Note,
            x,
            y: 0,
            width: 180,
            height: 100,
            text: name.into(),
            color: "yellow".into(),
            shape: String::new(),
            points: Vec::new(),
            from: None,
            to: None,
            collapsed: false,
        };
        let arrow = crate::NewBoardItem {
            ref_name: None,
            kind: crate::BoardItemKind::Arrow,
            from: Some("first".into()),
            to: Some("second".into()),
            width: 0,
            height: 0,
            text: String::new(),
            color: "ink".into(),
            ..note("arrow", 0)
        };
        let board = a.add_board_items(created.id.clone(), vec![note("first", 0), note("second", 260), arrow]).unwrap();
        send(&api, &a);
        advance(&api, &b);
        assert_eq!(b.board_items(created.id.clone()).unwrap().len(), 3);
        a.restack_board_item(board[0].id.clone(), board[0].version, 1).unwrap();
        send(&api, &a);
        advance(&api, &b);
        assert_eq!(a.board_items(created.id.clone()).unwrap(), b.board_items(created.id.clone()).unwrap());
        let board = b.board_items(created.id.clone()).unwrap();
        let first = board.iter().find(|item| item.text == "first").unwrap();
        a.remove_board_items(vec![first.id.clone()]).unwrap();
        b.update_board_items(vec![crate::BoardItemChange {
            id: first.id.clone(),
            version: first.version,
            text: Some("Offline note text".into()),
            ..Default::default()
        }])
        .unwrap();
        send(&api, &a);
        send(&api, &b);
        let issue = pending(&b);
        assert!(matches!(issue[0].1, Some(Outcome::StaleStructure { .. })));
        b.sync_pilot_keep_shared_structure(issue[0].0.id.to_string()).unwrap();
        assert_eq!(b.board_items(created.id.clone()).unwrap().len(), 1);
        assert!(b.sync_pilot_recovery_copy(true).unwrap().contains("Offline note text"));
        a.delete_project(created.id.clone()).unwrap();
        send(&api, &a);
        advance(&api, &b);
        assert!(!db::project_exists(&b.connection(), &created.id).unwrap());

        let second = a.create_task(lanes[0].id.clone(), "Later numbered task".into(), false).unwrap();
        send(&api, &a);
        advance(&api, &b);
        a.delete_task(second.id.clone()).unwrap();
        let live_second = db::task(&b.connection(), &second.id).unwrap();
        b.update_task(TaskItem { notes: "A new edit blocks a stale delete".into(), ..live_second }).unwrap();
        send(&api, &b);
        send(&api, &a);
        let stale_delete = pending(&a);
        assert!(matches!(stale_delete[0].1, Some(Outcome::StaleStructure { .. })));
        a.sync_pilot_keep_shared_structure(stale_delete[0].0.id.to_string()).unwrap();
        let retained = db::task(&a.connection(), &second.id).unwrap();
        assert_eq!(retained.notes, "A new edit blocks a stale delete");
        assert!(retained.archived_at.is_none());

        a.delete_task(original_task.id.clone()).unwrap();
        send(&api, &a);
        advance(&api, &b);
        assert!(matches!(db::task(&b.connection(), &original_task.id), Err(CoreError::NotFound { .. })));
        assert!(matches!(
            api.push(Mutation {
                id: Uuid::new_v4(),
                generation,
                action: TaskAction::Create {
                    task_id: uuid(&original_task.id).unwrap(),
                    lane_id: uuid(&lanes[0].id).unwrap(),
                    title: "Stale replay".into(),
                    at_top: false,
                    fields: None,
                },
            })
            .unwrap()
            .unwrap()
            .outcome,
            Outcome::IdentityInUse
        ));

        a.delete_project(obsolete.id.clone()).unwrap();
        send(&api, &a);
        advance(&api, &b);
        let checkpoint = api.recovery_checkpoint().unwrap();
        assert!(checkpoint.retired_projects.contains(&uuid(&obsolete.id).unwrap()));

        assert!(checkpoint.retired_tasks.contains(&uuid(&original_task.id).unwrap()));
        let restored = Dataset::open(restored_path).unwrap();
        let replacement = restored.recover_generation(checkpoint).unwrap();
        assert_ne!(replacement, generation);
        assert!(!restored.snapshot().unwrap().document.contains("Obsolete backup project"));
        let old_task = db::task(&b.connection(), &second.id).unwrap();
        b.update_task(TaskItem { notes: "Preserve this unsent draft".into(), ..old_task }).unwrap();
        assert!(restored.push(pending(&b)[0].0.clone()).unwrap().is_none());
        b.sync_pilot_recover(encode(&restored.snapshot().unwrap()).unwrap()).unwrap();
        assert_eq!(b.sync_pilot_pending_count().unwrap(), 0);
        assert!(b.sync_pilot_recovery_copy(true).unwrap().contains("Preserve this unsent draft"));
        assert!(matches!(db::task(&b.connection(), &original_task.id), Err(CoreError::NotFound { .. })));
        let after = b.create_task(lanes[0].id.clone(), "After restore".into(), false).unwrap();
        send(&restored, &b);
        assert_eq!(db::task(&b.connection(), &after.id).unwrap().number, 3);
    }
}
