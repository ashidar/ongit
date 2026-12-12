//! The narrow activity bar on the far left: Explorer and Source Control.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{Activity, App};
use crate::config::IconStyle;

/// Nerd Font glyphs (Font Awesome codepoints, present in every Nerd Font).
pub const ICON_FILES_NERD: &str = "\u{f0c5}";
pub const ICON_GIT_NERD: &str = "\u{f126}";
/// Fallbacks for terminals without a patched font.
pub const ICON_FILES_UNICODE: &str = "▤";
pub const ICON_GIT_UNICODE: &str = "⑂";

pub fn files_icon(style: IconStyle) -> &'static str {
    match style {
        IconStyle::Nerd => ICON_FILES_NERD,
        IconStyle::Unicode => ICON_FILES_UNICODE,
    }
}

pub fn branch_icon(style: IconStyle) -> &'static str {
    match style {
        IconStyle::Nerd => ICON_GIT_NERD,
        IconStyle::Unicode => ICON_GIT_UNICODE,
    }
}

pub fn icon_set(style: IconStyle) -> [(Activity, &'static str); 2] {
    [
        (Activity::Files, files_icon(style)),
        (Activity::Git, branch_icon(style)),
    ]
}

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    frame.render_widget(
        Block::default().style(Style::default().bg(theme.sidebar_bg)),
        area,
    );
    if area.width == 0 || area.height == 0 {
        return;
    }

    // A thin hairline separates the bar from the sidebar. The icon column is
    // kept odd (5 cells) so centring never rounds to one side.
    if area.width > 2 {
        crate::ui::vertical_divider(
            frame,
            Rect {
                x: area.x + area.width - 1,
                y: area.y,
                width: 1,
                height: area.height,
            },
            theme.panel_border,
            theme.sidebar_bg,
        );
    }
    let content_width = area.width.saturating_sub(1).max(1);

    let entries = icon_set(app.config.icons);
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
            width: content_width,
            height,
        };
        let active = app.activity == activity;
        let hovered = app.hover_activity == Some(activity);

        let background = if active {
            Some(theme.inactive_selection)
        } else if hovered {
            Some(theme.hover)
        } else {
            None
        };
        if let Some(color) = background {
            frame.render_widget(Block::default().style(Style::default().bg(color)), rect);
        }

        let foreground = if active {
            theme.accent
        } else if hovered {
            theme.text
        } else {
            theme.dim
        };
        let mut style = Style::default().fg(foreground);
        if active {
            style = style.add_modifier(Modifier::BOLD);
        }
        let icon_area = Rect {
            x: area.x,
            y: y + height / 2,
            width: content_width,
            height: 1,
        };
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(icon.to_string(), style)))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nerd_icons_use_private_use_codepoints() {
        let icons = icon_set(IconStyle::Nerd);
        assert_eq!(icons[0].1, "\u{f0c5}");
        assert_eq!(icons[1].1, "\u{f126}");
    }

    #[test]
    fn unicode_icons_stay_single_cell() {
        let icons = icon_set(IconStyle::Unicode);
        for (_, icon) in icons {
            assert_eq!(unicode_width::UnicodeWidthStr::width(icon), 1);
        }
    }
}
