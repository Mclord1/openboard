//! Setting up a project in one step (our fork): several modules or labels at once, and lanes put
//! where they belong. Only agents use it (`agent/setup.rs`), so nothing here is exported to Swift.
//!
//! The app lets two labels share a name, because people pick them from a menu. Agents name things, so
//! here a name must point at one thing: repeats are refused. Every call saves all of it or none.

use rusqlite::{Connection, TransactionBehavior};

use crate::db;
use crate::error::CoreError;
use crate::model::{Lane, Module, TaskLabel, TaskStatus, required_text};
use crate::store::{ProjectStore, default_lane_index, set_lane_status};

/// The colors the app draws for projects and labels (`Theme.swift`). Any other word shows as gray there.
pub(crate) const COLORS: [&str; 10] =
    ["indigo", "blue", "teal", "green", "yellow", "orange", "red", "pink", "purple", "gray"];
/// What the app's own label form starts with.
pub(crate) const DEFAULT_LABEL_COLOR: &str = "blue";

/// Something a project has several of, told apart by name.
pub(crate) trait Named {
    const KIND: &'static str;
    fn name(&self) -> &str;
    fn id(&self) -> &str;
}

macro_rules! named {
    ($type:ty, $kind:literal) => {
        impl Named for $type {
            const KIND: &'static str = $kind;
            fn name(&self) -> &str {
                &self.name
            }
            fn id(&self) -> &str {
                &self.id
            }
        }
    };
}
named!(Module, "module");
named!(TaskLabel, "label");
named!(Lane, "lane");

fn same_name(one: &str, other: &str) -> bool {
    one.trim().to_lowercase() == other.trim().to_lowercase()
}

/// The one thing with this name. Two with the same name (made in the app) are refused, not guessed at.
pub(crate) fn find_named<'a, T: Named>(items: &'a [T], wanted: &str) -> Result<&'a T, CoreError> {
    let kind = T::KIND;
    let mut found = items.iter().filter(|item| same_name(item.name(), wanted));
    match (found.next(), found.next()) {
        (Some(item), None) => Ok(item),
        (Some(_), Some(_)) => Err(CoreError::invalid(format!(
            "More than one {kind} is named '{}'. Rename one in the app first.",
            wanted.trim()
        ))),
        _ => {
            let names: Vec<&str> = items.iter().map(Named::name).collect();
            let known = if names.is_empty() { "none yet".to_string() } else { names.join(", ") };
            Err(CoreError::invalid(format!("No {kind} '{}'. This project has: {known}.", wanted.trim())))
        }
    }
}

/// Finds each named thing once.
fn find_each<T: Named + Clone>(items: &[T], wanted: &[&str]) -> Result<Vec<T>, CoreError> {
    let mut found: Vec<T> = Vec::with_capacity(wanted.len());
    for name in wanted {
        let item = find_named(items, name)?;
        if found.iter().any(|other| other.id() == item.id()) {
            return Err(CoreError::invalid(format!("'{}' is listed twice. Name each {} once.", item.name(), T::KIND)));
        }
        found.push(item.clone());
    }
    Ok(found)
}

/// Refuses names used twice in the project as it would be saved, looking only at the new names.
fn refuse_repeats<T: Named>(after: &[T], new_names: &[String]) -> Result<(), CoreError> {
    match new_names.iter().find(|name| after.iter().filter(|item| same_name(item.name(), name)).count() > 1) {
        Some(name) => Err(CoreError::invalid(format!(
            "The project would have two {}s named '{name}'. Each needs its own name. Nothing was saved.",
            T::KIND
        ))),
        None => Ok(()),
    }
}

/// A color the app can draw, in lowercase.
pub(crate) fn known_color(color: &str) -> Result<String, CoreError> {
    let color = color.trim().to_lowercase();
    if COLORS.contains(&color.as_str()) {
        Ok(color)
    } else {
        Err(CoreError::invalid(format!("'{color}' is not a color here. Use one of: {}.", COLORS.join(", "))))
    }
}

/// The status a word stands for: "doing", "In Progress", "to-do".
pub(crate) fn status_word(text: &str) -> Option<TaskStatus> {
    match text.trim().to_lowercase().replace(['-', '_'], " ").as_str() {
        "backlog" => Some(TaskStatus::Backlog),
        "todo" | "to do" => Some(TaskStatus::Todo),
        "doing" | "in progress" | "started" => Some(TaskStatus::Doing),
        "done" | "complete" | "completed" | "closed" => Some(TaskStatus::Done),
        _ => None,
    }
}

/// A lane called "Done" that means doing would catch every task an agent moves to `done`.
fn refuse_misleading_name(name: &str, status: TaskStatus) -> Result<(), CoreError> {
    match status_word(name) {
        Some(meant) if meant != status => Err(CoreError::invalid(format!(
            "A lane named '{name}' must have the status {}, not {}. Pick another name or status.",
            meant.as_str(),
            status.as_str()
        ))),
        _ => Ok(()),
    }
}

