//! Editor tabs at the top of the main pane.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use unicode_width::UnicodeWidthStr;

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    app.hits.tabs.clear();
    app.hits.tab_closes.clear();

    let width = area.width as usize;
    if app.tabs.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from("")).style(Style::default().bg(theme.sidebar_bg)),
            area,
        );
        return;
    }

    let widths: Vec<usize> = app
        .tabs
        .iter()
        .map(|tab| UnicodeWidthStr::width(tab.title(app.config.icons).as_str()) + 4)
        .collect();
    let total: usize = widths.iter().sum();
    let start = if total <= width {
        0
    } else {
        let active = app.active_tab.unwrap_or(0).min(app.tabs.len() - 1);
        let mut start = active;
        let mut used = widths[active];
        while start > 0 && used + widths[start - 1] <= width {
            start -= 1;
            used += widths[start];
        }
        start
    };

    let mut spans = Vec::new();
    let mut x = 0usize;
    for (index, tab) in app.tabs.iter().enumerate().skip(start) {
        let title = tab.title(app.config.icons);
        let title_width = UnicodeWidthStr::width(title.as_str());
        let tab_width = title_width + 4;
        if x + tab_width > width {
            break;
        }

        let active = app.active_tab == Some(index);
        let hovered = app.hover_tab == Some(index);
        let close_hover = app.hover_tab_close == Some(index);
        let background = if active {
            theme.editor_bg
        } else if hovered {
            theme.hover
        } else {
            theme.sidebar_bg
        };
        let foreground = if active { theme.text } else { theme.dim };
        let mut style = Style::default().fg(foreground).bg(background);
        if active {
            style = style.add_modifier(Modifier::BOLD);
        }
        let close_style = if close_hover {
            Style::default().fg(theme.accent).bg(background)
        } else {
            Style::default().fg(theme.dim).bg(background)
        };

        spans.push(Span::styled(format!(" {title} "), style));
        spans.push(Span::styled("× ", close_style));

        let rect = Rect {
            x: area.x + x as u16,
            y: area.y,
            width: tab_width as u16,
            height: 1,
        };
        app.hits.tabs.push((rect, index));
        app.hits.tab_closes.push((
            Rect {
                x: area.x + x as u16 + title_width as u16 + 2,
                y: area.y,
                width: 1,
                height: 1,
            },
            index,
        ));
        x += tab_width;
    }

    if x < width {
        let background = theme.sidebar_bg;
        spans.push(Span::styled(
            " ".repeat(width - x),
            Style::default().bg(background),
        ));
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(theme.sidebar_bg)),
        area,
    );
}
