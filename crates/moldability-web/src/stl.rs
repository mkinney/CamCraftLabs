//! Reads an STL file, binary or text, into a closed triangle solid with shared corners, then into
//! the B-rep facts of the checks (segment.rs finds the faces). An STL file holds loose triangles
//! only: no faces, no unit and no exact curve, so the unit is a setting of the page and a file that
//! is not one closed surface is refused, never repaired by a guess.
//! Provenance: our own code for the public STL format (80-byte header, a count and 50 bytes for
//! each triangle; or the `solid` / `facet` / `vertex` words).

use crate::segment;
use machinability::brep::Brep;
use machinability::geom::{V, cross, dot, len, scale, sub, unit};
use machinability_web::step::MAX_TRIANGLES;
use std::collections::BTreeMap;

/// Corners closer than this share of the part's diagonal are one corner (single precision keeps
/// about a tenth of it).
const WELD: f64 = 1e-5;

/// A closed triangle surface: corners, triangles with their unit normals and areas, and for each
/// side `k` of a triangle (corner `k` to the next) the triangle across it.
pub struct Solid {
    pub v: Vec<V>,
    pub t: Vec<[usize; 3]>,
    pub n: Vec<V>,
    pub area: Vec<f64>,
    pub across: Vec<[usize; 3]>,
    /// Corners closer than this were joined, in mm.
    pub weld: f64,
    pub volume: f64,
}

/// Reads STL bytes, with `mm_per_unit` millimetres for each unit of the file.
pub fn read(bytes: &[u8], mm_per_unit: f64) -> Result<Brep, String> {
    if !(mm_per_unit.is_finite() && mm_per_unit > 0.0) {
        return Err("the unit of the STL file must be above 0 mm".into());
    }
    let mut tris = triangles(bytes)?;
    if tris.is_empty() {
        return Err("the STL file holds no triangle".into());
    }
    for p in tris.iter_mut().flatten() {
        *p = scale(*p, mm_per_unit);
        if p.iter().any(|x| !x.is_finite() || x.abs() > 1e6) {
            return Err("the STL file holds a corner that is not a usable number".into());
        }
    }
    Ok(segment::brep(&solid(&tris)?))
}

/// The triangles of the file, three corners each.
fn triangles(b: &[u8]) -> Result<Vec<[V; 3]>, String> {
    let count = b
        .get(80..84)
        .and_then(|c| c.try_into().ok())
        .map(|c| u32::from_le_bytes(c) as usize);
    let size = count.and_then(|n| n.checked_mul(50)?.checked_add(84));
    // The exact size decides first: some programs start a binary header with the word `solid`.
    if let (Some(n), true) = (count, size == Some(b.len())) {
        return binary(b, n);
    }
    let head: Vec<u8> = b.iter().copied().take(4096).collect();
    let head = String::from_utf8_lossy(&head).to_ascii_lowercase();
    if head.trim_start().starts_with("solid")
        && (head.contains("facet") || head.contains("endsolid"))
    {
        return text(&String::from_utf8_lossy(b));
    }
    match (count, size) {
        // Bytes after the last triangle do not change the part.
        (Some(n), Some(s)) if n > 0 && s < b.len() => binary(b, n),
        (Some(n), Some(s)) if n > 0 && b.len() > 84 && n <= MAX_TRIANGLES => Err(format!(
            "the STL file is cut short: it names {n} triangles ({s} bytes) and has {} bytes",
            b.len()
        )),
        _ => Err("this is not an STL file (neither the binary nor the text form)".into()),
    }
}

fn too_many(n: usize) -> Result<(), String> {
    if n > MAX_TRIANGLES {
        return Err(format!(
            "the STL file has {n} triangles or more; the browser check takes at most {MAX_TRIANGLES}. Export it coarser, or use a STEP file"
        ));
    }
    Ok(())
}

fn binary(b: &[u8], n: usize) -> Result<Vec<[V; 3]>, String> {
    too_many(n)?;
    let number = |at: usize| -> f64 {
        b.get(at..at + 4)
            .and_then(|x| x.try_into().ok())
            .map_or(f64::NAN, |x| f64::from(f32::from_le_bytes(x)))
    };
    // The 12 bytes of the stored normal are skipped: the corners give it, by the right-hand rule.
    Ok((0..n)
        .map(|i| {
            let at = 84 + 50 * i + 12;
            [0, 1, 2].map(|c| [0, 1, 2].map(|k| number(at + 12 * c + 4 * k)))
        })
        .collect())
}

