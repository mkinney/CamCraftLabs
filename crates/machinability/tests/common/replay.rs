//! A small stand-in for SolidCraft in the tests of the jaws (CamCraftLabs#1085): it runs the drawing
//! script and says which points lie in the bodies that are left. So the tests look at what is drawn,
//! not at the model that the overlap check reads.

use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use machinability::jaws_script::Script;
use serde_json::Value;
use std::collections::BTreeMap;

/// A body: a shape, or what a command made of other bodies.
#[derive(Clone)]
enum Body {
    Box(V, V),
    Cylinder(V, V, f64, f64),
    /// Turned about an axis through the origin by an angle in radians, then moved.
    Moved(Box<Body>, V, f64, V),
    Cut(Box<Body>, Box<Body>),
    Both(Box<Body>, Box<Body>),
}

impl Body {
    fn holds(&self, p: V) -> bool {
        match self {
            Body::Box(lo, hi) => (0..3).all(|i| p[i] > lo[i] && p[i] < hi[i]),
            Body::Cylinder(base, axis, radius, height) => {
                let v = sub(p, *base);
                let along = dot(v, *axis);
                along > 0.0 && along < *height && len(sub(v, scale(*axis, along))) < *radius
            }
            Body::Moved(body, k, angle, by) => {
                // Back the other way (the formula of Rodrigues).
                let q = sub(p, *by);
                let (s, c) = (-angle).sin_cos();
                let turned = add(scale(q, c), scale(cross(*k, q), s));
                body.holds(add(turned, scale(*k, dot(*k, q) * (1.0 - c))))
            }
            Body::Cut(a, b) => a.holds(p) && !b.holds(p),
            Body::Both(a, b) => a.holds(p) && b.holds(p),
        }
    }
}

fn vector(v: &Value) -> V {
    std::array::from_fn(|i| v[i].as_f64().expect("a number"))
}

fn name(v: &Value) -> String {
    v.as_str().expect("a name").to_string()
}

/// The bodies that the script leaves.
pub struct Drawn(BTreeMap<String, Body>);

impl Drawn {
    pub fn run(script: &Script) -> Drawn {
        let mut all: BTreeMap<String, Body> = BTreeMap::new();
        for (command, p) in script {
            let number = |key: &str| p[key].as_f64().expect("a number");
            let shape = match command.as_str() {
                "solid.box" => {
                    let lo = vector(&p["corner"]);
                    let size = [number("length"), number("width"), number("height")];
                    Some(Body::Box(lo, add(lo, size)))
                }
                "solid.cylinder" => {
                    let (base, axis) = (vector(&p["base"]), unit(vector(&p["axis"])));
                    Some(Body::Cylinder(
                        base,
                        axis,
                        number("radius"),
                        number("height"),
                    ))
                }
                _ => None,
            };
            match (command.as_str(), shape) {
                (_, Some(shape)) if p["operation"] == "cut" => {
                    let target = name(&p["targets"][0]);
                    let body = all.remove(&target).expect("the target");
                    all.insert(target, Body::Cut(Box::new(body), Box::new(shape)));
                }
                (_, Some(shape)) => {
                    all.insert(name(&p["body_name"]), shape);
                }
                ("solid.move", _) => {
                    let body = name(&p["bodies"][0]);
                    let old = all.remove(&body).expect("the body");
                    let (axis, angle) = match p.get("angle") {
                        Some(a) => (vector(&p["axis"]), a.as_f64().expect("an angle")),
                        None => ([1.0, 0.0, 0.0], 0.0),
                    };
                    let by = vector(&p["translate"]);
                    let new = Body::Moved(Box::new(old), unit(axis), angle.to_radians(), by);
                    all.insert(body, new);
                }
                ("solid.combine", _) => {
                    let target = name(&p["target"]);
                    let a = Box::new(all.remove(&target).expect("the target"));
                    let b = Box::new(all.remove(&name(&p["tools"][0])).expect("the tool"));
                    let new = if p["operation"] == "cut" {
                        Body::Cut(a, b)
                    } else {
                        Body::Both(a, b)
                    };
                    all.insert(target, new);
                }
                ("appearance.assign", _) => {}
                (other, _) => panic!("the stand-in does not know {other}"),
            }
        }
        Drawn(all)
    }

    pub fn names(&self) -> Vec<&str> {
        self.0.keys().map(String::as_str).collect()
    }

    /// Whether the body of this name holds the point.
    pub fn holds(&self, body: &str, p: V) -> bool {
        self.0.get(body).expect("a drawn body").holds(p)
    }
}
