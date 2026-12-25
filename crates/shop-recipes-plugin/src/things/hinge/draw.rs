//! The hinge as SolidCraft commands. Every size is a design parameter and every point is an
//! expression of them, so the design follows when a size is changed later: the leaves, the pin and
//! the flat pattern.
//! Provenance: our own geometry against SolidCraft's command schemas, v0.67.0.

use super::sizes::{Sizes, Way};
use crate::length::number;
use crate::thing::{Command, Motion, Pair};
use serde_json::{Value, json};

/// The parameter that turns the hinge.
pub const ANGLE: &str = "hinge_angle";
pub const LEAF_A: &str = "Leaf A";
pub const LEAF_B: &str = "Leaf B";
pub const PIN: &str = "Pin";
pub const BLANK_A: &str = "Blank A";
pub const BLANK_B: &str = "Blank B";

/// A commands' list that is easy to read below.
#[derive(Default)]
struct Script(Vec<Command>);

impl Script {
    fn run(&mut self, command: &'static str, args: Value) {
        self.0.push((command, args));
    }
    fn size(&mut self, name: &str, expression: String) {
        let args = json!({"name": name, "expression": expression});
        self.run("parameters.add", args);
    }
    fn plain(&mut self, name: &str, expression: &str, unit: &str) {
        let args = json!({"name": name, "expression": expression, "unit": unit});
        self.run("parameters.add", args);
    }
    fn sketch(&mut self, plane: &str, name: &str, offset: Option<&str>) {
        let mut args = json!({"plane": plane, "name": name});
        if let Some(o) = offset {
            args["offset"] = json!(o);
        }
        self.run("sketch.create", args);
    }
    fn line(&mut self, points: &[[&str; 2]], closed: bool) {
        let args = json!({"points": points, "closed": closed});
        self.run("sketch.line", args);
    }
    fn finish(&mut self) {
        self.run("sketch.finish", json!({}));
    }
    /// An arc of radius `r` about (`cx`, `cy`) from the angle `from` to `to`, each measured from
    /// the sketch's second axis towards its first.
    fn arc(&mut self, (cx, cy): (&str, &str), r: &str, from: &str, to: &str) {
        let at = |a: &str| [format!("{cx} + {r}*sin({a})"), format!("{cy} + {r}*cos({a})")];
        let middle = format!("(({from}) + ({to}))/2");
        let args = json!({"start": at(from), "through": at(&middle), "end": at(to)});
        self.run("sketch.arc.three_point", args);
    }
    /// The cut just sketched, through `body`, and as many as there are fingers of the other leaf.
    fn cut_row(&mut self, name: &str, body: &str, deep: &str, first_leaf: bool) {
        let count = if first_leaf {
            "(hinge_knuckles - 1)/2"
        } else {
            "(hinge_knuckles + 1)/2"
        };
        self.finish();
        self.run(
            "solid.extrude",
            json!({"distance": deep, "operation": "cut", "targets": [body], "name": name}),
        );
        self.run(
            "solid.pattern.rectangular",
            json!({"features": [name], "dir1": [0, 1, 0], "count1": count,
                   "spacing1": "2*hinge_pitch", "name": format!("{name} row")}),
        );
    }
    /// The cut-outs of a finished leaf, sketched on its end. The step takes away all that stands on
    /// the leaf there: the back of the eye and the tab reach over the bottom of the cut-outs.
    fn notches(&mut self, s: &Sizes, name: &str, body: &str, first_leaf: bool) {
        let side = if first_leaf { "-" } else { "" };
        let other = if first_leaf { "" } else { "-" };
        let far = if s.way.folded() {
            "hinge_neck + hinge_tab + 1 mm"
        } else {
            "hinge_notch + hinge_eye_o"
        };
        let notch = format!("{side}hinge_notch");
        let far = format!("{side}({far})");
        let free = format!("{other}(hinge_eye_o + 1 mm)");
        let (down, up) = ("hinge_eye_o + 1 mm", "-hinge_eye_o - 1 mm");
        self.sketch("XZ", &format!("{name} sketch"), Some(first_cut(first_leaf)));
        self.line(
            &[
                [&notch, down],
                [&free, down],
                [&free, up],
                [&far, up],
                [&far, "hinge_eye_r"],
                [&notch, "hinge_eye_r"],
            ],
            true,
        );
        self.cut_row(name, body, "hinge_pitch + hinge_gap", first_leaf);
    }
    /// The cut-outs of a blank, x from `x0` to `x1`.
    fn blank_notches(&mut self, name: &str, body: &str, (x0, x1): (&str, &str), first_leaf: bool) {
        let y0 = format!("{BLANKS_Y}{}", first_cut(first_leaf));
        let y1 = format!("{y0} + hinge_pitch + hinge_gap");
        self.sketch("XY", &format!("{name} sketch"), Some("-1 mm"));
        self.line(&[[x0, &y0], [x1, &y0], [x1, &y1], [x0, &y1]], true);
        self.cut_row(name, body, "hinge_thickness + 2 mm", first_leaf);
    }
    /// The row of screw holes in `body` at `x`; `y` moves the row.
    fn holes(&mut self, s: &Sizes, body: &str, x: &str, y: &str, z: &str) {
        if s.holes == 0 {
            return;
        }
        let name = format!("{body} holes");
        self.run(
            "solid.cylinder",
            json!({"base": [x, format!("{y}hinge_length/hinge_holes/2"), z], "axis": [0, 0, 1],
                   "diameter": "hinge_hole", "height": "hinge_thickness", "operation": "cut",
                   "targets": [body], "name": name}),
        );
        self.run(
            "solid.pattern.rectangular",
            json!({"features": [name], "dir1": [0, 1, 0], "count1": "hinge_holes",
                   "spacing1": "hinge_length/hinge_holes", "name": format!("{body} hole row")}),
        );
    }
}

