//! # tour-core
//!
//! The engine behind `tour`. Pure library crate — no UI, no `main`,
//! no rendering. Every interface (`tour-cli`, `tour-gui`, `tour-lsp`)
//! depends on this crate and nothing else from the workspace.
//!
//! ## Public API
//!
//! Import from the crate root — not from submodules:
//!
//! ```rust,ignore
//! use tour_core::{Session, TourSpec, TourConfig, TourError};
//! ```

mod cache;
mod config;
mod error;
mod session;
mod spec;

// ── Re-exports ────────────────────────────────────────────────────────────────
//
// Everything a downstream crate needs, from one place.
// Internal module layout can change freely without breaking callers.

pub use cache::{Cache, NoopCache};
pub use config::{ApiConfig, Defaults, RepoConfig, TourConfig};
pub use error::{Result, TourError};
pub use session::{Mode, Session};
pub use spec::{Confidence, Meta, Note, Stop, TourSpec};
