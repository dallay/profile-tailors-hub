mod app;
pub mod config;
mod console;
pub mod events;
pub mod features;
pub mod http;
pub(crate) mod ideas;
mod identity;
pub mod links;
pub mod listeners;
pub mod media;
pub mod models;
pub mod outbox;
pub mod publishing;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;
pub mod workspaces;

pub use app::{configure, create};

mod platform;

pub mod newsletters;
pub(crate) mod workflows;
