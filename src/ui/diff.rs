//! The right pane: a flat diff editor with a toolbar, hunk headers carrying
//! stage actions, and VS Code's added/removed line backgrounds.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};
use unicode_width::UnicodeWidthStr;

use crate::app::{App, DiffRow, Focus};
use crate::git::diff::{DiffLine, FileDiff, Hunk, LineKind};
use crate::ui::theme::Theme;
use crate::ui::{pad_spans, right_align};

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    let rows = Layout::vertical([
        Constraint::Length(1), // toolbar
        Constraint::Length(1), // divider
        Constraint::Min(1),    // diff
    ])
    .split(area);

    draw_toolbar(frame, rows[0], app, &theme);
    frame.render_widget(
        Block::default().style(Style::default().bg(theme.panel_border)),
        rows[1],
    );

    let content = rows[2];
    app.diff_view_height = content.height as usize;
    app.hits.diff = content;
    app.hits.hunks.clear();
    app.hits.hunk_actions.clear();

    if let Some(error) = &app.diff_error {
        frame.render_widget(
            Paragraph::new(error.clone())
                .style(Style::default().fg(theme.removed_fg).bg(theme.editor_bg))
                .wrap(Wrap { trim: false }),
            content,
        );
        return;
    }

    let Some(diff) = &app.diff else {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "  Select a file to see its diff",
                Style::default().fg(theme.dim).bg(theme.editor_bg),
            )),
            content,
        );
        return;
    };

    if diff.binary {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "  Binary file — no textual diff",
                Style::default().fg(theme.dim).bg(theme.editor_bg),
            )),
            content,
        );
        return;
    }

    if app.diff_rows.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "  No textual changes",
                Style::default().fg(theme.dim).bg(theme.editor_bg),
            )),
            content,
        );
        return;
    }

    let width = content.width as usize;
    let number_width = number_width(diff);
    let selection = app.diff_selection_range();
    let cursor_focused = app.focus == Focus::Diff;
    let action = if app
        .current()
        .map(|(group, _)| group.staged())
        .unwrap_or(false)
    {
        "Unstage Hunk"
    } else {
        "Stage Hunk"
    };

    let action_width = UnicodeWidthStr::width(action) + 1;
    let mut hunk_lines: Vec<(usize, usize)> = Vec::new();
    let mut lines = Vec::with_capacity(app.diff_rows.len());
    for (index, row) in app.diff_rows.iter().enumerate() {
        if let DiffRow::Hunk(hunk) = *row {
            hunk_lines.push((index, hunk));
        }
        let mut line = match *row {
            DiffRow::Mode => {
                let mut spans = vec![Span::styled(
                    format!("  {}", diff.mode_change.clone().unwrap_or_default()),
                    Style::default().fg(theme.dim),
                )];
                pad_spans(&mut spans, width, Style::default());
                Line::from(spans)
            }
            DiffRow::Hunk(hunk) => hunk_line(&diff.hunks[hunk], width, action, &theme),
            DiffRow::Line { hunk, line } => {
                diff_line(&diff.hunks[hunk].lines[line], width, number_width, &theme)
            }
        };

        if let Some((start, end)) = selection
            && index >= start
            && index <= end
        {
            line = line.style(Style::default().bg(theme.selection));
        }
        if cursor_focused && index == app.diff_cursor {
            line = line.style(
                Style::default()
                    .bg(theme.selection)
                    .add_modifier(Modifier::BOLD),
            );
        }
        lines.push(line);
    }

    let height = content.height as usize;
    if height > 0 {
        if cursor_focused {
            if app.diff_cursor < app.diff_offset {
                app.diff_offset = app.diff_cursor;
            } else if app.diff_cursor >= app.diff_offset + height {
                app.diff_offset = app.diff_cursor + 1 - height;
            }
        }
        let max_offset = lines.len().saturating_sub(height);
        app.diff_offset = app.diff_offset.min(max_offset);

        for (line, hunk) in hunk_lines {
            if line < app.diff_offset || line >= app.diff_offset + height {
                continue;
            }
            let y = content.y + (line - app.diff_offset) as u16;
            app.hits.hunks.push((
                Rect {
                    x: content.x,
                    y,
                    width: content.width,
                    height: 1,
                },
                hunk,
            ));
            if content.width as usize > action_width + 2 {
                app.hits.hunk_actions.push((
                    Rect {
                        x: content.x + content.width - action_width as u16,
                        y,
                        width: action_width as u16,
                        height: 1,
                    },
                    hunk,
                ));
            }
        }
    }

    frame.render_widget(
        Paragraph::new(lines).scroll((clamp_u16(app.diff_offset), 0)),
        content,
    );
}

