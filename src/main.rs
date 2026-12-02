mod controls;
mod device;
mod error;
mod fov;
mod ioctl;
mod parse;
mod vendor;

use std::io::Write;

use crate::controls::ControlKind;
use crate::device::Device;
use crate::error::C200Error;

fn usage(argv0: &str) {
    let mut stream = std::io::stderr();
    let pad = "       ";
    let _ = writeln!(
        stream,
        "Usage: {argv0} [--device /dev/videoN] list-controls"
    );
    let _ = writeln!(stream, "{pad}{argv0} [--device /dev/videoN] get <control>");
    let _ = writeln!(
        stream,
        "{pad}{argv0} [--device /dev/videoN] set <control> <value>"
    );
    let _ = writeln!(stream, "Compatibility aliases:");
    let _ = writeln!(stream, "{pad}{argv0} [--device /dev/videoN] get-fov");
    let _ = writeln!(
        stream,
        "{pad}{argv0} [--device /dev/videoN] set-fov <65|78|95|narrow|medium|wide|raw>"
    );
}

fn open_device(path: &str) -> Result<device::RealDevice, C200Error> {
    let result = device::RealDevice::open(path);
    if let Err(err) = &result {
        eprintln!("failed to open {path}: {err}");
    }
    result
}

fn handle_get_control(
    device: &mut dyn Device,
    control: &controls::ControlInfo,
) -> error::Result<()> {
    match control.kind {
        ControlKind::VendorBool => {
            let value = vendor::get_bool(device, control.id as u8)?;
            println!("{}", controls::format_bool(value));
            Ok(())
        }
        ControlKind::VendorU8 => {
            let value = vendor::get_u8(device, control.id as u8)?;
            println!("{value}");
            Ok(())
        }
        ControlKind::VendorFov => {
            let value = fov::get(device)?;
            println!("{}", fov::describe_value(value));
            Ok(())
        }
        ControlKind::V4l2Bool => {
            let value = device.v4l2_get(control.id)?;
            println!("{}", controls::format_bool(value != 0));
            Ok(())
        }
        ControlKind::V4l2Int | ControlKind::V4l2Menu => {
            let value = device.v4l2_get(control.id)?;
            println!("{value}");
            Ok(())
        }
    }
}

fn handle_set_control(
    device: &mut dyn Device,
    control: &controls::ControlInfo,
    value_text: &str,
) -> error::Result<()> {
    match control.kind {
        ControlKind::VendorBool => {
            let value = controls::parse_bool(value_text).ok_or(C200Error::new(libc::EINVAL))?;
            vendor::set_bool(device, control.id as u8, value)
        }
        ControlKind::VendorU8 => {
            let parsed = parse::parse_i32(value_text)?;
            if !(0..=255).contains(&parsed) {
                return Err(C200Error::new(libc::EINVAL));
            }
            vendor::set_u8(device, control.id as u8, parsed as u8)
        }
        ControlKind::VendorFov => {
            let value = fov::parse_value(value_text).ok_or(C200Error::new(libc::EINVAL))?;
            fov::set(device, value)
        }
        ControlKind::V4l2Bool => {
            let value = controls::parse_bool(value_text).ok_or(C200Error::new(libc::EINVAL))?;
            device.v4l2_set(control.id, if value { 1 } else { 0 })
        }
        ControlKind::V4l2Int | ControlKind::V4l2Menu => {
            let value = parse::parse_i32(value_text)?;
            device.v4l2_set(control.id, value)
        }
    }
}

fn control_limits(
    device: &mut dyn Device,
    control: &controls::ControlInfo,
) -> error::Result<device::ControlLimits> {
    match control.kind {
        ControlKind::VendorBool => {
            let (min, _) = vendor::get_u8_limits(device, control.id as u8)?;
            Ok(device::ControlLimits {
                min: min as i32,
                max: 1,
            })
        }
        ControlKind::VendorU8 => {
            let (min, max) = vendor::get_u8_limits(device, control.id as u8)?;
            Ok(device::ControlLimits {
                min: min as i32,
                max: max as i32,
            })
        }
        ControlKind::VendorFov => {
            let (min, max) = fov::get_limits(device)?;
            Ok(device::ControlLimits {
                min: min as i32,
                max: max as i32,
            })
        }
        ControlKind::V4l2Bool | ControlKind::V4l2Int | ControlKind::V4l2Menu => {
            device.v4l2_query(control.id)
        }
    }
}

fn format_limits(limits: device::ControlLimits) -> String {
    format!("min={} max={}", limits.min, limits.max)
}

fn format_row(control: &controls::ControlInfo, limits: &str) -> String {
    format!(
        "{:<28} {:<20} {}",
        control.name, limits, control.description
    )
}

const UNKNOWN_LIMITS: &str = "min=? max=?";
const UNSUPPORTED_LIMITS: &str = "not supported";

fn control_is_absent(err: &C200Error) -> bool {
    matches!(err.errno(), libc::ENOENT | libc::ENOTTY)
}

fn list_controls(device_path: &str) -> i32 {
    let mut device = match device::RealDevice::open(device_path) {
        Ok(device) => Some(device),
        Err(err) => {
            eprintln!("warning: failed to open {device_path}: {err}");
            None
        }
    };

    for control in controls::CONTROLS {
        let limits = match device.as_mut() {
            Some(device) => match control_limits(device, control) {
                Ok(limits) => format_limits(limits),
                Err(err) if control_is_absent(&err) => UNSUPPORTED_LIMITS.to_string(),
                Err(err) => {
                    eprintln!(
                        "warning: cannot query limits for {} on {device_path}: {err}",
                        control.name
                    );
                    UNKNOWN_LIMITS.to_string()
                }
            },
            None => UNKNOWN_LIMITS.to_string(),
        };

        println!("{}", format_row(control, &limits));
    }

    0
}

