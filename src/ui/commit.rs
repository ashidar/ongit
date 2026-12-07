//! The commit message box below the diff.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let mut title = vec![Span::styled(
        if app.amend {
            " Amend message "
        } else {
            " Message "
        },
        Style::default().add_modifier(Modifier::BOLD),
    )];
    if app.staged.is_empty() && !app.amend {
        title.push(Span::styled(
            " nothing staged ",
            Style::default().fg(Color::DarkGray),
        ));
    }

    let block = Block::bordered()
        .title(Line::from(title))
        .border_style(if app.editing {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().fg(Color::DarkGray)
        });
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.message.is_empty() && !app.editing {
        frame.render_widget(
            Paragraph::new(Span::styled(
                " Describe your changes…  (c to commit, A to amend)",
                Style::default()
                    .fg(Color::DarkGray)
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
                Style::default().add_modifier(Modifier::REVERSED),
            ));
            if !after.is_empty() {
                spans.push(Span::raw(after));
            }
        } else {
            spans.push(Span::raw(chars.iter().collect::<String>()));
        }
        rendered.push(Line::from(spans));
    }

    frame.render_widget(Paragraph::new(rendered), inner);
}
