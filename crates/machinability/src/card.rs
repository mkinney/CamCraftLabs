//! The finding card (CamCraftLabs#269), the same in the Markdown output, the static page and the
//! web page: the title in bold, then Where, Measured and Why it matters, then the fixes with their
//! trade-offs, and the sources last, one per line, each web address a link. Each card has two
//! pictures: a close-up of the part's flagged faces and the sketch of its rule.
//! Provenance: our own layout.

use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::geom::Mesh;
use crate::groups::{self, Group};
use crate::text::{one_or, t, tr};
use crate::{closeup, pictures};
use findings::Finding;
use serde::Serialize;

/// One source of a finding: its text, split around the web address when it has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceLine {
    pub before: String,
    pub url: Option<String>,
    pub after: String,
}

impl SourceLine {
    /// The whole line as plain text.
    pub fn text(&self) -> String {
        format!(
            "{}{}{}",
            self.before,
            self.url.as_deref().unwrap_or(""),
            self.after
        )
    }
}

/// Splits one source at its web address. Only http and https addresses count; an address ends at
/// a space or a comma (the sources of rules.json put a comma after it).
fn split_url(s: &str) -> SourceLine {
    let start = s.find("https://").or_else(|| s.find("http://"));
    let plain = || SourceLine {
        before: s.to_string(),
        url: None,
        after: String::new(),
    };
    let Some(i) = start else {
        return plain();
    };
    let rest = &s[i..];
    let end = rest.find([' ', ',', ';']).unwrap_or(rest.len());
    let url = rest[..end].trim_end_matches(['.', ')']);
    if url.len() <= "https://".len() || url.contains(['"', '<', '>', '\'']) {
        return plain();
    }
    SourceLine {
        before: s[..i].to_string(),
        url: Some(url.to_string()),
        after: s[i + url.len()..].to_string(),
    }
}

/// The sources of a finding, one per entry (rules.json separates them with "; ").
pub fn sources(f: &Finding) -> Vec<SourceLine> {
    f.why
        .source
        .show()
        .split("; ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(split_url)
        .collect()
}

/// The title of a finding (the rule's title) and the rest of its sentence. A machinability finding
/// says `"<title>: <what>"`; a sentence without a colon is all title.
pub fn title(f: &Finding) -> (&str, &str) {
    f.what.split_once(": ").unwrap_or((f.what.as_str(), ""))
}

/// What the web page needs to draw a card besides the finding itself.
#[derive(Debug, Clone, Serialize)]
pub struct Card {
    pub title: String,
    pub rest: String,
    pub sources: Vec<SourceLine>,
    /// The close-up SVG of the part's flagged faces.
    pub closeup: String,
    /// The SVG sketch of the rule (empty for a rule without one).
    pub sketch: String,
}

/// The cards of all findings of `a`, in the order of the findings. A problem found in several
/// places (CamCraftLabs#263) is one card: the close-up of its first finding shows the faces of all
/// its places, numbered as the group; the other findings of the group get no close-up. The sketch
/// of a rule is the same for every finding of it, so it is shown once on a page (CamCraftLabs#426):
/// only the first finding of each rule (the first card of the rule's first problem) carries it.
pub fn cards(brep: &Brep, a: &Analysis) -> Vec<Card> {
    let mesh = Mesh::from_brep(brep);
    let mut sketched: Vec<&str> = Vec::new();
    a.report
        .findings
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let sketch = if sketched.contains(&f.rule_id.as_str()) {
                ""
            } else {
                sketched.push(f.rule_id.as_str());
                pictures::sketch(&f.rule_id).unwrap_or("")
            };
            let closeup = match a.groups.iter().find(|g| g.findings.contains(&i)) {
                Some(g) if g.findings.first() == Some(&i) => {
                    closeup::of_places(&mesh, a, &g.findings, g.id + 1)
                }
                Some(_) => String::new(),
                None => closeup::svg(&mesh, a, i),
            };
            card(f, closeup, sketch)
        })
        .collect()
}

/// The card of a finding with its two pictures (the mold check gives its own, CamCraftLabs#428).
pub fn card(f: &Finding, closeup: String, sketch: &str) -> Card {
    let (name, rest) = title(f);
    Card {
        title: name.to_string(),
        rest: rest.to_string(),
        sources: sources(f),
        closeup,
        sketch: sketch.to_string(),
    }
}

/// The findings as Markdown cards: the summary line, then one card per problem, most serious
/// first. A problem in several places (CamCraftLabs#263) says its count after the title and lists
/// its places, collapsed, before the sources.
pub fn markdown(findings: &[Finding], groups: &[Group]) -> String {
    let mut sorted: Vec<&Group> = groups.iter().collect();
    sorted.sort_by_key(|g| g.severity);
    if sorted.is_empty() {
        return format!("{}\n", t("card.none"));
    }
    let mut s = format!("{}.\n\n", groups::capital(&groups::summary(groups)));
    for g in sorted {
        let Some(f) = g.findings.first().and_then(|&i| findings.get(i)) else {
            continue;
        };
        let (name, rest) = title(f);
        let places = tr!(
            one_or(g.count, "problems.place.one", "problems.place.other"),
            n = g.count
        );
        let rest = if g.count > 1 {
            format!(": {places}")
        } else if rest.is_empty() {
            String::new()
        } else {
            format!(": {rest}")
        };
        s.push_str(&format!(
            "- **{name}**{rest} _({}, `{}`)_\n",
            f.severity.label(),
            f.rule_id
        ));
        if g.count == 1
            && let Some(d) = &f.location.detail
        {
            s.push_str(&format!("  - **{}** {d}\n", t("card.where")));
        }
        if let (Some(m), Some(l)) = (&f.why.measured, &f.why.limit) {
            let measure = tr!("card.measure", measured = m, limit = l);
            s.push_str(&format!("  - **{}** {measure}\n", t("card.measured")));
        }
        s.push_str(&format!("  - **{}** {}\n", t("card.why"), f.why.text));
        if f.suggestions.is_empty() {
            if let Some(r) = &f.no_safe_suggestion {
                let none = tr!("card.no_fix", reason = r);
                s.push_str(&format!("  - **{}** {none}\n", t("card.fix")));
            }
        } else {
            s.push_str(&format!("  - **{}**\n", t("card.fix")));
            for g in &f.suggestions {
                let cost = tr!("card.trade_off", text = g.trade_off);
                s.push_str(&format!("    - {}  \n      _{cost}_\n", g.fix));
            }
        }
        if g.count > 1 {
            s.push_str(&format!("  - <details><summary>{places}</summary>\n\n"));
            for p in g.findings.iter().filter_map(|&i| findings.get(i)) {
                s.push_str(&format!("    - {}\n", groups::place(p)));
            }
            s.push_str("\n    </details>\n");
        }
        let src = sources(f);
        s.push_str(&format!("  - **{}**\n", tr!("card.sources", n = src.len())));
        for x in &src {
            let link = x
                .url
                .as_deref()
                .map(|u| format!("[{u}]({u})"))
                .unwrap_or_default();
            s.push_str(&format!("    - {}{link}{}\n", x.before, x.after));
        }
    }
    s
}