/// Where the blanks lie: behind the hinge.
const BLANKS_Y: &str = "-hinge_length - 20 mm + ";

/// The y at which the first cut-out begins.
fn first_cut(first_leaf: bool) -> &'static str {
    if first_leaf {
        "hinge_pitch - hinge_gap/2"
    } else {
        "-hinge_gap/2"
    }
}

/// The parameters: the typed ones in the unit they were typed in, then those that follow.
fn parameters(d: &mut Script, s: &Sizes) {
    for (name, l) in [
        ("hinge_length", s.length),
        ("hinge_width", s.width),
        ("hinge_thickness", s.thickness),
        ("hinge_pin", s.pin),
        ("hinge_play", s.play),
        ("hinge_gap", s.gap),
    ] {
        d.size(name, l.unit.expression(l.mm));
    }
    d.plain("hinge_knuckles", &s.knuckles.to_string(), "");
    if s.holes > 0 {
        d.plain("hinge_holes", &s.holes.to_string(), "");
        d.size("hinge_hole", s.hole.unit.expression(s.hole.mm));
    }
    d.plain(ANGLE, &format!("{} deg", number(s.opening, 4)), "deg");
    let follow = |d: &mut Script, name: &str, e: &str| d.size(name, e.to_string());
    follow(d, "hinge_eye_r", "(hinge_pin + hinge_play)/2");
    follow(d, "hinge_eye_o", "hinge_eye_r + hinge_thickness");
    follow(d, "hinge_pitch", "hinge_length/hinge_knuckles");
    follow(
        d,
        "hinge_notch",
        "sqrt((hinge_eye_o + hinge_gap)^2 - hinge_eye_r^2)",
    );
    if s.way == Way::Milled {
        d.plain(
            "hinge_eye_turn",
            "360 deg - acos(hinge_eye_r/hinge_eye_o)",
            "deg",
        );
        return;
    }
    // Where the strip keeps its length: 0.5 is the middle of its thickness.
    d.plain("hinge_k", "0.5", "");
    let round = "(hinge_eye_r + hinge_k*hinge_thickness)";
    if s.way == Way::Rolled {
        d.plain(
            "hinge_eye_turn",
            "270 deg + asin((hinge_eye_r - hinge_gap)/hinge_eye_o)",
            "deg",
        );
        let finger = format!("hinge_notch + hinge_eye_turn/(1 rad)*{round}");
        d.size("hinge_finger", finger);
    } else {
        d.plain(
            "hinge_back",
            "acos(hinge_thickness/(2*hinge_eye_r + hinge_thickness))",
            "deg",
        );
        d.plain("hinge_eye_turn", "180 deg + hinge_back", "deg");
        follow(
            d,
            "hinge_neck",
            "(2*hinge_eye_r + hinge_thickness)*sin(hinge_back)",
        );
        d.size("hinge_tab", s.unit.expression(s.tab));
        let finger =
            format!("hinge_notch + (hinge_eye_turn + hinge_back)/(1 rad)*{round} + hinge_tab");
        d.size("hinge_finger", finger);
    }
}

