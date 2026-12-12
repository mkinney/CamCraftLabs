//! Bounds of a project's stocks and models, and the resolution of an
//! operation's height parameters (`{reference, offset}`). Provenance: our
//! own reading of the project file (the layout is read from CamCraft's
//! catalog projects); the height references (`fixed`, `top_of_stock`,
//! `top_of_model`, `bottom_of_stock`, `bottom_of_model`) are the project's
//! own vocabulary, read off its operations.

use serde_json::Value;

/// True when the entity carries no rotation (the identity quaternion).
pub(crate) fn unrotated(e: &Value) -> bool {
    e["rotation"].as_array().is_some_and(|r| {
        r.len() == 4
            && r.iter()
                .zip([0.0, 0.0, 0.0, 1.0])
                .all(|(v, w)| v.as_f64().is_some_and(|x| (x - w).abs() < 1e-9))
    })
}

/// Bounds `[min, max]` for x, y and z of a mesh entity's facets.
pub(crate) fn mesh_bounds(e: &Value) -> Option<([f64; 3], [f64; 3])> {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for tri in e["facets"].as_array()? {
        for p in tri.as_array()? {
            for (i, c) in p.as_array()?.iter().enumerate().take(3) {
                let v = c.as_f64()?;
                lo[i] = lo[i].min(v);
                hi[i] = hi[i].max(v);
            }
        }
    }
    lo.iter().all(|x| x.is_finite()).then_some((lo, hi))
}

/// Bounds `[min, max]` of a stock entity: a box with no rotation, placed by
/// its translation (the centre in x and y, the bottom in z), or a mesh
/// stock. Any other stock gives `None` (its shape is not read, never
/// guessed).
pub fn stock_bounds(st: &Value) -> Option<([f64; 3], [f64; 3])> {
    let b = &st["stock"]["box"];
    let (dx, dy, dz) = (b["dx"].as_f64()?, b["dy"].as_f64()?, b["dz"].as_f64()?);
    let t = st["translation"].as_array().filter(|t| t.len() == 3)?;
    if !unrotated(st) {
        return None;
    }
    let c: Vec<f64> = t.iter().filter_map(Value::as_f64).collect();
    if c.len() != 3 {
        return None;
    }
    Some((
        [c[0] - dx / 2.0, c[1] - dy / 2.0, c[2]],
        [c[0] + dx / 2.0, c[1] + dy / 2.0, c[2] + dz],
    ))
}

/// The one stock box of a plain project (see `Frames::block`).
fn solid_block(entities: &[Value]) -> Option<([f64; 3], [f64; 3])> {
    let of = |k: &str| -> Vec<&Value> {
        entities
            .iter()
            .filter(|e| e["kind"].as_str() == Some(k))
            .collect()
    };
    let (stocks, setups, offsets) = (of("stock"), of("setup"), of("wcs"));
    let plain = stocks.len() == 1
        && setups.len() <= 1
        && setups
            .iter()
            .all(|s| s["setup"]["part_alignment"].is_null())
        && offsets.len() <= 1
        && offsets
            .iter()
            .all(|w| w["flip"].is_null() && (w["rotation"].is_null() || unrotated(w)));
    plain.then(|| stock_bounds(stocks[0])).flatten()
}

/// The stock, model and work-offset frames of a project.
pub struct Frames {
    /// The bounds of the first stock that can be read (`None` when the
    /// project has no stock, or none of a shape this reads).
    pub stock: Option<([f64; 3], [f64; 3])>,
    /// The top and bottom Z of the model entities (their facets).
    pub model: Option<(f64, f64)>,
    /// The work offset of the posted program, when the project has exactly
    /// one `wcs` entity: the program's coordinates plus this translation
    /// are the part's coordinates. Measured on CamCraft's
    /// `first-router-part` catalog case (its program runs at Z 15 where
    /// the part frame has 27, its `wcs` at Z 12). `None` when the project
    /// has no `wcs` entity, or more than one: an operation does not record
    /// its setup, so the offset of a multi-`wcs` project is not known.
    pub wcs: Option<[f64; 3]>,
    /// True when the project has more than one `wcs` entity: which offset
    /// the posted program ran at is not known, so the posted time and
    /// retract checks stay off for it (`crate::posted`); judging them at
    /// the part frame would compare program Z with the wrong stock top.
    pub multi_wcs: bool,
    /// The stock block, when the project is plain enough to say where solid
    /// material is: one box stock, at most one setup (and that one holds the
    /// part as modelled), and at most one work offset, neither turned nor
    /// flipped. `None` otherwise: the checks of solid material stay off.
    pub block: Option<([f64; 3], [f64; 3])>,
}

