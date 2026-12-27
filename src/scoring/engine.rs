use crate::scoring::config::ScoringConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    Pass,
    Warning,
    Critical,
    Info,
    Na,
    NeedsAdmin,
    Skipped,
}

impl Status {
    pub fn kind(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warning => "warning",
            Self::Critical => "critical",
            Self::Info => "info",
            Self::Na => "na",
            Self::NeedsAdmin => "needs_admin",
            Self::Skipped => "skipped",
        }
    }

    pub fn is_measured(self) -> bool {
        matches!(self, Self::Pass | Self::Warning | Self::Critical)
    }

    pub fn contributes_to_coverage(self) -> bool {
        self.is_measured() || self == Self::Info
    }

    fn severity(self) -> u8 {
        match self {
            Self::Pass => 1,
            Self::Warning => 2,
            Self::Critical => 3,
            _ => 0,
        }
    }

    pub fn worse(self, other: Self) -> Self {
        if other.severity() > self.severity() {
            other
        } else {
            self
        }
    }
}

#[derive(Clone, Debug)]
pub struct Indicator {
    pub kind: &'static str,
    pub status: Status,
    pub text: String,
}

impl Indicator {
    pub fn new(kind: &'static str, status: Status, text: impl Into<String>) -> Self {
        Self {
            kind,
            status,
            text: text.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ModuleAssessment {
    pub id: &'static str,
    pub status: Status,
    pub included: bool,
    pub covered: bool,
    pub indicators: Vec<Indicator>,
}

impl ModuleAssessment {
    pub fn from_indicators(id: &'static str, indicators: Vec<Indicator>) -> Self {
        let measured = indicators
            .iter()
            .filter(|indicator| indicator.status.is_measured())
            .map(|indicator| indicator.status);
        let status = measured.reduce(Status::worse).unwrap_or_else(|| {
            if !indicators.is_empty()
                && indicators
                    .iter()
                    .all(|indicator| indicator.status == Status::Info)
            {
                Status::Info
            } else if indicators
                .iter()
                .any(|indicator| indicator.status == Status::NeedsAdmin)
            {
                Status::NeedsAdmin
            } else if indicators
                .iter()
                .any(|indicator| indicator.status == Status::Na)
            {
                Status::Na
            } else if indicators.is_empty() {
                Status::Skipped
            } else {
                Status::Skipped
            }
        });
        let has_unchecked_part = indicators.iter().any(|indicator| {
            matches!(
                indicator.status,
                Status::NeedsAdmin | Status::Na | Status::Skipped
            )
        });
        let covered = status.contributes_to_coverage() && !has_unchecked_part;
        let included = status.is_measured();
        Self {
            id,
            status,
            included,
            covered,
            indicators,
        }
    }

    pub fn unchecked(id: &'static str, status: Status) -> Self {
        Self {
            id,
            status,
            included: false,
            covered: false,
            indicators: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Grade {
    pub score: Option<f64>,
    pub raw_score: Option<f64>,
    pub worst: Option<Status>,
    pub covered_count: usize,
    pub total_count: usize,
    pub scored_count: usize,
    pub critical_count: usize,
    pub capped_by_critical: bool,
}

impl Grade {
    pub fn insufficient(&self) -> bool {
        self.score.is_none()
    }
}

fn factor(status: Status) -> Option<f64> {
    match status {
        Status::Pass => Some(1.0),
        Status::Warning => Some(0.5),
        Status::Critical => Some(0.0),
        _ => None,
    }
}

pub fn grade(modules: &[ModuleAssessment], config: &ScoringConfig) -> Grade {
    let covered_count = modules.iter().filter(|module| module.covered).count();
    let scored: Vec<&ModuleAssessment> = modules
        .iter()
        .filter(|module| module.included && config.weight(module.id) > 0.0)
        .collect();
    let scored_count = scored.len();
    let critical_count = scored
        .iter()
        .filter(|module| module.status == Status::Critical)
        .count();
    let worst = scored
        .iter()
        .map(|module| module.status)
        .reduce(Status::worse);
    let total_weight: f64 = scored.iter().map(|module| config.weight(module.id)).sum();
    let weighted: f64 = scored
        .iter()
        .filter_map(|module| factor(module.status).map(|value| config.weight(module.id) * value))
        .sum();
    let raw_score = (total_weight > 0.0).then(|| config.max_score * weighted / total_weight);
    let mut capped_by_critical = false;
    let score = if scored_count < config.min_scored_modules {
        None
    } else {
        raw_score.map(|raw| {
            let capped = if critical_count > 0 {
                let value = raw.min(config.critical_cap);
                capped_by_critical = raw > config.critical_cap;
                value
            } else {
                raw
            };
            (capped * 10.0).round() / 10.0
        })
    };
    Grade {
        score,
        raw_score,
        worst,
        covered_count,
        total_count: modules.len(),
        scored_count,
        critical_count,
        capped_by_critical,
    }
}
