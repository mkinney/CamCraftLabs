//! Drawing (CamCraftLabs#31): the queue, the card, the diff, the toolpath
//! view and the confirmation line, with ratatui widgets.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use review_card::Risk;
use review_card::card::{Card, Status};
use review_card::checks::CheckStatus;

use crate::app::{App, Entry, InputKind, Mode};
use crate::digest::{Queue, render};
use crate::post::{Action, dry_run, parse_iso};

fn age(now: u64, e: &Entry) -> String {
    let t = e.card.meta.as_ref().and_then(|m| parse_iso(&m.created_at));
    match t {
        Some(t) if now >= t => {
            let h = (now - t) / 3600;
            if h >= 48 {
                format!("{}d", h / 24)
            } else {
                format!("{h}h")
            }
        }
        _ => "?".to_string(),
    }
}

fn ci(e: &Entry) -> String {
    e.card.meta.as_ref().map_or("ci ?".to_string(), |m| {
        let c = &m.ci;
        if c.failed > 0 {
            format!("ci FAIL {}", c.failed)
        } else if c.pending > 0 {
            "ci wait".to_string()
        } else if c.passed == 0 {
            // No check is not a pass (coor digest: "CI unknown").
            "ci none".to_string()
        } else {
            "ci ok".to_string()
        }
    })
}

fn risk_style(r: Risk) -> Style {
    match r {
        Risk::A => Style::default().fg(Color::Green),
        Risk::B => Style::default().fg(Color::Yellow),
    }
}

pub fn draw(f: &mut Frame, app: &App) {
    let rows = Layout::vertical([Constraint::Min(3), Constraint::Length(3)]).split(f.area());
    match &app.mode {
        Mode::Detail => detail(f, rows[0], app),
        Mode::Diff => diff(f, rows[0], app),
        Mode::Toolpath => toolpath(f, rows[0], app),
        Mode::Confirm(actions) => confirm(f, rows[0], app, actions),
        _ => queue(f, rows[0], app),
    }
    footer(f, rows[1], app);
}

fn queue(f: &mut Frame, area: Rect, app: &App) {
    let vis = app.visible();
    let items: Vec<ListItem> = vis
        .iter()
        .map(|e| {
            let c = &e.card;
            let mark = if app.marked.contains(&c.pr) {
                "[x]"
            } else {
                "[ ]"
            };
            let m = c.meta.as_ref();
            let line = format!(
                "{mark} {:?} #{:<5} {:>4} {:<8} {} {:<40}",
                c.risk,
                c.pr,
                age(app.now, e),
                ci(e),
                digest_cell(e),
                m.map_or("", |m| m.title.as_str()),
            );
            ListItem::new(Line::styled(line, risk_style(c.risk)))
        })
        .collect();
    let title = format!(
        " Queue: {} of {} PRs, filter `{}`; {} left: they do not wait for the maintainer ",
        vis.len(),
        app.entries.len(),
        app.filter,
        app.left.len()
    );
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
    f.render_stateful_widget(
        list,
        area,
        &mut ListState::default().with_selected(Some(app.sel)),
    );
}

/// The digest mark, the reviews and the wait reasons of a queue line.
fn digest_cell(e: &Entry) -> String {
    match &e.queue {
        Queue::Waits { entry, .. } => format!(
            "{:<8} {} rev {}/{} waits: {} |",
            render::mark(entry),
            render::priority(entry),
            entry.counted.len(),
            entry.needed,
            render::reasons(entry)
        ),
        _ => format!(
            "{:<8} rev {} |",
            "unread",
            e.card.reviews.as_ref().map_or(0, |r| r.counted)
        ),
    }
}

