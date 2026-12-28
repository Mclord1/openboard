//! Versioned protocol shared by the task sync pilot client and service.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{BoardItem, Lane, Pin, Priority, Project, TaskChange, TaskItem, TaskKind};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, uniffi::Record)]
#[serde(deny_unknown_fields)]
pub struct TaskFields {
    pub title: String,
    pub notes: String,
    pub kind: TaskKind,
    pub priority: Priority,
    pub due_date: Option<String>,
}

impl From<&TaskItem> for TaskFields {
    fn from(task: &TaskItem) -> Self {
        Self {
            title: task.title.clone(),
            notes: task.notes.clone(),
            kind: task.kind,
            priority: task.priority,
            due_date: task.due_date.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TaskAction {
    Create {
        task_id: Uuid,
        lane_id: Uuid,
        title: String,
        at_top: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fields: Option<TaskFields>,
    },
    Edit {
        task_id: Uuid,
        original: TaskFields,
        proposed: TaskFields,
    },
    Move {
        task_id: Uuid,
        from: Lane,
        to: Lane,
        source_order: Vec<String>,
        destination_order: Vec<String>,
        index: u32,
    },
    DeleteTask {
        task: Box<TaskItem>,
        history: Vec<TaskChange>,
        pin: Option<Pin>,
    },
    Board {
        project_id: Uuid,
        original: Vec<BoardItem>,
        proposed: Vec<BoardItem>,
    },
    Project {
        original: Option<Project>,
        proposed: Project,
        lanes: Vec<Lane>,
    },
    ReorderProjects {
        original: Vec<String>,
        proposed: Vec<String>,
    },
    Workspace {
        base_cursor: i64,
        document: String,
    },
    DeleteProject {
        project_id: Uuid,
        original: String,
        next_task_number: i64,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    pub id: Uuid,
    pub generation: Uuid,
    pub action: TaskAction,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Outcome {
    Accepted { task: TaskItem, cursor: i64 },
    Conflict { fields: Vec<String>, current: TaskFields },
    Deleted,
    IdentityInUse,
    Applied { cursor: i64 },
    StaleStructure { message: String },
    WorkspaceReplaced { message: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Receipt {
    pub duplicate: bool,
    pub outcome: Outcome,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seed {
    pub id: Uuid,
    pub document: String,
    pub next_task_numbers: BTreeMap<String, i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub generation: Uuid,
    pub cursor: i64,
    pub document: String,
    pub next_task_numbers: BTreeMap<String, i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Change {
    pub cursor: i64,
    pub mutation_id: Uuid,
    pub delta: Delta,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Delta {
    Task(TaskDelta),
    DeleteTask { deleted_task: String },
    Board { board_project: String, items: Vec<BoardItem> },
    Project { project: Project, lanes: Vec<Lane> },
    ReorderProjects { project_order: Vec<String> },
    DeleteProject { deleted_project: String },
    Workspace { workspace: Snapshot },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskDelta {
    pub task: TaskItem,
    pub lane_order: Vec<String>,
    pub history: Vec<TaskChange>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Changes {
    pub generation: Uuid,
    pub cursor: i64,
    pub changes: Vec<Change>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryManifest {
    pub generation: Uuid,
    pub last_confirmed_cursor: i64,
    pub next_task_numbers: BTreeMap<String, i64>,
    pub retired_tasks: Vec<Uuid>,
    pub retired_projects: Vec<Uuid>,
    pub retired_board_items: Vec<Uuid>,
}

#[cfg(feature = "sync-server")]
mod server;
#[cfg(feature = "sync-server")]
pub use server::Dataset;
