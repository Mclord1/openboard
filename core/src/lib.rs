uniffi::setup_scaffolding!();

pub mod agent;
pub mod cli;
mod db;
mod error;
mod model;
pub mod previous;
mod replica;
mod search;
mod setup;
mod store;
pub mod sync;
mod transfer;
mod whiteboard;

pub use error::CoreError;
pub use model::{
    Cycle, Lane, Module, NewProject, Pin, PinKind, Priority, Project, TaskChange, TaskItem, TaskKind, TaskLabel,
    TaskStatus, ThemeMode,
};
pub use search::SearchResults;
pub use store::ProjectStore;
pub use transfer::{ImportMode, ImportSummary};
pub use whiteboard::{
    BoardBox, BoardItem, BoardItemChange, BoardItemKind, BoardPoint, BoardTones, BranchTone, CardLook, MapCard,
    MapLink, MapLook, MapParent, MapPlace, NewBoardItem,
};

/// The `openboard` command, for the app's executable when it starts under that name.
#[uniffi::export]
pub fn run_command_line(arguments: Vec<String>) -> i32 {
    cli::run(arguments)
}
