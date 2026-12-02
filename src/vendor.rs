use crate::device::Device;
use crate::error::{C200Error, Result};

pub const UNIT_ID: u8 = 0x06;
pub const MAX_PAYLOAD_SIZE: usize = 64;

pub const SET_CUR: u8 = 0x01;
pub const GET_CUR: u8 = 0x81;
pub const GET_MIN: u8 = 0x82;
pub const GET_MAX: u8 = 0x83;
pub const GET_LEN: u8 = 0x85;

pub fn get_length(device: &mut dyn Device, selector: u8) -> Result<u16> {
    let mut len_bytes = [0u8; 2];

    device.xu_query(UNIT_ID, selector, GET_LEN, 2, &mut len_bytes)?;

    let size = u16::from_le_bytes([len_bytes[0], len_bytes[1]]);
    if size == 0 || size > MAX_PAYLOAD_SIZE as u16 {
        return Err(C200Error::new(libc::EMSGSIZE));
    }

    Ok(size)
}

pub fn query_payload(
    device: &mut dyn Device,
    selector: u8,
    query: u8,
) -> Result<(u16, [u8; MAX_PAYLOAD_SIZE])> {
    let size = get_length(device, selector)?;
    let mut payload = [0u8; MAX_PAYLOAD_SIZE];
    device.xu_query(UNIT_ID, selector, query, size, &mut payload)?;
    Ok((size, payload))
}

pub fn get_payload(device: &mut dyn Device, selector: u8) -> Result<(u16, [u8; MAX_PAYLOAD_SIZE])> {
    query_payload(device, selector, GET_CUR)
}

pub fn set_payload(
    device: &mut dyn Device,
    selector: u8,
    payload: &mut [u8],
    size: u16,
) -> Result<()> {
    device.xu_query(UNIT_ID, selector, SET_CUR, size, payload)
}

pub fn get_bool(device: &mut dyn Device, selector: u8) -> Result<bool> {
    let (_, payload) = get_payload(device, selector)?;
    Ok(payload[0] == 0x01)
}

pub fn set_bool(device: &mut dyn Device, selector: u8, value: bool) -> Result<()> {
    let (size, mut payload) = get_payload(device, selector)?;

    payload.fill(0);
    payload[0] = if value { 0x01 } else { 0x00 };
    set_payload(device, selector, &mut payload, size)
}

pub fn get_u8(device: &mut dyn Device, selector: u8) -> Result<u8> {
    let (_, payload) = get_payload(device, selector)?;
    Ok(payload[0])
}

pub fn set_u8(device: &mut dyn Device, selector: u8, value: u8) -> Result<()> {
    let (size, mut payload) = get_payload(device, selector)?;

    payload.fill(0);
    payload[0] = value;
    set_payload(device, selector, &mut payload, size)
}

pub fn get_u16(device: &mut dyn Device, selector: u8, value_offset: usize) -> Result<u16> {
    if value_offset + 1 >= MAX_PAYLOAD_SIZE {
        return Err(C200Error::new(libc::EINVAL));
    }

    let (_, payload) = get_payload(device, selector)?;
    Ok(u16::from_le_bytes([
        payload[value_offset],
        payload[value_offset + 1],
    ]))
}

pub fn set_u16(
    device: &mut dyn Device,
    selector: u8,
    value: u16,
    value_offset: usize,
) -> Result<()> {
    if value_offset + 1 >= MAX_PAYLOAD_SIZE {
        return Err(C200Error::new(libc::EINVAL));
    }

    let (size, mut payload) = get_payload(device, selector)?;

    payload.fill(0);
    payload[0] = 0x00;
    payload[1] = 0x01;
    payload[value_offset] = (value & 0xff) as u8;
    payload[value_offset + 1] = (value >> 8) as u8;
    set_payload(device, selector, &mut payload, size)
}

pub fn get_u8_limits(device: &mut dyn Device, selector: u8) -> Result<(u8, u8)> {
    let (_, min) = query_payload(device, selector, GET_MIN)?;
    let (_, max) = query_payload(device, selector, GET_MAX)?;

    Ok((min[0], max[0]))
}