fn text(s: &str) -> Result<Vec<[V; 3]>, String> {
    let (mut out, mut open) = (Vec::new(), Vec::<V>::new());
    for (i, line) in s.lines().enumerate() {
        let mut w = line.split_whitespace();
        let Some(word) = w.next() else { continue };
        if word.eq_ignore_ascii_case("vertex") {
            let x: Vec<f64> = w.map_while(|x| x.parse().ok()).collect();
            let [a, b, c] = x[..] else {
                return Err(format!("line {}: a vertex needs three numbers", i + 1));
            };
            open.push([a, b, c]);
        } else if word.eq_ignore_ascii_case("endfacet") {
            let [a, b, c] = open[..] else {
                return Err(format!(
                    "line {}: a facet has {} corners, not 3",
                    i + 1,
                    open.len()
                ));
            };
            out.push([a, b, c]);
            too_many(out.len())?;
            open.clear();
        }
    }
    if !open.is_empty() {
        return Err("the STL file is cut short: its last facet does not end".into());
    }
    Ok(out)
}

/// Joins equal corners and checks that the triangles close: each side is used once in each
/// direction, and all triangles are one surface. Turns an inside-out solid.
fn solid(tris: &[[V; 3]]) -> Result<Solid, String> {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in tris.iter().flatten() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let size = len(sub(hi, lo));
    if size < 1e-6 {
        return Err("the STL part has no size".into());
    }
    let weld = size * WELD;
    let (v, t) = joined(tris, weld);
    if t.is_empty() {
        return Err("every triangle of the STL file is flat to a line or a point".into());
    }
    let mut side: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (i, c) in t.iter().enumerate() {
        for k in 0..3 {
            side.entry((c[k], c[(k + 1) % 3])).or_default().push(i);
        }
    }
    let open = side
        .iter()
        .filter(|((a, b), o)| o.len() != 1 || side.get(&(*b, *a)).is_none_or(|x| x.len() != 1))
        .count();
    if open > 0 {
        return Err(format!(
            "the STL part is not one closed solid: {open} triangle side(s) have no single neighbour (a hole, a gap, or bodies that touch). Repair the mesh, or use a STEP file"
        ));
    }
    let across: Vec<[usize; 3]> = t
        .iter()
        .map(|c| {
            [0, 1, 2].map(|k| {
                side.get(&(c[(k + 1) % 3], c[k]))
                    .and_then(|o| o.first())
                    .copied()
                    .unwrap_or(0)
            })
        })
        .collect();
    // The total volume shows which way one surface faces, not which way each of several does.
    let surfaces = surfaces(&across);
    if surfaces > 1 {
        return Err(format!(
            "the STL file holds {surfaces} separate closed surfaces; the check takes one part with one closed surface. Export each body to its own file, and remove a closed hollow inside the part"
        ));
    }
    let mut s = Solid {
        v,
        t,
        n: Vec::new(),
        area: Vec::new(),
        across,
        weld,
        volume: 0.0,
    };
    s.volume =
        s.t.iter()
            .map(|c| dot(s.v[c[0]], cross(s.v[c[1]], s.v[c[2]])) / 6.0)
            .sum();
    if s.volume < 0.0 {
        s.volume = -s.volume;
        for (c, x) in s.t.iter_mut().zip(&mut s.across) {
            c.swap(1, 2);
            // corners a b c with sides ab bc ca become a c b with sides ac cb ba
            x.swap(0, 2);
        }
    }
    if s.volume < 1e-9 * size.powi(3) {
        return Err("the STL part encloses no volume".into());
    }
    for c in &s.t {
        let x = cross(sub(s.v[c[1]], s.v[c[0]]), sub(s.v[c[2]], s.v[c[0]]));
        s.area.push(len(x) / 2.0);
        s.n.push(unit(x));
    }
    Ok(s)
}

/// The number of separate surfaces: groups of triangles with no shared side between them.
fn surfaces(across: &[[usize; 3]]) -> usize {
    let mut seen = vec![false; across.len()];
    let mut count = 0;
    for start in 0..across.len() {
        if seen[start] {
            continue;
        }
        count += 1;
        seen[start] = true;
        let mut todo = vec![start];
        while let Some(i) = todo.pop() {
            for j in across[i] {
                if !seen[j] {
                    seen[j] = true;
                    todo.push(j);
                }
            }
        }
    }
    count
}

/// The corners of the triangles with near ones joined, and the triangles on them; a triangle whose
/// corners joined is left out.
fn joined(tris: &[[V; 3]], weld: f64) -> (Vec<V>, Vec<[usize; 3]>) {
    let mut cells: BTreeMap<[i64; 3], Vec<usize>> = BTreeMap::new();
    let mut v: Vec<V> = Vec::new();
    let mut id = |p: V| -> usize {
        let cell = p.map(|x| (x / weld).floor() as i64);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let near = cells.get(&[cell[0] + dx, cell[1] + dy, cell[2] + dz]);
                    if let Some(&i) = near
                        .into_iter()
                        .flatten()
                        .find(|&&i| len(sub(v[i], p)) <= weld)
                    {
                        return i;
                    }
                }
            }
        }
        v.push(p);
        cells.entry(cell).or_default().push(v.len() - 1);
        v.len() - 1
    };
    let t = tris
        .iter()
        .map(|c| c.map(&mut id))
        .filter(|[a, b, c]| a != b && b != c && a != c)
        .collect();
    (v, t)
}

#[cfg(test)]
#[path = "stl_tests.rs"]
mod tests;
