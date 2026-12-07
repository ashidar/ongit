//! Rendering. The layout mirrors VS Code's Source Control view: a flat
//! sidebar with the commit input at the top and change groups below, a diff
//! editor on the right, and a blue status bar at the bottom.

pub mod changes;
pub mod commit;
pub mod diff;
pub mod graph;
pub mod menu;
pub mod overlay;
pub mod repositories;
pub mod side_by_side;
pub mod status;
pub mod theme;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use unicode_width::UnicodeWidthStr;

use crate::app::App;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    let theme = app.theme.clone();
    app.hits = crate::app::HitAreas::default();

    frame.render_widget(
        Block::default().style(Style::default().bg(theme.editor_bg)),
        area,
    );

    if area.height < 5 || area.width < 40 {
        frame.render_widget(
            Paragraph::new("Terminal too small for inlinegit")
                .style(Style::default().fg(theme.text)),
            area,
        );
        return;
    }

    let status_area = Rect {
        x: area.x,
        y: area.y + area.height - 1,
        width: area.width,
        height: 1,
    };
    let body = Rect {
        height: area.height - 1,
        ..area
    };

    // Sidebar: 30–46 columns, always leaving room for the diff.
    let max_sidebar = body.width.saturating_sub(24).max(1);
    let sidebar_width = (u32::from(body.width) * 32 / 100).clamp(30, 46) as u16;
    let sidebar_width = sidebar_width.min(max_sidebar);

    let sidebar = Rect {
        width: sidebar_width,
        ..body
    };
    let separator = Rect {
        x: body.x + sidebar_width,
        y: body.y,
        width: 1,
        height: body.height,
    };
    let main = Rect {
        x: body.x + sidebar_width + 1,
        width: body.width.saturating_sub(sidebar_width + 1),
        ..body
    };

    frame.render_widget(
        Block::default().style(Style::default().bg(theme.sidebar_bg)),
        sidebar,
    );
    frame.render_widget(
        Block::default().style(Style::default().bg(theme.editor_bg)),
        main,
    );
    frame.render_widget(
        Block::default().style(Style::default().bg(theme.panel_border)),
        separator,
    );

    let repos_header = if app.repos_visible { 1 } else { 0 };
    let repos_row = if app.repos_visible && app.repos_open {
        1
    } else {
        0
    };
    let changes_header = if app.changes_visible { 1 } else { 0 };
    let changes_block = if app.changes_visible && app.changes_open {
        5
    } else {
        0
    };
    let graph_header = if app.graph_visible { 1 } else { 0 };
    let graph_body = if app.graph_visible && app.graph_open && body.height >= 20 {
        (u32::from(body.height) * 28 / 100).clamp(4, 12) as u16
    } else {
        0
    };

    let rows = Layout::vertical([
        Constraint::Length(1), // view title
        Constraint::Length(repos_header),
        Constraint::Length(repos_row),
        Constraint::Length(changes_header),
        Constraint::Length(changes_block),
        if app.changes_visible && app.changes_open {
            Constraint::Min(3)
        } else {
            Constraint::Length(0)
        },
        Constraint::Length(graph_header),
        Constraint::Length(graph_body),
    ])
    .split(sidebar);

    draw_title(frame, rows[0], app);

    if app.repos_visible {
        repositories::render(frame, rows[1], (rows[2].height > 0).then_some(rows[2]), app);
    }

    if app.changes_visible {
        changes::render_header(frame, rows[3], app);
        if app.changes_open {
            let input = Rect {
                x: sidebar.x + 1,
                y: rows[4].y,
                width: sidebar.width.saturating_sub(2),
                height: 4,
            };
            commit::render(frame, input, app);
            changes::render(frame, rows[5], app);
        } else {
            app.list_view_height = 0;
        }
    } else {
        app.list_view_height = 0;
    }

    if app.graph_visible {
        graph::render(frame, rows[6], rows[7], app);
    } else {
        app.graph_view_height = 0;
    }

    diff::render(frame, main, app);
    menu::render(frame, sidebar, app);
    status::render(frame, status_area, app);
}

fn draw_title(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    let mut spans = vec![
        Span::raw(" "),
        Span::styled(
            "SOURCE CONTROL",
            Style::default().fg(theme.dim).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(
            "☰",
            Style::default().fg(if app.menu_open {
                theme.accent
            } else {
                theme.dim
            }),
        ),
    ];
    let menu_end = span_width(&spans) as u16;
    app.hits.menu_button = Rect {
        x: area.x + menu_end.saturating_sub(2),
        y: area.y,
        width: 3.min(area.width),
        height: 1,
    };
    right_align(
        &mut spans,
        area.width as usize,
        "⟳   ?",
        Style::default().fg(theme.dim),
    );
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

pub(crate) fn span_width(spans: &[Span]) -> usize {
    spans
        .iter()
        .map(|span| UnicodeWidthStr::width(span.content.as_ref()))
        .sum()
}

/// Pad a span list with spaces so a background style covers the whole row.
pub(crate) fn pad_spans(spans: &mut Vec<Span>, width: usize, style: Style) {
    let used = span_width(spans);
    if used < width {
        spans.push(Span::styled(" ".repeat(width - used), style));
    }
}

pub(crate) fn right_align(
    spans: &mut Vec<Span>,
    width: usize,
    right: impl Into<String>,
    style: Style,
) {
    let right = right.into();
    let used = span_width(spans) + UnicodeWidthStr::width(right.as_str());
    if used < width {
        spans.push(Span::raw(" ".repeat(width - used)));
    }
    spans.push(Span::styled(right, style));
}
