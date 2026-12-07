//! The left pane: staged and working-tree changes, VS Code style.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, Focus, Group};
use crate::ui::{badge_style, border_style};

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let block = Block::bordered()
        .title(Line::from(Span::styled(
            " Source Control ",
            Style::default().add_modifier(Modifier::BOLD),
        )))
        .border_style(border_style(app.focus == Focus::Changes));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    app.list_view_height = inner.height as usize;

    let mut lines: Vec<Line> = Vec::new();
    let mut selected_line = 0usize;
    let mut item_index = 0usize;

    for group in [Group::Staged, Group::Changes] {
        let changes = app.list(group);
        if changes.is_empty() {
            continue;
        }

        lines.push(Line::from(vec![
            Span::styled(
                format!("▾ {}", group.title()),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {}", changes.len()),
                Style::default().fg(Color::DarkGray),
            ),
        ]));

        for change in changes {
            let selected = item_index == app.cursor;
            if selected {
                selected_line = lines.len();
            }

            let badge = change.badge(group.staged());
            let mut spans = vec![
                Span::raw("  "),
                Span::styled(format!("{badge}"), badge_style(badge)),
                Span::raw("   "),
                Span::styled(change.path.clone(), Style::default()),
            ];
            if let Some(orig) = &change.orig_path {
                spans.push(Span::styled(
                    format!("  ← {orig}"),
                    Style::default().fg(Color::DarkGray),
                ));
            }
            if change.kind == crate::git::status::Kind::Unmerged {
                spans.push(Span::styled(
                    format!("  ({})", change.description()),
                    Style::default().fg(Color::Red),
                ));
            }

            let mut line = Line::from(spans);
            if selected {
                line = line.style(Style::default().add_modifier(Modifier::REVERSED));
            }
            lines.push(line);
            item_index += 1;
        }
    }

    if lines.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                " Working tree clean ",
                Style::default().fg(Color::Green),
            ))),
            inner,
        );
        app.list_offset = 0;
        return;
    }

    let height = inner.height as usize;
    if height > 0 {
        if selected_line < app.list_offset {
            app.list_offset = selected_line;
        } else if selected_line >= app.list_offset + height {
            app.list_offset = selected_line + 1 - height;
        }
        let max_offset = lines.len().saturating_sub(height);
        app.list_offset = app.list_offset.min(max_offset);
    }

    frame.render_widget(
        Paragraph::new(lines).scroll((clamp_u16(app.list_offset), 0)),
        inner,
    );
}

fn clamp_u16(value: usize) -> u16 {
    value.min(u16::MAX as usize) as u16
}
