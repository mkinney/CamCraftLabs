//! Whether SolidCraft's mesh of a body is where its listed edges are (CamCraftLabs#1321).
//! Provenance: our own geometry.

use crate::direct::v3;
use machinability::geom::{V, len, sub};
use serde_json::Value;

/// True when each end of the listed edges is a corner of the mesh. The faces and edges are in the
/// coordinates of the design and the mesh is in those of the component, so in a moved component
/// they are apart. False too when no edge has an end: then nothing says where the part is.
pub(crate) fn in_place(edges: &[Value], corners: &[V], near: f64) -> bool {
    let mut by_x: Vec<&V> = corners.iter().collect();
    by_x.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let met = |p: V| {
        let from = by_x.partition_point(|c| c[0] < p[0] - near);
        by_x[from..]
            .iter()
            .take_while(|c| c[0] <= p[0] + near)
            .any(|c| len(sub(**c, p)) <= near)
    };
    let mut ends = edges
        .iter()
        .flat_map(|e| [v3(&e["start"]), v3(&e["end"])])
        .flatten()
        .peekable();
    ends.peek().is_some() && ends.all(met)
}
