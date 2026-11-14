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

fn list_controls() {
    for control in controls::CONTROLS {
        println!("{:<28} {}", control.name, control.description);
    }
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

        list_controls();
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
