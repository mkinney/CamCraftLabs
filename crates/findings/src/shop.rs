//! Shop report (CamCraftLabs#574): one check of a part as a short Markdown page to send to a
//! shop: the part, the settings, the verdict, and each finding with its faces and fix.
//! Provenance: our own layout; no outside source.

use crate::{Finding, Severity};

/// The most face names one finding lists; the rest are counted.
pub const MAX_FACES: usize = 32;

/// What a report says of the fix of one finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fix {
    /// The first suggestion.
    Do(String),
    /// Why there is no safe one.
    NotSafe(String),
    /// The finding has neither.
    NotOffered,
}

/// One finding as the report shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopItem {
    pub severity: Severity,
    pub rule_id: String,
    pub what: String,
    /// The faces in the tool's own words (`face 12`, or the CAD program's face names).
    pub faces: Vec<String>,
    pub fix: Fix,
}

impl ShopItem {
    pub fn new(f: &Finding, faces: Vec<String>) -> Self {
        let fix = match (f.suggestions.first(), &f.no_safe_suggestion) {
            (Some(s), _) => Fix::Do(s.fix.clone()),
            (None, Some(why)) => Fix::NotSafe(why.clone()),
            (None, None) => Fix::NotOffered,
        };
        ShopItem {
            severity: f.severity,
            rule_id: f.rule_id.clone(),
            what: f.what.clone(),
            faces,
            fix,
        }
    }
}

/// A named block of lines between the settings and the findings (CamCraftLabs#1084): the
/// machinability report uses it for the ways to hold each setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    /// One line per entry, shown as a Markdown list.
    pub lines: Vec<String>,
}

/// One check of one part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopReport {
    /// The check, for example `Moldability`.
    pub tool: String,
    pub part: String,
    /// The score and verdict in one or two sentences.
    pub verdict: String,
    /// (name, value), in the order shown.
    pub settings: Vec<(String, String)>,
    /// Blocks between the settings and the findings, in order (CamCraftLabs#1084).
    pub sections: Vec<Section>,
    pub items: Vec<ShopItem>,
    /// Blocks after the findings, in order (CamCraftLabs#1293): the questions to the designer.
    pub closing: Vec<Section>,
}

impl ShopReport {
    /// A report of `findings`; `faces[n]` names the faces of finding `n` (none when missing).
    pub fn new(
        tool: &str,
        part: &str,
        verdict: &str,
        settings: Vec<(String, String)>,
        findings: &[Finding],
        faces: &[Vec<String>],
    ) -> Self {
        let items = findings
            .iter()
            .enumerate()
            .map(|(n, f)| ShopItem::new(f, faces.get(n).cloned().unwrap_or_default()))
            .collect();
        ShopReport {
            tool: tool.to_string(),
            part: part.to_string(),
            verdict: verdict.to_string(),
            settings,
            sections: Vec::new(),
            items,
            closing: Vec::new(),
        }
    }

    /// A block of lines between the settings and the findings (CamCraftLabs#1084).
    pub fn add_section(&mut self, title: &str, lines: Vec<String>) {
        self.sections.push(Section {
            title: title.to_string(),
            lines,
        });
    }

    /// A block of lines after the findings (CamCraftLabs#1293).
    pub fn add_closing(&mut self, title: &str, lines: Vec<String>) {
        self.closing.push(Section {
            title: title.to_string(),
            lines,
        });
    }

    /// The findings in the order in which a report shows them: the most serious first.
    pub fn sorted(&self) -> Vec<&ShopItem> {
        let mut sorted: Vec<&ShopItem> = self.items.iter().collect();
        sorted.sort_by_key(|i| i.severity);
        sorted
    }

    /// The report as Markdown, the most serious findings first.
    pub fn to_markdown(&self) -> String {
        let mut s = self.head_and_findings();
        s.push_str(&blocks(&self.closing));
        s
    }

    fn head_and_findings(&self) -> String {
        let mut s = format!(
            "# {} report: {}\n\n{}\n\n## Settings\n\n| Setting | Value |\n|---|---|\n",
            one_line(&self.tool),
            one_line(&self.part),
            one_line(&self.verdict)
        );
        for (name, value) in &self.settings {
            s.push_str(&format!("| {} | {} |\n", cell(name), cell(value)));
        }
        s.push_str(&blocks(&self.sections));
        s.push_str("\n## Findings\n\n");
        let sorted = self.sorted();
        if sorted.is_empty() {
            s.push_str("No findings.\n");
            return s;
        }
        let noun = if sorted.len() == 1 {
            "finding"
        } else {
            "findings"
        };
        s.push_str(&format!(
            "{} {noun}, the most serious first.\n\n",
            sorted.len()
        ));
        for (n, i) in sorted.iter().enumerate() {
            s.push_str(&format!(
                "{}. **{}** `{}`: {}\n",
                n + 1,
                i.severity.label(),
                one_line(&i.rule_id),
                one_line(&i.what)
            ));
            s.push_str(&format!("   - Faces: {}\n", face_list(&i.faces)));
            s.push_str(&format!("   - Fix: {}\n", one_line(&fix_text(&i.fix))));
        }
        s
    }
}

fn fix_text(fix: &Fix) -> String {
    match fix {
        Fix::Do(fix) => fix.clone(),
        Fix::NotSafe(why) => format!("no safe fix: {why}"),
        Fix::NotOffered => "none offered".to_string(),
    }
}

/// The named blocks as Markdown lists, each after an empty line.
fn blocks(sections: &[Section]) -> String {
    let mut s = String::new();
    for sec in sections {
        s.push_str(&format!("\n## {}\n\n", one_line(&sec.title)));
        for line in &sec.lines {
            s.push_str(&format!("- {}\n", one_line(line)));
        }
    }
    s
}

/// The file name of `file` without its folder (the whole text when it has no file name).
pub fn part_name(file: &str) -> String {
    std::path::Path::new(file)
        .file_name()
        .map_or_else(|| file.to_string(), |n| n.to_string_lossy().into_owned())
}

fn face_list(faces: &[String]) -> String {
    if faces.is_empty() {
        return "not named".to_string();
    }
    let shown: Vec<String> = faces.iter().take(MAX_FACES).map(|f| one_line(f)).collect();
    match faces.len().saturating_sub(MAX_FACES) {
        0 => shown.join(", "),
        more => format!("{} and {more} more", shown.join(", ")),
    }
}

/// Text on one line: a line break would end a list item or a table row.
fn one_line(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A table cell: one line, and a `|` does not end the cell.
fn cell(t: &str) -> String {
    one_line(t).replace('|', "\\|")
}
