use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Result, TourError};

// ── TourSpec ─────────────────────────────────────────────────────────────────

/// The complete tour — loaded from a `tour.yaml` or produced by the
/// AI traversal pipeline. Hand-writable and machine-readable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TourSpec {
    pub meta:  Meta,
    pub stops: Vec<Stop>,
}

impl TourSpec {
    /// Load a spec from a YAML file on disk.
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path).map_err(|_| TourError::SpecNotFound {
            path: path.display().to_string(),
        })?;

        serde_yaml::from_str(&content).map_err(|e| TourError::InvalidSpec {
            reason: e.to_string(),
        })
    }

    /// Serialize the spec back to YAML — used by `tour export`.
    pub fn to_yaml(&self) -> Result<String> {
        serde_yaml::to_string(self).map_err(|e| TourError::InvalidSpec {
            reason: e.to_string(),
        })
    }

    pub fn len(&self) -> usize {
        self.stops.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stops.is_empty()
    }

    /// Look up a stop by its id.
    pub fn stop(&self, id: &str) -> Option<&Stop> {
        self.stops.iter().find(|s| s.id == id)
    }
}

// ── Meta ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    pub repo: String,

    /// GitHub issue number this tour was generated for.
    pub issue: u64,

    /// Short human-readable title of the issue, if known.
    #[serde(default)]
    pub issue_title: Option<String>,

    /// ISO-8601 date string. Use `chrono::Utc::now().date_naive().to_string()`.
    pub generated_at: String,

    /// The model that generated this tour. `None` for hand-written tours.
    #[serde(default)]
    pub model: Option<String>,

    /// Approximate generation cost in USD. `None` for hand-written tours.
    #[serde(default)]
    pub cost_usd: Option<f64>,
}

// ── Stop ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stop {
    /// Unique identifier within this tour, e.g. `"stop-1"`.
    pub id: String,

    /// File path relative to the repository root.
    pub file: String,

    /// Specific function, struct, trait, or impl block to focus on.
    /// `None` means the whole file is the stop.
    #[serde(default)]
    pub symbol: Option<String>,

    /// Line range `[start, end]`, 1-indexed, inclusive.
    #[serde(default)]
    pub lines: Option<[u32; 2]>,

    /// Human-readable explanation of why this stop matters for the issue.
    pub why: String,

    /// How confident the AI (or human author) is that this stop is relevant.
    pub confidence: Confidence,

    /// One-line justification for the confidence level.
    #[serde(default)]
    pub confidence_reason: Option<String>,

    /// IDs of stops this one logically leads to.
    /// Linear tours have one link per stop; branching tours can have many.
    #[serde(default)]
    pub links: Vec<String>,

    /// User annotations attached during a session.
    #[serde(default)]
    pub notes: Vec<Note>,
}

impl Stop {
    /// Display label shown in the TUI header:
    /// `"src/elaborate/mod.rs · elaborate_predicates"` or just the file path.
    pub fn label(&self) -> String {
        match &self.symbol {
            Some(sym) => format!("{} · {}", self.file, sym),
            None      => self.file.clone(),
        }
    }

    /// Short line-range hint: `"lines 84–142"` or `None`.
    pub fn line_hint(&self) -> Option<String> {
        self.lines.map(|[start, end]| format!("lines {start}–{end}"))
    }

    /// The file name component only (last path segment).
    pub fn file_name(&self) -> &str {
        self.file
            .rsplit('/')
            .next()
            .unwrap_or(&self.file)
    }
}

// ── Confidence ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    High,
    Medium,
    Low,
}

impl Confidence {
    /// Short label for display in the TUI meta bar.
    pub fn label(&self) -> &'static str {
        match self {
            Confidence::High   => "● high",
            Confidence::Medium => "◐ medium",
            Confidence::Low    => "○ low ⚠",
        }
    }
}

// ── Note ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub text:       String,
    /// RFC-3339 timestamp, e.g. `"2026-03-31T14:00:00Z"`.
    pub created_at: String,
}

impl Note {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text:       text.into(),
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}