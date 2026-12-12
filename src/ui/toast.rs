//! Transient feedback shown as a small floating pill in the bottom-right
//! corner. The permanent status bar is gone; this only appears when there is a
//! toast or a background sync in progress.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use unicode_width::UnicodeWidthStr;

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let (text, background) = if let Some(toast) = &app.toast {
        let background = if toast.error {
            Color::Rgb(163, 42, 42)
        } else {
            Color::Rgb(22, 90, 45)
        };
        (toast.text.replace('\n', " "), background)
    } else if let Some(job) = &app.sync {
        (
            format!("⇅ {}…", job.kind.present()),
            app.theme.inactive_selection,
        )
    } else {
        return;
    };

    if area.width < 4 || area.height == 0 {
        return;
    }

    let desired = UnicodeWidthStr::width(text.as_str()) + 2;
    let width = desired.min(area.width.saturating_sub(1) as usize) as u16;
    let x = area.x + area.width - width - 1;
    let y = area.y + area.height - 1;
    let toast_area = Rect {
        x,
        y,
        width,
        height: 1,
    };

    frame.render_widget(
        Paragraph::new(Line::from(format!(" {text} ")))
            .style(Style::default().fg(app.theme.status_fg).bg(background)),
        toast_area,
    );
}
