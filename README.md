# anker-powerconf-c200-linux

Linux CLI tools for the Anker PowerConf C200 webcam.

This project reverse engineers the vendor camera controls used by the official Anker app and exposes them as a small command-line utility for Linux.

## Status

Confirmed on an Anker PowerConf C200 with USB VID:PID `291a:3369`.

The current binary is:

```sh
./build/anker-powerconf-c200-linux-tools
```

## Features

- Read and set the vendor FOV presets on Linux
- Access additional vendor-only controls that are not exposed as normal V4L2 controls
- Access standard V4L2/UVC controls through the same CLI

Currently exposed controls:

- `fov`
- `hdr`
- `horizontal_flip`
- `anti_flicker`
- `brightness`
- `contrast`
- `saturation`
- `hue`
- `white_balance_automatic`
- `gamma`
- `power_line_frequency`
- `white_balance_temperature`
- `sharpness`
- `auto_exposure`
- `exposure_time_absolute`
- `pan_absolute`
- `tilt_absolute`
- `focus_absolute`
- `focus_automatic_continuous`
- `zoom_absolute`

## Reverse Engineering Notes

The C200 uses a UVC Extension Unit for at least some vendor-specific camera controls.

Confirmed FOV control path:

- Unit ID: `0x06`
- Selector: `0x10`
- Linux `GET_INFO`: `0x03`
- Linux `GET_LEN`: `60`

FOV payload layout:

- bytes `0..1`: `0x0100` little-endian when setting
- bytes `2..3`: FOV value as `uint16_le`
- byte `4`: `0x00`

Known FOV presets:

- `65`: narrow
- `78`: medium
- `95`: wide

Other confirmed vendor selectors currently wired into the CLI:

- `0x11`: `horizontal_flip`
- `0x12`: `anti_flicker`
- `0x13`: `hdr`

The extension unit (`bUnitID 6`) declares `bControlSize 3` with `bmControls` `0x00 0xf8 0x27`, so the selectors the camera advertises are `0x0c`-`0x10`, `0x11`-`0x13` and `0x16`. Of those, the device actually answers extension-unit queries for `0x0d`, `0x0f`, `0x10`, `0x11`, `0x12`, `0x13` and `0x16`; `0x0c` and `0x0e` are advertised but rejected. Selector `0x0a`, previously wired as `vertical_screen`, is not advertised at all and every query for it fails with `ENOENT`, so it was removed from the CLI. `0x0d`, `0x0f` and `0x16` exist on the device but their meaning is not known yet and are not exposed.

## Releases

Prebuilt binaries are published on the GitHub Releases page:

- [GitHub Releases](https://github.com/erans/anker-powerconf-c200-linux-tools/releases)

Download the release tarball for your architecture if you do not want to build from source.

## Build

```sh
cargo build --release
```

`make` is kept as a wrapper that builds the crate and copies the binary to the documented path:

```sh
make
```

Run tests:

```sh
cargo test
```

## Usage

List controls (name, min/max range, description):

```sh
./build/anker-powerconf-c200-linux-tools list-controls
```

```text
fov                          min=0 max=65535      Vendor FOV preset/value
hdr                          min=0 max=1          Vendor HDR toggle
anti_flicker                 min=0 max=255        Vendor anti-flicker mode
brightness                   min=0 max=100        Standard UVC brightness
pan_absolute                 min=-36000 max=36000 Standard UVC pan
zoom_absolute                min=100 max=400      Standard UVC zoom
```

The ranges are queried from the device: standard controls use `VIDIOC_QUERYCTRL`, vendor controls use the extension-unit `GET_MIN` (`0x82`) and `GET_MAX` (`0x83`) requests decoded at the control's value offset. Vendor boolean controls are reported as `0..1`. Controls the device does not expose are printed as `not supported` without a warning, other limit query failures print `min=? max=?` with a warning on stderr, and `list-controls` still exits `0` when the device node cannot be opened.

Read a control:

```sh
./build/anker-powerconf-c200-linux-tools get fov
./build/anker-powerconf-c200-linux-tools get hdr
./build/anker-powerconf-c200-linux-tools get brightness
```

Set a control:

```sh
./build/anker-powerconf-c200-linux-tools set fov narrow
./build/anker-powerconf-c200-linux-tools set fov wide
./build/anker-powerconf-c200-linux-tools set hdr on
./build/anker-powerconf-c200-linux-tools set horizontal_flip off
./build/anker-powerconf-c200-linux-tools set brightness 60
```

Use a different device node:

```sh
./build/anker-powerconf-c200-linux-tools --device /dev/video0 get fov
```

Compatibility aliases are also available:

```sh
./build/anker-powerconf-c200-linux-tools get-fov
./build/anker-powerconf-c200-linux-tools set-fov narrow
```

## Notes

- The standard `zoom_absolute` control is separate from the vendor FOV preset control.
- On this machine, `/dev/video0` is the node that accepts the camera extension-unit queries.
- The vendor macOS code uses a 64-byte staging buffer for FOV, but Linux reports the real control length as `60`, and the Linux ioctl path must use the reported length.

## Port Notes

This implementation is a Rust port of the original C tool. The CLI contract is unchanged: same binary name, subcommands, `--device` flag, output formatting and exit codes (`0` ok, `1` device or ioctl failure, `2` usage or unknown control).

One intentional behavior change: the C `parse_i32` helper truncated `long` to `int32_t`, so values outside the `int32_t` range were accepted and wrapped silently. The Rust version rejects them with `EINVAL`.

Another intentional change: `vertical_screen` (`0x0a`) is no longer a control name, because the camera does not implement that selector. `get vertical_screen` and `set vertical_screen` now report `unknown control` and exit `2` instead of failing on the device with `ENOENT`.

## Acknowledgements

Based on the [original C project](https://github.com/erans/anker-powerconf-c200-linux-tools) by Eran Sandler.
