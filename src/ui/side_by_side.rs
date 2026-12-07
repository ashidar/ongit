//! Side-by-side diff rendering: deletions on the left, additions on the right,
//! aligned the way VS Code pairs changed lines.

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::git::diff::{DiffLine, FileDiff, LineKind};
use crate::ui::diff::{
    RenderedRow, action_span, expand_tabs, gap_row, gutter_glyph, hunk_line, number_width,
};
use crate::ui::pad_spans;
use crate::ui::theme::Theme;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build(
    diff: &FileDiff,
    width: usize,
    action: &str,
    theme: &Theme,
    hunk_rows: &[usize],
    line_rows: &[Vec<usize>],
    mode_row: Option<usize>,
    gaps: &[(usize, usize, usize)],
    hover_gap: Option<usize>,
    staged: bool,
    can_stage_line: bool,
    hover: Option<usize>,
) -> Vec<RenderedRow> {
    let mut rows = Vec::new();
    let mut gap_index = 0usize;
    let number_width = number_width(diff);
    let left_width = width.saturating_sub(1) / 2;
    let right_width = width.saturating_sub(1 + left_width);

    if let (Some(mode), Some(row)) = (&diff.mode_change, mode_row) {
        let mut spans = vec![Span::styled(
            format!(" {mode}"),
            Style::default().fg(theme.dim),
        )];
        pad_spans(&mut spans, width, Style::default());
        rows.push(RenderedRow {
            line: Line::from(spans),
            hunk: None,
            diff: vec![row],
            hits: vec![(0, width, row)],
            actions: Vec::new(),
            gap: None,
        });
    }

    for (hunk_index, hunk) in diff.hunks.iter().enumerate() {
        while gap_index < gaps.len() && gaps[gap_index].0 == hunk_index {
            let (_, hidden, line) = gaps[gap_index];
            rows.push(gap_row(hidden, line, width, theme, hover_gap == Some(line)));
            gap_index += 1;
        }
        rows.push(RenderedRow {
            line: hunk_line(hunk, width, action, theme),
            hunk: Some(hunk_index),
            diff: vec![hunk_rows[hunk_index]],
            hits: Vec::new(),
            actions: Vec::new(),
            gap: None,
        });

        let lines = &hunk.lines;
        let mut index = 0;
        while index < lines.len() {
            match lines[index].kind {
                LineKind::Context => {
                    rows.push(pair(
                        hunk_index,
                        lines,
                        Some(index),
                        Some(index),
                        left_width,
                        right_width,
                        number_width,
                        theme,
                        line_rows,
                        staged,
                        can_stage_line,
                        hover,
                    ));
                    index += 1;
                }
                LineKind::Note => {
                    let row = line_rows[hunk_index][index];
                    rows.push(note_row(&lines[index].text, width, row, theme));
                    index += 1;
                }
                _ => {
                    let mut deletions = Vec::new();
                    let mut additions = Vec::new();
                    let mut notes = Vec::new();
                    while index < lines.len() && lines[index].kind != LineKind::Context {
                        match lines[index].kind {
                            LineKind::Del => deletions.push(index),
                            LineKind::Add => additions.push(index),
                            LineKind::Note => notes.push(index),
                            _ => {}
                        }
                        index += 1;
                    }
                    for position in 0..deletions.len().max(additions.len()) {
                        rows.push(pair(
                            hunk_index,
                            lines,
                            deletions.get(position).copied(),
                            additions.get(position).copied(),
                            left_width,
                            right_width,
                            number_width,
                            theme,
                            line_rows,
                            staged,
                            can_stage_line,
                            hover,
                        ));
                    }
                    for note in notes {
                        let row = line_rows[hunk_index][note];
                        rows.push(note_row(&lines[note].text, width, row, theme));
                    }
                }
            }
        }
    }

    while gap_index < gaps.len() {
        let (_, hidden, line) = gaps[gap_index];
        rows.push(gap_row(hidden, line, width, theme, hover_gap == Some(line)));
        gap_index += 1;
    }

    rows
}