/// The section of leaf A with its eye. The sketch's second axis points down.
fn section(d: &mut Script, s: &Sizes) {
    const O: (&str, &str) = ("0 mm", "0 mm");
    const C: (&str, &str) = ("-hinge_neck", "-hinge_thickness");
    let (r, o, turn) = ("hinge_eye_r", "hinge_eye_o", "hinge_eye_turn");
    d.sketch("XZ", "Hinge section", None);
    d.arc(O, o, "0 deg", turn);
    match s.way {
        Way::Rolled => {
            let end = |r: &str| [format!("{r}*sin({turn})"), format!("{r}*cos({turn})")];
            let (a, b) = (end(o), end(r));
            d.line(&[[&a[0], &a[1]], [&b[0], &b[1]]], false);
            d.arc(O, r, "0 deg", turn);
            d.line(&[["0", r], ["-hinge_width", r], ["-hinge_width", o], ["0", o]], false);
        }
        Way::Welded | Way::Riveted => {
            d.arc(C, r, "hinge_back", "0 deg");
            let end = "-hinge_neck - hinge_tab";
            let top = "hinge_eye_r - hinge_thickness";
            d.line(
                &[
                    ["-hinge_neck", top],
                    [end, top],
                    [end, r],
                    ["-hinge_width", r],
                    ["-hinge_width", o],
                    ["0", o],
                ],
                false,
            );
            // The eye's inside, closed by the leaf.
            d.arc(O, r, "0 deg", turn);
            d.arc(C, o, "hinge_back", "0 deg");
            d.line(&[["-hinge_neck", r], ["0", r]], false);
        }
        Way::Milled => {
            let x = format!("{o}*sin({turn})");
            d.line(
                &[[&x, r], ["-hinge_width", r], ["-hinge_width", o], ["0", o]],
                false,
            );
            d.run(
                "sketch.circle.center",
                json!({"center": ["0", "0"], "radius": r}),
            );
        }
    }
    d.finish();
}

/// The leaves and the pin.
fn hinge(d: &mut Script, s: &Sizes) {
    section(d, s);
    d.run(
        "solid.extrude",
        json!({"distance": "hinge_length", "name": "Leaf with its eye", "body_name": LEAF_A}),
    );
    d.holes(s, LEAF_A, hole_x(s, true), "", "-hinge_eye_o");
    d.run(
        "solid.mirror",
        json!({"bodies": [LEAF_A], "plane": "YZ", "name": "The other leaf", "body_name": LEAF_B}),
    );
    d.notches(s, "Cut-outs A", LEAF_A, true);
    d.notches(s, "Cut-outs B", LEAF_B, false);
    d.run(
        "solid.move",
        json!({"bodies": [LEAF_B], "origin": [0, 0, 0], "axis": [0, -1, 0],
               "angle": format!("180 deg - {ANGLE}"), "name": "Opening"}),
    );
    d.run(
        "solid.cylinder",
        json!({"base": [0, 0, 0], "axis": [0, 1, 0], "diameter": "hinge_pin",
               "height": "hinge_length", "operation": "new", "name": "Pin", "body_name": PIN}),
    );
}

