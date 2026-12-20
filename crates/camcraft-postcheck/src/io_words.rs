//! Required I/O words from checked-in ncfacts: LinuxCNC 2.9.7 pp. 982–984 and Tormach 1100MX p. 21.

use camcraft_nclint::token::Block;

use crate::binding::Rule;
use crate::run::{Ctx, fmt_num};

pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    let hits: Vec<_> = cx
        .rules()
        .filter(|(r, _)| matches!(r, Rule::IoWords { .. }))
        .flat_map(|(r, codes)| {
            codes
                .iter()
                .filter(|c| b.has_code(**c))
                .map(move |c| (r, *c))
        })
        .collect();
    for (rule, code) in hits {
        let Rule::IoWords { words, any, .. } = rule else {
            continue;
        };
        let missing: Vec<_> = words.chars().filter(|w| !b.has(*w)).collect();
        if missing.is_empty() || (*any && missing.len() != words.chars().count()) {
            continue;
        }
        let join = if *any { " or " } else { ", " };
        let needed = missing
            .iter()
            .map(char::to_string)
            .collect::<Vec<_>>()
            .join(join);
        cx.emit(
            rule,
            "io-words",
            b.line,
            format!("{}{} with no {needed} word", code.0, fmt_num(code.1)),
        );
    }
}
