use durparse::{parse_duration, to_unit, ParseError};

#[test]
fn single_units() {
    let cases = [
        ("45", 45u64),
        ("45s", 45),
        ("10m", 600),
        ("2h", 7_200),
        ("3d", 259_200),
        ("1w", 604_800),
    ];
    for (input, expected) in cases {
        assert_eq!(parse_duration(input).unwrap(), expected, "input {input}");
    }
}

#[test]
fn long_suffixes_match_short_ones() {
    assert_eq!(parse_duration("2hour").unwrap(), 7_200);
    assert_eq!(parse_duration("2h").unwrap(), 7_200);
    assert_eq!(parse_duration("90sec").unwrap(), 90);
    assert_eq!(parse_duration("90s").unwrap(), 90);
}

#[test]
fn mixed_pairs_are_summed() {
    assert_eq!(parse_duration("1w2d3h4m5s").unwrap(), 788_645);
}

#[test]
fn whitespace_is_trimmed() {
    assert_eq!(parse_duration("  1h30m \n").unwrap(), 5_400);
}

#[test]
fn trailing_pair_defaults_to_seconds() {
    assert_eq!(parse_duration("1h30").unwrap(), 3_630);
}

#[test]
fn empty_input_is_rejected() {
    assert_eq!(parse_duration("   ").unwrap_err(), ParseError::Empty);
}

#[test]
fn overflow_is_reported() {
    assert_eq!(
        parse_duration("18446744073709551616").unwrap_err(),
        ParseError::Overflow
    );
    assert_eq!(
        parse_duration("18446744073709551615s1s").unwrap_err(),
        ParseError::Overflow
    );
}

#[test]
fn conversion_rounds_down() {
    assert_eq!(to_unit(5_400, "hour").unwrap(), 1);
    assert_eq!(to_unit(5_400, "min").unwrap(), 90);
    assert!(to_unit(5_400, "fortnight").is_err());
}
