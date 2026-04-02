mod input;
mod render;

use std::path::Path;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use tour_core::{Mode, Session};

use input::Action;

// ── Public entry point ────────────────────────────────────────────────────────

/// Set up the terminal, run the event loop, restore on exit.
/// The `repo_root` is passed to `Session::open_in_editor`.
pub fn run(mut session: Session, repo_root: &Path) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend  = CrosstermBackend::new(stdout);
    let mut term = Terminal::new(backend)?;

    let result = event_loop(&mut term, &mut session, repo_root);

    // Always restore — even if the loop errored.
    disable_raw_mode()?;
    execute!(
        term.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
    )?;
    term.show_cursor()?;

    result
}

// ── Event loop ────────────────────────────────────────────────────────────────

fn event_loop(
    term: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    session: &mut Session,
    repo_root: &Path,
) -> Result<()> {
    loop {
        term.draw(|f| render::draw(f, session))?;

        if let Event::Key(key) = event::read()? {
            // Ignore key-release and key-repeat events on Windows.
            if key.kind != KeyEventKind::Press {
                continue;
            }

            let action = input::handle(key, &session.mode);

            match action {
                Action::Quit => break,

                Action::Next => { session.advance(); }
                Action::Prev => { session.retreat(); }

                Action::OpenEditor => {
                    // Temporarily leave the alternate screen so the editor
                    // can take over the full terminal.
                    disable_raw_mode()?;
                    execute!(
                        term.backend_mut(),
                        LeaveAlternateScreen,
                        DisableMouseCapture,
                    )?;

                    // Ignore editor errors — user may have cancelled.
                    let _ = session.open_in_editor(repo_root);

                    enable_raw_mode()?;
                    execute!(
                        term.backend_mut(),
                        EnterAlternateScreen,
                        EnableMouseCapture,
                    )?;
                    term.clear()?;
                }

                Action::EnterNoteMode => { session.mode = Mode::Note; }
                Action::EnterAskMode  => { session.mode = Mode::Ask; }

                Action::PushChar(c) => { session.push_char(c); }
                Action::PopChar     => { session.pop_char(); }

                Action::CommitInput => {
                    match session.mode {
                        Mode::Note => session.commit_note(),
                        Mode::Ask  => {
                            // Phase 5: wire up AI Q&A here.
                            session.cancel_input();
                        }
                        Mode::Navigate => {}
                    }
                }

                Action::CancelInput => { session.cancel_input(); }

                Action::Noop => {}
            }
        }
    }

    Ok(())
}