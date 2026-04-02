use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tour_core::Mode;

/// What the event loop should do after handling a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Advance to the next stop.
    Next,
    /// Retreat to the previous stop.
    Prev,
    /// Open current stop in $EDITOR.
    OpenEditor,
    /// Enter note-input mode.
    EnterNoteMode,
    /// Enter ask-input mode (Phase 5).
    EnterAskMode,
    /// Append a character to the input buffer.
    PushChar(char),
    /// Delete the last character from the input buffer.
    PopChar,
    /// Commit the current input buffer (note or question).
    CommitInput,
    /// Cancel input and return to Navigate mode.
    CancelInput,
    /// Quit the session.
    Quit,
    /// Do nothing.
    Noop,
}

/// Translate a raw key event + current mode into an `Action`.
/// No side effects — pure mapping.
pub fn handle(key: KeyEvent, mode: &Mode) -> Action {
    match mode {
        Mode::Navigate => navigate(key),
        Mode::Note     => input(key),
        Mode::Ask      => input(key),
    }
}

fn navigate(key: KeyEvent) -> Action {
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => Action::Quit,

        KeyCode::Char('n') | KeyCode::Right => Action::Next,
        KeyCode::Char('p') | KeyCode::Left  => Action::Prev,

        KeyCode::Char('o') => Action::OpenEditor,

        KeyCode::Char('+') | KeyCode::Char('N') => Action::EnterNoteMode,

        // ctrl-/ reserved for ask (Phase 5)
        KeyCode::Char('/') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            Action::EnterAskMode
        }

        _ => Action::Noop,
    }
}

fn input(key: KeyEvent) -> Action {
    match key.code {
        KeyCode::Enter     => Action::CommitInput,
        KeyCode::Esc       => Action::CancelInput,
        KeyCode::Backspace => Action::PopChar,
        KeyCode::Char(c)   => Action::PushChar(c),
        _                  => Action::Noop,
    }
}