//! The sizes of the gravity feed system (CamCraftLabs#235), each from its rule in
//! data/mold/rules.json: the choke (sprue base) from Chastain's formula A = W / (d t c
//! sqrt(2 g H)) with the pour time t = W / pour rate (pp. 88-89, 91), or the 1/2 in at the low
//! end of his small-foundry sprues (p. 88) for a metal with no pour rate; the sprue taper (DOE
//! p. 5); runner and ingates from the choke by the permanent-mold ratio 1:2:5 (DOE p. 13); the
//! well (Chastain pp. 81, 92); the basin (p. 79); the runner extension (p. 82); and the riser
//! from the casting modulus (Campbell pp. 663-664). Chastain works in inches and pounds, so the
//! sums do too. Provenance: our own code and arithmetic.

use crate::cast_part::cite;
use crate::data::{Row, Value};
use crate::fit::{MM_PER_IN, known};
use crate::rules::Rules;

/// One g/cm3 in lb/in3: 16.387064 cm3 per in3 (the inch is 25.4 mm) over 453.59237 g per lb
/// (the international pound).
pub const LB_IN3_PER_G_CM3: f64 = 16.387064 / 453.59237;

/// The metal's density in lb/in3 with the value it came from: the liquid density where a source
/// gives one (Chastain p. 89), otherwise the solid density (a little high for the melt, so the
/// melt check errs on the safe side).
pub fn density_lb_in3(row: &Row) -> Option<(f64, &Value)> {
    if let Some(v) = known(row, "density_liquid").filter(|v| v.unit.as_deref() == Some("lb/in3")) {
        return Some((v.max.or(v.min)?, v));
    }
    let v = known(row, "density").filter(|v| v.unit.as_deref() == Some("g/cm3"))?;
    Some((v.max.or(v.min)? * LB_IN3_PER_G_CM3, v))
}

/// The pour rate of an aluminium casting in lb/s by its thinnest section (Chastain p. 91).
pub fn al_pour_rate(rules: &Rules, weight_lb: f64, thinnest_in: f64) -> Result<f64, String> {
    let l = |k: &str| rules.limit("CAST-SPRUE", k);
    let k = if thinnest_in < l("al_thin_below_in")? {
        l("al_rate_thin")?
    } else if thinnest_in <= l("al_thick_above_in")? {
        l("al_rate_mid")?
    } else {
        l("al_rate_thick")?
    };
    Ok(k * weight_lb.max(0.0).sqrt())
}

/// The choke area in in2 for a casting of `weight_lb` poured at `rate_lb_s`, metal of
/// `density` lb/in3, through a round tapered sprue of effective height `height_in`.
pub fn choke_area_in2(
    rules: &Rules,
    weight_lb: f64,
    rate_lb_s: f64,
    density: f64,
    height_in: f64,
) -> Result<f64, String> {
    if !(weight_lb > 0.0 && rate_lb_s > 0.0 && density > 0.0 && height_in > 0.0) {
        return Err(format!(
            "mold make: the choke needs a weight, pour rate, density and sprue height above 0 (got {weight_lb}, {rate_lb_s}, {density}, {height_in})"
        ));
    }
    let c = rules.limit("CAST-SPRUE", "discharge_round_tapered")?;
    let g = rules.limit("CAST-SPRUE", "gravity_in_s2")?;
    let t = weight_lb / rate_lb_s;
    Ok(weight_lb / (density * t * c * (2.0 * g * height_in).sqrt()))
}

/// The diameter of an open cylindrical riser of height `h` whose modulus (volume over the
/// cooling area of its side and top) is `m`: m = D h / (4 h + D), so D = 4 m h / (h - m).
/// None when the riser is too short to reach that modulus at any diameter.
pub fn riser_diameter(m: f64, h: f64) -> Option<f64> {
    (m > 0.0 && h > m * 1.0001).then(|| 4.0 * m * h / (h - m))
}

/// The modulus of an open cylindrical riser of diameter `d` and height `h`.
pub fn riser_modulus(d: f64, h: f64) -> f64 {
    d * h / (4.0 * h + d)
}

/// How the choke was sized.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Choke {
    pub area_in2: f64,
    /// Pour rate (lb/s) and time (s) when the metal has a pour rate.
    pub rate_lb_s: Option<f64>,
    pub time_s: Option<f64>,
    pub how: String,
}

/// The choke for the casting: Chastain's formula for aluminium; for a metal with no pour rate in
/// the sources, the 1/2 in sprue at the low end of his small-foundry range, said in `how`.
pub fn choke(
    rules: &Rules,
    metal: (&str, &Row),
    weight_lb: f64,
    thinnest_in: f64,
    height_in: f64,
) -> Result<Choke, String> {
    let (id, row) = metal;
    let (density, dv) =
        density_lb_in3(row).ok_or(format!("mold make: no density for {id} in materials.json"))?;
    if id.starts_with("aluminium") {
        let rate = al_pour_rate(rules, weight_lb, thinnest_in)?;
        let area = choke_area_in2(rules, weight_lb, rate, density, height_in)?;
        return Ok(Choke {
            area_in2: area,
            rate_lb_s: Some(rate),
            time_s: Some(weight_lb / rate),
            how: format!(
                "Chastain's choke for {weight_lb:.3} lb poured at {rate:.3} lb/s (thinnest section {thinnest_in:.3} in) through {height_in:.2} in of sprue, liquid density {density} lb/in3 ({})",
                cite(rules, dv)
            ),
        });
    }
    let d = rules.limit("CAST-SPRUE", "small_min_in")?;
    Ok(Choke {
        area_in2: std::f64::consts::PI * d * d / 4.0,
        rate_lb_s: None,
        time_s: None,
        how: format!(
            "not known: no source gives a pour rate for {}, so the choke is the {d} in sprue at the low end of Chastain's {d}-{} in for small-foundry castings",
            row.name,
            rules.limit("CAST-SPRUE", "small_max_in")?
        ),
    })
}

/// The sprue taper per side in degrees: the DOE's least taper per length, taken on the radius
/// so that it holds whether the source means the radius or the diameter.
pub fn sprue_taper_deg(rules: &Rules) -> Result<f64, String> {
    Ok(rules
        .limit("CAST-SPRUE", "taper_per_length")?
        .atan()
        .to_degrees())
}

/// The square runner side in mm for a choke of `a_in2` (runner area = ratio x choke).
pub fn runner_side_mm(rules: &Rules, a_in2: f64) -> Result<f64, String> {
    Ok((rules.limit("CAST-GATING", "permanent_runner_ratio")? * a_in2).sqrt() * MM_PER_IN)
}