#[allow(clippy::too_many_arguments)]
fn pair(
    hunk: usize,
    lines: &[DiffLine],
    left: Option<usize>,
    right: Option<usize>,
    left_width: usize,
    right_width: usize,
    number_width: usize,
    theme: &Theme,
    line_rows: &[Vec<usize>],
    staged: bool,
    can_stage_line: bool,
    hover: Option<usize>,
) -> RenderedRow {
    let left_row = left.map(|index| line_rows[hunk][index]);
    let right_row = right.map(|index| line_rows[hunk][index]);
    let left_glyph = left.and_then(|index| gutter_glyph(lines[index].kind, staged, can_stage_line));
    let right_glyph =
        right.and_then(|index| gutter_glyph(lines[index].kind, staged, can_stage_line));

    let mut spans = cell(
        left.map(|index| &lines[index]),
        Side::Left,
        left_width,
        number_width,
        theme,
        left_glyph,
        left_row.is_some() && left_row == hover,
    );
    spans.push(Span::styled(
        "│",
        Style::default().fg(theme.panel_border).bg(theme.editor_bg),
    ));
    spans.extend(cell(
        right.map(|index| &lines[index]),
        Side::Right,
        right_width,
        number_width,
        theme,
        right_glyph,
        right_row.is_some() && right_row == hover,
    ));

    let mut diff = Vec::new();
    if let Some(row) = left_row {
        diff.push(row);
    }
    if let Some(row) = right_row
        && !diff.contains(&row)
    {
        diff.push(row);
    }

    let mut hits = Vec::new();
    if let Some(row) = left_row {
        hits.push((0, left_width, row));
    } else if let Some(row) = right_row {
        hits.push((0, left_width, row));
    }
    if let Some(row) = right_row {
        hits.push((left_width + 1, right_width, row));
    } else if let Some(row) = left_row {
        hits.push((left_width + 1, right_width, row));
    }

    let mut actions = Vec::new();
    if left_glyph.is_some()
        && let Some(row) = left_row
    {
        actions.push((0, 2, row));
    }
    if right_glyph.is_some()
        && let Some(row) = right_row
    {
        actions.push((left_width + 1, 2, row));
    }

    RenderedRow {
        line: Line::from(spans),
        hunk: None,
        diff,
        hits,
        actions,
        gap: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn cell(
    line: Option<&DiffLine>,
    side: Side,
    width: usize,
    number_width: usize,
    theme: &Theme,
    glyph: Option<char>,
    hovered: bool,
) -> Vec<Span<'static>> {
    let kind = line.map(|line| line.kind);
    let (background, foreground) = match (kind, side) {
        (Some(LineKind::Del), Side::Left) => (theme.removed_bg, theme.removed_fg),
        (Some(LineKind::Add), Side::Right) => (theme.added_bg, theme.added_fg),
        _ => (theme.editor_bg, theme.text),
    };

    let number = line.and_then(|line| match side {
        Side::Left => line.old_no,
        Side::Right => line.new_no,
    });
    let sign = match kind {
        Some(LineKind::Del) => '-',
        Some(LineKind::Add) => '+',
        _ => ' ',
    };

    let number_text = number.map(|number| number.to_string()).unwrap_or_default();
    let prefix_width = number_width + 5;
    let text_width = width.saturating_sub(prefix_width);
    let text = line.map(|line| expand_tabs(&line.text)).unwrap_or_default();
    let text = truncate(&text, text_width);
    let used = prefix_width + UnicodeWidthStr::width(text.as_str());

    let mut spans = vec![action_span(glyph, hovered, theme, theme.gutter_bg)];
    spans.push(Span::styled(
        format!("{number_text:>number_width$} "),
        Style::default().fg(theme.dim).bg(theme.gutter_bg),
    ));
    spans.extend([
        Span::styled(
            format!("{sign} "),
            Style::default().fg(foreground).bg(background),
        ),
        Span::styled(text, Style::default().fg(foreground).bg(background)),
    ]);
    if used < width {
        spans.push(Span::styled(
            " ".repeat(width - used),
            Style::default().bg(background),
        ));
    }
    spans
}

fn note_row(text: &str, width: usize, diff_row: usize, theme: &Theme) -> RenderedRow {
    let mut spans = vec![Span::styled(
        format!(" {text}"),
        Style::default().fg(theme.dim),
    )];
    pad_spans(&mut spans, width, Style::default());
    RenderedRow {
        line: Line::from(spans),
        hunk: None,
        diff: vec![diff_row],
        hits: vec![(0, width, diff_row)],
        actions: Vec::new(),
        gap: None,
    }
}

fn truncate(text: &str, max: usize) -> String {
    if UnicodeWidthStr::width(text) <= max {
        return text.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0;
    for ch in text.chars() {
        let width = UnicodeWidthChar::width(ch).unwrap_or(0);
        if used + width > max.saturating_sub(1) {
            break;
        }
        out.push(ch);
        used += width;
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::diff::Hunk;

    fn line(kind: LineKind, text: &str) -> DiffLine {
        DiffLine {
            kind,
            text: text.to_string(),
            old_no: None,
            new_no: None,
        }
    }

    fn row_text(row: &RenderedRow) -> String {
        row.line
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    #[test]
    fn pairs_deletions_and_additions_by_position() {
        let diff = FileDiff {
            path: "f".to_string(),
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 3,
                new_start: 1,
                new_count: 3,
                section: None,
                lines: vec![
                    line(LineKind::Context, "same"),
                    line(LineKind::Del, "old1"),
                    line(LineKind::Del, "old2"),
                    line(LineKind::Add, "new1"),
                    line(LineKind::Context, "tail"),
                ],
            }],
            ..FileDiff::default()
        };
        let theme = Theme::for_kind(crate::config::ThemeKind::Vscode);
        let rows = build(
            &diff,
            60,
            "Stage Hunk",
            &theme,
            &[0],
            &[vec![0, 1, 2, 3, 4]],
            None,
            &[],
            None,
            false,
            true,
            None,
        );

        // header + context + 2 paired rows + context
        assert_eq!(rows.len(), 5);
        let first = row_text(&rows[2]);
        assert!(first.contains("old1"));
        assert!(first.contains("new1"));
        let second = row_text(&rows[3]);
        assert!(second.contains("old2"));
        assert!(!second.contains("new1"));
        assert_eq!(rows[2].diff, vec![1, 3]);
        assert_eq!(rows[2].actions.len(), 2);
        assert!(rows[1].actions.is_empty());
    }

    #[test]
    fn handles_unbalanced_blocks() {
        let diff = FileDiff {
            path: "f".to_string(),
            hunks: vec![Hunk {
                old_start: 1,
                old_count: 1,
                new_start: 1,
                new_count: 3,
                section: None,
                lines: vec![
                    line(LineKind::Del, "gone"),
                    line(LineKind::Add, "a"),
                    line(LineKind::Add, "b"),
                ],
            }],
            ..FileDiff::default()
        };
        let theme = Theme::for_kind(crate::config::ThemeKind::Vscode);
        let rows = build(
            &diff,
            60,
            "Stage Hunk",
            &theme,
            &[0],
            &[vec![0, 1, 2]],
            None,
            &[],
            None,
            false,
            true,
            None,
        );
        assert_eq!(rows.len(), 3);
        assert!(row_text(&rows[1]).contains("gone"));
        assert!(row_text(&rows[1]).contains("a"));
        assert!(row_text(&rows[2]).contains("b"));
        assert_eq!(rows[1].actions.len(), 2);
        assert_eq!(rows[2].actions.len(), 1);
    }
}
