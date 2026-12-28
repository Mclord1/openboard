use super::*;
use crate::{CoreError, ImportMode, ProjectStore, db, store, transfer, whiteboard};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};

pub struct Dataset {
    store: std::sync::Arc<ProjectStore>,
}

// ProjectStore owns the SQLite connection and its ordinary domain rules.

fn json_error(error: serde_json::Error) -> CoreError {
    CoreError::Storage { message: error.to_string() }
}

impl Dataset {
    pub fn open(path: String) -> Result<Self, CoreError> {
        let store = ProjectStore::open(path)?;
        store.connection().execute_batch(
            "CREATE TABLE IF NOT EXISTS pilot_dataset (
                 singleton INTEGER PRIMARY KEY CHECK (singleton=1), generation TEXT NOT NULL,
                 seed_id TEXT NOT NULL, seed_input TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS pilot_log (
                 cursor INTEGER PRIMARY KEY AUTOINCREMENT, mutation_id TEXT NOT NULL, task TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS pilot_tombstone (kind TEXT NOT NULL, id TEXT NOT NULL, PRIMARY KEY (kind,id));
             CREATE TABLE IF NOT EXISTS pilot_receipt (
                 mutation_id TEXT PRIMARY KEY, request TEXT NOT NULL, outcome TEXT NOT NULL
             );",
        )?;
        Ok(Self { store })
    }

    pub fn generation(&self) -> Result<Option<Uuid>, CoreError> {
        generation(&self.store.connection())
    }

    pub fn seed(&self, seed: Seed) -> Result<Uuid, CoreError> {
        let mut connection = self.store.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let encoded = format!("{:x}", Sha256::digest(serde_json::to_vec(&seed).map_err(json_error)?));
        if let Some(existing) = generation(&tx)? {
            let matches: bool = tx.query_row(
                "SELECT seed_id=?1 AND seed_input=?2 FROM pilot_dataset WHERE singleton=1",
                params![seed.id.to_string(), encoded],
                |row| row.get(0),
            )?;
            if matches {
                return Ok(existing);
            }
            return Err(CoreError::invalid("The sync dataset is already initialized."));
        }
        if db::project_count(&tx)? != 0 {
            return Err(CoreError::invalid("The server store already contains projects."));
        }
        let report = transfer::import_into(&tx, &seed.document, ImportMode::Merge)?;
        if report.dropped_board_items > 0 {
            return Err(CoreError::invalid("The seed contains incomplete whiteboard links."));
        }
        let imported = next_numbers(&tx)?;
        if seed.next_task_numbers.len() != imported.len()
            || imported
                .iter()
                .any(|(id, floor)| seed.next_task_numbers.get(id).is_none_or(|n| n < floor || *n == i64::MAX))
        {
            return Err(CoreError::invalid("Each seeded project needs its original next task number."));
        }
        for (id, number) in seed.next_task_numbers {
            tx.execute("UPDATE project SET next_number=?2 WHERE id=?1", params![id, number])?;
        }
        let generation = Uuid::new_v4();
        tx.execute(
            "INSERT INTO pilot_dataset (singleton, generation, seed_id, seed_input) VALUES (1, ?1, ?2, ?3)",
            params![generation.to_string(), seed.id.to_string(), encoded],
        )?;
        tx.commit()?;
        Ok(generation)
    }

    /// Export independently of the database backups. Keep the latest successful checkpoint
    /// across restores. If its high-water marks are uncertain, do not reopen writes.
    pub fn recovery_checkpoint(&self) -> Result<RecoveryManifest, CoreError> {
        let mut connection = self.store.connection();
        let tx = connection.transaction()?;
        let generation = generation(&tx)?.ok_or_else(|| CoreError::invalid("The sync dataset has no seed."))?;
        let manifest = RecoveryManifest {
            generation,
            last_confirmed_cursor: cursor(&tx)?,
            next_task_numbers: next_numbers(&tx)?,
            retired_tasks: retired_ids(&tx, "task")?,
            retired_projects: retired_ids(&tx, "project")?,
            retired_board_items: retired_ids(&tx, "board")?,
        };
        tx.commit()?;
        Ok(manifest)
    }

    /// Private startup operation after restoring a backup. Manifest high-water values must come
    /// from the newest surviving checkpoint, never from the older backup being restored.
    pub fn recover_generation(&self, manifest: RecoveryManifest) -> Result<Uuid, CoreError> {
        let mut connection = self.store.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if generation(&tx)? != Some(manifest.generation) || manifest.last_confirmed_cursor < cursor(&tx)? {
            return Err(CoreError::invalid("The recovery manifest does not match the restored dataset."));
        }
        let restored = next_numbers(&tx)?;
        if restored.iter().any(|(id, floor)| {
            !manifest.retired_projects.iter().any(|project| project.to_string() == *id)
                && manifest.next_task_numbers.get(id).is_none_or(|n| n < floor || *n == i64::MAX)
        }) {
            return Err(CoreError::invalid("Recovery needs a trusted next task number for every restored project."));
        }
        for (id, next) in manifest.next_task_numbers {
            tx.execute("UPDATE project SET next_number=?2 WHERE id=?1", params![id, next])?;
        }
        for id in manifest.retired_projects {
            let id = id.to_string();
            // The old backup may still hold items in a project deleted after the backup.
            for task in db::all_tasks(&tx)?.into_iter().filter(|task| task.project_id == id) {
                retire(&tx, "task", &task.id)?;
            }
            for item in whiteboard::items_on_board(&tx, &id)? {
                retire(&tx, "board", &item.id)?;
            }
            retire(&tx, "project", &id)?;
            tx.execute("DELETE FROM project WHERE id=?1", [&id])?;
        }
        for id in manifest.retired_tasks {
            let id = id.to_string();
            retire(&tx, "task", &id)?;
            tx.execute("DELETE FROM task WHERE id=?1", [&id])?;
        }
        for id in manifest.retired_board_items {
            let id = id.to_string();
            retire(&tx, "board", &id)?;
            tx.execute("DELETE FROM board_item WHERE id=?1", [&id])?;
        }
        let replacement = Uuid::new_v4();
        tx.execute("DELETE FROM pilot_receipt", [])?;
        tx.execute("DELETE FROM pilot_log", [])?;
        tx.execute("DELETE FROM sqlite_sequence WHERE name='pilot_log'", [])?;
        tx.execute(
            "UPDATE pilot_dataset SET generation=?1,seed_id='',seed_input='' WHERE singleton=1",
            [replacement.to_string()],
        )?;
        tx.commit()?;
        Ok(replacement)
    }

    pub fn snapshot(&self) -> Result<Snapshot, CoreError> {
        let mut connection = self.store.connection();
        let tx = connection.transaction()?;
        let generation = generation(&tx)?.ok_or_else(|| CoreError::invalid("The sync dataset has no seed."))?;
        let snapshot = Snapshot {
            generation,
            cursor: cursor(&tx)?,
            document: transfer::export(&tx)?,
            next_task_numbers: next_numbers(&tx)?,
        };
        tx.commit()?;
        Ok(snapshot)
    }

    pub fn pull(&self, requested: Uuid, after: i64) -> Result<Option<Changes>, CoreError> {
        let mut connection = self.store.connection();
        let tx = connection.transaction()?;
        if generation(&tx)? != Some(requested) || after < 0 || after > cursor(&tx)? {
            return Ok(None);
        }
        let mut query =
            tx.prepare("SELECT cursor, mutation_id, task FROM pilot_log WHERE cursor > ?1 ORDER BY cursor LIMIT 25")?;
        let mut rows = query.query([after])?;
        let mut changes = Vec::new();
        let mut bytes = 0;
        while let Some(row) = rows.next()? {
            let body: String = row.get(2)?;
            if !changes.is_empty() && bytes + body.len() > 16 * 1024 * 1024 {
                break;
            }
            bytes += body.len();
            changes.push(Change {
                cursor: row.get(0)?,
                mutation_id: parse_uuid(row.get(1)?)?,
                delta: serde_json::from_str(&body).map_err(json_error)?,
            });
        }
        Ok(Some(Changes { generation: requested, cursor: changes.last().map_or(after, |row| row.cursor), changes }))
    }

    pub fn push(&self, mutation: Mutation) -> Result<Option<Receipt>, CoreError> {
        let mut connection = self.store.connection();
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if generation(&tx)? != Some(mutation.generation) {
            return Ok(None);
        }
        let id = mutation.id.to_string();
        let request = format!("{:x}", Sha256::digest(serde_json::to_vec(&mutation).map_err(json_error)?));
        let existing: Option<(String, String)> = tx
            .query_row("SELECT request, outcome FROM pilot_receipt WHERE mutation_id=?1", [&id], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()?;
        if let Some((saved, outcome)) = existing {
            if saved != request {
                return Err(CoreError::invalid("The mutation ID was already used for a different action."));
            }
            return Ok(Some(Receipt { duplicate: true, outcome: serde_json::from_str(&outcome).map_err(json_error)? }));
        }
        let outcome = match mutation.action {
            TaskAction::Create { task_id, lane_id, title, at_top, fields } => {
                if existing_task(&tx, &task_id.to_string())?.is_some() || retired(&tx, "task", &task_id.to_string())? {
                    Outcome::IdentityInUse
                } else {
                    let mut task =
                        store::create_task_in(&tx, task_id.to_string(), &lane_id.to_string(), &title, at_top)?;
                    if let Some(fields) = fields {
                        if fields.title != task.title {
                            return Err(CoreError::invalid("The create title does not match its initial fields."));
                        }
                        task = store::update_task_in(
                            &tx,
                            TaskItem {
                                notes: fields.notes,
                                kind: fields.kind,
                                priority: fields.priority,
                                due_date: fields.due_date,
                                ..task
                            },
                        )?;
                    }
                    accepted(&tx, task, &id, true)?
                }
            }
            TaskAction::Edit { task_id, original, proposed } => match existing_task(&tx, &task_id.to_string())? {
                None => Outcome::Deleted,
                Some(current) => edit(&tx, current, original, proposed, &id)?,
            },
            TaskAction::Move { task_id, from, to, source_order, destination_order, index } => {
                let task_id = task_id.to_string();
                if existing_task(&tx, &task_id)?.is_none_or(|task| task.lane_id != from.id)
                    || db::lane(&tx, &from.id).ok().as_ref() != Some(&from)
                    || db::lane(&tx, &to.id).ok().as_ref() != Some(&to)
                    || db::task_ids_in_lane(&tx, &from.id)? != source_order
                    || db::task_ids_in_lane(&tx, &to.id)? != destination_order
                {
                    stale("The task or its lane order changed. Review before moving it again.")
                } else {
                    accepted(&tx, store::move_task(&tx, &task_id, &to.id, index)?, &id, true)?
                }
            }
            TaskAction::DeleteTask { task, history, pin } => {
                let target = task.id.clone();
                match existing_task(&tx, &target)? {
                    None => Outcome::Applied { cursor: cursor(&tx)? },
                    Some(current)
                        if current == *task
                            && db::task_changes(&tx, Some(&target))? == history
                            && db::pin_for_item(&tx, crate::PinKind::Task, &target)? == pin =>
                    {
                        retire(&tx, "task", &target)?;
                        store::delete_task_in(&tx, &target)?;
                        record_delta(&tx, &id, Delta::DeleteTask { deleted_task: target })?
                    }
                    _ => stale("The task or its history changed. Review before deleting it again."),
                }
            }
            TaskAction::Board { project_id, original, proposed } => {
                let project = project_id.to_string();
                if !db::project_exists(&tx, &project)? || whiteboard::items_on_board(&tx, &project)? != original {
                    stale("This whiteboard changed. The local board draft is still saved.")
                } else {
                    for item in &proposed {
                        if retired(&tx, "board", &item.id)? {
                            return Err(CoreError::invalid(
                                "A removed board item cannot be recreated with its old reference.",
                            ));
                        }
                    }
                    let after: std::collections::HashSet<_> = proposed.iter().map(|row| row.id.as_str()).collect();
                    for removed in original.iter().filter(|row| !after.contains(row.id.as_str())) {
                        retire(&tx, "board", &removed.id)?;
                    }
                    whiteboard::replace_synced_board(&tx, &project, &proposed)?;
                    record_delta(&tx, &id, Delta::Board { board_project: project, items: proposed })?
                }
            }
            TaskAction::Project { original, proposed, lanes } => {
                let current = project_if_exists(&tx, &proposed.id)?;
                if current != original
                    || retired(&tx, "project", &proposed.id)?
                    || db::key_is_taken(&tx, &proposed.key, &proposed.id)?
                {
                    stale("This project changed. The local project draft is still saved.")
                } else {
                    store::apply_synced_project(&tx, &proposed, &lanes, current.as_ref())?;
                    record_delta(&tx, &id, Delta::Project { project: proposed, lanes })?
                }
            }
            TaskAction::ReorderProjects { original, proposed } => {
                let current: Vec<_> = db::projects(&tx, true)?.into_iter().map(|p| p.id).collect();
                if current != original {
                    stale("Project order changed. Review before moving projects again.")
                } else if !same_members(&original, &proposed) {
                    return Err(CoreError::invalid("Project order must contain each existing project once."));
                } else {
                    db::set_project_order(&tx, &proposed)?;
                    record_delta(&tx, &id, Delta::ReorderProjects { project_order: proposed })?
                }
            }
            TaskAction::Workspace { base_cursor, document } => {
                if cursor(&tx)? != base_cursor {
                    stale("Shared workspace changed. Review your saved configuration or import draft.")
                } else {
                    apply_workspace(&tx, &document)?;
                    let workspace = Snapshot {
                        generation: mutation.generation,
                        cursor: base_cursor
                            .checked_add(1)
                            .ok_or_else(|| CoreError::invalid("Sync cursor exhausted."))?,
                        document: transfer::stable_workspace(&tx)?,
                        next_task_numbers: db::project_counters(&tx)?,
                    };
                    record_delta(&tx, &id, Delta::Workspace { workspace })?
                }
            }
            TaskAction::DeleteProject { project_id, original, next_task_number } => {
                let project = project_id.to_string();
                if !db::project_exists(&tx, &project)? {
                    Outcome::Applied { cursor: cursor(&tx)? }
                } else if transfer::stable_project(&tx, &project)? != original
                    || db::project_next_number(&tx, &project)? != next_task_number
                {
                    stale("This project or one of its records changed. Review before deleting it again.")
                } else {
                    for task in db::all_tasks(&tx)?.into_iter().filter(|task| task.project_id == project) {
                        retire(&tx, "task", &task.id)?;
                    }
                    for item in whiteboard::items_on_board(&tx, &project)? {
                        retire(&tx, "board", &item.id)?;
                    }
                    retire(&tx, "project", &project)?;
                    tx.execute("DELETE FROM project WHERE id=?1", [&project])?;
                    record_delta(&tx, &id, Delta::DeleteProject { deleted_project: project })?
                }
            }
        };
        let saved = serde_json::to_string(&outcome).map_err(json_error)?;
        tx.execute(
            "INSERT INTO pilot_receipt (mutation_id, request, outcome) VALUES (?1, ?2, ?3)",
            params![id, request, saved],
        )?;
        tx.commit()?;
        Ok(Some(Receipt { duplicate: false, outcome }))
    }
}

fn apply_workspace(connection: &rusqlite::Connection, document: &str) -> Result<(), CoreError> {
    let before = transfer::workspace_identities(connection)?;
    transfer::import_linked(connection, document, ImportMode::Replace)?;
    let after = transfer::workspace_identities(connection)?;
    for (kind, ids) in &after {
        for id in ids {
            if retired(connection, kind, id)? {
                return Err(CoreError::invalid(
                    "The workspace contains a previously deleted record. Remove it from the import.",
                ));
            }
        }
    }
    for (kind, ids) in before {
        for id in ids.difference(&after[&kind]) {
            retire(connection, kind, id)?;
        }
    }
    Ok(())
}

fn stale(message: &str) -> Outcome {
    Outcome::StaleStructure { message: message.into() }
}

fn record_delta(connection: &rusqlite::Connection, id: &str, delta: Delta) -> Result<Outcome, CoreError> {
    let body = serde_json::to_string(&delta).map_err(json_error)?;
    connection.execute("INSERT INTO pilot_log (mutation_id, task) VALUES (?1, ?2)", params![id, body])?;
    Ok(Outcome::Applied { cursor: connection.last_insert_rowid() })
}

fn retired_ids(connection: &rusqlite::Connection, kind: &str) -> Result<Vec<Uuid>, CoreError> {
    let mut query = connection.prepare("SELECT id FROM pilot_tombstone WHERE kind=?1 ORDER BY id")?;
    let values = query.query_map([kind], |row| row.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
    values.into_iter().map(parse_uuid).collect()
}

fn retired(connection: &rusqlite::Connection, kind: &str, id: &str) -> Result<bool, CoreError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM pilot_tombstone WHERE kind=?1 AND id=?2)",
        params![kind, id],
        |row| row.get(0),
    )?)
}

