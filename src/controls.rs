pub const V4L2_CID_BRIGHTNESS: u32 = 0x980900;
pub const V4L2_CID_CONTRAST: u32 = 0x980901;
pub const V4L2_CID_SATURATION: u32 = 0x980902;
pub const V4L2_CID_HUE: u32 = 0x980903;
pub const V4L2_CID_AUTO_WHITE_BALANCE: u32 = 0x98090C;
pub const V4L2_CID_GAMMA: u32 = 0x980910;
pub const V4L2_CID_POWER_LINE_FREQUENCY: u32 = 0x980918;
pub const V4L2_CID_WHITE_BALANCE_TEMPERATURE: u32 = 0x98091A;
pub const V4L2_CID_SHARPNESS: u32 = 0x98091B;
pub const V4L2_CID_EXPOSURE_AUTO: u32 = 0x9A0901;
pub const V4L2_CID_EXPOSURE_ABSOLUTE: u32 = 0x9A0902;
pub const V4L2_CID_PAN_ABSOLUTE: u32 = 0x9A0908;
pub const V4L2_CID_TILT_ABSOLUTE: u32 = 0x9A0909;
pub const V4L2_CID_FOCUS_ABSOLUTE: u32 = 0x9A090A;
pub const V4L2_CID_FOCUS_AUTO: u32 = 0x9A090C;
pub const V4L2_CID_ZOOM_ABSOLUTE: u32 = 0x9A090D;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlKind {
    VendorBool,
    VendorU8,
    VendorFov,
    V4l2Bool,
    V4l2Int,
    V4l2Menu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlInfo {
    pub name: &'static str,
    pub kind: ControlKind,
    pub id: u32,
    pub description: &'static str,
}

pub const CONTROLS: &[ControlInfo] = &[
    ControlInfo {
        name: "fov",
        kind: ControlKind::VendorFov,
        id: 0x10,
        description: "Vendor FOV preset/value",
    },
    ControlInfo {
        name: "hdr",
        kind: ControlKind::VendorBool,
        id: 0x13,
        description: "Vendor HDR toggle",
    },
    ControlInfo {
        name: "horizontal_flip",
        kind: ControlKind::VendorBool,
        id: 0x11,
        description: "Vendor horizontal mirror",
    },
    ControlInfo {
        name: "anti_flicker",
        kind: ControlKind::VendorU8,
        id: 0x12,
        description: "Vendor anti-flicker mode",
    },
    ControlInfo {
        name: "brightness",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_BRIGHTNESS,
        description: "Standard UVC brightness",
    },
    ControlInfo {
        name: "contrast",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_CONTRAST,
        description: "Standard UVC contrast",
    },
    ControlInfo {
        name: "saturation",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_SATURATION,
        description: "Standard UVC saturation",
    },
    ControlInfo {
        name: "hue",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_HUE,
        description: "Standard UVC hue",
    },
    ControlInfo {
        name: "white_balance_automatic",
        kind: ControlKind::V4l2Bool,
        id: V4L2_CID_AUTO_WHITE_BALANCE,
        description: "Standard UVC auto white balance",
    },
    ControlInfo {
        name: "gamma",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_GAMMA,
        description: "Standard UVC gamma",
    },
    ControlInfo {
        name: "power_line_frequency",
        kind: ControlKind::V4l2Menu,
        id: V4L2_CID_POWER_LINE_FREQUENCY,
        description: "Standard UVC power-line frequency",
    },
    ControlInfo {
        name: "white_balance_temperature",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_WHITE_BALANCE_TEMPERATURE,
        description: "Standard UVC white balance temperature",
    },
    ControlInfo {
        name: "sharpness",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_SHARPNESS,
        description: "Standard UVC sharpness",
    },
    ControlInfo {
        name: "auto_exposure",
        kind: ControlKind::V4l2Menu,
        id: V4L2_CID_EXPOSURE_AUTO,
        description: "Standard UVC auto exposure mode",
    },
    ControlInfo {
        name: "exposure_time_absolute",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_EXPOSURE_ABSOLUTE,
        description: "Standard UVC exposure time",
    },
    ControlInfo {
        name: "pan_absolute",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_PAN_ABSOLUTE,
        description: "Standard UVC pan",
    },
    ControlInfo {
        name: "tilt_absolute",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_TILT_ABSOLUTE,
        description: "Standard UVC tilt",
    },
    ControlInfo {
        name: "focus_absolute",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_FOCUS_ABSOLUTE,
        description: "Standard UVC focus",
    },
    ControlInfo {
        name: "focus_automatic_continuous",
        kind: ControlKind::V4l2Bool,
        id: V4L2_CID_FOCUS_AUTO,
        description: "Standard UVC autofocus",
    },
    ControlInfo {
        name: "zoom_absolute",
        kind: ControlKind::V4l2Int,
        id: V4L2_CID_ZOOM_ABSOLUTE,
        description: "Standard UVC zoom",
    },
];

pub fn find_control(name: &str) -> Option<&'static ControlInfo> {
    CONTROLS
        .iter()
        .find(|control| control.name.eq_ignore_ascii_case(name))
}

pub fn parse_bool(text: &str) -> Option<bool> {
    if text.eq_ignore_ascii_case("1")
        || text.eq_ignore_ascii_case("on")
        || text.eq_ignore_ascii_case("true")
        || text.eq_ignore_ascii_case("yes")
    {
        return Some(true);
    }

    if text.eq_ignore_ascii_case("0")
        || text.eq_ignore_ascii_case("off")
        || text.eq_ignore_ascii_case("false")
        || text.eq_ignore_ascii_case("no")
    {
        return Some(false);
    }

    None
}

pub fn format_bool(value: bool) -> &'static str {
    if value {
        "on"
    } else {
        "off"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_table_has_20_entries() {
        assert_eq!(CONTROLS.len(), 20);
    }

    #[test]
    fn vertical_screen_is_not_a_control() {
        assert!(find_control("vertical_screen").is_none());
        assert!(!CONTROLS.iter().any(|control| control.id == 0x0a));
    }

    #[test]
    fn find_control_is_case_insensitive() {
        assert_eq!(find_control("FOV").unwrap().id, 0x10);
        assert_eq!(find_control("HDR").unwrap().id, 0x13);
        assert_eq!(find_control("brightness").unwrap().id, V4L2_CID_BRIGHTNESS);
        assert!(find_control("banana").is_none());
    }

    #[test]
    fn parse_bool_accepts_the_c_spellings() {
        assert_eq!(parse_bool("1"), Some(true));
        assert_eq!(parse_bool("ON"), Some(true));
        assert_eq!(parse_bool("True"), Some(true));
        assert_eq!(parse_bool("yes"), Some(true));
        assert_eq!(parse_bool("0"), Some(false));
        assert_eq!(parse_bool("OFF"), Some(false));
        assert_eq!(parse_bool("false"), Some(false));
        assert_eq!(parse_bool("No"), Some(false));
        assert_eq!(parse_bool("banana"), None);
    }

    #[test]
    fn format_bool_matches_c_output() {
        assert_eq!(format_bool(true), "on");
        assert_eq!(format_bool(false), "off");
    }
}
