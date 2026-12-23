//! The wire EDM taper check (CamCraftLabs#1086): the angle of a program against the limit of a
//! machine with its setup and part thickness. The programs are our own; the limits and pages are
//! those of `machines/wire-edm/` (docs/decisions/590-wedm-limits-sources.md).

use nc_lint::wire_limits::{TaperWord, builtin, builtin_all, is_wire_control};
use nc_lint::wire_taper::{
    Angle, Inputs, Level, OpenKind, Report, Setup, Verdict, check, judge, length, scan,
};

fn run(program: &str, machine: &str, thickness: &str, setup: &str) -> Report {
    let inputs = Inputs::read(None, Some(machine), Some(thickness), Some(setup))
        .unwrap_or_else(|e| panic!("{machine} {thickness} {setup}: {e}"));
    check(program, &inputs)
}

/// The levels of the results, with their lines.
fn levels(r: &Report) -> Vec<(Level, Option<usize>)> {
    r.items.iter().map(|i| (i.level, i.line)).collect()
}

fn robofil(t: &str) -> String {
    format!("%\nG90 G21\nG92 X0. Y0.\nG51 {t}\nG41 D1 G01 X10. Y0.\nG50 G40 X0.\nM02\n")
}

fn sodick(a: &str) -> String {
    format!("G90 G20\nG92 X0. Y0.\nTP0.5 TN0 G51 {a}\nG41 H001 G01 X1. Y0.\nG50 G40 X0.\nM02\n")
}

#[test]
fn forty_degrees_on_a_robofil_240_needs_the_kit() {
    let p = robofil("T40.");
    for setup in ["standard", "13 mm"] {
        let r = run(&p, "robofil-240", "50mm", setup);
        assert_eq!(levels(&r), [(Level::Error, Some(4))], "{setup}");
        assert_eq!(r.summary, None, "{setup}");
        let i = &r.items[0];
        assert!(i.source.contains("205 975 570") && i.source.ends_with("p. 2.19"));
        assert_eq!(i.block.as_deref(), Some("G51 T40."));
    }
    let r = run(&p, "robofil-240", "50mm", "taper extension kit");
    assert_eq!(r.items, []);
    let s = r.summary.expect("says what was compared");
    assert!(s.contains("`T40.` on line 4") && s.contains("45 deg") && s.contains("p. 3"));
}

#[test]
fn the_limit_itself_is_allowed_unless_the_page_says_under() {
    // ROBOFIL 240, 6 mm nozzles: "under 10 deg". 13 mm nozzle: 30 deg.
    let over = |t: &str, setup| {
        !run(&robofil(t), "robofil-240", "50", setup)
            .items
            .is_empty()
    };
    assert!(over("T10.", "standard") && !over("T9.99", "standard"));
    assert!(over("T-10.", "standard"), "either way from vertical");
    assert!(over("T30.01", "13 mm") && !over("T-30.", "13 mm"));
}

#[test]
fn the_sodick_formula_limits_a_thick_part() {
    // AP350, 12 mm nozzle: U 1.38 in each way. 4 in thick: atan(1.38 / 4.8) = 16.04 deg.
    let r = run(&sodick("A20."), "sodick-ap350", "4in", "12 mm");
    assert_eq!(levels(&r), [(Level::Error, Some(3))]);
    assert!(r.items[0].message.contains("16.04 deg"), "{:?}", r.items);
    assert!(r.items[0].source.ends_with("p. 8-2"));
    // The same angle in a 2 in part is within atan(1.38 / 2.8) = 26.24 deg.
    assert_eq!(
        run(&sodick("A20."), "sodick-ap350", "50.8mm", "12 mm").items,
        []
    );
    // In a thin part the formula gives over 30 deg, and the nozzle is the limit.
    let r = run(&sodick("A31."), "sodick-ap350", "0.5", "12 mm");
    assert!(r.items[0].message.contains("is 30 deg"), "{:?}", r.items);
    // The 6 mm cups as delivered.
    let r = run(&sodick("A12."), "sodick-ap350", "1", "standard");
    assert!(r.items[0].source.ends_with("p. 8-14"));
}

