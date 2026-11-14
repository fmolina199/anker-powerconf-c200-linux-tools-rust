use crate::error::{C200Error, Result};

fn scan_digits(text: &str) -> Option<(bool, u64)> {
    let bytes = text.as_bytes();
    let mut i = 0;

    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }

    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }

    let start = i;
    let mut value: u64 = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value
            .checked_mul(10)?
            .checked_add((bytes[i] - b'0') as u64)?;
        i += 1;
    }

    if i == start || i != bytes.len() {
        return None;
    }

    Some((negative, value))
}

pub fn parse_long(text: &str) -> Option<i64> {
    let (negative, value) = scan_digits(text)?;

    if negative {
        if value > i64::MAX as u64 + 1 {
            return None;
        }
        Some((-(value as i128)) as i64)
    } else {
        if value > i64::MAX as u64 {
            return None;
        }
        Some(value as i64)
    }
}

pub fn parse_ulong(text: &str) -> Option<u64> {
    let (negative, value) = scan_digits(text)?;

    if negative {
        Some(0u64.wrapping_sub(value))
    } else {
        Some(value)
    }
}

pub fn parse_i32(text: &str) -> Result<i32> {
    let parsed = parse_long(text).ok_or(C200Error::new(libc::EINVAL))?;

    if parsed < i32::MIN as i64 || parsed > i32::MAX as i64 {
        return Err(C200Error::new(libc::EINVAL));
    }

    Ok(parsed as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_i32_accepts_plain_integers() {
        assert_eq!(parse_i32("60").unwrap(), 60);
        assert_eq!(parse_i32("-3").unwrap(), -3);
        assert_eq!(parse_i32(" 42").unwrap(), 42);
    }

    #[test]
    fn parse_i32_rejects_trailing_text_and_empty_input() {
        let err = parse_i32("60x").unwrap_err();
        assert_eq!(err.errno(), libc::EINVAL);

        let err = parse_i32("").unwrap_err();
        assert_eq!(err.errno(), libc::EINVAL);
    }

    #[test]
    fn parse_i32_rejects_values_outside_i32_range() {
        let err = parse_i32("2147483648").unwrap_err();
        assert_eq!(err.errno(), libc::EINVAL);

        let err = parse_i32("-2147483649").unwrap_err();
        assert_eq!(err.errno(), libc::EINVAL);
    }

    #[test]
    fn parse_ulong_wraps_negative_values_like_strtoul() {
        assert_eq!(parse_ulong("65535").unwrap(), 65535);
        assert_eq!(parse_ulong("-0").unwrap(), 0);
        assert_eq!(parse_ulong("-1").unwrap(), u64::MAX);
    }
}