/// The x of the screw holes in leaf A (`a`) or, on the blank, from the leaf's edge.
fn hole_x(s: &Sizes, a: bool) -> &'static str {
    match (s.way.folded(), a) {
        (false, true) => "-(hinge_notch + hinge_width)/2",
        (true, true) => "-(hinge_neck + hinge_tab + hinge_width)/2",
        (false, false) => "(hinge_width - hinge_notch)/2",
        (true, false) => "(hinge_width - hinge_neck - hinge_tab)/2",
    }
}

/// The flat pattern of both leaves, beside the hinge, laid so that the fingers of one are in the
/// cut-outs of the other.
fn blanks(d: &mut Script, s: &Sizes) {
    d.size(
        "hinge_strip",
        "2*(hinge_width - hinge_notch) + hinge_finger + hinge_gap".into(),
    );
    // Leaf A from the left end of the strip, leaf B from the right end.
    let body = "-hinge_strip/2 + hinge_width - hinge_notch";
    let ends = [
        (BLANK_A, "-hinge_strip/2", format!("{body} + hinge_finger"), "-hinge_strip/2 + "),
        (BLANK_B, "hinge_strip/2", format!("{body} + hinge_gap"), "hinge_strip/2 - "),
    ];
    for (name, edge, tip, hole) in &ends {
        let low = "-hinge_length - 20 mm";
        d.sketch("XY", &format!("{name} outline"), None);
        d.line(
            &[[edge, low], [tip, low], [tip, "-20 mm"], [edge, "-20 mm"]],
            true,
        );
        d.finish();
        d.run(
            "solid.extrude",
            json!({"distance": "hinge_thickness", "name": name, "body_name": name}),
        );
        let x = format!("{hole}{}", hole_x(s, false));
        d.holes(s, name, &x, BLANKS_Y, "0 mm");
    }
    let end = format!("{body} + hinge_finger + 1 mm");
    d.blank_notches("Blank A cut-outs", BLANK_A, (body, &end), true);
    let (body, end) = (format!("-({body})"), format!("-({end})"));
    d.blank_notches("Blank B cut-outs", BLANK_B, (&end, &body), false);
}

/// The whole script.
pub fn script(s: &Sizes) -> Vec<Command> {
    let mut d = Script::default();
    parameters(&mut d, s);
    hinge(&mut d, s);
    let mut colours = vec![(LEAF_A, "#8fb8d8"), (LEAF_B, "#4f7fa6"), (PIN, "#d9a04a")];
    if s.way != Way::Milled {
        blanks(&mut d, s);
        colours.extend([(BLANK_A, "#8fb8d8"), (BLANK_B, "#4f7fa6")]);
    }
    for (body, colour) in colours {
        d.run(
            "appearance.assign",
            json!({"bodies": [body], "color": colour}),
        );
    }
    d.0
}

/// Each body with its volume, mm³. A blank has its leaf's: the strip keeps its length on its middle.
pub fn volumes(s: &Sizes) -> Vec<(String, f64)> {
    let (a, b, pin) = s.volumes();
    let mut out = vec![(LEAF_A, a), (LEAF_B, b), (PIN, pin)];
    if s.way != Way::Milled {
        out.extend([(BLANK_A, a), (BLANK_B, b)]);
    }
    out.into_iter().map(|(n, v)| (n.to_string(), v)).collect()
}

/// From closed to the asked opening, every 45° and at the end. The pin has half its play all round.
pub fn motion(s: &Sizes) -> Motion {
    let steps = (0..6).map(|k| f64::from(k) * 45.0);
    let mut values: Vec<f64> = steps.filter(|v| *v < s.opening).collect();
    values.push(s.opening);
    let pair = |a, b, gap| Pair { a, b, gap };
    Motion {
        parameter: ANGLE,
        unit: "deg",
        values,
        rest: s.opening,
        pairs: vec![
            pair(LEAF_A, LEAF_B, s.gap.mm),
            pair(LEAF_A, PIN, s.play.mm / 2.0),
            pair(LEAF_B, PIN, s.play.mm / 2.0),
        ],
    }
}