#[test]
fn a_part_height_picks_its_entry() {
    // Mitsubishi MV1200R: 15 deg at 200 mm, 30 deg at 87 mm.
    let m = builtin("mitsubishi-mv1200r").expect("machine");
    let at = |t, deg| judge(&m, &Setup::Standard, t, deg);
    assert!(matches!(at(87.0, 30.0), Verdict::Within(_)));
    assert!(matches!(at(88.0, 30.0), Verdict::Over(l) if l.deg == 15.0));
    assert!(matches!(at(200.0, 15.0), Verdict::Within(_)));
    // Taller than the page goes: over its last angle is over, less than it is not known.
    assert!(matches!(at(210.0, 16.0), Verdict::Over(_)));
    assert!(matches!(at(210.0, 10.0), Verdict::Unknown(w) if w.contains("15 deg")));
}

#[test]
fn no_known_limit_is_said_and_never_passed() {
    // No page gives the taper of a ROBOFIL 380.
    let r = run(&robofil("T3."), "robofil-380", "50", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(4))]);
    assert!(r.items[0].message.contains("no limit known for this model"));
    assert_eq!(r.summary, None);
    // The U travel of an AQ400L has no source: over the nozzle's angle is over, under it is open.
    let r = run(&sodick("A5."), "sodick-aq400l", "1", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(3))]);
    assert!(r.items[0].message.contains("U travel"));
    let r = run(&sodick("A11."), "sodick-aq400l", "1", "standard");
    assert_eq!(levels(&r), [(Level::Error, Some(3))]);
    // No source says how a Mitsubishi program gives its angle.
    let r = run(&robofil("T3."), "mitsubishi-mv1200r", "50", "standard");
    assert_eq!(levels(&r), [(Level::Warning, None)]);
    // Thicker than the machine takes (220 mm, p. 1.4).
    let r = run(&robofil("T3."), "robofil-240", "221", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(4))]);
    assert!(r.items[0].message.contains("220 mm"));
}

#[test]
fn an_angle_the_program_does_not_show_is_said() {
    for t in ["T#101", "T-#101", "T[#1 + 2.]", "G65 P100 T5."] {
        let r = run(&robofil(t), "robofil-240", "50", "standard");
        assert_eq!(levels(&r), [(Level::Warning, Some(4))], "{t}");
        assert_eq!(r.summary, None, "{t}");
    }
    // No decimal point: within the limit as whole degrees is within it at any scale.
    let at = |t: &str| run(&robofil(t), "robofil-240", "50", "standard");
    assert_eq!(at("T5").items, []);
    assert_eq!(levels(&at("T5000")), [(Level::Warning, Some(4))]);
    // An angle over the limit stays an error beside one that cannot be read.
    let both = format!("{}G51 T40.\nG51 T5\n", robofil("T#1"));
    let r = run(&both, "robofil-240", "50", "standard");
    assert_eq!(
        levels(&r),
        [(Level::Error, Some(8)), (Level::Warning, Some(4))]
    );
    assert_eq!(r.summary, None);
}

#[test]
fn the_older_robofil_has_its_own_word_and_corners() {
    let p = |g: &str, a: &str| format!("G92 X0 Y0 I20. J0\n{g}\nG38 A{a}\nG01 X10.\nG27\nM02\n");
    let run = |g, a| run(&p(g, a), "robofil-290p", "100", "standard");
    assert_eq!(run("G28", "30.").items, []);
    assert_eq!(levels(&run("G28", "31.")), [(Level::Error, Some(3))]);
    // Three implied decimals: A30000 is 30 deg, A31000 is 31.
    assert_eq!(run("G28", "30000").items, []);
    assert_eq!(levels(&run("G28", "31000")), [(Level::Error, Some(3))]);
    // G29 and G30 lean more in a corner than the programmed angle.
    for g in ["G29", "G30"] {
        let r = run(g, "5.");
        assert_eq!(levels(&r), [(Level::Warning, Some(2))], "{g}");
        assert!(r.items[0].source.ends_with("p. 7.2.9"));
        assert!(run(g, "0").items.is_empty(), "{g} with no taper");
    }
}