fn run(args: &[String]) -> i32 {
    let argv0 = args.first().map(String::as_str).unwrap_or("");
    let argc = args.len();
    let mut argi = 1;
    let mut device = "/dev/video0";

    while argi < argc && args[argi] == "--device" {
        if argi + 1 >= argc {
            usage(argv0);
            return 2;
        }
        device = &args[argi + 1];
        argi += 2;
    }

    if argi >= argc {
        usage(argv0);
        return 2;
    }

    let mut command = args[argi].clone();
    argi += 1;

    if command == "list-controls" {
        if argi != argc {
            usage(argv0);
            return 2;
        }

        list_controls(device);
        return 0;
    }

    let mut control = None;

    if command == "get-fov" {
        command = "get".to_string();
        control = controls::find_control("fov");
    }

    if command == "set-fov" {
        command = "set".to_string();
        control = controls::find_control("fov");
    }

    if command == "get" {
        if control.is_none() {
            if argi + 1 != argc {
                usage(argv0);
                return 2;
            }
            control = controls::find_control(&args[argi]);
        }

        let Some(control) = control else {
            eprintln!("unknown control: {}", args[argi]);
            return 2;
        };

        let mut fd = match open_device(device) {
            Ok(fd) => fd,
            Err(_) => return 1,
        };

        if let Err(err) = handle_get_control(&mut fd, control) {
            eprintln!("failed to read {} from {}: {}", control.name, device, err);
            return 1;
        }

        return 0;
    }

    if command == "set" {
        let value_text;

        if control.is_none() {
            if argi + 2 != argc {
                usage(argv0);
                return 2;
            }
            control = controls::find_control(&args[argi]);
            value_text = &args[argi + 1];
        } else {
            if argi + 1 != argc {
                usage(argv0);
                return 2;
            }
            value_text = &args[argi];
        }

        let Some(control) = control else {
            eprintln!("unknown control: {}", args[argi]);
            return 2;
        };

        let mut fd = match open_device(device) {
            Ok(fd) => fd,
            Err(_) => return 1,
        };

        if let Err(err) = handle_set_control(&mut fd, control, value_text) {
            eprintln!("failed to set {} on {}: {}", control.name, device, err);
            return 1;
        }

        if let Err(err) = handle_get_control(&mut fd, control) {
            eprintln!(
                "warning: set succeeded but readback for {} failed: {}",
                control.name, err
            );
            return 1;
        }

        return 0;
    }

    usage(argv0);
    2
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    std::process::exit(run(&args));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::{ControlLimits, FakeDevice};

    #[test]
    fn v4l2_limits_come_from_queryctrl() {
        let mut fake = FakeDevice::new();
        fake.v4l2_control(
            controls::V4L2_CID_PAN_ABSOLUTE,
            ControlLimits {
                min: -36000,
                max: 36000,
            },
        );

        let control = controls::find_control("pan_absolute").unwrap();
        assert_eq!(
            control_limits(&mut fake, control).unwrap(),
            ControlLimits {
                min: -36000,
                max: 36000,
            }
        );
    }

    #[test]
    fn missing_v4l2_control_reports_no_limits() {
        let mut fake = FakeDevice::new();
        let control = controls::find_control("brightness").unwrap();
        let err = control_limits(&mut fake, control).unwrap_err();

        assert_eq!(err.errno(), libc::ENOTTY);
        assert!(control_is_absent(&err));
    }

    #[test]
    fn absent_vendor_errno_is_not_a_query_failure() {
        assert!(control_is_absent(&C200Error::new(libc::ENOENT)));
        assert!(!control_is_absent(&C200Error::new(libc::EIO)));
    }

    #[test]
    fn vendor_bool_limits_are_on_and_off() {
        let mut fake = FakeDevice::new();
        fake.control(0x13, 60, &[0x01; 60]);
        fake.limits(0x13, &[0x00; 60], &[0xff; 60]);

        let control = controls::find_control("hdr").unwrap();
        assert_eq!(
            control_limits(&mut fake, control).unwrap(),
            ControlLimits { min: 0, max: 1 }
        );
    }

    #[test]
    fn vendor_u8_limits_are_read_from_the_payload() {
        let mut fake = FakeDevice::new();
        fake.control(0x12, 60, &[0x02; 60]);
        fake.limits(0x12, &[0x01; 60], &[0x03; 60]);

        let control = controls::find_control("anti_flicker").unwrap();
        assert_eq!(
            control_limits(&mut fake, control).unwrap(),
            ControlLimits { min: 1, max: 3 }
        );
    }

    #[test]
    fn fov_limits_are_read_at_the_value_offset() {
        let mut min = [0u8; 60];
        let mut max = [0u8; 60];
        min[2] = 65;
        max[2] = 195;
        max[3] = 0x17;

        let mut fake = FakeDevice::new();
        fake.control(0x10, 60, &[0x00; 60]);
        fake.limits(0x10, &min, &max);

        let control = controls::find_control("fov").unwrap();
        assert_eq!(
            control_limits(&mut fake, control).unwrap(),
            ControlLimits { min: 65, max: 6083 }
        );
    }

    #[test]
    fn limits_and_rows_are_formatted() {
        assert_eq!(
            format_limits(ControlLimits { min: 0, max: 100 }),
            "min=0 max=100"
        );
        assert_eq!(
            format_limits(ControlLimits {
                min: -36000,
                max: 36000,
            }),
            "min=-36000 max=36000"
        );

        let control = controls::find_control("brightness").unwrap();
        assert_eq!(
            format_row(control, "min=0 max=100"),
            "brightness                   min=0 max=100        Standard UVC brightness"
        );
    }
}
