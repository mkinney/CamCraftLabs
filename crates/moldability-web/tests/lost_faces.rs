//! The Moldability page reads the file with the same STEP reader as the machinability page, so a
//! face that the STEP library leaves out is named there too (CamCraftLabs#1656). Provenance: our
//! own test geometry; the entities are those of ISO 10303-21.

use moldability_web::report;

/// A ring whose torus cuts through itself: its tube (3) is fatter than the radius it runs about
/// (2), so the STEP library refuses the surface and leaves the one face of the file out.
const SPINDLE: &str = "\
ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('test part'),'2;1');
FILE_NAME('part.step','',(''),(''),'','','');
FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));
ENDSEC;
DATA;
#1=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));
#2=CARTESIAN_POINT('',(0.,0.,0.));
#3=DIRECTION('',(0.,0.,1.));
#4=DIRECTION('',(1.,0.,0.));
#5=AXIS2_PLACEMENT_3D('',#2,#3,#4);
#6=TOROIDAL_SURFACE('',#5,2.,3.);
#7=ADVANCED_FACE('',(),#6,.T.);
#8=CLOSED_SHELL('',(#7));
#9=MANIFOLD_SOLID_BREP('part',#8);
#10=(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#1))GLOBAL_UNIT_ASSIGNED_CONTEXT((#1,#1,#1))REPRESENTATION_CONTEXT('',''));
#11=ADVANCED_BREP_SHAPE_REPRESENTATION('part',(#9,#5),#10);
ENDSEC;
END-ISO-10303-21;
";

#[test]
fn the_page_refuses_a_spindle_torus_by_name() {
    let e = report::read("part.step", SPINDLE.as_bytes(), 1.0)
        .expect_err("the spindle torus is refused");
    assert!(e.contains("face 0"), "{e}");
    assert!(e.contains("torus"), "{e}");
    assert!(e.contains("cuts through itself"), "{e}");
}
