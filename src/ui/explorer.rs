//! Explorer view for browsing the working tree.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, Focus};
use crate::ui::{pad_spans, right_align, theme::Theme};

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    app.list_view_height = 0;
    app.hits.explorer_rows.clear();

    let rows = Layout::vertical([
        Constraint::Length(1), // header
        Constraint::Min(1),    // tree
    ])
    .split(area);
    draw_header(frame, rows[0], &theme, app);

    let body = rows[1];
    if body.height == 0 || body.width == 0 {
        app.explorer.set_view_height(0);
        return;
    }

    app.explorer.set_view_height(body.height as usize);

    let height = body.height as usize;
    let width = body.width as usize;
    let start = app.explorer.offset.min(app.explorer.visible.len());
    let end = (start + height).min(app.explorer.visible.len());
    let mut lines = Vec::with_capacity(end.saturating_sub(start));

    for (index, entry) in app.explorer.visible[start..end].iter().enumerate() {
        let index = start + index;
        let selected = app.focus == Focus::Changes && index == app.explorer.selected;
        let hovered = app.hover_explorer == Some(index);

        let icon = if entry.is_dir {
            if app.explorer.is_expanded(&entry.path) {
                "▾"
            } else {
                "▸"
            }
        } else {
            "·"
        };
        let mut spans = vec![
            Span::raw(" ".repeat(2 + entry.depth * 2)),
            Span::styled(format!("{icon} "), Style::default().fg(theme.dim)),
            Span::styled(entry.name.clone(), Style::default().fg(theme.text)),
        ];
        pad_spans(&mut spans, width, Style::default());

        let mut line = Line::from(spans);
        if selected {
            let background = if app.focus == Focus::Changes {
                theme.selection
            } else {
                theme.inactive_selection
            };
            line = line.style(Style::default().bg(background).fg(theme.selection_text));
        } else if hovered {
            line = line.style(Style::default().bg(theme.hover));
        }
        lines.push(line);

        let y = body.y + (index - start) as u16;
        app.hits.explorer_rows.push((
            Rect {
                x: body.x,
                y,
                width: body.width,
                height: 1,
            },
            index,
        ));
    }

    frame.render_widget(
        Paragraph::new(lines).style(Style::default().bg(theme.sidebar_bg)),
        body,
    );
}

fn draw_header(frame: &mut Frame, area: Rect, theme: &Theme, app: &App) {
    let mut spans = vec![
        Span::raw(" "),
        Span::styled(
            "EXPLORER",
            Style::default().fg(theme.dim).add_modifier(Modifier::BOLD),
        ),
    ];
    right_align(
        &mut spans,
        area.width as usize,
        format!("{} ", app.explorer.visible.len()),
        Style::default().fg(theme.dim),
    );
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(theme.sidebar_bg)),
        area,
    );
}
