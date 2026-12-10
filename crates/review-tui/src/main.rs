//! review-tui (CamCraftLabs#31): the maintainer's queue of PR cards.
//!   review-tui [--rules FILE] <cards-dir>
//! `<cards-dir>` is the cache of `review-card build` (`pr-<N>/<head>/card.json`).
//! The queue holds the PRs that wait for the maintainer's word by the rules
//! of `coor digest` (CamCraftLabs#180): the built-in Camcraft profile, or the
//! rules file of `--rules` (the same format).
//! Sign, hold and ask are dry runs: the lines that they would post are
//! recorded and printed when the TUI ends. Nothing is sent.

use std::io;
use std::process::ExitCode;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use review_tui::app::{App, load_with};
use review_tui::digest::{camcraft, rules};
use review_tui::post::{now_secs, utc_date};
use review_tui::ui::draw;

const USAGE: &str = "usage: review-tui [--rules FILE] <cards-dir>";

/// The cards directory and the digest rules of the arguments.
fn parse(args: &[String]) -> Result<(String, rules::DigestRules), String> {
    match args {
        [dir] => Ok((dir.clone(), camcraft()?)),
        [flag, file, dir] if flag == "--rules" => {
            let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
            Ok((dir.clone(), rules::parse(&text, file)?))
        }
        _ => Err(USAGE.to_string()),
    }
}

fn run(args: &[String]) -> Result<Vec<String>, String> {
    let (dir, rules) = parse(args)?;
    let (entries, skipped) = load_with(std::path::Path::new(&dir), &rules)?;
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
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
