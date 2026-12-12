//! Read/write file view for tabs opened from the Explorer.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, FileTab, Focus};
use crate::input::VisualLine;
use crate::syntax::{Highlighter, Language, TokenKind};
use crate::ui::{right_align, theme::Theme};

/// Files larger than this are shown as plain text; highlighting them on every
/// frame would be far more expensive than it is useful.
const HIGHLIGHT_LIMIT: usize = 256 * 1024;

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = app.theme.clone();
    let Some(index) = app.active_tab else {
        return;
    };
    let Some(file) = app.tabs.get(index).and_then(|tab| tab.file.as_ref()) else {
        return;
    };

    let rows = Layout::vertical([
        Constraint::Length(1), // toolbar
        Constraint::Min(1),    // content
    ])
    .split(area);
    draw_toolbar(frame, rows[0], &theme, file, app);

    let body = rows[1];
    if body.width == 0 || body.height == 0 {
        return;
    }
    app.diff_view_height = body.height as usize;
    app.hits.diff = body;

    let (lines, (cursor_row, cursor_column)) = file.input.layout_with_source(body.width as usize);
    let height = body.height as usize;
    let mut offset = file.offset;
    if app.file_editing && app.focus == Focus::Diff {
        if cursor_row < offset {
            offset = cursor_row;
        } else if cursor_row >= offset + height {
            offset = cursor_row + 1 - height;
        }
    }
    let max_offset = lines.len().saturating_sub(height);
    offset = offset.min(max_offset);

    let rendered = render_lines(file, &lines, offset, height, &theme);

    if let Some(tab) = app.tabs.get_mut(index)
        && let Some(file) = tab.file.as_mut()
    {
        file.offset = offset;
    }

    frame.render_widget(
        Paragraph::new(rendered).style(Style::default().fg(theme.text).bg(theme.editor_bg)),
        body,
    );

    if app.file_editing && app.focus == Focus::Diff && app.confirm.is_none() {
        let row = cursor_row.saturating_sub(offset);
        if row < height {
            frame.set_cursor_position(Position::new(
                body.x + cursor_column as u16,
                body.y + row as u16,
            ));
        }
    }
}

/// Turn the visible visual lines into styled rows, keeping syntax colours
/// across wrapped segments.
fn render_lines(
    file: &FileTab,
    lines: &[VisualLine],
    offset: usize,
    height: usize,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let language = Language::from_path(&file.path);
    let plain = language == Language::Plain || file.original.len() > HIGHLIGHT_LIMIT;
    if plain {
        return lines
            .iter()
            .skip(offset)
            .take(height)
            .map(|line| Line::from(line.chars.iter().collect::<String>()))
            .collect();
    }

    let text = file.input.text();
    let last_logical = lines
        .iter()
        .skip(offset)
        .take(height)
        .map(|line| line.logical)
        .max();
    let mut highlighter = Highlighter::new(&file.path);
    let mut source: Vec<Vec<(char, TokenKind)>> = Vec::new();
    if let Some(last) = last_logical {
        for line in text.split('\n').take(last + 1) {
            let mut chars = Vec::new();
            for (kind, segment) in highlighter.highlight(line) {
                for ch in segment.chars() {
                    chars.push((ch, kind));
                }
            }
            source.push(chars);
        }
    }

    lines
        .iter()
        .skip(offset)
        .take(height)
        .map(|line| {
            let styles = source.get(line.logical);
            let mut spans = Vec::new();
            let mut run = String::new();
            let mut run_kind: Option<TokenKind> = None;
            for (position, ch) in line.chars.iter().enumerate() {
                let kind = styles
                    .and_then(|chars| chars.get(line.start + position))
                    .map(|(_, kind)| *kind)
                    .unwrap_or(TokenKind::Plain);
                if run_kind.is_some_and(|current| current != kind) {
                    let current = run_kind.expect("checked above");
                    spans.push(Span::styled(std::mem::take(&mut run), theme.token(current)));
                }
                run_kind = Some(kind);
                run.push(*ch);
            }
            if !run.is_empty() {
                let kind = run_kind.unwrap_or(TokenKind::Plain);
                spans.push(Span::styled(run, theme.token(kind)));
            }
            Line::from(spans)
        })
        .collect()
}

fn draw_toolbar(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    file: &crate::app::FileTab,
    app: &App,
) {
    let mut spans = vec![
        Span::raw("  "),
        Span::styled(file.path.clone(), Style::default().fg(theme.text)),
    ];
    if file.dirty {
        spans.push(Span::styled(
            " ●",
            Style::default()
                .fg(theme.badge_modified)
                .add_modifier(Modifier::BOLD),
        ));
    }
    let hints = if app.file_editing {
        "ctrl+s save   esc view mode   "
    } else {
        "enter edit   "
    };
    right_align(
        &mut spans,
        area.width as usize,
        hints,
        Style::default().fg(theme.dim),
    );
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(theme.editor_bg)),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ThemeKind;
    use crate::input::Input;
    use ratatui::style::Color;

    fn file(path: &str, text: &str) -> FileTab {
        let mut input = Input::default();
        input.set(text);
        FileTab {
            path: path.to_string(),
            input,
            original: text.to_string(),
            dirty: false,
            offset: 0,
        }
    }

    #[test]
    fn rust_lines_get_keyword_colours() {
        let file = file("main.rs", "fn main() { let x = 1; }");
        let (lines, _) = file.input.layout_with_source(80);
        let theme = Theme::for_kind(ThemeKind::Dark);
        let rows = render_lines(&file, &lines, 0, 10, &theme);
        let colours: Vec<Color> = rows[0]
            .spans
            .iter()
            .filter_map(|span| span.style.fg)
            .collect();
        assert!(colours.contains(&theme.syntax_keyword));
        assert!(colours.contains(&theme.syntax_number));
    }

    #[test]
    fn wrapped_markdown_keeps_the_heading_colour() {
        let file = file("README.md", "# a heading that wraps over lines");
        let (lines, _) = file.input.layout_with_source(8);
        assert!(lines.len() > 1);
        let theme = Theme::for_kind(ThemeKind::Dark);
        let rows = render_lines(&file, &lines, 0, 10, &theme);
        for row in rows {
            for span in row.spans {
                if !span.content.trim().is_empty() {
                    assert_eq!(span.style.fg, Some(theme.syntax_heading));
                }
            }
        }
    }

    #[test]
    fn plain_text_files_are_not_tokenised() {
        let file = file("notes.txt", "fn main");
        let (lines, _) = file.input.layout_with_source(80);
        let theme = Theme::for_kind(ThemeKind::Dark);
        let rows = render_lines(&file, &lines, 0, 10, &theme);
        assert_eq!(rows[0].spans.len(), 1);
        assert_eq!(rows[0].spans[0].content, "fn main");
        assert_eq!(rows[0].spans[0].style.fg, None);
    }
}
