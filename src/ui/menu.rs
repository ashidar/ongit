//! The section menu opened from the ☰ icon in the Source Control title bar.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use crate::app::App;
use crate::ui::pad_spans;

const ITEMS: [&str; 3] = ["Repositories", "Changes", "Graph"];

pub fn render(frame: &mut Frame, sidebar: Rect, app: &mut App) {
    app.hits.menu_items.clear();
    if !app.menu_open {
        return;
    }

    let theme = app.theme.clone();
    let width = 24u16.min(sidebar.width.saturating_sub(2));
    let height = (ITEMS.len() as u16) + 2;
    if width < 10 || sidebar.height < height + 4 {
        return;
    }

    let area = Rect {
        x: sidebar.x + 1,
        y: sidebar.y + 1,
        width,
        height,
    };
    frame.render_widget(Clear, area);

    let block = Block::bordered()
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.editor_bg));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    for (index, item) in ITEMS.iter().enumerate() {
        if index as u16 >= inner.height {
            break;
        }
        let row = Rect {
            x: inner.x,
            y: inner.y + index as u16,
            width: inner.width,
            height: 1,
        };
        let checked = match index {
            0 => app.repos_visible,
            1 => app.changes_visible,
            2 => app.graph_visible,
            _ => false,
        };

        let mut spans = vec![
            Span::raw(" "),
            Span::styled(
                if checked { "✓" } else { " " },
                Style::default().fg(theme.accent),
            ),
            Span::raw(" "),
            Span::styled(*item, Style::default().fg(theme.text)),
        ];
        pad_spans(&mut spans, row.width as usize, Style::default());

        let mut line = Line::from(spans);
        if index == app.menu_cursor {
            line = line.style(
                Style::default()
                    .bg(theme.selection)
                    .fg(theme.selection_text),
            );
        } else if app.hover_menu == Some(index) {
            line = line.style(Style::default().bg(theme.hover));
        }
        frame.render_widget(Paragraph::new(line), row);
        app.hits.menu_items.push((row, index));
    }
}
