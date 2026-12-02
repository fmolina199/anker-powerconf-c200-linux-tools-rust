use std::mem::size_of;

#[allow(dead_code)]
pub const IOC_NONE: u64 = 0;
pub const IOC_WRITE: u64 = 1;
pub const IOC_READ: u64 = 2;

const IOC_NRSHIFT: u64 = 0;
const IOC_TYPESHIFT: u64 = 8;
const IOC_SIZESHIFT: u64 = 16;
const IOC_DIRSHIFT: u64 = 30;

pub const fn ioc(dir: u64, control_type: u64, nr: u64, size: u64) -> u64 {
    (dir << IOC_DIRSHIFT)
        | (control_type << IOC_TYPESHIFT)
        | (nr << IOC_NRSHIFT)
        | (size << IOC_SIZESHIFT)
}

#[repr(C)]
pub struct XuControlQuery {
    pub unit: u8,
    pub selector: u8,
    pub query: u8,
    pub size: u16,
    pub data: *mut u8,
}

#[repr(C)]
pub struct V4l2Control {
    pub id: u32,
    pub value: i32,
}

#[repr(C)]
pub struct V4l2QueryCtrl {
    pub id: u32,
    pub ctrl_type: u32,
    pub name: [u8; 32],
    pub minimum: i32,
    pub maximum: i32,
    pub step: i32,
    pub default_value: i32,
    pub flags: u32,
    pub reserved: [u32; 2],
}

pub const UVCIOC_CTRL_QUERY: u64 = ioc(
    IOC_READ | IOC_WRITE,
    b'u' as u64,
    0x21,
    size_of::<XuControlQuery>() as u64,
);
pub const VIDIOC_G_CTRL: u64 = ioc(
    IOC_READ | IOC_WRITE,
    b'V' as u64,
    27,
    size_of::<V4l2Control>() as u64,
);
pub const VIDIOC_S_CTRL: u64 = ioc(
    IOC_READ | IOC_WRITE,
    b'V' as u64,
    28,
    size_of::<V4l2Control>() as u64,
);
pub const VIDIOC_QUERYCTRL: u64 = ioc(
    IOC_READ | IOC_WRITE,
    b'V' as u64,
    36,
    size_of::<V4l2QueryCtrl>() as u64,
);

#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<XuControlQuery>() == 16);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<V4l2Control>() == 8);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<V4l2QueryCtrl>() == 68);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(UVCIOC_CTRL_QUERY == 0xC010_7521);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(VIDIOC_G_CTRL == 0xC008_561B);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(VIDIOC_S_CTRL == 0xC008_561C);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(VIDIOC_QUERYCTRL == 0xC044_5624);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v4l2_control_layout_matches_kernel_header() {
        assert_eq!(size_of::<V4l2Control>(), 8);
    }

    #[test]
    fn v4l2_queryctrl_layout_matches_kernel_header() {
        assert_eq!(size_of::<V4l2QueryCtrl>(), 68);
        assert_eq!(std::mem::offset_of!(V4l2QueryCtrl, minimum), 40);
        assert_eq!(std::mem::offset_of!(V4l2QueryCtrl, maximum), 44);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn ioctl_request_numbers_match_kernel_headers() {
        assert_eq!(UVCIOC_CTRL_QUERY, 0xC010_7521);
        assert_eq!(VIDIOC_G_CTRL, 0xC008_561B);
        assert_eq!(VIDIOC_S_CTRL, 0xC008_561C);
        assert_eq!(VIDIOC_QUERYCTRL, 0xC044_5624);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn ioctl_request_numbers_match_32_bit_struct_sizes() {
        assert_eq!(size_of::<XuControlQuery>(), 12);
        assert_eq!(UVCIOC_CTRL_QUERY, 0xC00C_7521);
    }
}
