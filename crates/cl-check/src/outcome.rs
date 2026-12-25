//! What the CLI says at the end: clean, a finding, or a program or a part of it that was not
//! checked. Our own design.

/// What a subcommand has to say, in the order of its exit statuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Clean,
    Found,
    Unchecked,
}

impl Outcome {
    pub fn clean_if(clean: bool) -> Self {
        if clean { Self::Clean } else { Self::Found }
    }

    /// The outcome of two cases: a finding counts before a part not checked.
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Found, _) | (_, Self::Found) => Self::Found,
            (Self::Unchecked, _) | (_, Self::Unchecked) => Self::Unchecked,
            _ => Self::Clean,
        }
    }
}

/// Says which part of `case` was not checked, if any: from the line that the reader refused (its
/// message begins with the line), or all of it.
pub fn unread(brief: bool, case: &str, refused: Option<&str>, moves: usize) -> Outcome {
    match refused {
        Some(why) => not_checked(
            brief,
            case,
            &format!("{why}; no move from there on is checked"),
        ),
        None if moves == 0 => not_checked(brief, case, cl_check::NO_MOVES),
        None => return Outcome::Clean,
    }
    Outcome::Unchecked
}

/// Says that `case` was not checked: in the report, or beside the findings.
fn not_checked(brief: bool, case: &str, why: &str) {
    if brief {
        println!("  NOT CHECKED {case}: {why}");
    } else {
        eprintln!("cl-check: not checked: {case}: {why}");
    }
}
