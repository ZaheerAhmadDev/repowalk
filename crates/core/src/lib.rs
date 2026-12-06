//! repowalk core — indexing, model, and algorithms. No GUI/CLI deps.
pub mod analysis;
pub mod analyze;
mod cache_lock;
pub mod cognitive;
pub mod complexity;
pub mod export;
pub mod feature;
pub mod flow;
pub mod learn;
pub mod metrics;
pub mod model;
pub mod modules;
pub mod parallel;
pub mod parse_go;
pub mod parse_py;
pub mod parse_rust;
pub mod pipeline;
pub mod refs;
pub mod resolve;
pub mod rules;
pub mod search;
pub mod store;
pub mod syntax;
pub mod tour;
pub mod types;
pub mod walk;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
