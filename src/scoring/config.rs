use std::collections::BTreeMap;

use serde::Deserialize;

const EMBEDDED: &str = include_str!("../../config/scoring.json");

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Thresholds {
    pub pass_min_percent: f64,
    pub warning_min_percent: f64,
}

impl Thresholds {
    /// Ngưỡng biên: đúng mức Pass là Pass, đúng mức Warning là Warning.
    pub fn classify(&self, value: f64) -> crate::scoring::Status {
        if value >= self.pass_min_percent {
            crate::scoring::Status::Pass
        } else if value >= self.warning_min_percent {
            crate::scoring::Status::Warning
        } else {
            crate::scoring::Status::Critical
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ScoringConfig {
    pub battery: Thresholds,
    pub storage_health: Thresholds,
    pub stress_performance: Thresholds,
    pub media_errors_warn_above: u64,
    pub min_scored_modules: usize,
    pub critical_cap: f64,
    pub max_score: f64,
    pub weights: BTreeMap<String, f64>,
}

impl Default for ScoringConfig {
    fn default() -> Self {
        Self {
            battery: Thresholds {
                pass_min_percent: 80.0,
                warning_min_percent: 60.0,
            },
            storage_health: Thresholds {
                pass_min_percent: 80.0,
                warning_min_percent: 50.0,
            },
            stress_performance: Thresholds {
                pass_min_percent: 90.0,
                warning_min_percent: 60.0,
            },
            media_errors_warn_above: 0,
            min_scored_modules: 3,
            critical_cap: 4.0,
            max_score: 10.0,
            weights: [
                ("system", 2.0),
                ("battery", 2.0),
                ("storage", 2.0),
                ("devices", 1.0),
                ("screen", 2.0),
                ("input", 2.0),
                ("av", 1.0),
                ("stress", 1.5),
                ("ports", 1.5),
            ]
            .into_iter()
            .map(|(id, weight)| (id.to_string(), weight))
            .collect(),
        }
    }
}

impl ScoringConfig {
    pub fn embedded() -> Self {
        match serde_json::from_str::<Self>(EMBEDDED) {
            Ok(config) if config.is_valid() => config,
            _ => Self::default(),
        }
    }

    pub fn weight(&self, id: &str) -> f64 {
        self.weights.get(id).copied().unwrap_or(0.0)
    }

    fn is_valid(&self) -> bool {
        let ranges = [
            &self.battery,
            &self.storage_health,
            &self.stress_performance,
        ];
        ranges.iter().all(|range| {
            range.warning_min_percent > 0.0
                && range.pass_min_percent > range.warning_min_percent
                && range.pass_min_percent <= 100.0
        }) && self.min_scored_modules > 0
            && self.critical_cap >= 0.0
            && self.max_score > self.critical_cap
            && self.weights.values().all(|weight| *weight > 0.0)
    }
}