fn retire(connection: &rusqlite::Connection, kind: &str, id: &str) -> Result<(), CoreError> {
    connection.execute("INSERT OR IGNORE INTO pilot_tombstone (kind,id) VALUES (?1,?2)", params![kind, id])?;
    Ok(())
}

fn project_if_exists(connection: &rusqlite::Connection, id: &str) -> Result<Option<Project>, CoreError> {
    match db::project(connection, id) {
        Ok(project) => Ok(Some(project)),
        Err(CoreError::NotFound { .. }) => Ok(None),
        Err(error) => Err(error),
    }
}

fn same_members(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().collect::<std::collections::HashSet<_>>() == b.iter().collect()
}

fn generation(connection: &rusqlite::Connection) -> Result<Option<Uuid>, CoreError> {
    let value = connection
        .query_row("SELECT generation FROM pilot_dataset WHERE singleton=1", [], |row| row.get(0))
        .optional()?;
    value.map(parse_uuid).transpose()
}

fn parse_uuid(value: String) -> Result<Uuid, CoreError> {
    Uuid::parse_str(&value).map_err(|_| CoreError::Storage { message: "The stored sync identifier is invalid.".into() })
}

fn next_numbers(connection: &rusqlite::Connection) -> Result<BTreeMap<String, i64>, CoreError> {
    db::project_counters(connection)
}

