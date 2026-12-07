//! Centered overlays: confirmation dialogs, help and the raw git command log.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};

use crate::app::{App, Overlay};

const HELP: &str = "\
inlinegit — keys

  j / k, ↑ / ↓      move selection / diff cursor
  g / G             jump to first / last
  PgUp / PgDn       page up / down
  tab, h / l        switch focus between list and diff
  space             stage / unstage file, hunk or selected lines
  v                 select a line range in the diff (space to apply)
  d                 discard working tree changes (asks first)
  s / u             stage all / unstage all
  c / A             write a commit message / amend HEAD
  enter             commit (while editing)
  alt+enter         newline in the commit message
  r                 refresh status
  L                 git command log
  ?                 this help
  q, Ctrl+C         quit
";

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    if let Some(confirm) = &app.confirm {
        render_confirm(frame, area, confirm.message());
        return;
    }

    let Some(overlay) = app.overlay else {
        return;
    };
    let area = centered(area, 74, 80);
    frame.render_widget(Clear, area);

    let (title, body) = match overlay {
        Overlay::Help => (" Help ", HELP.to_string()),
        Overlay::Log => {
            let entries = app.repo.log_snapshot();
            let body = if entries.is_empty() {
                "No git commands yet.".to_string()
            } else {
                entries.join("\n\n")
            };
            (" Git command log (newest first) ", body)
        }
    };

    let block = Block::bordered()
        .title(Line::from(title))
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let line_count = body.lines().count();
    let max_offset = line_count.saturating_sub(inner.height as usize);
    app.overlay_offset = app.overlay_offset.min(max_offset);

    frame.render_widget(
        Paragraph::new(body)
            .wrap(Wrap { trim: false })
            .scroll((clamp_u16(app.overlay_offset), 0)),
        inner,
    );
}

fn render_confirm(frame: &mut Frame, area: Rect, message: String) {
    let area = centered(area, 60, 28);
    frame.render_widget(Clear, area);

    let block = Block::bordered()
        .title(Line::from(Span::styled(
            " Confirm ",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )))
        .border_style(Style::default().fg(Color::Red));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = message
        .lines()
        .map(|line| Line::from(line.to_string()))
        .collect();
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " y / enter to confirm     n / esc to cancel ",
        Style::default().fg(Color::DarkGray),
    )));

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn centered(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let vertical = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(area);
    let horizontal = Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(vertical[1]);
    horizontal[1]
}

fn clamp_u16(value: usize) -> u16 {
    value.min(u16::MAX as usize) as u16
}
