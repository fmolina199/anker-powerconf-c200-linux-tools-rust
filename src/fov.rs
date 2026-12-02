use std::borrow::Cow;

use crate::device::Device;
use crate::error::Result;
use crate::parse;
use crate::vendor;

pub const FOV_SELECTOR: u8 = 0x10;
pub const FOV_PAYLOAD_SIZE: usize = vendor::MAX_PAYLOAD_SIZE;
pub const FOV_VALUE_OFFSET: usize = 2;

pub fn get(device: &mut dyn Device) -> Result<u16> {
    vendor::get_u16(device, FOV_SELECTOR, FOV_VALUE_OFFSET)
}

pub fn set(device: &mut dyn Device, value: u16) -> Result<()> {
    vendor::set_u16(device, FOV_SELECTOR, value, FOV_VALUE_OFFSET)
}

pub fn get_limits(device: &mut dyn Device) -> Result<(u16, u16)> {
    vendor::get_u16_limits(device, FOV_SELECTOR, FOV_VALUE_OFFSET)
}

#[allow(dead_code)]
pub fn encode_set_payload(payload: &mut [u8; FOV_PAYLOAD_SIZE], value: u16) {
    *payload = [0u8; FOV_PAYLOAD_SIZE];
    payload[0] = 0x00;
    payload[1] = 0x01;
    payload[FOV_VALUE_OFFSET] = (value & 0xff) as u8;
    payload[FOV_VALUE_OFFSET + 1] = (value >> 8) as u8;
    payload[FOV_VALUE_OFFSET + 2] = 0x00;
}

#[allow(dead_code)]
pub fn decode_payload(payload: &[u8; FOV_PAYLOAD_SIZE]) -> u16 {
    u16::from_le_bytes([payload[FOV_VALUE_OFFSET], payload[FOV_VALUE_OFFSET + 1]])
}

pub fn parse_value(text: &str) -> Option<u16> {
    if text.eq_ignore_ascii_case("narrow") {
        return Some(65);
    }

    if text.eq_ignore_ascii_case("medium") {
        return Some(78);
    }

    if text.eq_ignore_ascii_case("wide") {
        return Some(95);
    }

    let parsed = parse::parse_ulong(text)?;
    if parsed > u16::MAX as u64 {
        return None;
    }

    Some(parsed as u16)
}

pub fn describe_value(value: u16) -> Cow<'static, str> {
    match value {
        65 => Cow::Borrowed("65 (narrow)"),
        78 => Cow::Borrowed("78 (medium)"),
        95 => Cow::Borrowed("95 (wide)"),
        _ => Cow::Owned(format!("{value}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_set_payload() {
        let mut payload = [0xaa_u8; FOV_PAYLOAD_SIZE];
        encode_set_payload(&mut payload, 95);

        assert_eq!(payload[0], 0x00);
        assert_eq!(payload[1], 0x01);
        assert_eq!(payload[2], 0x5f);
        assert_eq!(payload[3], 0x00);
        assert_eq!(payload[4], 0x00);
        assert_eq!(payload[5], 0x00);
        assert_eq!(payload[63], 0x00);
    }

    #[test]
    fn test_decode_payload() {
        let mut payload = [0u8; FOV_PAYLOAD_SIZE];
        payload[2] = 78;
        payload[3] = 0;
        assert_eq!(decode_payload(&payload), 78);
    }

    #[test]
    fn test_parse_presets() {
        assert_eq!(parse_value("65"), Some(65));
        assert_eq!(parse_value("narrow"), Some(65));
        assert_eq!(parse_value("medium"), Some(78));
        assert_eq!(parse_value("wide"), Some(95));
        assert_eq!(parse_value("banana"), None);
    }

    #[test]
    fn test_describe_value() {
        assert_eq!(describe_value(65), "65 (narrow)");
        assert_eq!(describe_value(78), "78 (medium)");
        assert_eq!(describe_value(95), "95 (wide)");
        assert_eq!(describe_value(123), "123");
    }
}
