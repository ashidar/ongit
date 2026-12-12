//! The narrow activity bar on the far left: Explorer and Source Control.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{Activity, App};

pub const ICON_FILES: &str = "▤";
pub const ICON_GIT: &str = "⑂";

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    frame.render_widget(
        Block::default().style(Style::default().bg(theme.sidebar_bg)),
        area,
    );

    let entries = [(Activity::Files, ICON_FILES), (Activity::Git, ICON_GIT)];
    let cell_height = 3u16.min(area.height);
    let mut y = area.y;

    for (activity, icon) in entries {
        if y >= area.y + area.height {
            break;
        }
        let height = cell_height.min(area.y + area.height - y);
        let rect = Rect {
            x: area.x,
            y,
            width: area.width,
            height,
        };
        let active = app.activity == activity;
        let hovered = app.hover_activity == Some(activity);
        let background = if active || hovered {
            theme.hover
        } else {
            theme.sidebar_bg
        };
        let foreground = if active {
            theme.accent
        } else if hovered {
            theme.text
        } else {
            theme.dim
        };

        frame.render_widget(
            Block::default().style(Style::default().bg(background)),
            rect,
        );
        let icon_area = Rect {
            x: area.x,
            y: y + height / 2,
            width: area.width,
            height: 1,
        };
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                icon.to_string(),
                Style::default().fg(foreground),
            )))
            .alignment(Alignment::Center),
            icon_area,
        );

        match activity {
            Activity::Files => app.hits.activity_files = rect,
            Activity::Git => app.hits.activity_git = rect,
        }
        y += height;
    }
}
