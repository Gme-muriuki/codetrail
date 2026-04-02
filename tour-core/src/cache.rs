/// Persistence layer for `tour-core`.
///
/// Phase 1: the trait is defined, `NoopCache` is the implementation.
/// Phase 3: `SqliteCache` replaces it — the rest of the codebase is unchanged.

// ── Trait ─────────────────────────────────────────────────────────────────────

/// Everything tour-core needs to persist between runs.
/// Implemented by `NoopCache` (Phase 1) and `SqliteCache` (Phase 3).
pub trait Cache: Send + Sync {
    // Notes are persisted per stop.
    // Phase 1: no-ops. Phase 3: reads/writes SQLite.
}

// ── NoopCache ────────────────────────────────────────────────────────────────

/// Does nothing. Used until Phase 3 wires up SQLite.
#[derive(Debug, Default)]
pub struct NoopCache;

impl Cache for NoopCache {}