/// The digest block of a card: the three lines of `coor digest` and its
/// notes, or why the digest could not read the card.
fn digest_lines(e: &Entry, date: &str) -> Vec<Line<'static>> {
    match &e.queue {
        Queue::Waits { entry, notes } => {
            let style = Style::default().fg(if entry.reviewed() {
                Color::Green
            } else {
                Color::Yellow
            });
            let mut v: Vec<Line> = render::entry_block(entry, date)
                .lines()
                .map(|l| Line::styled(l.to_string(), style))
                .collect();
            v.extend(notes.iter().map(|n| Line::from(format!("note: {n}"))));
            v
        }
        Queue::Unread(why) => vec![Line::styled(
            format!("digest: not read ({why}); the card stays in the queue"),
            Style::default().fg(Color::DarkGray),
        )],
        Queue::Leaves(why) => vec![Line::from(format!("digest: does not wait ({why})"))],
    }
}

fn card_lines(c: &Card) -> Vec<Line<'static>> {
    let mut v = Vec::new();
    if let Some(m) = &c.meta {
        v.push(Line::from(format!("#{} {}", c.pr, m.title)));
        v.push(Line::from(format!(
            "author {} · created {} · labels {}",
            m.author,
            m.created_at,
            m.labels.join(", ")
        )));
    }
    v.push(Line::from(format!("head {}", c.head)));
    v.push(Line::from(vec![
        Span::raw("risk class "),
        Span::styled(
            format!("{:?}", c.risk),
            risk_style(c.risk).add_modifier(Modifier::BOLD),
        ),
        Span::raw(match c.risk {
            Risk::A => "  (all output byte-identical, or refusals only)",
            Risk::B => "  (output changed)",
        }),
    ]));
    let n = &c.counts;
    v.push(Line::from(format!(
        "outputs {}: {} identical, {} changed, {} added, {} removed",
        n.total, n.identical, n.changed, n.added, n.removed
    )));
    for o in c.outputs.iter().filter(|o| o.status != Status::Identical) {
        v.push(Line::from(format!(
            "  {:?} {} (+{} -{})",
            o.status, o.path, o.added, o.removed
        )));
    }
    v.push(Line::from("checks"));
    for k in &c.checks {
        let (tag, col) = match k.status {
            CheckStatus::Pass => ("pass", Color::Green),
            CheckStatus::Fail => ("FAIL", Color::Red),
            CheckStatus::Incomplete => ("incomplete", Color::Yellow),
            CheckStatus::NotRun => ("not run", Color::DarkGray),
        };
        v.push(Line::from(vec![
            Span::raw(format!("  {}: ", k.name)),
            Span::styled(tag, Style::default().fg(col)),
            Span::raw(format!(" - {}", k.detail)),
        ]));
        for l in &k.findings {
            v.push(Line::from(format!("    {l}")));
        }
        for file in k.files.iter().filter(|x| x.errors + x.warnings > 0) {
            v.push(Line::from(format!("    {} ({})", file.path, file.rules)));
            v.extend(
                file.findings
                    .iter()
                    .map(|l| Line::from(format!("      {l}"))),
            );
        }
    }
    match &c.reviews {
        Some(r) => {
            let checked = if r.collaborators_checked {
                "by collaborators"
            } else {
                "collaborators not checked"
            };
            v.push(Line::from(format!(
                "reviews at this head: {} ({checked})",
                r.counted
            )));
            for e in &r.entries {
                let at = if e.at_head { "this head" } else { "other head" };
                let outsider = if e.collaborator == Some(false) {
                    " [not a collaborator: not counted]"
                } else {
                    ""
                };
                v.push(Line::from(format!(
                    "  {} {} [{}]{outsider} {}",
                    e.author,
                    e.state,
                    at,
                    e.verdict.clone().unwrap_or_default()
                )));
                v.extend(e.excerpt.iter().map(|l| Line::from(format!("      {l}"))));
            }
        }
        None => v.push(Line::from("reviews: not fetched")),
    }
    v
}

fn detail(f: &mut Frame, area: Rect, app: &App) {
    let lines = app
        .current()
        .map(|e| {
            let mut v = digest_lines(e, &app.date);
            v.extend(card_lines(&e.card));
            v
        })
        .unwrap_or_default();
    let p = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL).title(" Card "))
        .wrap(Wrap { trim: false })
        .scroll((app.scroll, 0));
    f.render_widget(p, area);
}

