//! review-tui (CamCraftLabs#31): the maintainer's queue of PR cards.
//!   review-tui <cards-dir>
//! `<cards-dir>` is the cache of `review-card build` (`pr-<N>/<head>/card.json`).
//! Sign, hold and ask are dry runs: the lines that they would post are
//! recorded and printed when the TUI ends. Nothing is sent.

use std::io;
use std::process::ExitCode;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use review_tui::app::{App, load};
use review_tui::post::{now_secs, utc_date};
use review_tui::ui::draw;

fn run(dir: &str) -> Result<Vec<String>, String> {
    let (entries, skipped) = load(std::path::Path::new(dir))?;
    if entries.is_empty() {
        return Err(format!("{dir}: no cards (pr-<N>/<head>/card.json)"));
    }
    let now = now_secs();
    let mut app = App::new(entries, now, utc_date(now));
    if !skipped.is_empty() {
        app.message = format!("skipped unreadable card(s): {}", skipped.join("; "));
    }
    let mut term = ratatui::init();
    let res = loop_events(&mut term, &mut app);
    ratatui::restore();
    res.map_err(|e| format!("terminal: {e}"))?;
    Ok(app.log)
}

fn loop_events(term: &mut ratatui::DefaultTerminal, app: &mut App) -> io::Result<()> {
    loop {
        term.draw(|f| draw(f, app))?;
        if !event::poll(Duration::from_millis(250))? {
            continue;
        }
        if let Event::Key(k) = event::read()?
            && k.kind == KeyEventKind::Press
            && app.key(k.code)
        {
            return Ok(());
        }
    }
}

fn main() -> ExitCode {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: review-tui <cards-dir>");
        return ExitCode::from(2);
    };
    match run(&dir) {
        Ok(log) => {
            for l in log {
                println!("{l}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("review-tui: {e}");
            ExitCode::from(2)
        }
    }
}