impl Frames {
    /// Reads the frames of a project's entities.
    pub fn new(entities: &[Value]) -> Frames {
        let mut stock = None;
        let mut model: Option<(f64, f64)> = None;
        let mut wcs: Vec<[f64; 3]> = Vec::new();
        for e in entities {
            match e["kind"].as_str() {
                Some("stock") => {
                    if stock.is_none() {
                        stock = stock_bounds(e).or_else(|| mesh_bounds(e));
                    }
                }
                Some("wcs") => {
                    if let Some(t) = e["translation"].as_array().filter(|t| t.len() == 3) {
                        let c: Vec<f64> = t.iter().filter_map(Value::as_f64).collect();
                        if c.len() == 3 {
                            wcs.push([c[0], c[1], c[2]]);
                        }
                    }
                }
                _ => {
                    if e["facets"].is_array()
                        && let Some((lo, hi)) = mesh_bounds(e)
                    {
                        model = Some(match model {
                            None => (hi[2], lo[2]),
                            Some((t, b)) => (t.max(hi[2]), b.min(lo[2])),
                        });
                    }
                }
            }
        }
        Frames {
            stock,
            model,
            wcs: if wcs.len() == 1 { Some(wcs[0]) } else { None },
            multi_wcs: wcs.len() > 1,
            block: solid_block(entities),
        }
    }

    /// The Z of a height parameter in part coordinates. `None` when the
    /// parameter is missing or its reference needs a frame the project does
    /// not carry (`fixed` is read in the part frame).
    pub fn height(&self, hz: &Value) -> Option<f64> {
        let off = hz["offset"].as_f64().filter(|x| x.is_finite())?;
        let base = match hz["reference"].as_str()? {
            "fixed" => 0.0,
            "top_of_stock" => self.stock?.1[2],
            "bottom_of_stock" => self.stock?.0[2],
            "top_of_model" => self.model?.0,
            "bottom_of_model" => self.model?.1,
            _ => return None,
        };
        Some(base + off)
    }

    /// The Z a posted program's coordinate has in the part frame.
    pub fn to_part_z(&self, z: f64) -> f64 {
        z + self.wcs.map_or(0.0, |w| w[2])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_box_stock_is_read_from_its_translation() {
        let st = json!({ "kind": "stock", "translation": [10.0, 20.0, 5.0],
            "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 20.0, "dy": 10.0, "dz": 6.0 } } });
        let (lo, hi) = stock_bounds(&st).unwrap();
        assert_eq!(lo, [0.0, 15.0, 5.0]);
        assert_eq!(hi, [20.0, 25.0, 11.0]);
    }

    #[test]
    fn heights_resolve_against_their_frames() {
        let ents = vec![
            json!({ "kind": "stock", "translation": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0],
                "stock": { "box": { "dx": 10.0, "dy": 10.0, "dz": 12.0 } } }),
            json!({ "name": "M", "facets": [[[0.0, 0.0, 3.0], [1.0, 0.0, 3.0], [0.0, 1.0, 8.0]]] }),
            json!({ "kind": "wcs", "translation": [0.0, 0.0, 12.0] }),
        ];
        let f = Frames::new(&ents);
        assert_eq!(
            f.height(&json!({ "reference": "top_of_stock", "offset": 15.0 })),
            Some(27.0)
        );
        assert_eq!(
            f.height(&json!({ "reference": "fixed", "offset": 4.0 })),
            Some(4.0)
        );
        assert_eq!(
            f.height(&json!({ "reference": "top_of_model", "offset": 1.0 })),
            Some(9.0)
        );
        assert_eq!(
            f.height(&json!({ "reference": "nowhere", "offset": 1.0 })),
            None
        );
        assert_eq!(f.to_part_z(15.0), 27.0);
    }

    #[test]
    fn several_work_offsets_give_no_offset() {
        let ents = vec![
            json!({ "kind": "wcs", "translation": [0.0, 0.0, 1.0] }),
            json!({ "kind": "wcs", "translation": [0.0, 0.0, 2.0] }),
        ];
        let f = Frames::new(&ents);
        assert!(f.wcs.is_none());
        assert!(f.multi_wcs);
        // A single `wcs`, or none at all, is not multi: the offset is the
        // one `wcs` carries, or the part frame itself.
        assert!(!Frames::new(&ents[..1]).multi_wcs);
        assert!(!Frames::new(&[]).multi_wcs);
    }
}
