# osc-servo-firmware

[![CI](https://github.com/OpenServoCore/osc-servo-firmware/actions/workflows/ci.yml/badge.svg)](https://github.com/OpenServoCore/osc-servo-firmware/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

osc-servo-firmware builds the firmware images of the [OpenServoCore](https://github.com/OpenServoCore) servo boards. OpenServoCore turns a hobby servo into a smart servo on a bus.

A servo board runs two images: the servo image, built on [osc-servo-ch32](https://github.com/OpenServoCore/osc-servo-ch32), and the [tinyboot](https://github.com/OpenServoCore/tinyboot) bootloader, which installs new servo images over the bus. Both images must match the board they run on. This repository holds one board config per board revision, in `boards/<board>/<revision>.toml`. It builds both images of a revision from that one file.

## Highlights

- The servo image runs the servo's current, velocity and position loops, and reports position, motor current, voltages and temperature over the bus.
- Board configs for osc-dev-v006 Rev. 2A and Rev. 3A, and for osc-sg90-v006 Rev. 1A.
- After the first flash, new images install over the bus, with no probe.
- Builds for CH32V006 boards only.

## Getting started

The first flash of a new board needs a WCH-LinkE debug probe and [wlink](https://github.com/ch32-rs/wlink). Each release on the [releases page](https://github.com/OpenServoCore/osc-servo-firmware/releases) has one zip per board revision, such as `osc-dev-v006-3A-firmware-<version>.zip`. The zip holds `boot.bin` and `app.bin`, the two images to flash.

To build the images from source instead, install nightly Rust with `rust-src` (`rust-toolchain.toml` selects it) and the `llvm-tools` component. These commands build both images of a Rev. 3A [osc-dev-v006](https://github.com/OpenServoCore/osc-dev-v006) board from the checked-out commit (`HEAD`). The script prints the folder that holds the images:

```sh
git clone https://github.com/OpenServoCore/osc-servo-firmware
cd osc-servo-firmware
rustup component add llvm-tools
scripts/build-image.sh HEAD osc-dev-v006/3A
```

The script names the images `osc-dev-v006-3A-boot.bin` and `osc-dev-v006-3A-app.bin`. Use these names in place of `boot.bin` and `app.bin` below.

### Flashing

On a new board, write both images over the WCH-LinkE with wlink. The bootloader goes into system flash at `0x1FFF0000`, and the app goes to `0x08000000`:

```sh
wlink flash --address 0x1FFF0000 boot.bin
wlink flash --address 0x08000000 app.bin
```

The board's own README names the probe header and the rest of the first boot. The USB adapter is a WCH-LinkE with the [osc-adapter-ch32](https://github.com/OpenServoCore/osc-adapter-ch32) firmware. After the first flash, [osc-bus](https://github.com/OpenServoCore/osc-bus) installs a new app image over the bus through the USB adapter:

```sh
osc-bus flash app.bin --rate 1000000
```

## The xtask commands

`cargo xtask` builds the working tree into ELF files. `scripts/build-image.sh` runs it on a clean export of one commit and also writes the `.bin` files that wlink takes (see Concepts).

| Command | What it does |
|---------|--------------|
| `cargo xtask boards` | Lists the board revisions, one `<board> <revision>` per line. |
| `cargo xtask build <board> <revision>` | Builds the app and the bootloader as release builds, and prints `<image> <ELF path>` for each. |
| `cargo xtask build <board> <revision> <flag>` | Builds one measurement image of the app. The flags are in the next section. |
| `cargo xtask clippy <board> <revision>` | Runs clippy over both images as the board builds them. |
| `cargo xtask flash <board> <revision>` | Builds the app and writes it over a WCH-LinkE with `wlink flash`. |

Each board revision builds in its own target folder, `target/<board>-<revision>/`. A plain `cargo` command builds and tests only the `osc-board-config` crate and the xtask.

## Measurement images

The features of the app crate `osc-servo-app` select the measurement images. None is on by default. Each feature except `defmt` has a flag in `cargo xtask build` and in `scripts/build-image.sh`. The image is named `<board>-<revision>-app-<name>`.

| Feature | Flag | What it adds |
|---------|------|--------------|
| `defmt` | - | defmt logging over RTT. |
| `bench` | `--bench` | Probe counters that a debug probe can read. The timing records are one example. The `budgets` test of [osc-bench](https://github.com/OpenServoCore/osc-bench) checks them against the budget table. The wire and the control table do not change. |
| `bench-telcost` | `--telcost` | The cost of each telemetry step, with no bus record. Includes `bench`. |
| `bench-window` | `--window` | More timing records. gamma(k) is the longest time that the bodies of k ticks in a row took, for k = 2, 4, 10 and 20. The records also count the ticks that took 30 us or more. The entry lateness is the longest time that another context held a tick off. Includes `bench`. |
| `experiment` | `--experiment` | The experiment image that the [notebooks](https://github.com/OpenServoCore/notebooks) capture with. |
| `margin` | `--margin` | The loop-margin stimulus ([kernel sec 2.7](https://github.com/OpenServoCore/osc-servo-core/blob/main/docs/osc-servo-kernel.md)). A host uses it to read the margins of the control loops. Includes `bench`. |

## Concepts

**The board config describes one board revision.** It holds the chip part, the pins, the sense chain, the protection limits and the configuration defaults, with the reason for each value as a comment. `cargo xtask` names the file in `OSC_BOARD`. The build scripts of both images read it through [osc-board-spec](https://github.com/OpenServoCore/osc-board-spec). A value that breaks a rule stops the build with an error that names the key and its line. The `osc-board-config` crate in `boards/` holds every board config as text. [osc-integration](https://github.com/OpenServoCore/osc-integration) seeds its simulated servos from that crate, so the simulation and the images start from the same files.

**The compatibility key matches the app to its bootloader.** The key of the tinyboot bootloader is `<name>/<revision>`, from `[board] name` and `revision`. The app and the bootloader both take it from the board config. The bootloader accepts only an app image with its own key. Thus the bootloader refuses an image that was built for another board revision when it comes over the bus.

**Released and measured images come from `scripts/build-image.sh`.** The function layout of an image depends on the path it is built from. Cargo hashes the absolute path of a path dependency outside the workspace (a local `[patch]`) into the symbol names. rustc orders the functions by those names. The script builds every image from a clean export of one commit at one fixed path, so two builds of one commit have one layout. Without a board revision it builds every board config. It writes each image as an ELF file, a raw `.bin` file and a `.sha1` file. The output folder is `~/.cache/osc-build/out/<commit>/`, or `$OSC_BUILD_ROOT/out/<commit>/` when `OSC_BUILD_ROOT` is set.

**The bootloader is flashed from its `.bin`.** The boot ELF links at the alias address 0, so the bootloader is always written from its `.bin`. The app can also be written from its ELF, with `wlink flash` and no address.

**A release has one zip per board revision.** A tag `vX.Y.Z` that matches the version in `app/Cargo.toml` starts the release workflow. The workflow builds the images of every board config. It attaches the zips to a GitHub release. Each zip is named `<board>-<revision>-firmware-<version>.zip`. It holds `app.bin`, `app.elf`, `boot.bin`, `boot.elf`, the board config, `CHANGELOG.md` and a `SHA256SUMS` file.

**The firmware crates come from their `main` branches.** `Cargo.toml` takes osc-servo-ch32 and osc-board-spec from git, and `Cargo.lock` pins the revision of each.

## Adding a board revision

1. Write `boards/<board>/<revision>.toml`. `[board] name` is the board's repository name, and `revision` is a digit and a letter A-F, the same as the file name. The file states every field, with no inheritance and no default. Start from the board config of a similar board.
2. Add `("<board>", "<revision>")` to the `board_files!` list in `boards/lib.rs`.
3. Run `cargo test`. It fails if a file is missing from the list, if a file names another board or revision, or if osc-board-spec refuses a table.
4. Run `cargo xtask build <board> <revision>`. The compiler checks every value of the generated board config.

`[chip] part` must be a part that osc-board-spec knows. A part of a new chip family also needs its memory maps in `chips/<family>/` and a `chip-<family>` feature in `app/Cargo.toml` and `boot/Cargo.toml`. CI and the release workflow get the list of board revisions from `cargo xtask boards`.

## Further reading

- [driver-pattern sec 2.6](https://github.com/OpenServoCore/osc-servo-drivers/blob/main/docs/driver-pattern.md) in osc-servo-drivers: every table of the board config, its units and the checks that run on each value.
- [osc-board-spec](https://github.com/OpenServoCore/osc-board-spec): the reader of the board config and its checks.
- [osc-servo-ch32](https://github.com/OpenServoCore/osc-servo-ch32): the chip layer, its `run!` macro and the V006 performance notes.
- [tinyboot](https://github.com/OpenServoCore/tinyboot): the bootloader.
- [osc-dev-v006](https://github.com/OpenServoCore/osc-dev-v006) and [osc-sg90-v006](https://github.com/OpenServoCore/osc-sg90-v006): the boards, with their pinouts and the first boot.
- [V006 feature budget](https://github.com/OpenServoCore/osc-dev-v006/blob/main/docs/v006-feature-budget.md): what each firmware feature costs in flash, RAM, stack and CPU.

## Contributing

There is no separate contributing guide. CI runs these checks on every pull request, with nightly Rust:

```sh
cargo fmt --all -- --check
cargo clippy --tests -- -D warnings
cargo test
```

For every board revision that `cargo xtask boards` lists, CI also runs `cargo xtask clippy <board> <revision>`, and `cargo xtask build <board> <revision> --locked` with no flag and with each measurement flag. The images must link inside the memory regions of their chip.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
