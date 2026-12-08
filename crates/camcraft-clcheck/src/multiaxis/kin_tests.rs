use super::*;

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

/// An own, invented tilt-head machine (A about X carries B about Y).
pub const HEAD_HEAD: &str = r#"{
  "kinematics": { "default": { "units": { "length": "mm" }, "parts": [
    { "id": "base", "type": "table", "parts": [
      { "id": "x", "name": "X", "type": "linear", "parts": [ { "id": "y", "name": "Y", "type": "linear" } ] },
      { "id": "z", "name": "Z", "type": "linear", "parts": [
        { "id": "a", "name": "A", "type": "rotary", "axis": [1,0,0], "parts": [
          { "id": "b", "name": "B", "type": "rotary", "axis": [0,1,0], "parts": [
            { "id": "h", "name": "head", "type": "head" } ] } ] } ] } ] } ] } } }"#;

/// An own, invented table-table trunnion (A about X carries C about Z).
pub const TABLE_TABLE: &str = r#"{
  "kinematics": { "default": { "units": { "length": "mm" }, "parts": [
    { "id": "base", "type": "table", "parts": [
      { "id": "a", "name": "A", "type": "rotary", "axis": [1,0,0], "pivot": [0,0,-80], "parts": [
        { "id": "c", "name": "C", "type": "rotary", "axis": [0,0,1], "offset": [0,0,20] } ] },
      { "id": "z", "name": "Z", "type": "linear", "parts": [ { "id": "h", "name": "head", "type": "head" } ] } ] } ] } },
  "controller": { "rtcp": false } }"#;

#[test]
fn a_rotary_with_a_head_below_it_turns_the_tool() {
    let k = Kinematics::from_mch(HEAD_HEAD).expect("machine");
    assert_eq!(k.layout(), Layout::HeadHead);
    assert!(k.rtcp, "tilting axes infer tool centre point control");
    let letters: Vec<char> = k.rotary.iter().map(|r| r.letter).collect();
    assert_eq!(letters, ['A', 'B']);
    assert!(k.rotary.iter().all(|r| r.side == Side::Head));
}

#[test]
fn head_chain_axis_is_rx_a_ry_b_z() {
    let k = Kinematics::from_mch(HEAD_HEAD).expect("machine");
    // The indexed catalog case posts A33.69 B25.659 for the CL axis
    // (0.433, -0.5, 0.75) (CamCraftLabs#22).
    let v = k.tool_axis(&[33.69, 25.659]);
    assert!(
        (v[0] - 0.433).abs() < 2e-3 && (v[1] + 0.5).abs() < 2e-3 && (v[2] - 0.75).abs() < 2e-3,
        "{v:?}"
    );
}

#[test]
fn table_chain_axis_is_rc_c_ra_a_z() {
    let k = Kinematics::from_mch(TABLE_TABLE).expect("machine");
    assert_eq!(k.layout(), Layout::TableTable);
    assert!(k.rotary.iter().all(|r| r.side == Side::Table));
    // A first (tilt Z towards -Y for +A about X), then C about Z.
    let a = math::apply(&math::about([1.0, 0.0, 0.0], 30f64.to_radians()), Z);
    let want = math::apply(&math::about([0.0, 0.0, 1.0], 40f64.to_radians()), a);
    assert!(close(k.tool_axis(&[30.0, 40.0]), want));
    // The other order gives another axis: the order is not a free choice.
    let other = math::apply(
        &math::about([1.0, 0.0, 0.0], 30f64.to_radians()),
        math::apply(&math::about([0.0, 0.0, 1.0], 40f64.to_radians()), Z),
    );
    assert!(!close(want, other));
}

#[test]
fn pivots_come_from_pivot_or_the_parent_plus_offset() {
    let k = Kinematics::from_mch(TABLE_TABLE).expect("machine");
    assert_eq!(k.rotary[0].pivot, [0.0, 0.0, -80.0]);
    assert_eq!(k.rotary[1].pivot, [0.0, 0.0, -60.0]);
}

#[test]
fn without_rtcp_the_work_turns_about_its_pivot() {
    let k = Kinematics::from_mch(TABLE_TABLE).expect("machine");
    assert!(!k.rtcp);
    // A point 10 above the A pivot, A = 90 about X: Z' = -Y rotation of (0,0,10).
    let p = k.pose([0.0, 0.0, -70.0], &[90.0, 0.0]);
    assert!(close(p.tip, [0.0, -10.0, -80.0]), "{:?}", p.tip);
    // Angles zero: the program point is the part point.
    assert!(close(
        k.pose([1.0, 2.0, 3.0], &[0.0, 0.0]).tip,
        [1.0, 2.0, 3.0]
    ));
}

