//! Parse human durations such as `1h30m` into whole seconds.

pub mod units;

use units::table;

/// Everything that can go wrong while reading a duration string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingNumber(String),
    UnknownUnit(String),
    Overflow,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Empty => write!(f, "duration is empty"),
            ParseError::MissingNumber(rest) => write!(f, "expected a number before `{rest}`"),
            ParseError::UnknownUnit(unit) => write!(f, "unknown unit `{unit}`"),
            ParseError::Overflow => write!(f, "duration does not fit in u64"),
        }
    }
}

impl std::error::Error for ParseError {}

const OUTPUT_UNITS: [(&str, u64); 4] = [
    ("sec", 1),
    ("min", 60),
    ("hour", 3_600),
    ("day", 86_400),
];

/// Sum every `number + unit` pair found in `input`.
pub fn parse_duration(input: &str) -> Result<u64, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }

    let index = table();
    let bytes = trimmed.as_bytes();
    let mut total: u64 = 0;
    let mut pairs = 0usize;
    let mut cursor = 0usize;

    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if byte == b' ' || byte == b',' || byte == b'_' {
            cursor += 1;
            continue;
        }
        if !byte.is_ascii_digit() {
            return Err(ParseError::MissingNumber(trimmed[cursor..].to_string()));
        }

        let number_start = cursor;
        while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
            cursor += 1;
        }
        let value: u64 = trimmed[number_start..cursor]
            .parse()
            .map_err(|_| ParseError::Overflow)?;

        let unit_start = cursor;
        while cursor < bytes.len() && bytes[cursor].is_ascii_alphabetic() {
            cursor += 1;
        }
        let suffix = &trimmed[unit_start..cursor];
        let multiplier = if suffix.is_empty() {
            1
        } else {
            index
                .lookup(suffix)
                .ok_or_else(|| ParseError::UnknownUnit(suffix.to_string()))?
        };

        let scaled = value.checked_mul(multiplier).ok_or(ParseError::Overflow)?;
        total = total.checked_add(scaled).ok_or(ParseError::Overflow)?;
        pairs += 1;
    }

    if pairs == 0 {
        return Err(ParseError::Empty);
    }
    Ok(total)
}

/// Convert a second count into `unit`, rounding down.
pub fn to_unit(seconds: u64, unit: &str) -> Result<u64, ParseError> {
    let multiplier = OUTPUT_UNITS
        .iter()
        .find(|(name, _)| *name == unit)
        .map(|(_, value)| *value)
        .ok_or_else(|| ParseError::UnknownUnit(unit.to_string()))?;
    Ok(seconds / multiplier)
}

/// Render a second count for the CLI.
pub fn format_total(seconds: u64, unit: &str) -> Result<String, ParseError> {
    let value = to_unit(seconds, unit)?;
    Ok(format!("{value}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_seconds() {
        assert_eq!(parse_duration("90").unwrap(), 90);
    }

    #[test]
    fn compound_units() {
        assert_eq!(parse_duration("1h30m").unwrap(), 5_400);
    }

    #[test]
    fn separators_are_optional() {
        assert_eq!(parse_duration("1h, 30m").unwrap(), 5_400);
        assert_eq!(parse_duration("2d_4h").unwrap(), 187_200);
    }

    #[test]
    fn rejects_unknown_suffix() {
        assert_eq!(
            parse_duration("3x").unwrap_err(),
            ParseError::UnknownUnit("x".to_string())
        );
    }
}
