//! The left pane: commit input at the top, then staged and working-tree
//! changes with right-aligned status badges, like VS Code's Source Control.

use crate::app::{App, Focus, Group};
use crate::ui::{pad_spans, right_align, span_width, theme::Theme};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

pub fn render_header(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    app.hits.changes_header = area;
    let mut spans = vec![
        Span::raw(" "),
        Span::styled(
            if app.changes_open { "▾ " } else { "▸ " },
            Style::default().fg(theme.dim),
        ),
        Span::styled(
            "CHANGES",
            Style::default().fg(theme.dim).add_modifier(Modifier::BOLD),
        ),
    ];
    right_align(
        &mut spans,
        area.width as usize,
        format!("{} ", app.staged.len() + app.changes.len()),
        Style::default().fg(theme.dim),
    );
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    app.list_view_height = area.height as usize;
    app.hits.list = area;
    app.hits.rows.clear();

    if app.items.is_empty() {
        let mut spans = vec![
            Span::raw("  "),
            Span::styled(
                "No changes",
                Style::default()
                    .fg(theme.dim)
                    .add_modifier(Modifier::ITALIC),
            ),
        ];
        pad_spans(&mut spans, area.width as usize, Style::default());
        frame.render_widget(Paragraph::new(Line::from(spans)), area);
        app.list_offset = 0;
        return;
    }

    let width = area.width as usize;
    let mut lines: Vec<Line> = Vec::new();
    let mut row_lines: Vec<(usize, usize)> = Vec::new();
    let mut selected_line = 0usize;
    let mut item_index = 0usize;

    for group in [Group::Staged, Group::Changes] {
        let changes = app.list(group);
        if changes.is_empty() {
            continue;
        }
        lines.push(group_header(group, changes.len(), width, &theme));

        for change in changes {
            let selected = item_index == app.cursor;
            if selected {
                selected_line = lines.len();
            }
            row_lines.push((lines.len(), item_index));
            let hovered = app.hover_item == Some(item_index);
            lines.push(file_row(
                change, group, selected, hovered, width, &theme, app.focus,
            ));
            item_index += 1;
        }
    }

    let height = area.height as usize;
    if height > 0 {
        if selected_line < app.list_offset {
            app.list_offset = selected_line;
        } else if selected_line >= app.list_offset + height {
            app.list_offset = selected_line + 1 - height;
        }
        let max_offset = lines.len().saturating_sub(height);
        app.list_offset = app.list_offset.min(max_offset);
    }

    for (line, item) in row_lines {
        if line < app.list_offset || line >= app.list_offset + height.max(1) {
            continue;
        }
        let y = area.y + (line - app.list_offset) as u16;
        if y < area.y + area.height {
            app.hits.rows.push((
                Rect {
                    x: area.x,
                    y,
                    width: area.width,
                    height: 1,
                },
                item,
            ));
        }
    }

    frame.render_widget(
        Paragraph::new(lines).scroll((clamp_u16(app.list_offset), 0)),
        area,
    );
}

fn group_header(group: Group, count: usize, width: usize, theme: &Theme) -> Line<'static> {
    let mut spans = vec![
        Span::raw("  "),
        Span::styled(
            "▾ ",
            Style::default().fg(theme.dim).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            group.title(),
            Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(
            format!(" {count} "),
            Style::default().fg(theme.text).bg(Color::Rgb(70, 70, 70)),
        ),
    ];
    let actions = match group {
        Group::Staged => "− ",
        Group::Changes => "+   ↶ ",
    };
    right_align(&mut spans, width, actions, Style::default().fg(theme.dim));
    Line::from(spans)
}

fn file_row(
    change: &crate::git::status::Change,
    group: Group,
    selected: bool,
    hovered: bool,
    width: usize,
    theme: &Theme,
    focus: Focus,
) -> Line<'static> {
    let badge = change.badge(group.staged());
    let (name, dir) = split_path(&change.path);

    let mut spans = vec![
        Span::raw("   "),
        Span::styled(name, Style::default().fg(theme.text)),
    ];
    if !dir.is_empty() {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(dir, Style::default().fg(theme.dim)));
    }
    if let Some(original) = &change.orig_path {
        spans.push(Span::styled(
            format!("  ← {original}"),
            Style::default().fg(theme.dim),
        ));
    }

    // Right-align the status letter, as VS Code does.
    let used = span_width(&spans);
    let padding = width.saturating_sub(used + 2);
    spans.push(Span::raw(" ".repeat(padding)));
    spans.push(Span::styled(
        badge.to_string(),
        Style::default()
            .fg(theme.badge(badge))
            .add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::raw(" "));

    let mut line = Line::from(spans);
    if selected {
        let background = if focus == Focus::Changes {
            theme.selection
        } else {
            theme.inactive_selection
        };
        line = line.style(Style::default().bg(background).fg(theme.selection_text));
    } else if hovered {
        line = line.style(Style::default().bg(theme.hover));
    }
    line
}

fn split_path(path: &str) -> (String, String) {
    match path.rsplit_once('/') {
        Some((dir, name)) => (name.to_string(), dir.to_string()),
        None => (path.to_string(), String::new()),
    }
}

fn clamp_u16(value: usize) -> u16 {
    value.min(u16::MAX as usize) as u16
}
