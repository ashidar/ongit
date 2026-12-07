//! Colour palettes. The default mirrors VS Code Dark+ closely enough that the
//! layout reads as "Source Control"; `theme = "terminal"` falls back to the
//! terminal's own 16 colours.

use ratatui::style::Color;

use crate::config::ThemeKind;

#[derive(Debug, Clone)]
pub struct Theme {
    pub sidebar_bg: Color,
    pub editor_bg: Color,
    pub input_bg: Color,
    pub input_bg_focus: Color,
    pub gutter_bg: Color,
    pub panel_border: Color,
    pub border_hover: Color,
    pub text: Color,
    pub dim: Color,
    pub selection: Color,
    pub inactive_selection: Color,
    pub hover: Color,
    pub selection_text: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub status_bg: Color,
    pub status_fg: Color,
    pub added_bg: Color,
    pub added_fg: Color,
    pub removed_bg: Color,
    pub removed_fg: Color,
    pub hunk_bg: Color,
    pub hunk_fg: Color,
    pub badge_modified: Color,
    pub badge_added: Color,
    pub badge_deleted: Color,
    pub badge_renamed: Color,
    pub badge_untracked: Color,
    pub badge_conflict: Color,
}

impl Theme {
    pub fn for_kind(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Vscode => Self::vscode_dark(),
            ThemeKind::Terminal => Self::terminal(),
        }
    }

    fn vscode_dark() -> Self {
        Self {
            sidebar_bg: Color::Rgb(37, 37, 38),
            editor_bg: Color::Rgb(30, 30, 30),
            input_bg: Color::Rgb(60, 60, 60),
            input_bg_focus: Color::Rgb(69, 69, 69),
            gutter_bg: Color::Rgb(37, 37, 38),
            panel_border: Color::Rgb(60, 60, 60),
            border_hover: Color::Rgb(85, 85, 85),
            text: Color::Rgb(204, 204, 204),
            dim: Color::Rgb(133, 133, 133),
            selection: Color::Rgb(4, 57, 94),
            inactive_selection: Color::Rgb(55, 55, 61),
            hover: Color::Rgb(42, 45, 46),
            selection_text: Color::Rgb(255, 255, 255),
            accent: Color::Rgb(0, 122, 204),
            accent_hover: Color::Rgb(17, 119, 187),
            status_bg: Color::Rgb(0, 122, 204),
            status_fg: Color::Rgb(255, 255, 255),
            added_bg: Color::Rgb(36, 55, 34),
            added_fg: Color::Rgb(137, 209, 133),
            removed_bg: Color::Rgb(58, 36, 36),
            removed_fg: Color::Rgb(244, 135, 113),
            hunk_bg: Color::Rgb(38, 79, 120),
            hunk_fg: Color::Rgb(156, 194, 230),
            badge_modified: Color::Rgb(226, 192, 141),
            badge_added: Color::Rgb(129, 184, 139),
            badge_deleted: Color::Rgb(199, 78, 57),
            badge_renamed: Color::Rgb(115, 201, 145),
            badge_untracked: Color::Rgb(115, 201, 145),
            badge_conflict: Color::Rgb(228, 103, 107),
        }
    }

    fn terminal() -> Self {
        Self {
            sidebar_bg: Color::Reset,
            editor_bg: Color::Reset,
            input_bg: Color::Reset,
            input_bg_focus: Color::Indexed(237),
            gutter_bg: Color::Indexed(236),
            panel_border: Color::DarkGray,
            border_hover: Color::Gray,
            text: Color::Reset,
            dim: Color::DarkGray,
            selection: Color::Blue,
            inactive_selection: Color::DarkGray,
            hover: Color::Indexed(237),
            selection_text: Color::White,
            accent: Color::Cyan,
            accent_hover: Color::LightCyan,
            status_bg: Color::Blue,
            status_fg: Color::White,
            added_bg: Color::Reset,
            added_fg: Color::Green,
            removed_bg: Color::Reset,
            removed_fg: Color::Red,
            hunk_bg: Color::Reset,
            hunk_fg: Color::Magenta,
            badge_modified: Color::Yellow,
            badge_added: Color::Green,
            badge_deleted: Color::Red,
            badge_renamed: Color::Cyan,
            badge_untracked: Color::Green,
            badge_conflict: Color::Red,
        }
    }

    pub fn badge(&self, badge: char) -> Color {
        match badge {
            'M' | 'T' => self.badge_modified,
            'A' => self.badge_added,
            'D' => self.badge_deleted,
            'R' | 'C' => self.badge_renamed,
            'U' => self.badge_conflict,
            '?' => self.badge_untracked,
            _ => self.text,
        }
    }
}
