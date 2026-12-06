# osc-servo-firmware

[![CI](https://github.com/OpenServoCore/osc-servo-firmware/actions/workflows/ci.yml/badge.svg)](https://github.com/OpenServoCore/osc-servo-firmware/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

The firmware images of the [OpenServoCore](https://github.com/OpenServoCore) servo boards: the servo image, built on [osc-servo-ch32](https://github.com/OpenServoCore/osc-servo-ch32), and the [tinyboot](https://github.com/OpenServoCore/tinyboot) bootloader. One board config per board revision, `boards/<board>/<revision>.toml`, holds the board's pins, sense chain, protection limits and bus setup. Both images of a board revision build from its file.

## Getting started

The build needs nightly Rust with `rust-src` and `llvm-tools`; `rust-toolchain.toml` selects nightly. Build the images of one board revision:

```sh
cargo xtask build osc-dev-v006 2A
```

`cargo xtask boards` lists the board revisions. The released images of every board revision are on the [releases page](https://github.com/OpenServoCore/osc-servo-firmware/releases), one zip per board revision.

The simulator takes the same files from the `osc-board-config` crate in `boards/`:

```toml
[build-dependencies]
osc-board-config = { git = "https://github.com/OpenServoCore/osc-servo-firmware", branch = "main" }
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