pub(crate) struct NewModule {
    pub name: String,
    pub description: String,
}

pub(crate) struct ModuleChange {
    /// The name it has now.
    pub module: String,
    pub name: Option<String>,
    pub description: Option<String>,
}

pub(crate) struct NewLabel {
    pub name: String,
    pub color: String,
}

pub(crate) struct LabelChange {
    /// The name it has now.
    pub label: String,
    pub name: Option<String>,
    pub color: Option<String>,
}

/// Where a lane goes, next to a lane given by name.
pub(crate) enum LanePlace {
    Before(String),
    After(String),
}

pub(crate) struct LaneChange {
    /// The name it has now.
    pub lane: String,
    pub name: Option<String>,
    pub status: Option<TaskStatus>,
    pub place: Option<LanePlace>,
}

impl ProjectStore {
    /// Runs `work` as one saved step: an error leaves the store as it was.
    fn in_one_step<T>(&self, work: impl FnOnce(&Connection) -> Result<T, CoreError>) -> Result<T, CoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = work(&transaction)?;
        transaction.commit()?;
        Ok(result)
    }

    pub(crate) fn add_modules(&self, project_id: &str, new: Vec<NewModule>) -> Result<Vec<Module>, CoreError> {
        self.in_one_step(|connection| {
            let first = db::next_order(connection, "module", project_id)?;
            let mut added = Vec::with_capacity(new.len());
            for (offset, module) in new.into_iter().enumerate() {
                let module = Module {
                    id: db::new_id(),
                    project_id: project_id.to_string(),
                    name: required_text(&module.name, "Module name")?,
                    description: module.description.trim().to_string(),
                    sort_order: first + offset as i64,
                };
                db::upsert_module(connection, &module)?;
                added.push(module);
            }
            let names: Vec<String> = added.iter().map(|module| module.name.clone()).collect();
            refuse_repeats(&db::modules(connection, Some(project_id))?, &names)?;
            Ok(added)
        })
    }

    pub(crate) fn change_modules(
        &self,
        project_id: &str,
        changes: Vec<ModuleChange>,
    ) -> Result<Vec<Module>, CoreError> {
        self.in_one_step(|connection| {
            let wanted: Vec<&str> = changes.iter().map(|change| change.module.as_str()).collect();
            let mut modules = find_each(&db::modules(connection, Some(project_id))?, &wanted)?;
            let mut new_names = Vec::new();
            for (module, change) in modules.iter_mut().zip(changes) {
                if let Some(name) = change.name {
                    module.name = required_text(&name, "Module name")?;
                    new_names.push(module.name.clone());
                }
                if let Some(description) = change.description {
                    module.description = description.trim().to_string();
                }
                db::upsert_module(connection, module)?;
            }
            refuse_repeats(&db::modules(connection, Some(project_id))?, &new_names)?;
            Ok(modules)
        })
    }

    /// Deletes modules by name. Their tasks stay and leave the module.
    pub(crate) fn remove_modules(&self, project_id: &str, names: &[String]) -> Result<Vec<Module>, CoreError> {
        self.in_one_step(|connection| {
            let wanted: Vec<&str> = names.iter().map(String::as_str).collect();
            let modules = find_each(&db::modules(connection, Some(project_id))?, &wanted)?;
            for module in &modules {
                connection.execute("DELETE FROM module WHERE id = ?1", [&module.id])?;
            }
            Ok(modules)
        })
    }

    pub(crate) fn add_labels(&self, project_id: &str, new: Vec<NewLabel>) -> Result<Vec<TaskLabel>, CoreError> {
        self.in_one_step(|connection| {
            let first = db::next_label_order(connection, project_id)?;
            let mut added = Vec::with_capacity(new.len());
            for (offset, label) in new.into_iter().enumerate() {
                let label = TaskLabel {
                    id: db::new_id(),
                    project_id: project_id.to_string(),
                    name: required_text(&label.name, "Label name")?,
                    color: known_color(&label.color)?,
                    sort_order: first + offset as i64,
                };
                db::upsert_label(connection, &label)?;
                added.push(label);
            }
            let names: Vec<String> = added.iter().map(|label| label.name.clone()).collect();
            refuse_repeats(&db::labels(connection, project_id)?, &names)?;
            Ok(added)
        })
    }

    pub(crate) fn change_labels(
        &self,
        project_id: &str,
        changes: Vec<LabelChange>,
    ) -> Result<Vec<TaskLabel>, CoreError> {
        self.in_one_step(|connection| {
            let wanted: Vec<&str> = changes.iter().map(|change| change.label.as_str()).collect();
            let mut labels = find_each(&db::labels(connection, project_id)?, &wanted)?;
            let mut new_names = Vec::new();
            for (label, change) in labels.iter_mut().zip(changes) {
                if let Some(name) = change.name {
                    label.name = required_text(&name, "Label name")?;
                    new_names.push(label.name.clone());
                }
                if let Some(color) = change.color {
                    label.color = known_color(&color)?;
                }
                db::upsert_label(connection, label)?;
            }
            refuse_repeats(&db::labels(connection, project_id)?, &new_names)?;
            Ok(labels)
        })
    }

    /// Deletes labels by name. Their tasks stay and lose the label.
    pub(crate) fn remove_labels(&self, project_id: &str, names: &[String]) -> Result<Vec<TaskLabel>, CoreError> {
        self.in_one_step(|connection| {
            let wanted: Vec<&str> = names.iter().map(String::as_str).collect();
            let labels = find_each(&db::labels(connection, project_id)?, &wanted)?;
            for label in &labels {
                connection.execute("DELETE FROM label WHERE id = ?1", [&label.id])?;
            }
            Ok(labels)
        })
    }

    /// Adds a lane, where `place` says or where the app would put it. Returns the lanes in board order.
    pub(crate) fn add_lane(
        &self,
        project_id: &str,
        name: &str,
        status: TaskStatus,
        place: Option<LanePlace>,
    ) -> Result<Vec<Lane>, CoreError> {
        let name = required_text(name, "Lane name")?;
        if status == TaskStatus::Backlog {
            return Err(CoreError::invalid("A project has a single backlog. Use todo, doing or done."));
        }
        refuse_misleading_name(&name, status)?;
        self.in_one_step(|connection| {
            let lanes = db::lanes(connection, project_id)?;
            let index = match &place {
                Some(place) => lane_index(&lanes, place)?,
                None => default_lane_index(&lanes, status),
            };
            let lane = Lane { id: db::new_id(), project_id: project_id.to_string(), name, status, sort_order: 0 };
            db::upsert_lane(connection, &lane)?;
            let mut order: Vec<String> = lanes.into_iter().map(|lane| lane.id).collect();
            order.insert(index, lane.id);
            db::set_lane_order(connection, &order)?;
            let lanes = db::lanes(connection, project_id)?;
            refuse_repeats(&lanes, &[lane.name])?;
            Ok(lanes)
        })
    }

    /// Renames a lane, changes what it means (every task in it follows), or moves it. Returns the
    /// lanes in board order.
    pub(crate) fn change_lane(&self, project_id: &str, change: LaneChange) -> Result<Vec<Lane>, CoreError> {
        self.in_one_step(|connection| {
            let before = db::lanes(connection, project_id)?;
            let mut lane = find_named(&before, &change.lane)?.clone();
            let mut new_names = Vec::new();
            if let Some(name) = &change.name {
                lane.name = required_text(name, "Lane name")?;
                new_names.push(lane.name.clone());
                db::upsert_lane(connection, &lane)?;
            }
            if let Some(status) = change.status.filter(|status| *status != lane.status) {
                lane = set_lane_status(connection, lane, status)?;
            }
            if change.name.is_some() || change.status.is_some() {
                refuse_misleading_name(&lane.name, lane.status)?;
            }
            if let Some(place) = &change.place {
                if lane.status == TaskStatus::Backlog {
                    return Err(CoreError::invalid("The backlog always comes first and can't be moved."));
                }
                let (LanePlace::Before(next_to) | LanePlace::After(next_to)) = place;
                if find_named(&before, next_to)?.id == lane.id {
                    return Err(CoreError::invalid("A lane can't be placed next to itself. Name another lane."));
                }
                let others: Vec<Lane> = before.into_iter().filter(|other| other.id != lane.id).collect();
                let index = lane_index(&others, place)?;
                let mut order: Vec<String> = others.into_iter().map(|lane| lane.id).collect();
                order.insert(index, lane.id);
                db::set_lane_order(connection, &order)?;
            }
            let lanes = db::lanes(connection, project_id)?;
            refuse_repeats(&lanes, &new_names)?;
            Ok(lanes)
        })
    }
}

fn lane_index(lanes: &[Lane], place: &LanePlace) -> Result<usize, CoreError> {
    let (LanePlace::Before(name) | LanePlace::After(name)) = place;
    let next_to = find_named(lanes, name)?;
    let index = lanes.iter().position(|lane| lane.id == next_to.id).unwrap_or(lanes.len());
    match place {
        LanePlace::Before(_) if next_to.status == TaskStatus::Backlog => {
            Err(CoreError::invalid("Nothing goes before the backlog. Place the lane after it."))
        }
        LanePlace::Before(_) => Ok(index),
        LanePlace::After(_) => Ok(index + 1),
    }
}
