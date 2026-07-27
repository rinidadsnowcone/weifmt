use std::error::Error;
use std::fmt;

pub const ETHER_DECIMALS: u32 = 18;
pub const MAX_DECIMALS: u32 = 38;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    Empty,
    InvalidDigit(char),
    Overflow,
    TooManyDecimals(u32),
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatError::Empty => write!(f, "value is empty"),
            FormatError::InvalidDigit(ch) => write!(f, "invalid digit: {ch:?}"),
            FormatError::Overflow => write!(f, "value does not fit in u128"),
            FormatError::TooManyDecimals(value) => {
                write!(f, "decimals must be 0..={MAX_DECIMALS}, got {value}")
            }
        }
    }
}

impl Error for FormatError {}

pub fn parse_wei(input: &str) -> Result<u128, FormatError> {
    let text = input.trim();
    if text.is_empty() {
        return Err(FormatError::Empty);
    }

    let mut value = 0u128;
    for ch in text.chars() {
        if !ch.is_ascii_digit() {
            return Err(FormatError::InvalidDigit(ch));
        }
        let digit = ch.to_digit(10).expect("ascii digit") as u128;
        value = value.checked_mul(10).ok_or(FormatError::Overflow)?;
        value = value.checked_add(digit).ok_or(FormatError::Overflow)?;
    }

    Ok(value)
}

pub fn format_units(value: u128, decimals: u32, pad: bool) -> Result<String, FormatError> {
    if decimals > MAX_DECIMALS {
        return Err(FormatError::TooManyDecimals(decimals));
    }

    if decimals == 0 {
        return Ok(value.to_string());
    }

    let divisor = 10u128.pow(decimals);
    let whole = value / divisor;
    let fraction = value % divisor;

    if pad {
        return Ok(format!(
            "{whole}.{fraction:0width$}",
            width = decimals as usize
        ));
    }

    if fraction == 0 {
        return Ok(whole.to_string());
    }

    let mut text = format!("{fraction:0width$}", width = decimals as usize);
    while text.ends_with('0') {
        text.pop();
    }
    Ok(format!("{whole}.{text}"))
}

pub fn format_ether(value: u128) -> String {
    format_units(value, ETHER_DECIMALS, false).expect("ether decimals are valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zero_and_small_values() {
        assert_eq!(parse_wei("0"), Ok(0));
        assert_eq!(parse_wei("1"), Ok(1));
        assert_eq!(parse_wei(" 123 "), Ok(123));
    }

    #[test]
    fn parses_max_u128() {
        let max = u128::MAX.to_string();
        assert_eq!(parse_wei(&max), Ok(u128::MAX));
    }

    #[test]
    fn rejects_empty_and_invalid_input() {
        assert_eq!(parse_wei(""), Err(FormatError::Empty));
        assert_eq!(parse_wei("12x"), Err(FormatError::InvalidDigit('x')));
    }

    #[test]
    fn rejects_overflow() {
        let too_big = u128::MAX.to_string() + "0";
        assert_eq!(parse_wei(&too_big), Err(FormatError::Overflow));
    }

    #[test]
    fn formats_ether_without_trailing_zeroes() {
        assert_eq!(format_ether(0), "0");
        assert_eq!(format_ether(1), "0.000000000000000001");
        assert_eq!(format_ether(1_000_000_000_000_000_000), "1");
        assert_eq!(format_ether(1_234_500_000_000_000_000), "1.2345");
        assert_eq!(format_ether(500_000_000_000_000_000), "0.5");
    }

    #[test]
    fn formats_with_padding_when_requested() {
        let text = format_units(1_234_500_000_000_000_000, ETHER_DECIMALS, true).unwrap();
        assert_eq!(text, "1.234500000000000000");
    }

    #[test]
    fn formats_zero_decimals() {
        assert_eq!(format_units(42, 0, false).unwrap(), "42");
    }

    #[test]
    fn rejects_too_many_decimals() {
        assert_eq!(
            format_units(1, MAX_DECIMALS + 1, false),
            Err(FormatError::TooManyDecimals(MAX_DECIMALS + 1))
        );
    }
}
