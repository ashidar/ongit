//! The commit input, placed at the top of the sidebar with a commit button on
//! its right, matching the Source Control view.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::App;
use crate::ui::theme::Theme;
use unicode_width::UnicodeWidthStr;

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    if area.height < 3 {
        return;
    }

    if area.width < 20 {
        app.hits.commit_input = area;
        render_input(frame, area, app, &theme);
        return;
    }

    let columns = Layout::horizontal([Constraint::Min(10), Constraint::Length(4)]).split(area);
    app.hits.commit_input = columns[0];
    app.hits.commit_button = button_rect(columns[1]);
    render_input(frame, columns[0], app, &theme);
    render_button(frame, app.hits.commit_button, app, &theme);
}

fn button_rect(area: Rect) -> Rect {
    Rect {
        x: area.x,
        y: area.y + area.height.saturating_sub(3) / 2,
        width: area.width.min(4),
        height: 3,
    }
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
        let placeholder = placeholder(app, inner.width as usize);
        frame.render_widget(
            Paragraph::new(Span::styled(
                placeholder,
                Style::default()
                    .fg(theme.dim)
                    .add_modifier(Modifier::ITALIC),
            )),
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

fn placeholder(app: &App, width: usize) -> String {
    if app.amend {
        return "Amend HEAD (Enter to commit)".to_string();
    }
    let branch = app.status.branch.head.as_deref();
    let candidates = [
        branch.map(|branch| format!("Message (Enter to commit on '{branch}')")),
        Some("Message (Enter to commit)".to_string()),
        Some("Message".to_string()),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|text| UnicodeWidthStr::width(text.as_str()) <= width)
        .unwrap_or_default()
}

fn render_button(frame: &mut Frame, rect: Rect, app: &App, theme: &Theme) {
    let enabled = !app.staged.is_empty() || app.amend;
    let background = if enabled {
        theme.accent
    } else {
        theme.inactive_selection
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
        Paragraph::new("✓").alignment(Alignment::Center).style(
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
