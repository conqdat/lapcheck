//! Chấm điểm Phase 5. Phần tính điểm thuần túy, không đọc phần cứng.

pub mod config;
pub mod engine;
pub mod evaluate;
mod score_auto;
mod score_manual;

pub use config::ScoringConfig;
pub use engine::{Grade, Indicator, ModuleAssessment, Status, grade};

#[cfg(test)]
mod fixtures;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
