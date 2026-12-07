//! The commit area: a one-line message input and a one-line button row,
//! matching VS Code's stacked layout.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::app::{App, CommitAction};
use crate::ui::pad_spans;
use crate::ui::theme::Theme;

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    if area.height < 2 || area.width < 10 {
        return;
    }

    let input = Rect { height: 3, ..area };
    let buttons = Rect {
        y: area.y + 3,
        height: 1,
        ..area
    };

    app.hits.commit_input = input;
    render_input(frame, input, app, &theme);

    let columns = Layout::horizontal([Constraint::Min(8), Constraint::Length(4)]).split(buttons);
    app.hits.commit_button = columns[0];
    app.hits.commit_chevron = columns[1];

    let commit_enabled = !app.staged.is_empty() || app.amend;
    let options_enabled = app.status.branch.oid.is_some();
    let primary_label = if columns[0].width >= 12 {
        "✓ Commit"
    } else {
        "✓"
    };

    draw_button(
        frame,
        columns[0],
        primary_label,
        commit_enabled,
        app.hover_commit == Some(CommitAction::Commit),
        &theme,
    );
    draw_button(
        frame,
        columns[1],
        "▾",
        options_enabled,
        app.hover_commit == Some(CommitAction::Options),
        &theme,
    );
}

fn render_input(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let border = if app.editing {
        theme.accent
    } else if app.hover_commit_input {
        theme.border_hover
    } else {
        theme.panel_border
    };
    let background = if app.editing {
        theme.input_bg_focus
    } else {
        theme.input_bg
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border))
        .style(Style::default().bg(background));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.width < 3 || inner.height == 0 {
        return;
    }

    let inner = Rect {
        x: inner.x + 1,
        width: inner.width.saturating_sub(2),
        height: 1,
        ..inner
    };

    if app.message.is_empty() && !app.editing {
        let placeholder = placeholder(app, inner.width as usize);
        let mut spans = vec![Span::styled(
            placeholder,
            Style::default()
                .fg(theme.dim)
                .add_modifier(Modifier::ITALIC),
        )];
        pad_spans(&mut spans, inner.width as usize, Style::default());
        frame.render_widget(Paragraph::new(Line::from(spans)), inner);
        return;
    }

    let chars: Vec<char> = app.message.text().chars().collect();
    let cursor = app.message.cursor().min(chars.len());
    let mut flat = Vec::with_capacity(chars.len() + 2);
    let mut widths = Vec::with_capacity(chars.len() + 2);
    let mut cursor_flat = 0usize;
    for (index, ch) in chars.iter().enumerate() {
        if index == cursor {
            cursor_flat = flat.len();
        }
        if *ch == '\n' {
            flat.push(' ');
            widths.push(1);
            flat.push('↵');
            widths.push(1);
        } else {
            flat.push(*ch);
            widths.push(UnicodeWidthChar::width(*ch).unwrap_or(0).max(1));
        }
    }
    if cursor == chars.len() {
        cursor_flat = flat.len();
    }

    let width = inner.width as usize;
    let cursor_width: usize = widths.iter().take(cursor_flat).sum();
    let mut start = 0usize;
    if cursor_width >= width {
        let target = cursor_width + 1 - width;
        let mut accumulated = 0usize;
        while start < flat.len() && accumulated < target {
            accumulated += widths[start];
            start += 1;
        }
    }
    let ellipsis = usize::from(start > 0);
    let available = width.saturating_sub(ellipsis);
    let start_width: usize = widths.iter().take(start).sum();
    let mut used = 0usize;
    let mut end = start;
    while end < flat.len() && used + widths[end] <= available {
        used += widths[end];
        end += 1;
    }

    let mut spans = Vec::new();
    if ellipsis > 0 {
        spans.push(Span::styled("…", Style::default().fg(theme.dim)));
    }
    for ch in flat.iter().take(end).skip(start) {
        spans.push(Span::styled(
            ch.to_string(),
            Style::default().fg(theme.text),
        ));
    }

    frame.render_widget(Paragraph::new(Line::from(spans)), inner);

    if app.editing && app.message.is_empty() && inner.width > 12 {
        frame.render_widget(
            Paragraph::new(Span::styled("↵ commit", Style::default().fg(theme.dim)))
                .alignment(Alignment::Right),
            inner,
        );
    }

    if app.editing {
        let column = ellipsis + cursor_width.saturating_sub(start_width);
        let column = column.min(width.saturating_sub(1));
        frame.set_cursor_position(Position::new(inner.x + column as u16, inner.y));
    }
}

fn draw_button(
    frame: &mut Frame,
    rect: Rect,
    label: &str,
    enabled: bool,
    hovered: bool,
    theme: &Theme,
) {
    let background = if !enabled {
        theme.inactive_selection
    } else if hovered {
        theme.accent_hover
    } else {
        theme.accent
    };
    let foreground = if enabled {
        theme.selection_text
    } else {
        theme.dim
    };

    frame.render_widget(
        Block::default().style(Style::default().bg(background)),
        rect,
    );
    frame.render_widget(
        Paragraph::new(label).alignment(Alignment::Center).style(
            Style::default()
                .fg(foreground)
                .bg(background)
                .add_modifier(Modifier::BOLD),
        ),
        rect,
    );
}

pub fn render_options(frame: &mut Frame, sidebar: Rect, app: &mut App) {
    app.hits.commit_options.clear();
    if !app.commit_options_open {
        return;
    }

    let theme = app.theme.clone();
    let width = 22u16.min(sidebar.width.saturating_sub(2));
    let height = 4u16;
    if width < 12 {
        return;
    }

    let anchor = app.hits.commit_chevron;
    let mut x = anchor.x + anchor.width;
    x = x.saturating_sub(width);
    let mut y = anchor.y + 1;
    if y + height > sidebar.y + sidebar.height {
        y = anchor.y.saturating_sub(height);
    }
    let area = Rect {
        x,
        y,
        width,
        height,
    };

    frame.render_widget(Clear, area);
    let block = Block::bordered()
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.editor_bg));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    for (index, label) in ["Commit", "Commit (Amend)"].iter().enumerate() {
        let row = Rect {
            x: inner.x,
            y: inner.y + index as u16,
            width: inner.width,
            height: 1,
        };
        let mut spans = vec![
            Span::raw("  "),
            Span::styled(*label, Style::default().fg(theme.text)),
        ];
        pad_spans(&mut spans, row.width as usize, Style::default());

        let mut line = Line::from(spans);
        if index == app.commit_options_cursor {
            line = line.style(
                Style::default()
                    .bg(theme.selection)
                    .fg(theme.selection_text),
            );
        } else if app.hover_commit_option == Some(index) {
            line = line.style(Style::default().bg(theme.hover));
        }
        frame.render_widget(Paragraph::new(line), row);
        app.hits.commit_options.push((row, index));
    }
}

fn placeholder(app: &App, width: usize) -> String {
    if app.amend {
        return "Amend HEAD (Enter to commit)".to_string();
    }
    let branch = app.status.branch.head.as_deref();
    let candidates = [
        branch.map(|branch| format!("Message (Enter to commit on '{branch}')")),
        Some("Message (Enter to commit)".to_string()),
        Some("Message (Enter)".to_string()),
        Some("Message".to_string()),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|text| UnicodeWidthStr::width(text.as_str()) <= width)
        .unwrap_or_default()
}
