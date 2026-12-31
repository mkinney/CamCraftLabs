//! The findings of the trapped-air check as text (CamCraftLabs#961): one for each pocket, with
//! what pressure and a vacuum do to its air.
//! Provenance: our own wording, in the catalog.

use crate::air::{AirSettings, Pour, RULE, after_vacuum, pressed};
use crate::catalog::{f1, f2, faces_near, t, tr};
use crate::hit::{HitSpec, hit};
use crate::rules::Rules;
use crate::settings::label;
use findings::Finding;

/// A volume under this is shown with one more decimal, cm3: `0.04 cm3` can be 0.035 or 0.045.
const FINE_CM3: f64 = 0.1;
/// And one under this is not shown as a number, cm3.
const LEAST_CM3: f64 = 0.005;

/// `3.60 cm3`; a small volume has three decimals, and a very small one is not shown as 0.00.
pub(crate) fn volume_text(cm3: f64) -> String {
    if cm3 > 0.0 && cm3 < LEAST_CM3 {
        t("air.volume.small").to_string()
    } else if cm3 > 0.0 && cm3 < FINE_CM3 {
        tr!("air.volume", v = format!("{cm3:.3}"))
    } else {
        tr!("air.volume", v = f2(cm3))
    }
}

/// One finding for each pocket of the two pours.
pub(crate) fn findings(
    rules: &Rules,
    s: &AirSettings,
    silicone: &Pour,
    fill: &Pour,
) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    for (one, name) in [(silicone, "air.silicone.what"), (fill, "air.fill.what")] {
        for p in &one.pockets {
            let volume = volume_text(p.volume_cm3);
            let mut extra = vec![t("air.why").to_string()];
            if p.at_bottom {
                extra.push(t("air.at_bottom").to_string());
            }
            if let Some(w) = p.width_mm {
                extra.push(tr!("air.thin", width = f2(w), step = f2(one.step_mm)));
            }
            // The pressure works on what the vacuum left.
            let mut left = p.volume_cm3;
            let cast_alone = s.vacuum_silicone_only && name == "air.fill.what";
            if let Some(mbar) = s.vacuum_mbar.filter(|_| !cast_alone) {
                left = after_vacuum(left, mbar);
                extra.push(tr!("air.vacuum", mbar = mbar, left = volume_text(left)));
            }
            if let Some(bar) = s.pressure_bar {
                let left = volume_text(pressed(left, bar));
                extra.push(tr!("air.pressed", bar = bar, left = left));
            }
            let spec = HitSpec {
                rule: RULE,
                severity: None,
                what: tr!(name, up = label(one.up), volume = volume),
                detail: faces_near(&p.faces, p.at),
                measure: Some((
                    tr!("air.measure", height = f1(p.height_mm), volume = volume),
                    t("air.limit").to_string(),
                )),
                extra: extra.join(" "),
                first_fix: None,
                faces: p.faces.clone(),
                at: p.at,
            };
            out.push(hit(rules, spec).finding);
        }
    }
    out
}
