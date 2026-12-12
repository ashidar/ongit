//! Centered overlays: confirmation dialogs, help and the raw git command log.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};

use crate::app::{App, Confirm, Overlay};
use crate::ui::theme::Theme;

const HELP: &str = "\
og — keys

  j / k, Up / Down   move selection / diff cursor
  g / G              jump to first / last
  PgUp / PgDn        page up / down
  tab                changes → graph → diff → commit message
  space              stage / unstage file, hunk or selected lines
  v                  select a line range in the diff (space to apply)
  t                  toggle inline / side-by-side diff
  w                  toggle line wrapping
  [ / ]              adjust the side-by-side split
  d                  discard working tree changes (asks first)
  D                  discard all working tree changes
  s / u              stage all / unstage all
  c / A              write a commit message / amend HEAD
  enter              open file / resume editing / commit while editing
  ctrl+s             save the active file
  alt+enter          newline in the commit message
  up / down          move between message lines while editing
  f / p / P          fetch / pull / push
  r                  refresh status
  L                  git command log
  ?                  this help
  q, Ctrl+Q          quit (asks to save unsaved files)
  Ctrl+C             force quit

  graph
  j / k              move through commits (shows the commit)
  tab                jump from the graph to the diff / back

  side-by-side diff
  click / drag       select lines on one side
  ctrl+c             copy the selected side (no line numbers)
  enter              edit the selected line in the file editor

  explorer / editor
  j / k              move through the file tree
  enter, space       open the selected file
  shift+arrows       extend the text selection
  ctrl+c             copy the selection (otherwise force quit)
  ctrl+s             save the active file
  esc                leave file editing

mouse
  click ✓ / ▾        commit / commit options (Commit, Amend)
  click ⟳ / ? / ☰    refresh / help / section menu
  click ☰            show / hide Repositories, Changes, Graph
  click activity     switch Explorer / Source Control
  click a folder     expand / collapse it
  click a file       open it in a tab
  click in a file    place the caret and start editing
  drag in a file     select text
  click a tab / ×    switch / close a tab
  click a change     select it and show its diff
  hover a change     reveal stage / discard actions
  click + / − / ↶    stage / unstage / discard that file
  click a commit     show that commit in the diff pane
  click a title      collapse / expand a section
  click Stage Hunk   stage / unstage that hunk
  click + / −        stage / unstage that single line
  click ⋯ hidden     expand collapsed lines around a gap
  click the message  place the cursor in the commit message
  click ✓            commit
  scroll wheel       move through the list / diff
  drag the divider   resize the sidebar
  drag the │         resize the side-by-side split
";

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();

    if let Some(confirm) = &app.confirm {
        let message = confirm.message();
        let height = match confirm {
            Confirm::QuitUnsaved(_) => {
                let lines = message.lines().count() as u16;
                ((lines + 4) * 100 / area.height.max(1)).clamp(28, 60)
            }
            _ => 28,
        };
        render_confirm(frame, area, message, confirm.hint(), height, &theme);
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
        .title(Line::from(Span::styled(
            title,
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )))
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.editor_bg));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let line_count = body.lines().count();
    let max_offset = line_count.saturating_sub(inner.height as usize);
    app.overlay_offset = app.overlay_offset.min(max_offset);

    frame.render_widget(
        Paragraph::new(body)
            .style(Style::default().fg(theme.text))
            .wrap(Wrap { trim: false })
            .scroll((clamp_u16(app.overlay_offset), 0)),
        inner,
    );
}

fn render_confirm(
    frame: &mut Frame,
    area: Rect,
    message: String,
    hint: &str,
    percent_y: u16,
    theme: &Theme,
) {
    let area = centered(area, 60, percent_y);
    frame.render_widget(Clear, area);

    let block = Block::bordered()
        .title(Line::from(Span::styled(
            " Confirm ",
            Style::default()
                .fg(theme.badge_conflict)
                .add_modifier(Modifier::BOLD),
        )))
        .border_style(Style::default().fg(theme.badge_conflict))
        .style(Style::default().bg(theme.editor_bg));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = message
        .lines()
        .map(|line| {
            Line::from(Span::styled(
                line.to_string(),
                Style::default().fg(theme.text),
            ))
        })
        .collect();
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        hint,
        Style::default().fg(theme.dim),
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
