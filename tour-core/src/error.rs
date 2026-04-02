use thiserror::Error;

#[derive(Debug, Error)]
pub enum TourError {
    // ── Spec ────────────────────────────────────────────────────────────────
    #[error("spec not found: {path}")]
    SpecNotFound { path: String },

    #[error("spec is invalid: {reason}")]
    InvalidSpec { reason: String },

    #[error("tour has no stops")]
    EmptyTour,

    // ── Session ─────────────────────────────────────────────────────────────
    #[error("no active session — run `tour start --issue <N>` first")]
    NoActiveSession,

    #[error("stop not found: {id}")]
    StopNotFound { id: String },

    // ── Editor ──────────────────────────────────────────────────────────────
    #[error("$EDITOR is not set")]
    EditorNotSet,

    #[error("editor exited with error: {0}")]
    EditorFailed(String),

    // ── Cache / persistence ──────────────────────────────────────────────────
    #[error("cache error: {0}")]
    Cache(String),

    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    // ── Config ───────────────────────────────────────────────────────────────
    #[error("config error: {reason}")]
    Config { reason: String },

    // ── IO ───────────────────────────────────────────────────────────────────
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Convenience alias used throughout tour-core.
pub type Result<T> = std::result::Result<T, TourError>;