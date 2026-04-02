use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Paragraph, Wrap},
    Frame,
};
use tour_core::{Confidence, Mode, Session};

// ── Palette ──────────────────────────────────────────────────────────────────

const GREEN:      Color = Color::Rgb(0, 255, 120);
const GREEN_DIM:  Color = Color::Rgb(0, 180, 80);
const GREEN_MUTE: Color = Color::Rgb(0, 100, 50);
const AMBER:      Color = Color::Rgb(255, 180, 50);
const RED:        Color = Color::Rgb(220, 60, 60);
const WHITE:      Color = Color::Rgb(230, 230, 230);
const GRAY:       Color = Color::Rgb(140, 140, 140);
const DIM:        Color = Color::Rgb(70, 70, 70);
const BG:         Color = Color::Rgb(10, 12, 10);
const BG2:        Color = Color::Rgb(16, 20, 16);

// ── Entry point ──────────────────────────────────────────────────────────────

/// Render the complete TUI frame from the current session state.
/// Called on every tick of the event loop.
pub fn draw(f: &mut Frame, session: &Session) {
    let area = f.area();

    // Background wash
    f.render_widget(Block::default().style(Style::default().bg(BG)), area);

    let stop      = session.current();
    let has_notes = !stop.notes.is_empty();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),                                                         // title bar
            Constraint::Length(2),                                                         // meta bar
            Constraint::Length(1),                                                         // breathing room
            Constraint::Min(6),                                                            // body
            Constraint::Length(if has_notes { stop.notes.len() as u16 + 2 } else { 0 }), // notes
            Constraint::Length(3),                                                         // footer
        ])
        .split(area);

    draw_titlebar(f, session, chunks[0]);
    draw_metabar(f, session, chunks[1]);
    // chunks[2] intentionally blank
    draw_body(f, session, chunks[3]);
    if has_notes {
        draw_notes(f, session, chunks[4]);
    }
    draw_footer(f, session, chunks[5]);
}

// ── Title bar ─────────────────────────────────────────────────────────────────

fn draw_titlebar(f: &mut Frame, session: &Session, area: ratatui::layout::Rect) {
    let stop = session.current();

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(20), Constraint::Length(28)])
        .split(area);

    // Dimmed path segments, bold filename
    let parts: Vec<&str> = stop.file.splitn(99, '/').collect();
    let mut path_spans = vec![Span::raw("  ")];

    for (i, part) in parts.iter().enumerate() {
        if i == parts.len() - 1 {
            path_spans.push(Span::styled(
                part.to_string(),
                Style::default().fg(WHITE).add_modifier(Modifier::BOLD),
            ));
        } else {
            path_spans.push(Span::styled(part.to_string(), Style::default().fg(DIM)));
            path_spans.push(Span::styled("/", Style::default().fg(DIM)));
        }
    }

    let symbol_line = match &stop.symbol {
        Some(sym) => Line::from(vec![
            Span::styled("  fn ", Style::default().fg(GREEN_MUTE)),
            Span::styled(sym.clone(), Style::default().fg(GREEN).add_modifier(Modifier::BOLD)),
            stop.line_hint().map_or(Span::raw(""), |h| {
                Span::styled(format!("  {h}"), Style::default().fg(DIM))
            }),
        ]),
        None => Line::from(Span::styled("  overview", Style::default().fg(DIM))),
    };

    let left = Paragraph::new(Text::from(vec![Line::from(path_spans), symbol_line]))
        .block(
            Block::default()
                .borders(Borders::LEFT | Borders::TOP | Borders::BOTTOM)
                .border_type(BorderType::Plain)
                .border_style(Style::default().fg(GREEN_MUTE))
                .style(Style::default().bg(BG2)),
        );

    f.render_widget(left, cols[0]);

    // Progress bar
    let total   = session.total();
    let current = session.cursor;
    let width: usize = 16;
    let filled  = if total > 1 { (current * width) / (total - 1) } else { width };

    let bar: String = (0..width)
        .map(|i| if i < filled { '█' } else if i == filled { '▓' } else { '░' })
        .collect();

    let right = Paragraph::new(Text::from(vec![
        Line::from(Span::styled(format!(" {bar} "), Style::default().fg(GREEN_DIM))),
        Line::from(Span::styled(
            format!("  stop {}/{}", current + 1, total),
            Style::default().fg(GRAY),
        )),
    ]))
    .alignment(Alignment::Right)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Plain)
            .border_style(Style::default().fg(GREEN_MUTE))
            .style(Style::default().bg(BG2)),
    );

    f.render_widget(right, cols[1]);
}

// ── Meta bar ──────────────────────────────────────────────────────────────────