fn draw_toolbar(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let (path, side) = match app.current() {
        Some((group, change)) => (
            change.path.clone(),
            if group.staged() {
                "Index"
            } else {
                "Working Tree"
            },
        ),
        None => ("Diff".to_string(), ""),
    };

    let mut spans = vec![
        Span::raw("  "),
        Span::styled(path, Style::default().fg(theme.text)),
    ];
    if !side.is_empty() {
        spans.push(Span::raw("   "));
        spans.push(Span::styled(side, Style::default().fg(theme.dim)));
    }

    let hints = if app.focus == Focus::Diff {
        "space stage hunk   v select lines   esc clear   "
    } else {
        "tab diff   "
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

fn hunk_line(hunk: &Hunk, width: usize, action: &str, theme: &Theme) -> Line<'static> {
    let mut left = format!(
        " @@ -{},{} +{},{} @@",
        hunk.old_start, hunk.old_count, hunk.new_start, hunk.new_count
    );
    if let Some(section) = &hunk.section {
        left.push(' ');
        left.push_str(section);
    }
    let right = format!("{action} ");
    let used = UnicodeWidthStr::width(left.as_str()) + UnicodeWidthStr::width(right.as_str());
    let padding = width.saturating_sub(used);

    Line::from(Span::styled(
        format!("{left}{}{right}", " ".repeat(padding)),
        Style::default().fg(theme.hunk_fg),
    ))
    .style(Style::default().bg(theme.hunk_bg))
}

fn diff_line(line: &DiffLine, width: usize, number_width: usize, theme: &Theme) -> Line<'static> {
    if line.kind == LineKind::Note {
        let mut spans = vec![Span::styled(
            format!("{}{}", " ".repeat(number_width * 2 + 4), line.text),
            Style::default()
                .fg(theme.dim)
                .add_modifier(Modifier::ITALIC),
        )];
        pad_spans(&mut spans, width, Style::default());
        return Line::from(spans);
    }

    let old = line.old_no.map(|no| no.to_string()).unwrap_or_default();
    let new = line.new_no.map(|no| no.to_string()).unwrap_or_default();
    let (sign, foreground, background) = match line.kind {
        LineKind::Add => ('+', theme.added_fg, theme.added_bg),
        LineKind::Del => ('-', theme.removed_fg, theme.removed_bg),
        _ => (' ', theme.text, theme.editor_bg),
    };

    let text = expand_tabs(&line.text);
    let mut spans = vec![
        Span::styled(
            format!("{old:>number_width$} {new:>number_width$} "),
            Style::default().fg(theme.dim),
        ),
        Span::styled(format!("{sign} "), Style::default().fg(foreground)),
        Span::styled(text, Style::default().fg(theme.text)),
    ];
    pad_spans(&mut spans, width, Style::default());

    Line::from(spans).style(Style::default().bg(background))
}

fn number_width(diff: &FileDiff) -> usize {
    let max = diff
        .hunks
        .iter()
        .map(|hunk| hunk.old_start + hunk.old_count)
        .chain(
            diff.hunks
                .iter()
                .map(|hunk| hunk.new_start + hunk.new_count),
        )
        .max()
        .unwrap_or(1);
    max.to_string().len().max(3)
}

fn expand_tabs(text: &str) -> String {
    if !text.contains('\t') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 8);
    let mut column = 0usize;
    for ch in text.chars() {
        if ch == '\t' {
            let spaces = 4 - column % 4;
            out.extend(std::iter::repeat_n(' ', spaces));
            column += spaces;
        } else {
            out.push(ch);
            column += 1;
        }
    }
    out
}

fn clamp_u16(value: usize) -> u16 {
    value.min(u16::MAX as usize) as u16
}
