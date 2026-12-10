//! review-tui (CamCraftLabs#31): the maintainer's queue of PR cards.
//!   review-tui [--rules FILE] <cards-dir>
//! `<cards-dir>` is the cache of `review-card build` (`pr-<N>/<head>/card.json`).
//! The queue holds the PRs that wait for the maintainer's word by the rules
//! of `coor digest` (CamCraftLabs#180): the built-in Camcraft profile, or the
//! rules file of `--rules` (the same format).
//! The `v` view shows a card's PNG pairs inline in kitty, WezTerm and iTerm2
//! (CamCraftLabs#182); `REVIEW_TUI_IMAGES=kitty|iterm2|off` overrides the
//! detection. Elsewhere it shows the block plot.
//! Sign, hold and ask are dry runs: the lines that they would post are
//! recorded and printed when the TUI ends. Nothing is sent.

use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::layout::Rect;
use review_tui::app::{App, load_with};
use review_tui::digest::{camcraft, rules};
use review_tui::graphics;
use review_tui::post::{now_secs, utc_date};
use review_tui::ui::{draw, images};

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
    app.graphics = graphics::detect(|k| std::env::var(k).ok());
    if !skipped.is_empty() {
        app.message = format!("skipped unreadable card(s): {}", skipped.join("; "));
    }
    let mut term = ratatui::init();
    let res = loop_events(&mut term, &mut app);
    ratatui::restore();
    res.map_err(|e| format!("terminal: {e}"))?;
    Ok(app.log)
}

type Shown = Vec<(u16, u16, u16, u16, std::path::PathBuf)>;

fn loop_events(term: &mut ratatui::DefaultTerminal, app: &mut App) -> io::Result<()> {
    let mut shown: Shown = Vec::new();
    let res = (|| loop {
        term.draw(|f| draw(f, app))?;
        show_images(term, app, &mut shown)?;
        if !event::poll(Duration::from_millis(250))? {
            continue;
        }
        if let Event::Key(k) = event::read()?
            && k.kind == KeyEventKind::Press
            && app.key(k.code)
        {
            return Ok(());
        }
    })();
    if let (Some(p), false) = (app.graphics, shown.is_empty()) {
        let mut out = io::stdout();
        out.write_all(graphics::clear(p))?;
        out.flush()?;
    }
    res
}

/// Puts the inline images of the screen (CamCraftLabs#182) once they
/// change: the old ones are removed and the screen drawn again in full
/// first, so no image stays over text that replaced it.
fn show_images(
    term: &mut ratatui::DefaultTerminal,
    app: &mut App,
    shown: &mut Shown,
) -> io::Result<()> {
    let Some(p) = app.graphics else {
        return Ok(());
    };
    let size = term.size()?;
    let want = images(app, Rect::new(0, 0, size.width, size.height));
    if want == *shown {
        return Ok(());
    }
    let mut out = io::stdout();
    if !shown.is_empty() {
        out.write_all(graphics::clear(p))?;
        out.flush()?;
        term.clear()?;
        term.draw(|f| draw(f, app))?;
    }
    let mut placed = Vec::new();
    for (x, y, c, r, file) in &want {
        match std::fs::read(file) {
            Ok(png) => placed.push((*x, *y, *c, *r, png)),
            Err(e) => app.message = format!("image unreadable: {}: {e}", file.display()),
        }
    }
    out.write_all(&graphics::place(p, &placed))?;
    out.flush()?;
    *shown = want;
    Ok(())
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