#[test]
fn a_free_upper_guide_is_said() {
    let r = run("G01 X1. Y1. U5. V0\nM02\n", "robofil-240", "50", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(1))]);
    let r = run("C001\nV5\nG74\nG01 X1.\n", "sodick-a325", "1", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(3))]);
    let r = run("G141\nG01 X1.\n", "sodick-a325", "1", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(1))]);
    let r = run("G32 R20.\nG01 X1.\n", "robofil-190", "50", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(1))]);
}

#[test]
fn a_slug_attachment_leans_the_wire_on_the_older_robofil() {
    // The words of G48 have no source here, so the programs give it none.
    let r = run("G48\nG01 X10.\nG49\n", "robofil-290p", "100", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(1))]);
    assert!(r.items[0].source.contains("205 952 110") && r.items[0].source.contains("120"));
    assert_eq!(r.summary, None);
    // A taper within the limit does not hide it, and neither does a G29 in the same block.
    let p = "G28\nG38 A5.\nG01 X10.\nG49\n";
    let r = run(p, "robofil-290p", "100", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(4))]);
    let r = run("G29 G48\nG38 A5.\n", "robofil-290p", "100", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(1)); 2]);
    // On the T controls G48 is the corner rounding.
    let r = run("G48\nG01 X10.\nG49\n", "robofil-240", "100", "standard");
    assert_eq!(r.items, []);
}

#[test]
fn an_arc_with_another_centre_on_the_other_surface_is_said() {
    let at = |p: &str, m: &str| levels(&run(p, m, "50", "standard"));
    for m in ["charmilles-fi-x40", "robofil-240"] {
        for w in ["K3. L3.", "K3.", "L-3.", "K#1"] {
            let p = format!("G02 X10. Y0 I5. J0 {w}\n");
            assert_eq!(at(&p, m), [(Level::Warning, Some(1))], "{m} {w}");
            // G02 and G03 stay active.
            let p = format!("G3 X10. Y0 I5. J0\nX0 Y0 I-5. J0 {w}\n");
            assert_eq!(at(&p, m), [(Level::Warning, Some(2))], "{m} {w}");
            // The last arc of a subprogram can have M99 in its block.
            let p = format!("G02 X10. Y0. I5. J0. {w} M99\n");
            assert_eq!(at(&p, m), [(Level::Warning, Some(1))], "{m} {w} M99");
        }
    }
    // M99 has no K of its own, so K counts with no arc word beside it. A taper within the limit
    // does not hide it.
    let p = "G51 T5. G01 X1.\nG50\nG02 X10. Y0 I5. J0\nK3. M99\n";
    assert_eq!(at(p, "robofil-240"), [(Level::Warning, Some(4))]);
    for p in [
        "G02 X10. Y0 I5. J0 K0 L0\n",
        // A corner radius on each surface, a repeat count, a scale factor, the entry length.
        "G02 X10. Y0 I5. J0 R2. K3.\n",
        "G02 X10. Y0 I5. J0\nM98 P10 L3\nM98 P10 K2.\nM99 L2\nG65 P20 L3\nG13 L4.\n",
        "G02 X10. Y0 I5. J0\nG01 X20. K3.\n",
    ] {
        assert_eq!(at(p, "robofil-240"), [], "{p}");
    }
}

#[test]
fn words_with_another_meaning_are_no_taper() {
    let none = |p: &str, m: &str| {
        let r = run(p, m, "1", "standard");
        assert_eq!(r.items, [], "{p}");
        assert!(r.summary.is_some_and(|s| s.contains("no taper angle")));
    };
    none(
        "G912 T45\n(T40. in a comment)\nT0\nM02 ; T40.\n",
        "robofil-240",
    );
    // The speed stop SVO; a U in the same block is still the upper guide.
    none("G13 V5.\nG01 X1.\n", "robofil-240");
    let r = run("G13 V5. U1.\n", "robofil-240", "1", "standard");
    assert_eq!(levels(&r), [(Level::Warning, Some(1))]);
    none("G26 RA45.\nG01 X1.\n", "sodick-a325");
    none("GAJ,A40000,H100000\nG01 X1.\n", "robofil-290p");
}

