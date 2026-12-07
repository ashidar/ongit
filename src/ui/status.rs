//! The blue status bar: branch and sync state on the left, context
//! hints (or a toast) on the right.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, Focus};
use crate::ui::{pad_spans, right_align};

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;

    if let Some(toast) = &app.toast {
        let background = if toast.error {
            Color::Rgb(163, 42, 42)
        } else {
            Color::Rgb(22, 90, 45)
        };
        let mut spans = vec![Span::raw(format!(" {} ", toast.text.replace('\n', " ")))];
        pad_spans(&mut spans, area.width as usize, Style::default());
        frame.render_widget(
            Paragraph::new(Line::from(spans))
                .style(Style::default().fg(theme.status_fg).bg(background)),
            area,
        );
        return;
    }

    let branch = app.status.branch.head.as_deref().unwrap_or("detached HEAD");
    let mut spans = vec![
        Span::raw(" "),
        Span::styled("⑂", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(" "),
        Span::styled(
            branch.to_string(),
            Style::default().add_modifier(Modifier::BOLD),
        ),
    ];
    if app.status.branch.ahead > 0 {
        spans.push(Span::raw(format!(" ↑{}", app.status.branch.ahead)));
    }
    if app.status.branch.behind > 0 {
        spans.push(Span::raw(format!(" ↓{}", app.status.branch.behind)));
    }
    if let Some(job) = &app.sync {
        spans.push(Span::styled(
            format!("  ⇅ {}…", job.kind.present()),
            Style::default().fg(Color::Rgb(255, 215, 130)),
        ));
    }

    spans.push(Span::raw("    "));
    spans.push(Span::raw(format!("● {} staged", app.staged.len())));
    spans.push(Span::raw("    "));
    spans.push(Span::raw(format!("● {} changes", app.changes.len())));

    let hints = if app.editing {
        "enter commit   alt+enter newline   esc cancel "
    } else if app.focus == Focus::Graph {
        "j/k commits   tab changes   esc changes "
    } else if app.show_commit {
        if app.focus == Focus::Diff {
            "j/k scroll   tab message "
        } else {
            "j/k commits   tab diff "
        }
    } else if app.focus == Focus::Diff {
        "space stage hunk   v select lines   tab list "
    } else {
        "space stage   c commit   f/p/P sync   ? help "
    };
    right_align(
        &mut spans,
        area.width as usize,
        hints,
        Style::default().fg(Color::Rgb(200, 220, 235)),
    );

    frame.render_widget(
        Paragraph::new(Line::from(spans))
            .style(Style::default().fg(theme.status_fg).bg(theme.status_bg)),
        area,
    );
}