fn draw_metabar(f: &mut Frame, session: &Session, area: ratatui::layout::Rect) {
    let stop = session.current();
    let meta = &session.spec.meta;

    let (icon, color) = match stop.confidence {
        Confidence::High   => ("● high",   GREEN),
        Confidence::Medium => ("◐ medium", AMBER),
        Confidence::Low    => ("○ low ⚠",  RED),
    };

    let mut spans = vec![
        Span::raw("  "),
        Span::styled(icon, Style::default().fg(color).add_modifier(Modifier::BOLD)),
    ];

    if let Some(reason) = &stop.confidence_reason {
        spans.push(Span::styled("  —  ", Style::default().fg(DIM)));
        spans.push(Span::styled(reason.clone(), Style::default().fg(GRAY)));
    }

    spans.push(Span::styled(
        format!("  issue #{}", meta.issue),
        Style::default().fg(DIM),
    ));

    f.render_widget(
        Paragraph::new(Line::from(spans)).block(
            Block::default()
                .borders(Borders::LEFT | Borders::BOTTOM)
                .border_type(BorderType::Plain)
                .border_style(Style::default().fg(DIM))
                .style(Style::default().bg(BG2)),
        ),
        area,
    );
}

// ── Body ──────────────────────────────────────────────────────────────────────

fn draw_body(f: &mut Frame, session: &Session, area: ratatui::layout::Rect) {
    let stop = session.current();

    let mut lines = vec![
        Line::from(Span::styled("  WHY THIS STOP", Style::default().fg(GREEN_MUTE))),
        Line::raw(""),
    ];

    for para in stop.why.split("\n\n") {
        let t = para.trim();
        if t.is_empty() { continue; }
        lines.push(Line::from(Span::styled(
            format!("  {t}"),
            Style::default().fg(WHITE),
        )));
        lines.push(Line::raw(""));
    }

    f.render_widget(
        Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .borders(Borders::LEFT)
                    .border_type(BorderType::Plain)
                    .border_style(Style::default().fg(DIM))
                    .style(Style::default().bg(BG)),
            ),
        area,
    );
}

// ── Notes ─────────────────────────────────────────────────────────────────────

fn draw_notes(f: &mut Frame, session: &Session, area: ratatui::layout::Rect) {
    let stop  = session.current();
    let mut lines = vec![
        Line::from(Span::styled("  NOTES", Style::default().fg(AMBER))),
        Line::raw(""),
    ];

    for note in &stop.notes {
        lines.push(Line::from(vec![
            Span::styled("  ✎  ", Style::default().fg(AMBER)),
            Span::styled(note.text.clone(), Style::default().fg(WHITE)),
        ]));
    }

    f.render_widget(
        Paragraph::new(Text::from(lines)).block(
            Block::default()
                .borders(Borders::LEFT | Borders::TOP)
                .border_type(BorderType::Plain)
                .border_style(Style::default().fg(DIM))
                .style(Style::default().bg(BG)),
        ),
        area,
    );
}

// ── Footer ────────────────────────────────────────────────────────────────────

fn draw_footer(f: &mut Frame, session: &Session, area: ratatui::layout::Rect) {
    let key = |k: &'static str| Span::styled(
        format!(" {k} "),
        Style::default().fg(BG).bg(GREEN_DIM).add_modifier(Modifier::BOLD),
    );
    let label = |l: &'static str| Span::styled(
        format!(" {l}  "),
        Style::default().fg(GRAY),
    );

    let content = match session.mode {
        Mode::Navigate => {
            let mut spans = vec![
                Span::raw("  "),
                key("n"), label("next"),
                key("p"), label("prev"),
                key("o"), label("open"),
                key("+"), label("note"),
                key("q"), label("quit"),
            ];
            if session.is_last() {
                spans.push(Span::styled(
                    "  ✓ tour complete",
                    Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
                ));
            }
            Line::from(spans)
        }

        Mode::Note => Line::from(vec![
            Span::styled(" NOTE ", Style::default().fg(BG).bg(AMBER).add_modifier(Modifier::BOLD)),
            Span::raw("  "),
            Span::styled(session.input.clone(), Style::default().fg(WHITE)),
            Span::styled("▌", Style::default().fg(AMBER)),
            Span::styled("   enter to save  ·  esc to cancel", Style::default().fg(DIM)),
        ]),

        Mode::Ask => Line::from(vec![
            Span::styled(" ASK ", Style::default().fg(BG).bg(GREEN).add_modifier(Modifier::BOLD)),
            Span::raw("  "),
            Span::styled(session.input.clone(), Style::default().fg(WHITE)),
            Span::styled("▌", Style::default().fg(GREEN)),
            Span::styled("   esc to cancel", Style::default().fg(DIM)),
        ]),
    };

    f.render_widget(
        Paragraph::new(content).block(
            Block::default()
                .borders(Borders::TOP)
                .border_type(BorderType::Plain)
                .border_style(Style::default().fg(GREEN_MUTE))
                .style(Style::default().bg(BG2)),
        ),
        area,
    );
}