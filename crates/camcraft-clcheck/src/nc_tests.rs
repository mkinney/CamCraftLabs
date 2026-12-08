use super::*;

#[test]
fn comments_and_semicolons_are_not_code() {
    let (code, c) = split_comments("G01 X1. (a) Y2. ; tail");
    assert_eq!(code.trim(), "G01 X1.  Y2.");
    assert_eq!(c, vec!["a".to_string(), " tail".to_string()]);
    assert_eq!(
        split_comments("G0 X1 (op) ; note"),
        ("G0 X1  ".into(), vec!["op".into(), " note".into()])
    );
}

#[test]
fn words_are_letters_and_numbers_and_upper_cased() {
    assert_eq!(
        words("g01 x1. y2.").expect("words"),
        vec![('G', 1.0), ('X', 1.0), ('Y', 2.0)]
    );
    assert_eq!(
        words("%/ N1 G0").expect("words"),
        vec![('N', 1.0), ('G', 0.0)]
    );
    assert!(words("G01 X#1").is_err());
    assert!(words("G01 X1.2.3").is_err());
}
