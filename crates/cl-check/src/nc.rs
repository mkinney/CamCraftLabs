//! Reads the tool-tip moves of a posted 3-axis or indexed (3+2) word-address program
//! (RS-274 / ISO 6983 subset: G0-G3 in G17, G20/G21, G90/G91, I/J incremental
//! arc centres, R arcs; Fanuc-style `(OPERATION: ...)` comments name the
//! operation). Moves to machine home (G28/G30/G53) make the axes unknown
//! until a later block states them again. With rotary axes (a tilt-head
//! machine, TCP on: X Y Z stay in the part frame), the rotary words set the
//! tool axis of the moves that follow; the move that turns the head has an
//! unknown start, because the control chooses the way it gets there. With
//! one part-turning axis (a rotary table, CamCraftLabs#129) X Y Z are
//! machine positions and each end is turned into the part frame by its
//! angle; G93 inverse-time feed changes only F, which the check ignores.

use camcraft_clcheck::guard::{self, Guard};
use camcraft_clcheck::nc::{split_comments, words};

use crate::index::{self, Rotary};
use crate::{Arc, Move, MoveKind};

/// Reads a 3-axis program. A rotary word other than zero is refused: the case
/// has no axis for it.
pub fn read(text: &str, ops: &[String]) -> Result<Vec<Move>, String> {
    read_indexed(text, ops, &[])
}

/// Reads `text` into moves. `ops` are the operation names of the case;
/// an `(OPERATION: <name> - ...)` comment switches to that operation.
/// `rotary` are the machine's rotary axes in chain order (empty: 3-axis).
pub fn read_indexed(text: &str, ops: &[String], rotary: &[Rotary]) -> Result<Vec<Move>, String> {
    match read_until(text, ops, rotary) {
        (out, None) => Ok(out),
        (_, Some(refused)) => Err(refused),
    }
}

/// Like [`read_indexed`], up to the line that is refused, if there is one, with
/// why that line is: the moves before it can still be checked.
pub fn read_until(text: &str, ops: &[String], rotary: &[Rotary]) -> (Vec<Move>, Option<String>) {
    let mut out = Vec::new();
    let refused = follow(text, ops, rotary, &mut out).err();
    (out, refused)
}

fn follow(
    text: &str,
    ops: &[String],
    rotary: &[Rotary],
    out: &mut Vec<Move>,
) -> Result<(), String> {
    let mut st = State {
        angles: vec![0.0; rotary.len()],
        rotary: rotary.to_vec(),
        ..State::default()
    };
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        guard::line_end(raw).map_err(|e| format!("line {line}: {e}"))?;
        let (code, comments) = split_comments(raw);
        for c in &comments {
            if let Some(rest) = c.trim().strip_prefix("OPERATION:") {
                let name = rest.split(" - ").next().unwrap_or("").trim();
                let idx = ops.iter().position(|o| o == name).ok_or_else(|| {
                    format!("line {line}: operation {name:?} is not in the case's operation list")
                })?;
                st.op = Some(idx);
            }
        }
        let words = words(&code).map_err(|e| format!("line {line}: {e}"))?;
        if let Some(m) = st.block(&words).map_err(|e| format!("line {line}: {e}"))? {
            let op = st
                .op
                .ok_or_else(|| format!("line {line}: move before any OPERATION comment"))?;
            out.push(Move { line, op, ..m });
        }
    }
    Ok(())
}

#[derive(Debug)]
struct State {
    pos: [Option<f64>; 3],
    motion: Option<u8>,
    absolute: bool,
    scale: f64,
    op: Option<usize>,
    rotary: Vec<Rotary>,
    /// Current angle of each rotary axis, degrees.
    angles: Vec<f64>,
    /// The head turned since the last move: that move's start is unknown.
    turn_pending: bool,
    guard: Guard,
}

impl Default for State {
    fn default() -> Self {
        State {
            pos: [None; 3],
            motion: None,
            absolute: true,
            scale: 1.0,
            op: None,
            rotary: Vec::new(),
            angles: Vec::new(),
            turn_pending: false,
            guard: Guard::default(),
        }
    }
}