#[test]
fn with_rtcp_the_program_point_is_the_tip() {
    let k = Kinematics::from_mch(HEAD_HEAD).expect("machine");
    let p = k.pose([1.0, 2.0, 3.0], &[30.0, 10.0]);
    assert_eq!(p.tip, [1.0, 2.0, 3.0]);
}

#[test]
fn a_head_rotary_without_rtcp_is_refused_by_name() {
    let j = HEAD_HEAD.replace("] } } }", "] } }, \"controller\": { \"rtcp\": false } }");
    let e = Kinematics::from_mch(&j).expect_err("refused").to_string();
    assert!(
        e.contains("head-side rotary without tool centre point control"),
        "{e}"
    );
}

#[test]
fn a_work_turning_rotary_must_state_the_program_frame() {
    let j = TABLE_TABLE.replace(",\n  \"controller\": { \"rtcp\": false }", "");
    let e = Kinematics::from_mch(&j).expect_err("refused").to_string();
    assert!(e.contains("needs controller.rtcp stated"), "{e}");
    // Stated true: the program words are part-frame tip positions.
    let j = TABLE_TABLE.replace("\"rtcp\": false", "\"rtcp\": true");
    let k = Kinematics::from_mch(&j).expect("machine");
    assert!(k.rtcp);
    assert_eq!(k.pose([1.0, 2.0, 3.0], &[90.0, 0.0]).tip, [1.0, 2.0, 3.0]);
}

#[test]
fn the_case_states_the_frame_only_when_the_machine_is_silent() {
    // The machine file is the first source: a stated rtcp it disagrees with is refused.
    let e = Kinematics::from_mch_with_rtcp(TABLE_TABLE, Some(true))
        .expect_err("disagrees")
        .to_string();
    assert!(e.contains("disagrees with the machine"), "{e}");
    // A work-turning machine the file leaves silent: the case states the frame.
    let j = TABLE_TABLE.replace(",\n  \"controller\": { \"rtcp\": false }", "");
    assert!(
        !Kinematics::from_mch_with_rtcp(&j, Some(false))
            .expect("stated")
            .rtcp
    );
    assert!(
        Kinematics::from_mch_with_rtcp(&j, Some(true))
            .expect("stated")
            .rtcp
    );
    assert!(
        Kinematics::from_mch_with_rtcp(&j, None).is_err(),
        "silent machine, silent case: refused"
    );
    // A leaning head infers tool centre point control; the case cannot turn it off.
    assert!(
        Kinematics::from_mch_with_rtcp(HEAD_HEAD, None)
            .expect("inferred")
            .rtcp
    );
    assert!(
        Kinematics::from_mch_with_rtcp(HEAD_HEAD, Some(true))
            .expect("agrees")
            .rtcp
    );
    let e = Kinematics::from_mch_with_rtcp(HEAD_HEAD, Some(false))
        .expect_err("refused")
        .to_string();
    assert!(
        e.contains("head-side rotary without tool centre point control"),
        "{e}"
    );
}

#[test]
fn bad_machines_are_errors_not_panics() {
    assert!(Kinematics::from_mch("{").is_err());
    assert!(Kinematics::from_mch("{}").is_err());
    let j = HEAD_HEAD.replace("[1,0,0]", "[0,0,0]");
    assert!(
        Kinematics::from_mch(&j)
            .expect_err("zero axis")
            .to_string()
            .contains("no direction")
    );
    let j = HEAD_HEAD.replace("\"name\": \"A\"", "\"name\": \"AB\"");
    assert!(
        Kinematics::from_mch(&j)
            .expect_err("name")
            .to_string()
            .contains("one letter")
    );
    let j = HEAD_HEAD.replace("\"mm\"", "\"furlong\"");
    assert!(
        Kinematics::from_mch(&j)
            .expect_err("unit")
            .to_string()
            .contains("furlong")
    );
}

#[test]
fn a_three_axis_machine_has_no_rotary() {
    let j = r#"{"kinematics":{"default":{"parts":[{"id":"b","type":"table","parts":[
        {"id":"z","name":"Z","type":"linear","parts":[{"id":"h","type":"head"}]}]}]}}}"#;
    let k = Kinematics::from_mch(j).expect("machine");
    assert_eq!(k.layout(), Layout::ThreeAxis);
    assert_eq!(k.tool_axis(&[]), Z);
}

#[test]
fn inch_machines_scale_their_pivots() {
    let j = TABLE_TABLE.replace("\"mm\"", "\"inch\"");
    let k = Kinematics::from_mch(&j).expect("machine");
    assert!(close(k.rotary[0].pivot, [0.0, 0.0, -80.0 * 25.4]));
}
