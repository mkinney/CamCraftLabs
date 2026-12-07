//! camcraft-oracle: calls CamCraft's own formula functions and the independent `formulas`
//! crate on the same inputs, and reports where they agree and where they differ.
//!
//! Provenance: the formula records of data/formulas/formulas.jsonl (CamCraftLabs#20);
//! CamCraft is called as a library from a read-only clone, never changed.

/// One comparison: the largest relative difference over a sweep, and the input where it was.
#[derive(Debug, Clone)]
pub struct Row {
    pub formula: &'static str,
    pub camcraft_fn: &'static str,
    pub cases: usize,
    pub max_rel: f64,
    pub worst: String,
    pub note: String,
}

impl Row {
    pub fn agrees(&self, tol: f64) -> bool {
        self.max_rel <= tol
    }

    /// The row as input of the formula check, which writes the finding (CamCraftLabs#34).
    pub fn comparison(&self) -> formulas::check::Comparison {
        formulas::check::Comparison {
            label: self.formula.to_string(),
            camcraft_fn: self.camcraft_fn.to_string(),
            cases: self.cases,
            max_rel: self.max_rel,
            worst: self.worst.clone(),
        }
    }
}

/// Relative difference of `got` from `want`, safe at zero.
pub fn rel(got: f64, want: f64) -> f64 {
    (got - want).abs() / want.abs().max(1e-300)
}

/// A fixed sweep of `n` values in `[lo, hi]`: both ends plus a golden-ratio fill.
pub fn sweep(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let mut v = vec![lo, hi];
    let mut x = 0.5_f64;
    for _ in 0..n {
        x = (x + 0.618_033_988_749_894_9).fract();
        v.push(lo + (hi - lo) * x);
    }
    v
}

/// Tracks the worst case of a sweep.
#[derive(Default)]
pub struct Worst {
    pub cases: usize,
    pub max_rel: f64,
    pub at: String,
}

impl Worst {
    pub fn see(&mut self, r: f64, at: impl FnOnce() -> String) {
        self.cases += 1;
        if r > self.max_rel || self.cases == 1 {
            self.max_rel = r;
            self.at = at();
        }
    }
}

/// The report as a Markdown table.
pub fn table(rows: &[Row], tol: f64) -> String {
    let mut s = String::from(
        "| Formula | CamCraft function | Cases | Max rel. diff | Worst input | Verdict | Note |\n|---|---|---:|---:|---|---|---|\n",
    );
    for r in rows {
        let verdict = if r.agrees(tol) { "agrees" } else { "DIFFERS" };
        s.push_str(&format!(
            "| {} | `{}` | {} | {:.3e} | {} | {} | {} |\n",
            r.formula, r.camcraft_fn, r.cases, r.max_rel, r.worst, verdict, r.note
        ));
    }
    s
}
