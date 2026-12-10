//! State and key handling of the TUI (CamCraftLabs#31). No terminal is
//! needed here, so the tests drive it with keys. Sign, hold and ask end in
//! `post::dry_run`: nothing is ever sent.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ratatui::crossterm::event::KeyCode;
use review_card::card::{Card, Status};
use review_card::{Risk, read};

use crate::digest::{DigestRules, Queue, camcraft, judge_card, render};
use crate::post::{Action, REPO, dry_run, parse_iso};

pub struct Entry {
    pub card: Card,
    pub dir: PathBuf,
    /// The card by the digest rules (CamCraftLabs#180).
    pub queue: Queue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputKind {
    Filter,
    Words,
    BatchWords,
    Question,
}

/// Most PRs one batch sign takes: the confirmation pane shows them all, without scrolling.
pub const MAX_BATCH: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Queue,
    Detail,
    Diff,
    Toolpath,
    Input(InputKind, String),
    /// Actions waiting for `y`.
    Confirm(Vec<Action>),
}

pub struct App {
    pub entries: Vec<Entry>,
    pub filter: String,
    /// Index in the visible list.
    pub sel: usize,
    pub marked: BTreeSet<u64>,
    pub mode: Mode,
    /// Where `Esc` goes back to from an input or a confirmation.
    pub back: Mode,
    /// Every dry-run line, newest last; printed when the TUI ends.
    pub log: Vec<String>,
    pub message: String,
    pub scroll: u16,
    pub date: String,
    pub now: u64,
    /// The cards whose PR does not wait for the maintainer: PR and why.
    pub left: Vec<(u64, String)>,
    /// The image protocol of the terminal (CamCraftLabs#182); none: block plot.
    pub graphics: Option<crate::graphics::Protocol>,
}

/// Loads the newest card of each PR under `dir/pr-<N>/<head>/card.json`,
/// judged by the built-in digest rules. A PR whose card cannot be read is
/// skipped; the second value tells which.
pub fn load(dir: &Path) -> Result<(Vec<Entry>, Vec<String>), String> {
    load_with(dir, &camcraft()?)
}

/// `load` with these digest rules.
pub fn load_with(dir: &Path, rules: &DigestRules) -> Result<(Vec<Entry>, Vec<String>), String> {
    let mut out = Vec::new();
    let mut skipped = Vec::new();
    let top = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for pr in top
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("pr-") && e.path().is_dir())
    {
        let name = pr.file_name().to_string_lossy().into_owned();
        let heads = match std::fs::read_dir(pr.path()) {
            Ok(h) => h,
            Err(e) => {
                skipped.push(format!("{name}: {e}"));
                continue;
            }
        };
        let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
        for head in heads.flatten() {
            let json = head.path().join("card.json");
            if let Ok(t) = std::fs::metadata(&json).and_then(|m| m.modified())
                && best.as_ref().is_none_or(|(b, _)| t > *b)
            {
                best = Some((t, head.path()));
            }
        }
        if let Some((_, d)) = best {
            match read(&d) {
                Ok(card) => {
                    let queue = judge_card(&d, card.pr, &card.head, rules, REPO);
                    out.push(Entry {
                        card,
                        dir: d,
                        queue,
                    });
                }
                Err(e) => skipped.push(format!("{name}: {e}")),
            }
        }
    }
    Ok((out, skipped))
}

impl App {
    pub fn new(entries: Vec<Entry>, now: u64, date: String) -> App {
        // A card whose PR does not wait leaves the queue.
        let (mut entries, gone): (Vec<Entry>, Vec<Entry>) = entries
            .into_iter()
            .partition(|e| !matches!(e.queue, Queue::Leaves(_)));
        let mut left: Vec<(u64, String)> = gone
            .into_iter()
            .filter_map(|e| match e.queue {
                Queue::Leaves(why) => Some((e.card.pr, why)),
                _ => None,
            })
            .collect();
        left.sort();
        // Class A first, then the digest order: REVIEWED first, then the
        // priority, then the oldest PR, then by number. An unread card has
        // no mark and no priority.
        entries.sort_by_key(|e| {
            let digest = match &e.queue {
                Queue::Waits { entry, .. } => render::order_key(entry),
                _ => {
                    let age = e
                        .card
                        .meta
                        .as_ref()
                        .and_then(|m| parse_iso(&m.created_at))
                        .unwrap_or(u64::MAX);
                    (true, usize::MAX, age, e.card.pr)
                }
            };
            (e.card.risk == Risk::B, digest)
        });
        App {
            entries,
            filter: String::new(),
            sel: 0,
            marked: BTreeSet::new(),
            mode: Mode::Queue,
            back: Mode::Queue,
            log: Vec::new(),
            message: String::new(),
            scroll: 0,
            date,
            now,
            left,
            graphics: None,
        }
    }