fn diff(f: &mut Frame, area: Rect, app: &App) {
    let lines: Vec<Line> = app
        .diff_text()
        .lines()
        .map(|l| {
            let col = match l.chars().next() {
                Some('+') => Color::Green,
                Some('-') => Color::Red,
                Some('=' | '@') => Color::Cyan,
                _ => Color::Reset,
            };
            Line::styled(l.to_string(), Style::default().fg(col))
        })
        .collect();
    let p = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" NC diff of the changed outputs "),
        )
        .scroll((app.scroll, 0));
    f.render_widget(p, area);
}

fn toolpath(f: &mut Frame, area: Rect, app: &App) {
    let v = app
        .current()
        .map(|e| crate::plots::view(e, app.graphics))
        .unwrap_or_default();
    let title = if v.plot_images {
        " Toolpath (images, XY) "
    } else {
        " Toolpath (block plot, XY) "
    };
    let p = Paragraph::new(v.lines.join("\n"))
        .block(Block::default().borders(Borders::ALL).title(title))
        .scroll((app.scroll, 0));
    f.render_widget(p, area);
}

/// The inline images to put on a screen of `size` after it is drawn
/// (CamCraftLabs#182): (column, row, columns, rows, file), in screen cells.
/// Only in the toolpath view, and only images that fit whole inside its
/// border at the current scroll, with room for both sides of their pair.
pub fn images(app: &App, size: Rect) -> Vec<(u16, u16, u16, u16, std::path::PathBuf)> {
    let (Mode::Toolpath, Some(e)) = (&app.mode, app.current()) else {
        return Vec::new();
    };
    let area = Layout::vertical([Constraint::Min(3), Constraint::Length(3)]).split(size)[0];
    let inner = Block::default().borders(Borders::ALL).inner(area);
    let top = usize::from(app.scroll);
    crate::plots::view(e, app.graphics)
        .images
        .into_iter()
        .filter(|p| {
            p.line >= top
                && p.line + usize::from(p.rows) <= top + usize::from(inner.height)
                // both sides of a pair or neither
                && 2 * p.cols + 3 <= inner.width
        })
        .map(|p| {
            let y = inner.y + (p.line - top) as u16;
            (inner.x + p.col, y, p.cols, p.rows, p.file)
        })
        .collect()
}

/// The confirmation: every action of the batch, one line each, then the prompt.
fn confirm(f: &mut Frame, area: Rect, app: &App, actions: &[Action]) {
    let mut lines: Vec<String> = Vec::new();
    for a in actions {
        match dry_run(a, &app.date) {
            Ok(l) => lines.extend(l),
            Err(e) => lines.push(format!("error: {e}")),
        }
    }
    lines.push(String::new());
    lines.push(format!(
        "{} action(s). Press y to record the dry run, n to cancel. Nothing is sent.",
        actions.len()
    ));
    let p = Paragraph::new(lines.join("\n"))
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Confirm (DRY RUN) "),
        );
    f.render_widget(p, area);
}

fn footer(f: &mut Frame, area: Rect, app: &App) {
    let text = match &app.mode {
        Mode::Input(k, t) => {
            let what = match k {
                InputKind::Filter => "filter",
                InputKind::Words => "your words for the sign line",
                InputKind::BatchWords => "your words for all marked PRs",
                InputKind::Question => "your question",
            };
            format!("{what}: {t}_   (Enter ok, Esc cancel)")
        }
        Mode::Confirm(_) => "[y] record dry run   [n] / Esc cancel".to_string(),
        _ if !app.message.is_empty() => app.message.clone(),
        _ => "j/k move  / filter  Enter card  d diff  v toolpath  s sign  S sign marked  space mark  h hold  a ask  q quit  (DRY RUN: nothing is posted)".to_string(),
    };
    let p = Paragraph::new(text)
        .wrap(Wrap { trim: false })
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(p, area);
}