impl State {
    /// Applies one block; returns the move it makes, if any (with `line`
    /// and `op` still to be set by the caller).
    fn block(&mut self, words: &[(char, f64)]) -> Result<Option<Move>, String> {
        if !self.guard.block(words).map_err(|e| e.to_string())? {
            return Ok(None);
        }
        let mut home = false;
        let mut motion_here = None;
        for &(l, v) in words {
            if l != 'G' {
                continue;
            }
            let g = (v * 10.0).round() as i64;
            match g {
                0 | 10 | 20 | 30 => motion_here = Some((g / 10) as u8),
                170 | 400 | 430 | 434 | 490 | 500 | 501 | 540..=593 | 610 | 611 | 640 => {}
                690 | 911 | 921 | 930 | 940 | 950 | 970 | 980 | 990 => {}
                180 | 190 => return Err("only the G17 (XY) plane is supported".into()),
                200 => self.scale = 25.4,
                210 => self.scale = 1.0,
                900 => self.absolute = true,
                910 => self.absolute = false,
                280 | 300 | 530 => home = true,
                // G80 is a canned-cycle code; clearing the motion mode too is
                // safe (an axis-only block then errors instead of guessing).
                800 => self.motion = None,
                730 | 740 | 760 | 810..=890 => {
                    return Err(format!("canned cycle G{v} is not supported by the pilot"));
                }
                _ => return Err(guard::unread(v).to_string()),
            }
        }
        let get = |c: char| words.iter().find(|w| w.0 == c).map(|w| w.1);
        let axes = [get('X'), get('Y'), get('Z')];
        let before = index::tool_axis(&self.rotary, &self.angles);
        let old_angles = self.angles.clone();
        for (r, a) in self.rotary.iter().zip(self.angles.iter_mut()) {
            if let Some(v) = get(r.letter) {
                *a = v;
            }
        }
        let axis = index::tool_axis(&self.rotary, &self.angles);
        let arc = motion_here.or(self.motion).is_some_and(|m| m >= 2);
        // An arc with a centre and no end point is a full circle (FANUC 0i-F
        // p. 134, Haas mill manual 96-8210 PDF p. 359; LinuxCNC p. 937 refuses
        // it, and then the tool does not go there).
        let centre = arc && words.iter().any(|w| matches!(w.0, 'I' | 'J' | 'R'));
        let moves = !home && (centre || axes.iter().any(Option::is_some));
        // G28 and G30 have words of their own; G53 names a place.
        if !home || words.contains(&('G', 53.0)) {
            let mut letters = vec!['X', 'Y', 'Z'];
            letters.extend(self.rotary.iter().map(|r| r.letter));
            // An axis that the case does not have may stand at zero only.
            let zero = |w: &&(char, f64)| matches!(w.0, 'A' | 'B' | 'C') && w.1 == 0.0;
            letters.extend(words.iter().filter(zero).map(|w| w.0));
            let checked = self.guard.words(words, &letters, arc, moves);
            checked.map_err(|e| e.to_string())?;
        }
        if index::is_table(&self.rotary) && !home {
            if motion_here.is_some() {
                self.motion = motion_here;
            }
            return self.table_move(words, axes, &old_angles, axis, moves);
        }
        self.turn_pending |= index::key(axis) != index::key(before);
        let turned = self.turn_pending;
        if home {
            // A move to machine home: the axes named go to an unknown place.
            for (k, a) in axes.iter().enumerate() {
                if a.is_some() {
                    self.pos[k] = None;
                }
            }
            // A G0/G1 in the same block (G53 G0 Z0) still sets the mode.
            if motion_here.is_some() {
                self.motion = motion_here;
            }
            return Ok(None);
        }
        if motion_here.is_some() {
            self.motion = motion_here;
        }
        if !moves {
            return Ok(None);
        }
        let motion = self.motion.ok_or("axis words without a motion mode")?;
        let mut to = [0.0; 3];
        for k in 0..3 {
            to[k] = match (axes[k], self.pos[k], self.absolute) {
                (Some(a), _, true) => a * self.scale,
                (Some(a), Some(p), false) => p + a * self.scale,
                (None, Some(p), _) => p,
                (Some(_), None, false) | (None, None, _) => f64::NAN,
            };
        }
        let from_known = self.pos.iter().all(Option::is_some) && !turned;
        let mut from = self.pos.map(|p| p.unwrap_or(f64::NAN));
        if turned {
            from = [f64::NAN; 3];
            self.turn_pending = false;
        }
        for (p, t) in self.pos.iter_mut().zip(to) {
            if !t.is_nan() {
                *p = Some(t);
            }
        }
        if motion == 0 {
            return Ok(Some(Move {
                line: 0,
                kind: MoveKind::Rapid,
                from,
                to,
                arc: None,
                op: 0,
                axis,
            }));
        }
        if !from_known || to.iter().any(|v| v.is_nan()) {
            return Err(
                "feed move from or to an unknown position (after G28/G53 or at start)".into(),
            );
        }
        let arc = if motion == 1 {
            None
        } else {
            if index::key(axis) != index::key(index::Z) {
                return Err("an arc with a tilted tool axis is not supported".into());
            }
            Some(self.arc(words, from, to, motion == 3)?)
        };
        Ok(Some(Move {
            line: 0,
            kind: MoveKind::Feed,
            from,
            to,
            arc,
            op: 0,
            axis,
        }))
    }