    /// Entries that match the filter (PR number, title, author, an output path).
    pub fn visible(&self) -> Vec<&Entry> {
        let f = self.filter.to_lowercase();
        self.entries
            .iter()
            .filter(|e| {
                f.is_empty() || {
                    let c = &e.card;
                    let m = c.meta.as_ref();
                    format!(
                        "#{} {} {} {}",
                        c.pr,
                        m.map_or("", |m| m.title.as_str()),
                        m.map_or("", |m| m.author.as_str()),
                        c.outputs
                            .iter()
                            .filter(|o| o.status != Status::Identical)
                            .map(|o| o.path.as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                    .to_lowercase()
                    .contains(&f)
                }
            })
            .collect()
    }

    pub fn current(&self) -> Option<&Entry> {
        self.visible().get(self.sel).copied()
    }

    /// The diff text of the selected card: each changed output, headed by its path.
    pub fn diff_text(&self) -> String {
        let Some(e) = self.current() else {
            return String::new();
        };
        let mut s = String::new();
        for o in e
            .card
            .outputs
            .iter()
            .filter(|o| o.status != Status::Identical)
        {
            s.push_str(&format!(
                "=== {:?} {} (+{} -{})\n",
                o.status, o.path, o.added, o.removed
            ));
            if let Some(f) = &o.diff_file {
                match std::fs::read_to_string(e.dir.join(f)) {
                    Ok(t) => s.push_str(&t),
                    Err(err) => s.push_str(&format!("(diff file unreadable: {err})\n")),
                }
            }
        }
        if s.is_empty() {
            s.push_str("All outputs are byte-identical: no diff.\n");
        }
        s
    }

    /// Handles one key. Returns true when the TUI should end.
    pub fn key(&mut self, k: KeyCode) -> bool {
        self.message.clear();
        match self.mode.clone() {
            Mode::Input(kind, text) => self.input_key(kind, text, k),
            Mode::Confirm(actions) => self.confirm_key(actions, k),
            Mode::Queue | Mode::Detail => return self.main_key(k),
            Mode::Diff | Mode::Toolpath => self.view_key(k),
        }
        false
    }

    fn main_key(&mut self, k: KeyCode) -> bool {
        let n = self.visible().len();
        let in_queue = self.mode == Mode::Queue;
        match k {
            KeyCode::Char('q') if in_queue => return true,
            KeyCode::Char('q') | KeyCode::Esc => self.mode = Mode::Queue,
            KeyCode::Char('j') | KeyCode::Down if in_queue => {
                self.sel = (self.sel + 1).min(n.saturating_sub(1));
            }
            KeyCode::Char('k') | KeyCode::Up if in_queue => self.sel = self.sel.saturating_sub(1),
            KeyCode::Char('/') if in_queue => {
                self.back = Mode::Queue;
                self.mode = Mode::Input(InputKind::Filter, self.filter.clone());
            }
            KeyCode::Enter if in_queue => self.open(Mode::Detail),
            KeyCode::Char('d') => self.open(Mode::Diff),
            KeyCode::Char('v') => self.open(Mode::Toolpath),
            KeyCode::Char(' ') if in_queue => self.mark(),
            KeyCode::Char('s') => self.ask_input(InputKind::Words),
            KeyCode::Char('S') => self.ask_input(InputKind::BatchWords),
            KeyCode::Char('a') => self.ask_input(InputKind::Question),
            KeyCode::Char('h') => {
                if let Some(pr) = self.current().map(|e| e.card.pr) {
                    self.back = self.mode.clone();
                    self.mode = Mode::Confirm(vec![Action::Hold { pr }]);
                }
            }
            _ => {}
        }
        false
    }

    fn open(&mut self, m: Mode) {
        if self.current().is_some() {
            self.mode = m;
            self.scroll = 0;
        }
    }

    fn mark(&mut self) {
        let Some(e) = self.current() else { return };
        let (pr, risk) = (e.card.pr, e.card.risk);
        if risk != Risk::A {
            self.message = format!("#{pr} is class B: sign it one at a time with `s`");
        } else if !self.marked.remove(&pr) {
            self.marked.insert(pr);
        }
    }

    fn ask_input(&mut self, kind: InputKind) {
        if kind == InputKind::BatchWords && self.marked.is_empty() {
            self.message = "mark class A PRs with space first".to_string();
        } else if self.current().is_some() {
            self.back = self.mode.clone();
            self.mode = Mode::Input(kind, String::new());
        }
    }

    fn view_key(&mut self, k: KeyCode) {
        match k {
            KeyCode::Char('q') | KeyCode::Esc => self.mode = Mode::Queue,
            KeyCode::Char('j') | KeyCode::Down => self.scroll = self.scroll.saturating_add(1),
            KeyCode::Char('k') | KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
            _ => {}
        }
    }

    fn input_key(&mut self, kind: InputKind, mut text: String, k: KeyCode) {
        match k {
            KeyCode::Esc => self.mode = self.back.clone(),
            KeyCode::Char(c) => text.push(c),
            KeyCode::Backspace => {
                text.pop();
            }
            KeyCode::Enter => return self.input_done(kind, text),
            _ => {}
        }
        if kind == InputKind::Filter {
            self.filter = text.clone();
            self.sel = 0;
        }
        if matches!(self.mode, Mode::Input(..)) {
            self.mode = Mode::Input(kind, text);
        }
    }

    fn input_done(&mut self, kind: InputKind, text: String) {
        let Some(cur) = self.current().map(|e| (e.card.pr, e.card.head.clone())) else {
            self.mode = Mode::Queue;
            return;
        };
        let actions: Vec<Action> = match kind {
            InputKind::Filter => {
                self.mode = Mode::Queue;
                return;
            }
            InputKind::Words => vec![Action::Sign {
                pr: cur.0,
                head: cur.1,
                words: text,
            }],
            InputKind::Question => vec![Action::Ask { pr: cur.0, text }],
            InputKind::BatchWords => self
                .entries
                .iter()
                .filter(|e| self.marked.contains(&e.card.pr) && e.card.risk == Risk::A)
                .map(|e| Action::Sign {
                    pr: e.card.pr,
                    head: e.card.head.clone(),
                    words: text.clone(),
                })
                .collect(),
        };
        // The confirmation pane does not scroll: a batch must fit on it.
        if actions.len() > MAX_BATCH {
            self.message = format!(
                "{} PRs are marked; sign at most {MAX_BATCH} at once so every line is seen",
                actions.len()
            );
            self.mode = self.back.clone();
            return;
        }
        // Show the exact lines first; a bad input is told now, not after `y`.
        match actions
            .iter()
            .map(|a| dry_run(a, &self.date))
            .collect::<Result<Vec<_>, _>>()
        {
            Ok(_) => self.mode = Mode::Confirm(actions),
            Err(e) => {
                self.message = e;
                self.mode = self.back.clone();
            }
        }
    }

    fn confirm_key(&mut self, actions: Vec<Action>, k: KeyCode) {
        match k {
            KeyCode::Char('y') => {
                let mut errors = Vec::new();
                for a in &actions {
                    match dry_run(a, &self.date) {
                        Ok(lines) => self.log.extend(lines),
                        Err(e) => errors.push(e),
                    }
                    if let Action::Sign { pr, .. } = a {
                        self.marked.remove(pr);
                    }
                }
                self.message = format!(
                    "{} dry run(s) recorded; nothing was sent",
                    actions.len() - errors.len()
                );
                if !errors.is_empty() {
                    self.message += &format!("; failed: {}", errors.join("; "));
                }
                self.mode = self.back.clone();
            }
            KeyCode::Char('n') | KeyCode::Esc => self.mode = self.back.clone(),
            _ => {}
        }
    }
}
