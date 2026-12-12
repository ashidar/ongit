//! Read/write file view for tabs opened from the Explorer.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, Focus};
use crate::ui::{right_align, theme::Theme};

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    let Some(index) = app.active_tab else {
        return;
    };
    let Some(file) = app.tabs.get(index).and_then(|tab| tab.file.as_ref()) else {
        return;
    };

    let rows = Layout::vertical([
        Constraint::Length(1), // toolbar
        Constraint::Min(1),    // content
    ])
    .split(area);
    draw_toolbar(frame, rows[0], &theme, file, app);

    let body = rows[1];
    if body.width == 0 || body.height == 0 {
        return;
    }
    app.diff_view_height = body.height as usize;
    app.hits.diff = body;

    let (lines, (cursor_row, cursor_column)) = file.input.layout(body.width as usize);
    let height = body.height as usize;
    let mut offset = file.offset;
    if app.file_editing && app.focus == Focus::Diff {
        if cursor_row < offset {
            offset = cursor_row;
        } else if cursor_row >= offset + height {
            offset = cursor_row + 1 - height;
        }
    }
    let max_offset = lines.len().saturating_sub(height);
    offset = offset.min(max_offset);

    if let Some(tab) = app.tabs.get_mut(index)
        && let Some(file) = tab.file.as_mut()
    {
        file.offset = offset;
    }

    let rendered: Vec<Line> = lines
        .into_iter()
        .skip(offset)
        .take(height)
        .map(|line| Line::from(line.into_iter().collect::<String>()))
        .collect();
    frame.render_widget(
        Paragraph::new(rendered).style(Style::default().fg(theme.text).bg(theme.editor_bg)),
        body,
    );

    if app.file_editing && app.focus == Focus::Diff && app.confirm.is_none() {
        let row = cursor_row.saturating_sub(offset);
        if row < height {
            frame.set_cursor_position(Position::new(
                body.x + cursor_column as u16,
                body.y + row as u16,
            ));
        }
    }
}

fn draw_toolbar(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    file: &crate::app::FileTab,
    app: &App,
) {
    let mut spans = vec![
        Span::raw("  "),
        Span::styled(file.path.clone(), Style::default().fg(theme.text)),
    ];
    if file.dirty {
        spans.push(Span::styled(
            " ●",
            Style::default()
                .fg(theme.badge_modified)
                .add_modifier(Modifier::BOLD),
        ));
    }
    let hints = if app.file_editing {
        "ctrl+s save   esc view mode   "
    } else {
        "enter edit   "
    };
    right_align(
        &mut spans,
        area.width as usize,
        hints,
        Style::default().fg(theme.dim),
    );
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(theme.editor_bg)),
        area,
    );
}
