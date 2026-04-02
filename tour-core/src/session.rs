use std::path::Path;

use crate::error::{Result, TourError};
use crate::spec::{Note, Stop, TourSpec};

// ── Session ──────────────────────────────────────────────────────────────────

/// The live state of an active tour session.
///
/// This struct is pure logic — it knows nothing about terminals, rendering,
/// or key events. The TUI (or any other interface) owns a `Session` and
/// calls its methods in response to user input.
#[derive(Debug)]
pub struct Session {
    pub spec:   TourSpec,
    pub cursor: usize,
    pub mode:   Mode,

    /// Accumulates characters while in `Mode::Note` or `Mode::Ask`.
    pub input:  String,
}

// ── Mode ─────────────────────────────────────────────────────────────────────

/// What the user is currently doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// Normal navigation — arrow keys move between stops.
    Navigate,
    /// User is typing a note for the current stop.
    Note,
    /// User is typing a question (wired up in Phase 5).
    Ask,
}

// ── Core impl ────────────────────────────────────────────────────────────────

impl Session {
    pub fn new(spec: TourSpec) -> Result<Self> {
        if spec.is_empty() {
            return Err(TourError::EmptyTour);
        }
        Ok(Self {
            spec,
            cursor: 0,
            mode:   Mode::Navigate,
            input:  String::new(),
        })
    }

    // ── Accessors ────────────────────────────────────────────────────────────

    /// The stop the user is currently looking at.
    /// Cursor is always in bounds — enforced by `advance` / `retreat`.
    pub fn current(&self) -> &Stop {
        &self.spec.stops[self.cursor]
    }

    pub fn total(&self) -> usize {
        self.spec.len()
    }

    /// Human-readable progress string: `"3 / 7"`.
    pub fn progress(&self) -> String {
        format!("{} / {}", self.cursor + 1, self.total())
    }

    pub fn is_first(&self) -> bool {
        self.cursor == 0
    }

    pub fn is_last(&self) -> bool {
        self.cursor + 1 == self.total()
    }

    // ── Navigation ───────────────────────────────────────────────────────────

    /// Move to the next stop. Returns `true` if the cursor actually moved.
    pub fn advance(&mut self) -> bool {
        if self.is_last() {
            false
        } else {
            self.cursor += 1;
            true
        }
    }

    /// Move to the previous stop. Returns `true` if the cursor actually moved.
    pub fn retreat(&mut self) -> bool {
        if self.is_first() {
            false
        } else {
            self.cursor -= 1;
            true
        }
    }

    /// Jump directly to a stop by index. Returns an error if out of bounds.
    pub fn jump(&mut self, index: usize) -> Result<()> {
        if index >= self.total() {
            return Err(TourError::StopNotFound {
                id: index.to_string(),
            });
        }
        self.cursor = index;
        Ok(())
    }

    // ── Input handling ───────────────────────────────────────────────────────

    pub fn push_char(&mut self, c: char) {
        self.input.push(c);
    }

    pub fn pop_char(&mut self) {
        self.input.pop();
    }

    pub fn cancel_input(&mut self) {
        self.input.clear();
        self.mode = Mode::Navigate;
    }

    // ── Notes ────────────────────────────────────────────────────────────────

    /// Commit the current input buffer as a note on the current stop.
    /// Clears the buffer and returns to `Navigate` mode.
    /// No-ops if the buffer is empty.
    pub fn commit_note(&mut self) {
        let text = self.input.trim().to_string();
        if text.is_empty() {
            self.mode = Mode::Navigate;
            return;
        }
        self.spec.stops[self.cursor].notes.push(Note::new(text));
        self.input.clear();
        self.mode = Mode::Navigate;
    }

    // ── Editor ───────────────────────────────────────────────────────────────

    /// Open the current stop in `$EDITOR` at the relevant line.
    /// Returns `TourError::EditorNotSet` if the env var is missing.
    pub fn open_in_editor(&self, repo_root: &Path) -> Result<()> {
        let editor = std::env::var("EDITOR")
            .map_err(|_| TourError::EditorNotSet)?;

        let stop      = self.current();
        let file_path = repo_root.join(&stop.file);

        let mut cmd = std::process::Command::new(&editor);

        if let Some([start, _]) = stop.lines {
            cmd.arg(format!("+{start}"));
        }

        let status = cmd.arg(&file_path).status()?;

        if !status.success() {
            return Err(TourError::EditorFailed(
                status.code().map_or("unknown exit code".into(), |c| c.to_string()),
            ));
        }

        Ok(())
    }
}