//! A result of the taper check in the brief form of `nc-lint lint` and in the shared form of
//! CamCraftLabs#34. Original design; the texts are our own words.

use findings::{Confidence, Location, Severity, Source, Suggestion, Why};

use super::{Item, Level, RULE};

const WHY_OVER: &str = "The control accepts a larger angle than this machine can cut. Over the limit the wire can leave the guides or touch a nozzle, or the U or V axis can run out of travel.";
const WHY_OPEN: &str = "The control accepts a larger angle than the machine can cut, so an angle that was not compared with the machine's limit can still be too large.";
const NO_FIX: &str = "The program and the sources do not settle it: compare the angle with the machine's own manual before you run the program.";

impl Level {
    /// The word of the brief form.
    pub fn label(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Note => "note",
        }
    }
}

impl Item {
    /// `file:line: level[WIRE-TAPER] message (source: ...)`.
    pub fn brief(&self, file: &str) -> String {
        let line = self.line.map_or(String::new(), |l| format!("{l}:"));
        format!(
            "{file}:{line} {}[{RULE}] {} (source: {})",
            self.level.label(),
            self.message,
            self.source
        )
    }

    /// The result in the shared form. `file` is the program's path.
    pub fn to_shared(&self, file: &str) -> findings::Finding {
        let over = self.level == Level::Error;
        let (measured, limit) = self.measured.clone().unzip();
        let (severity, why) = if over {
            (Severity::WillFail, WHY_OVER)
        } else {
            (Severity::Note, WHY_OPEN)
        };
        let suggestions = [
            (
                "Fit guides, a nozzle or a kit that takes this angle, and give it as the setup.",
                "The machine must offer it, and new guides need a new alignment of the wire.",
            ),
            (
                "Program a smaller taper angle, or cut the part on a machine that takes this one.",
                "A smaller angle changes the part.",
            ),
        ]
        .into_iter()
        .filter(|_| over)
        .map(|(fix, trade_off)| Suggestion {
            fix: fix.into(),
            trade_off: trade_off.into(),
            confidence: Confidence::Unsure,
        })
        .collect();
        findings::Finding {
            tool: "nc-lint".into(),
            rule_id: RULE.into(),
            severity,
            what: self.message.clone(),
            location: Location {
                file: Some(file.to_string()),
                line: self.line,
                block: self.block.clone(),
                detail: None,
            },
            why: Why {
                text: why.into(),
                measured,
                limit,
                // A printed page such as `2.19` is no page number, so it stays in the text.
                source: Source {
                    document: Some(self.source.clone()),
                    ..Source::default()
                },
            },
            suggestions,
            no_safe_suggestion: (!over).then(|| NO_FIX.into()),
        }
    }
}