pub fn get_u16_limits(
    device: &mut dyn Device,
    selector: u8,
    value_offset: usize,
) -> Result<(u16, u16)> {
    if value_offset + 1 >= MAX_PAYLOAD_SIZE {
        return Err(C200Error::new(libc::EINVAL));
    }

    let (_, min) = query_payload(device, selector, GET_MIN)?;
    let (_, max) = query_payload(device, selector, GET_MAX)?;

    Ok((
        u16::from_le_bytes([min[value_offset], min[value_offset + 1]]),
        u16::from_le_bytes([max[value_offset], max[value_offset + 1]]),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::FakeDevice;

    const FOV_SELECTOR: u8 = 0x10;

    #[test]
    fn get_len_then_get_cur_decodes() {
        let mut fake = FakeDevice::new();
        fake.control(FOV_SELECTOR, 60, &[0x00, 0x01, 0x4e, 0x00]);

        assert_eq!(get_length(&mut fake, FOV_SELECTOR).unwrap(), 60);

        let (size, payload) = get_payload(&mut fake, FOV_SELECTOR).unwrap();
        assert_eq!(size, 60);
        assert_eq!(payload[2], 78);
        assert_eq!(payload[3], 0);
    }

    #[test]
    fn set_cur_sends_the_full_payload() {
        let mut fake = FakeDevice::new();
        fake.control(FOV_SELECTOR, 60, &[0x00, 0x01, 0x5f, 0x00]);

        set_u16(&mut fake, FOV_SELECTOR, 95, 2).unwrap();

        assert_eq!(fake.queries.len(), 1);
        let (unit, selector, query, size, bytes) = &fake.queries[0];
        assert_eq!(*unit, UNIT_ID);
        assert_eq!(*selector, FOV_SELECTOR);
        assert_eq!(*query, SET_CUR);
        assert_eq!(*size, 60);
        assert_eq!(bytes.len(), 60);
        assert_eq!(&bytes[..4], &[0x00, 0x01, 0x5f, 0x00]);
        assert!(bytes[4..].iter().all(|&b| b == 0x00));
    }

    #[test]
    fn zero_length_is_emsgsize() {
        let mut fake = FakeDevice::new();
        fake.control(FOV_SELECTOR, 0, &[]);

        let err = get_length(&mut fake, FOV_SELECTOR).unwrap_err();
        assert_eq!(err.errno(), libc::EMSGSIZE);
    }

    #[test]
    fn oversized_length_is_emsgsize() {
        let mut fake = FakeDevice::new();
        fake.control(FOV_SELECTOR, 65, &[]);

        let err = get_length(&mut fake, FOV_SELECTOR).unwrap_err();
        assert_eq!(err.errno(), libc::EMSGSIZE);
    }

    #[test]
    fn value_offset_past_the_buffer_is_invalid() {
        let mut fake = FakeDevice::new();
        fake.control(FOV_SELECTOR, 60, &[0; 64]);

        let err = get_u16(&mut fake, FOV_SELECTOR, 63).unwrap_err();
        assert_eq!(err.errno(), libc::EINVAL);

        let err = set_u16(&mut fake, FOV_SELECTOR, 95, 63).unwrap_err();
        assert_eq!(err.errno(), libc::EINVAL);
    }

    #[test]
    fn bool_and_u8_round_trip() {
        let mut fake = FakeDevice::new();
        fake.control(0x13, 1, &[0x01]);
        fake.control(0x12, 1, &[0x02]);

        assert!(get_bool(&mut fake, 0x13).unwrap());
        assert_eq!(get_u8(&mut fake, 0x12).unwrap(), 2);

        set_bool(&mut fake, 0x13, false).unwrap();
        assert_eq!(fake.queries[0].4, vec![0x00]);
    }

    #[test]
    fn u8_limits_use_get_min_and_get_max() {
        let mut fake = FakeDevice::new();
        fake.control(0x12, 1, &[0x02]);
        fake.limits(0x12, &[0x01], &[0x03]);

        assert_eq!(get_u8_limits(&mut fake, 0x12).unwrap(), (1, 3));
    }

    #[test]
    fn u16_limits_use_the_value_offset() {
        let mut min = [0u8; 60];
        let mut max = [0u8; 60];
        min[2] = 65;
        max[2] = 0xff;
        max[3] = 0x17;

        let mut fake = FakeDevice::new();
        fake.control(FOV_SELECTOR, 60, &[0x00, 0x01, 0x4e, 0x00]);
        fake.limits(FOV_SELECTOR, &min, &max);

        assert_eq!(
            get_u16_limits(&mut fake, FOV_SELECTOR, 2).unwrap(),
            (65, 6143)
        );
    }

    #[test]
    fn limits_offset_past_the_buffer_is_invalid() {
        let mut fake = FakeDevice::new();
        fake.control(FOV_SELECTOR, 60, &[0; 64]);

        let err = get_u16_limits(&mut fake, FOV_SELECTOR, 63).unwrap_err();
        assert_eq!(err.errno(), libc::EINVAL);
    }

    #[test]
    fn v4l2_round_trip() {
        let mut fake = FakeDevice::new();
        fake.v4l2.insert(0x980900, 50);

        assert_eq!(fake.v4l2_get(0x980900).unwrap(), 50);
        fake.v4l2_set(0x980900, 60).unwrap();
        assert_eq!(fake.v4l2_get(0x980900).unwrap(), 60);
    }
}
