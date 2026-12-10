//! The part's own triangle mesh for the shot and clamp sums (CamCraftLabs#233): volume, the
//! projected area on the parting plane (the area of the part's shadow along the pull) and the
//! part's extents across and along the pull. SolidCraft gives no projected area as a number yet
//! (docs/decisions/226-mold-research.md section 6), so the tool computes it here.
//! Provenance: our own code. Volume by the divergence theorem (a sum of signed tetrahedra);
//! the shadow is the union of the projected triangles, integrated slab by slab.

use serde::Deserialize;

pub type V = [f64; 3];
pub type Tri = [V; 3];

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}

/// Two unit axes across the pull and the unit pull: the parting plane's frame.
pub fn frame(pull: V) -> Result<(V, V, V), String> {
    let l = norm(pull);
    if !(l.is_finite() && l > 1e-12) {
        return Err("mold fit: the pull direction is zero".into());
    }
    let w = [pull[0] / l, pull[1] / l, pull[2] / l];
    // The world axis least along the pull starts the plane's first axis.
    let k = (0..3)
        .min_by(|&a, &b| w[a].abs().total_cmp(&w[b].abs()))
        .unwrap_or(0);
    let mut e = [0.0; 3];
    e[k] = 1.0;
    let u0 = cross(w, cross(e, w));
    let lu = norm(u0);
    let u = [u0[0] / lu, u0[1] / lu, u0[2] / lu];
    let v = cross(w, u);
    Ok((u, v, w))
}

/// The enclosed volume of a closed mesh with consistent winding, in the mesh unit cubed.
pub fn volume(tris: &[Tri]) -> f64 {
    tris.iter()
        .map(|[a, b, c]| dot(*a, cross(*b, *c)))
        .sum::<f64>()
        .abs()
        / 6.0
}

/// The part's extent along each frame axis: (across u, across v, along the pull).
pub fn extents(tris: &[Tri], pull: V) -> Result<[f64; 3], String> {
    let (u, v, w) = frame(pull)?;
    if tris.is_empty() {
        return Err("mold fit: the mesh has no triangles".into());
    }
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    for p in tris.iter().flatten() {
        for (k, axis) in [u, v, w].iter().enumerate() {
            let x = dot(*p, *axis);
            lo[k] = lo[k].min(x);
            hi[k] = hi[k].max(x);
        }
    }
    Ok([hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]])
}

type P = [f64; 2];

/// The cross-section of a projected triangle at x: the interval of y that it covers.
fn section(t: &[P; 3], x: f64) -> Option<(f64, f64)> {
    let mut lo = f64::MAX;
    let mut hi = f64::MIN;
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        let (x0, x1) = (a[0].min(b[0]), a[0].max(b[0]));
        if x < x0 || x > x1 {
            continue;
        }
        if x1 - x0 < 1e-15 {
            lo = lo.min(a[1].min(b[1]));
            hi = hi.max(a[1].max(b[1]));
            continue;
        }
        let y = a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]);
        lo = lo.min(y);
        hi = hi.max(y);
    }
    (hi >= lo).then_some((lo, hi))
}

/// The length of the union of the active triangles' cross-sections at x.
fn union_length(tris: &[[P; 3]], active: &[usize], x: f64, buf: &mut Vec<(f64, f64)>) -> f64 {
    buf.clear();
    buf.extend(active.iter().filter_map(|&i| section(&tris[i], x)));
    buf.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut total = 0.0;
    let mut cur: Option<(f64, f64)> = None;
    for &(lo, hi) in buf.iter() {
        cur = match cur {
            Some((a, b)) if lo <= b => Some((a, b.max(hi))),
            Some((a, b)) => {
                total += b - a;
                Some((lo, hi))
            }
            None => Some((lo, hi)),
        };
    }
    total + cur.map_or(0.0, |(a, b)| b - a)
}

