pub mod algorithms;
pub mod cli;
pub mod dataset;
pub mod engine;
pub mod gui;
pub mod models;
pub mod text;
pub mod web;

pub use dataset::{load_records, DatasetSource};
pub use engine::SearchEngine;
pub use models::{
    AlgorithmKind, BnoRecord, MatchReason, SearchHit, SearchOptions, SearchResponse,
};
