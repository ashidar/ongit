//! Rendering. Every function here is pure with respect to git: it only reads
//! `App` state and writes to the frame.

pub mod changes;
pub mod commit;
pub mod diff;
pub mod overlay;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, Focus};

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(5),
        Constraint::Length(5),
        Constraint::Length(1),
    ])
    .split(area);

    draw_header(frame, rows[0], app);

    let columns =
        Layout::horizontal([Constraint::Percentage(38), Constraint::Min(20)]).split(rows[1]);
    changes::render(frame, columns[0], app);
    diff::render(frame, columns[1], app);

    commit::render(frame, rows[2], app);
    draw_footer(frame, rows[3], app);
    overlay::render(frame, area, app);
}

fn draw_header(frame: &mut Frame, area: ratatui::layout::Rect, app: &App) {
    let branch = &app.status.branch;
    let mut spans = vec![
        Span::styled(
            " inlinegit ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            app.repo
                .root()
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| app.repo.root().display().to_string()),
            Style::default().add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
    ];

    let branch_label = match (&branch.head, &branch.oid) {
        (Some(head), _) => head.clone(),
        (None, Some(oid)) => format!("detached @ {}", short_oid(oid)),
        (None, None) => "unborn".to_string(),
    };
    spans.push(Span::styled(
        format!("⑂ {branch_label}"),
        Style::default().fg(Color::Cyan),
    ));
    if branch.ahead > 0 {
        spans.push(Span::styled(
            format!(" ↑{}", branch.ahead),
            Style::default().fg(Color::Green),
        ));
    }
    if branch.behind > 0 {
        spans.push(Span::styled(
            format!(" ↓{}", branch.behind),
            Style::default().fg(Color::Red),
        ));
    }

    if app.staged.is_empty() && app.changes.is_empty() {
        spans.push(Span::styled(
            "   clean",
            Style::default().fg(Color::DarkGray),
        ));
    } else {
        spans.push(Span::raw("   "));
        spans.push(Span::styled(
            format!("{} staged", app.staged.len()),
            Style::default().fg(if app.staged.is_empty() {
                Color::DarkGray
            } else {
                Color::Green
            }),
        ));
        spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
        spans.push(Span::styled(
            format!("{} changes", app.changes.len()),
            Style::default().fg(if app.changes.is_empty() {
                Color::DarkGray
            } else {
                Color::Yellow
            }),
        ));
    }

    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn draw_footer(frame: &mut Frame, area: ratatui::layout::Rect, app: &App) {
    let line = match &app.toast {
        Some(toast) => Line::from(Span::styled(
            format!(" {} ", toast.text.replace('\n', " ")),
            Style::default().fg(if toast.error {
                Color::Red
            } else {
                Color::Green
            }),
        )),
        None => {
            let hints = if app.editing {
                " enter commit   alt+enter newline   esc stop editing   ctrl+u clear"
            } else if app.focus == Focus::Diff {
                " space stage hunk/lines   v select lines   esc clear   tab list   ? help   q quit"
            } else {
                " space stage   d discard   s stage all   u unstage all   c commit   A amend   ? help   q quit"
            };
            Line::from(Span::styled(hints, Style::default().fg(Color::DarkGray)))
        }
    };
    frame.render_widget(Paragraph::new(line), area);
}

pub(crate) fn border_style(focused: bool) -> Style {
    if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    }
}

pub(crate) fn badge_style(badge: char) -> Style {
    let color = match badge {
        'M' | 'T' => Color::Yellow,
        'A' => Color::Green,
        'D' | 'U' => Color::Red,
        'R' | 'C' => Color::Cyan,
        '?' => Color::DarkGray,
        _ => Color::Reset,
    };
    Style::default().fg(color).add_modifier(Modifier::BOLD)
}

fn short_oid(oid: &str) -> &str {
    oid.get(..7).unwrap_or(oid)
}
