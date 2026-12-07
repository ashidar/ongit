//! The commit input, placed at the top of the Changes section. The right
//! column holds VS Code's split button: ✓ commit and ▾ commit options.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};

use crate::app::{App, CommitAction};
use crate::ui::theme::Theme;

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    if area.height < 3 {
        return;
    }

    if area.width < 24 {
        app.hits.commit_input = area;
        app.hits.commit_button = Rect::default();
        app.hits.commit_chevron = Rect::default();
        render_input(frame, area, app, &theme);
        return;
    }

    let columns = Layout::horizontal([Constraint::Min(10), Constraint::Length(8)]).split(area);
    app.hits.commit_input = columns[0];
    render_input(frame, columns[0], app, &theme);
    render_buttons(frame, columns[1], app, &theme);
}

fn render_input(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let focused = app.editing;
    let block = Block::bordered()
        .border_style(Style::default().fg(if focused {
            theme.accent
        } else {
            theme.panel_border
        }))
        .style(Style::default().bg(theme.input_bg));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let inner = Rect {
        x: inner.x + 1,
        width: inner.width.saturating_sub(2),
        ..inner
    };

    if app.message.is_empty() && !focused {
        let branch = app.status.branch.head.as_deref();
        let placeholder = if app.amend {
            "Amend HEAD (Enter to commit)".to_string()
        } else {
            match branch {
                Some(branch) => format!("Message (Enter to commit on '{branch}')"),
                None => "Message (Enter to commit)".to_string(),
            }
        };
        frame.render_widget(
            Paragraph::new(Span::styled(
                placeholder,
                Style::default()
                    .fg(theme.dim)
                    .add_modifier(Modifier::ITALIC),
            ))
            .wrap(Wrap { trim: true }),
            inner,
        );
        return;
    }

    let lines = app.message.lines();
    let (cursor_line, cursor_column) = app.message.cursor_position();
    let height = inner.height as usize;
    let start = cursor_line.saturating_sub(height.saturating_sub(1));

    let mut rendered: Vec<Line> = Vec::new();
    for (index, chars) in lines.iter().enumerate().skip(start).take(height) {
        let mut spans: Vec<Span> = Vec::new();
        if app.editing && index == cursor_line {
            let column = cursor_column.min(chars.len());
            let before: String = chars[..column].iter().collect();
            let at = chars.get(column).copied().unwrap_or(' ');
            let after: String = if column < chars.len() {
                chars[column + 1..].iter().collect()
            } else {
                String::new()
            };
            spans.push(Span::raw(before));
            spans.push(Span::styled(
                at.to_string(),
                Style::default()
                    .fg(Color::Black)
                    .bg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ));
            if !after.is_empty() {
                spans.push(Span::raw(after));
            }
        } else {
            spans.push(Span::styled(
                chars.iter().collect::<String>(),
                Style::default().fg(theme.text),
            ));
        }
        rendered.push(Line::from(spans));
    }

    frame.render_widget(Paragraph::new(rendered), inner);
}

fn render_buttons(frame: &mut Frame, area: Rect, app: &mut App, theme: &Theme) {
    let y = area.y + area.height.saturating_sub(3) / 2;
    let check = Rect {
        x: area.x,
        y,
        width: 4,
        height: 3,
    };
    let chevron = Rect {
        x: area.x + 4,
        y,
        width: 4,
        height: 3,
    };
    app.hits.commit_button = check;
    app.hits.commit_chevron = chevron;

    let commit_enabled = !app.staged.is_empty() || app.amend;
    let options_enabled = app.status.branch.oid.is_some();

    draw_button(
        frame,
        check,
        "✓",
        commit_enabled,
        app.hover_commit == Some(CommitAction::Commit),
        theme,
    );
    draw_button(
        frame,
        chevron,
        "▾",
        options_enabled,
        app.hover_commit == Some(CommitAction::Options),
        theme,
    );
}

fn draw_button(
    frame: &mut Frame,
    rect: Rect,
    glyph: &str,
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
        Paragraph::new(glyph).alignment(Alignment::Center).style(
            Style::default()
                .fg(foreground)
                .bg(background)
                .add_modifier(Modifier::BOLD),
        ),
        Rect {
            y: rect.y + 1,
            height: 1,
            ..rect
        },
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
    let mut y = anchor.y + anchor.height;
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
        crate::ui::pad_spans(&mut spans, row.width as usize, Style::default());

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