#[test]
fn the_reader_goes_past_names_and_expressions() {
    let s = scan("X#1 G51T12.5\n", TaperWord::RobofilT);
    assert_eq!(s.angles[0].angle, Angle::Deg(12.5));
    let s = scan("g01 x1. u [#2]\n", TaperWord::RobofilT);
    assert_eq!(s.open[0].kind, OpenKind::UpperGuide);
}

#[test]
fn a_missing_input_skips_the_check_with_a_note() {
    let p = robofil("T40.");
    let read = |m, t, s| Inputs::read(Some("charmilles-wedm"), m, t, s).expect("inputs");
    let m = Some("robofil-240");
    for (inputs, says) in [
        (read(None, None, None), "the machine model"),
        (read(m, None, Some("standard")), "the part thickness"),
        (read(m, Some("50"), None), "the setup fitted"),
    ] {
        let r = check(&p, &inputs);
        assert_eq!(levels(&r), [(Level::Note, None)]);
        assert!(r.items[0].message.contains(says), "{:?}", r.items);
        assert_eq!(r.summary, None);
    }
    assert!(Inputs::read(None, None, Some("50"), None).is_err());
    assert!(is_wire_control("charmilles-wedm") && is_wire_control("sodick-edm"));
    assert!(!is_wire_control("haas-ngc-mill"));
}

#[test]
fn wrong_inputs_are_refused() {
    let read = |c, m, t, s| Inputs::read(c, Some(m), Some(t), Some(s)).expect_err("refused");
    assert!(read(None, "robofil-999", "5", "standard").contains("robofil-240"));
    let e = read(Some("sodick-edm"), "robofil-240", "5", "standard");
    assert!(e.contains("charmilles-wedm"));
    for t in ["0", "-5", "thick", "", "nan", "inf", "5cm"] {
        assert!(
            read(None, "robofil-240", t, "standard").contains("thickness"),
            "{t}"
        );
    }
    // A setup is its first whole words, and exactly one: `standard guides` is in the middle of
    // an AQ400L setup, and must not pick it.
    for (m, s) in [
        ("robofil-240", ""),
        ("robofil-240", "6 mm nozzle"),
        ("robofil-240", "1"),
        ("sodick-aq400l", "standard guides"),
        ("sodick-aq400l", "large"),
        ("robofil-380", "taper extension kit"),
    ] {
        assert!(read(None, m, "5", s).contains("standard"), "{m} {s}");
    }
}

#[test]
fn lengths_are_converted_to_the_unit_of_the_file() {
    assert_eq!(length("25.4mm", "inch"), Ok(1.0));
    assert_eq!(length("2 in", "mm"), Ok(50.8));
    assert_eq!(length(" 40 ", "mm"), Ok(40.0));
}

#[test]
fn every_control_of_a_machine_names_its_taper_word() {
    for (id, m) in builtin_all().expect("machines") {
        assert_eq!(m.control.is_some(), m.taper_word.is_some(), "{id}");
    }
}

#[test]
fn every_result_has_the_shared_form() {
    let mut seen = Vec::new();
    for r in [
        run(&robofil("T40."), "robofil-240", "50", "standard"),
        run(&robofil("T#1"), "robofil-240", "50", "standard"),
        run(&robofil("T1."), "mitsubishi-mv1200r", "50", "standard"),
        check("", &Inputs::default()),
    ] {
        for i in &r.items {
            i.to_shared("part.nc").validate().expect("complete");
            seen.push(i.brief("part.nc"));
        }
    }
    assert!(seen[0].starts_with("part.nc:4: error[WIRE-TAPER] taper `T40.` is 40 deg"));
    assert!(seen[2].starts_with("part.nc: warning[WIRE-TAPER]"));
    assert!(seen[3].starts_with("part.nc: note[WIRE-TAPER] taper check skipped"));
}