/// The integral of the union length over the slab [a, b], which holds no vertex x inside it.
/// Each active triangle spans the slab with one lower and one upper edge, both straight lines.
/// The union length can only bend where two of these lines cross, so the slab is cut at every
/// such crossing; between cuts the length is linear and the trapezoid is exact.
fn integrate(tris: &[[P; 3]], active: &[usize], a: f64, b: f64) -> f64 {
    let mut lines: Vec<(f64, f64)> = Vec::with_capacity(2 * active.len());
    for &i in active {
        if let (Some((lo0, hi0)), Some((lo1, hi1))) = (section(&tris[i], a), section(&tris[i], b)) {
            lines.push((lo0, lo1));
            lines.push((hi0, hi1));
        }
    }
    let mut cuts = vec![a, b];
    for (j, p) in lines.iter().enumerate() {
        for q in &lines[j + 1..] {
            let (d0, d1) = (p.0 - q.0, p.1 - q.1);
            if d0 * d1 < 0.0 {
                cuts.push(a + (b - a) * d0 / (d0 - d1));
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|x, y| (*x - *y).abs() < 1e-12);
    let mut buf = Vec::new();
    let ls: Vec<f64> = cuts
        .iter()
        .map(|&x| union_length(tris, active, x, &mut buf))
        .collect();
    cuts.windows(2)
        .zip(ls.windows(2))
        .map(|(x, l)| (x[1] - x[0]) * (l[0] + l[1]) / 2.0)
        .sum()
}

/// The projected area of the mesh on the plane normal to the pull: the area of its shadow, each
/// point counted once however many surfaces lie above it, in the mesh unit squared.
pub fn projected_area(tris: &[Tri], pull: V) -> Result<f64, String> {
    let (u, v, _) = frame(pull)?;
    let flat: Vec<[P; 3]> = tris
        .iter()
        .map(|t| t.map(|p| [dot(p, u), dot(p, v)]))
        .filter(|t| {
            let d = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1])
                - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1]);
            d.abs() > 1e-12
        })
        .collect();
    let mut xs: Vec<f64> = flat.iter().flatten().map(|p| p[0]).collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    let mut order: Vec<usize> = (0..flat.len()).collect();
    let xmin = |t: &[P; 3]| t.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
    let xmax = |t: &[P; 3]| t.iter().map(|p| p[0]).fold(f64::MIN, f64::max);
    order.sort_by(|&a, &b| xmin(&flat[a]).total_cmp(&xmin(&flat[b])));
    let mut next = 0;
    let mut active: Vec<usize> = Vec::new();
    let mut area = 0.0;
    for w in xs.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        while next < order.len() && xmin(&flat[order[next]]) < x1 {
            active.push(order[next]);
            next += 1;
        }
        active.retain(|&i| xmax(&flat[i]) > x0);
        area += integrate(&flat, &active, x0, x1);
    }
    Ok(area)
}

#[derive(Deserialize)]
struct ReaderFace {
    vertices: Vec<V>,
    triangles: Vec<[usize; 3]>,
}

#[derive(Deserialize)]
struct ReaderPart {
    volume: f64,
    faces: Vec<ReaderFace>,
}

/// The triangles of a STEP reader output (`.brep.json`, tools/step-reader), in mm, with the
/// volume that the reader gives for the solid.
pub fn from_reader_json(text: &str) -> Result<(Vec<Tri>, f64), String> {
    let part: ReaderPart =
        serde_json::from_str(text).map_err(|e| format!("mold fit: reader json: {e}"))?;
    let mut tris = Vec::new();
    for f in &part.faces {
        for t in &f.triangles {
            let p = |i: usize| {
                f.vertices
                    .get(i)
                    .copied()
                    .ok_or_else(|| format!("mold fit: reader json: vertex {i} out of range"))
            };
            tris.push([p(t[0])?, p(t[1])?, p(t[2])?]);
        }
    }
    if tris.is_empty() {
        return Err("mold fit: reader json has no triangles".into());
    }
    Ok((tris, part.volume))
}
