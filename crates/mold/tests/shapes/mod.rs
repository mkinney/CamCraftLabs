//! Test shapes as triangle meshes in mm, wound outward.

use mold::mesh::Tri;

/// An axis-aligned box from `lo` to `hi`, twelve triangles.
pub fn cuboid(lo: [f64; 3], hi: [f64; 3]) -> Vec<Tri> {
    let p = |i: usize, j: usize, k: usize| {
        [
            if i == 0 { lo[0] } else { hi[0] },
            if j == 0 { lo[1] } else { hi[1] },
            if k == 0 { lo[2] } else { hi[2] },
        ]
    };
    let quads = [
        [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
        [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
        [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
        [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
    ];
    quads
        .iter()
        .flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]])
        .collect()
}

/// An open cup, 40 x 30 x 20 mm outside with 2 mm walls and floor, opening up (+Z): a floor
/// slab and four walls standing on it.
/// Volume 40*30*20 - 36*26*18 = 24000 - 16848 = 7152 mm3; shadow along Z 40*30 = 1200 mm2.
pub fn cup() -> Vec<Tri> {
    let mut t = cuboid([0.0, 0.0, 0.0], [40.0, 30.0, 2.0]);
    t.extend(cuboid([0.0, 0.0, 2.0], [40.0, 2.0, 20.0]));
    t.extend(cuboid([0.0, 28.0, 2.0], [40.0, 30.0, 20.0]));
    t.extend(cuboid([0.0, 2.0, 2.0], [2.0, 28.0, 20.0]));
    t.extend(cuboid([38.0, 2.0, 2.0], [40.0, 28.0, 20.0]));
    t
}
