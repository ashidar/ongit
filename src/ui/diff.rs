//! The right pane: unified diff with line numbers, hunk headers, a cursor and
//! line-range selection for partial staging.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

use crate::app::{App, DiffRow, Focus};
use crate::git::diff::{DiffLine, FileDiff, Hunk, LineKind};
use crate::ui::border_style;

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let title = match app.current() {
        Some((group, change)) => {
            let suffix = if group.staged() { " (staged)" } else { "" };
            format!(" {}{suffix} ", change.path)
        }
        None => " Diff ".to_string(),
    };

    let block = Block::bordered()
        .title(Line::from(title))
        .border_style(border_style(app.focus == Focus::Diff));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    app.diff_view_height = inner.height as usize;

    if let Some(error) = &app.diff_error {
        frame.render_widget(
            Paragraph::new(error.clone())
                .style(Style::default().fg(Color::Red))
                .wrap(Wrap { trim: false }),
            inner,
        );
        return;
    }

    let Some(diff) = &app.diff else {
        frame.render_widget(
            Paragraph::new(Span::styled(
                " Select a file to see its diff ",
                Style::default().fg(Color::DarkGray),
            )),
            inner,
        );
        return;
    };

    if diff.binary {
        frame.render_widget(
            Paragraph::new(Span::styled(
                " Binary file — no textual diff ",
                Style::default().fg(Color::DarkGray),
            )),
            inner,
        );
        return;
    }

    if app.diff_rows.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                " No textual changes ",
                Style::default().fg(Color::DarkGray),
            )),
            inner,
        );
        return;
    }

    let width = number_width(diff);
    let selection = app.diff_selection_range();
    let mut lines = Vec::with_capacity(app.diff_rows.len());

    for (index, row) in app.diff_rows.iter().enumerate() {
        let mut line = match *row {
            DiffRow::Mode => Line::from(Span::styled(
                format!(" {}", diff.mode_change.clone().unwrap_or_default()),
                Style::default().fg(Color::DarkGray),
            )),
            DiffRow::Hunk(hunk) => hunk_line(&diff.hunks[hunk]),
            DiffRow::Line { hunk, line } => line_line(&diff.hunks[hunk].lines[line], width),
        };

        if let Some((start, end)) = selection
            && index >= start
            && index <= end
        {
            line = line.style(Style::default().bg(Color::Indexed(237)));
        }
        if app.focus == Focus::Diff && index == app.diff_cursor {
            line = line.style(Style::default().add_modifier(Modifier::REVERSED));
        }
        lines.push(line);
    }

    let height = inner.height as usize;
    if height > 0 {
        if app.focus == Focus::Diff {
            if app.diff_cursor < app.diff_offset {
                app.diff_offset = app.diff_cursor;
            } else if app.diff_cursor >= app.diff_offset + height {
                app.diff_offset = app.diff_cursor + 1 - height;
            }
        }
        let max_offset = lines.len().saturating_sub(height);
        app.diff_offset = app.diff_offset.min(max_offset);
    }

    frame.render_widget(
        Paragraph::new(lines).scroll((clamp_u16(app.diff_offset), 0)),
        inner,
    );
}

fn hunk_line(hunk: &Hunk) -> Line<'static> {
    let mut header = format!(
        "@@ -{},{} +{},{} @@",
        hunk.old_start, hunk.old_count, hunk.new_start, hunk.new_count
    );
    if let Some(section) = &hunk.section {
        header.push(' ');
        header.push_str(section);
    }
    Line::from(Span::styled(header, Style::default().fg(Color::Magenta)))
}

fn line_line(line: &DiffLine, width: usize) -> Line<'static> {
    if line.kind == LineKind::Note {
        return Line::from(Span::styled(
            format!("{}{}", " ".repeat(width * 2 + 4), line.text),
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::ITALIC),
        ));
    }

    let old = line.old_no.map(|no| no.to_string()).unwrap_or_default();
    let new = line.new_no.map(|no| no.to_string()).unwrap_or_default();
    let (sign, style) = match line.kind {
        LineKind::Add => ('+', Style::default().fg(Color::Green)),
        LineKind::Del => ('-', Style::default().fg(Color::Red)),
        _ => (' ', Style::default()),
    };

    let text = expand_tabs(&line.text);
    Line::from(vec![
        Span::styled(
            format!("{old:>width$} {new:>width$} "),
            Style::default().fg(Color::DarkGray),
        ),
        Span::styled(format!("{sign} {text}"), style),
    ])
}

fn number_width(diff: &FileDiff) -> usize {
    let max = diff
        .hunks
        .iter()
        .map(|hunk| hunk.old_start + hunk.old_count)
        .chain(
            diff.hunks
                .iter()
                .map(|hunk| hunk.new_start + hunk.new_count),
        )
        .max()
        .unwrap_or(1);
    max.to_string().len().max(3)
}

fn expand_tabs(text: &str) -> String {
    if !text.contains('\t') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 8);
    let mut column = 0usize;
    for ch in text.chars() {
        if ch == '\t' {
            let spaces = 4 - column % 4;
            out.extend(std::iter::repeat_n(' ', spaces));
            column += spaces;
        } else {
            out.push(ch);
            column += 1;
        }
    }
    out
}

fn clamp_u16(value: usize) -> u16 {
    value.min(u16::MAX as usize) as u16
}
