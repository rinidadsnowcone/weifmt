use weifmt::format::{format_units, parse_wei, FormatError, MAX_DECIMALS};

#[test]
fn formats_max_u128_with_default_decimals() {
    let text = format_units(u128::MAX, 18, false).unwrap();
    assert!(text.starts_with("340282366920938463463."));
}

#[test]
fn rejects_values_above_u128() {
    let too_big = format!("{}0", u128::MAX);
    assert_eq!(parse_wei(&too_big), Err(FormatError::Overflow));
}

#[test]
fn keeps_all_decimals_when_padded() {
    let text = format_units(1, MAX_DECIMALS, true).unwrap();
    assert_eq!(text.len(), 2 + MAX_DECIMALS as usize);
    assert!(text.ends_with('1'));
    assert!(text.starts_with("0."));
}