fn cursor(connection: &rusqlite::Connection) -> Result<i64, CoreError> {
    Ok(connection.query_row("SELECT COALESCE(max(cursor), 0) FROM pilot_log", [], |row| row.get(0))?)
}

fn existing_task(connection: &rusqlite::Connection, id: &str) -> Result<Option<TaskItem>, CoreError> {
    match db::task(connection, id) {
        Ok(task) => Ok(Some(task)),
        Err(CoreError::NotFound { .. }) => Ok(None),
        Err(error) => Err(error),
    }
}

fn accepted(
    connection: &rusqlite::Connection,
    task: TaskItem,
    id: &str,
    reordered: bool,
) -> Result<Outcome, CoreError> {
    let lane_order = if reordered { db::task_ids_in_lane(connection, &task.lane_id)? } else { Vec::new() };
    let history = db::task_changes(connection, Some(&task.id))?;
    let delta = TaskDelta { task: task.clone(), lane_order, history };
    let body = serde_json::to_string(&delta).map_err(json_error)?;
    connection.execute("INSERT INTO pilot_log (mutation_id, task) VALUES (?1, ?2)", params![id, body])?;
    Ok(Outcome::Accepted { task, cursor: connection.last_insert_rowid() })
}

fn edit(
    connection: &rusqlite::Connection,
    mut task: TaskItem,
    original: TaskFields,
    proposed: TaskFields,
    id: &str,
) -> Result<Outcome, CoreError> {
    let current = TaskFields::from(&task);
    let mut conflicts = Vec::new();
    task.title = merge_field("title", &original.title, proposed.title, &current.title, &mut conflicts);
    task.notes = merge_field("notes", &original.notes, proposed.notes, &current.notes, &mut conflicts);
    task.kind = merge_field("kind", &original.kind, proposed.kind, &current.kind, &mut conflicts);
    task.priority = merge_field("priority", &original.priority, proposed.priority, &current.priority, &mut conflicts);
    task.due_date = merge_field("due_date", &original.due_date, proposed.due_date, &current.due_date, &mut conflicts);
    if !conflicts.is_empty() {
        return Ok(Outcome::Conflict { fields: conflicts, current });
    }
    if TaskFields::from(&task) == current {
        return Ok(Outcome::Accepted { task, cursor: cursor(connection)? });
    }
    accepted(connection, store::update_task_in(connection, task)?, id, false)
}

fn merge_field<T: PartialEq + Clone>(
    name: &str,
    original: &T,
    proposed: T,
    current: &T,
    conflicts: &mut Vec<String>,
) -> T {
    if current == original {
        return proposed;
    }
    if &proposed != original && &proposed != current {
        conflicts.push(name.into());
    }
    current.clone()
}