    /// One block on a part-turning 4th axis (CamCraftLabs#129). X Y Z are
    /// machine positions; the move is turned into the part frame by the
    /// rotary angle at each end. A rapid that turns the part has an unknown
    /// path (from unknown, also for a block with only the rotary word, which
    /// moves the part under the tool); a feed that turns it is
    /// `Simultaneous`; an arc that turns it is refused.
    fn table_move(
        &mut self,
        words: &[(char, f64)],
        axes: [Option<f64>; 3],
        old_angles: &[f64],
        axis: [f64; 3],
        moves: bool,
    ) -> Result<Option<Move>, String> {
        let turned = old_angles != self.angles.as_slice();
        if !moves && !turned {
            return Ok(None);
        }
        let motion = self.motion.ok_or("axis words without a motion mode")?;
        let mut to = [0.0; 3];
        for k in 0..3 {
            to[k] = match (axes[k], self.pos[k], self.absolute) {
                (Some(a), _, true) => a * self.scale,
                (Some(a), Some(p), false) => p + a * self.scale,
                (None, Some(p), _) => p,
                (Some(_), None, false) | (None, None, _) => f64::NAN,
            };
        }
        let from_known = self.pos.iter().all(Option::is_some);
        let from_m = self.pos.map(|p| p.unwrap_or(f64::NAN));
        for (p, t) in self.pos.iter_mut().zip(to) {
            if !t.is_nan() {
                *p = Some(t);
            }
        }
        let from = index::part_point(&self.rotary, old_angles, from_m);
        let to_part = index::part_point(&self.rotary, &self.angles, to);
        let mv = |kind, from, arc| Move {
            line: 0,
            kind,
            from,
            to: to_part,
            arc,
            op: 0,
            axis,
        };
        if motion == 0 {
            let from = if turned { [f64::NAN; 3] } else { from };
            return Ok(Some(mv(MoveKind::Rapid, from, None)));
        }
        if !from_known || to.iter().any(|v| v.is_nan()) {
            return Err(
                "feed move from or to an unknown position (after G28/G53 or at start)".into(),
            );
        }
        if motion == 1 {
            let kind = if turned {
                MoveKind::Simultaneous
            } else {
                MoveKind::Feed
            };
            return Ok(Some(mv(kind, from, None)));
        }
        if turned {
            return Err("an arc that turns the part is not supported".into());
        }
        if index::key(axis) != index::key(index::Z) {
            return Err("an arc with a tilted tool axis is not supported".into());
        }
        let arc = self.arc(words, from, to_part, motion == 3)?;
        Ok(Some(mv(MoveKind::Feed, from, Some(arc))))
    }

    fn arc(
        &self,
        words: &[(char, f64)],
        from: [f64; 3],
        to: [f64; 3],
        ccw: bool,
    ) -> Result<Arc, String> {
        let get = |c: char| words.iter().find(|w| w.0 == c).map(|w| w.1 * self.scale);
        if let Some(r) = get('R') {
            return Ok(Arc {
                center: r_center(from, to, r, ccw)?,
                ccw,
            });
        }
        let (i, j) = (get('I').unwrap_or(0.0), get('J').unwrap_or(0.0));
        if get('I').is_none() && get('J').is_none() {
            return Err("arc without I/J or R".into());
        }
        Ok(Arc {
            center: [from[0] + i, from[1] + j],
            ccw,
        })
    }
}

/// Centre of an R-form arc: R > 0 takes the arc of 180 degrees or less,
/// R < 0 the longer one (RS-274 radius format).
fn r_center(from: [f64; 3], to: [f64; 3], r: f64, ccw: bool) -> Result<[f64; 2], String> {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let d = dx.hypot(dy);
    if d < 1e-9 {
        return Err("R arc with the same start and end point".into());
    }
    let h2 = r * r - d * d / 4.0;
    if h2 < -1e-6 {
        return Err(format!(
            "R arc radius {r} is smaller than half the chord {}",
            d / 2.0
        ));
    }
    let h = h2.max(0.0).sqrt();
    // Left normal of the chord; for a short ccw arc the centre is on the left.
    let (nx, ny) = (-dy / d, dx / d);
    let side = if (r > 0.0) == ccw { 1.0 } else { -1.0 };
    let (mx, my) = ((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0);
    Ok([mx + side * h * nx, my + side * h * ny])
}

#[cfg(test)]
#[path = "nc_tests.rs"]
mod tests;
