//! The build entry point of the images: cargo cannot take a target or
//! features from a file a build script reads, so this reads the board
//! config's `[chip]` and runs cargo with them.
//!
//! ```text
//! cargo xtask build <board> <rev> [--locked] [--bench|--telcost|--window|--experiment|--margin]
//! cargo xtask clippy <board> <rev>
//! cargo xtask flash <board> <rev>
//! cargo xtask boards
//! ```

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use osc_board_config::{BOARD_FILES, BoardFile};

const USAGE: &str = "usage:
  cargo xtask build <board> <rev> [--locked] [--bench|--telcost|--window|--experiment|--margin]
  cargo xtask clippy <board> <rev>
  cargo xtask flash <board> <rev>
  cargo xtask boards";

/// The app's measurement images: the flag, the feature, the image name's
/// suffix.
const VARIANTS: [(&str, &str); 5] = [
    ("--bench", "bench"),
    ("--telcost", "bench-telcost"),
    ("--window", "bench-window"),
    ("--experiment", "experiment"),
    ("--margin", "margin"),
];

const APP: &str = "osc-servo-app";
const BOOT: &str = "osc-servo-boot";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["boards"] => {
            for f in BOARD_FILES {
                println!("{} {}", f.board, f.revision);
            }
            Ok(())
        }
        ["build", board, rev, flags @ ..] => build(board, rev, flags),
        ["clippy", board, rev] => clippy(board, rev),
        ["flash", board, rev] => flash(board, rev),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits in the workspace")
        .to_owned()
}

/// A board revision's file and the chip it names.
struct Board {
    file: &'static BoardFile,
    path: PathBuf,
    chip: osc_board_spec::Chip,
}

fn board(name: &str, rev: &str) -> Result<Board, String> {
    let file = osc_board_config::find(name, rev).ok_or_else(|| {
        let known: Vec<String> = BOARD_FILES
            .iter()
            .map(|f| format!("{} {}", f.board, f.revision))
            .collect();
        format!(
            "no board config for {name} {rev}: one of {}",
            known.join(", ")
        )
    })?;
    let path = root().join("boards").join(file.path);
    let chip = osc_board_spec::read_chip(&path).map_err(|e| e.to_string())?;
    Ok(Board { file, path, chip })
}

/// A cargo command for one image of `b`, in its own target directory: the
/// chip crate builds from the board config, so each board revision and
/// each image keeps its own build.
fn cargo(b: &Board, sub: &str, package: &str, features: &[&str], dir: &str) -> Command {
    let base = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("target"));
    let mut features: Vec<String> = features.iter().map(|f| (*f).to_owned()).collect();
    features.insert(0, format!("chip-{}", b.chip.family));
    let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cmd.current_dir(root())
        .arg(sub)
        .args(["--release", "-p", package, "--target"])
        .arg(root().join("chips").join(format!("{}.json", b.chip.target)))
        .args(["-Zbuild-std=core", "--features", &features.join(",")])
        .env("OSC_BOARD", &b.path)
        .env("CARGO_TARGET_DIR", base.join(dir));
    cmd
}

fn run(mut cmd: Command) -> Result<(), String> {
    let status = cmd.status().map_err(|e| format!("running cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo failed: {status}"))
    }
}

fn elf(b: &Board, dir: &str, bin: &str) -> PathBuf {
    let base = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("target"));
    base.join(dir).join(b.chip.target).join("release").join(bin)
}

/// The app and the bootloader, or one measurement image of the app, as
/// release builds. Prints `<image> <elf path>` per image.
fn build(name: &str, rev: &str, flags: &[&str]) -> Result<(), String> {
    let b = board(name, rev)?;
    let mut locked = false;
    let mut variant = None;
    for flag in flags {
        match (*flag, VARIANTS.iter().find(|(f, _)| f == flag)) {
            ("--locked", _) => locked = true,
            (_, Some(v)) if variant.is_none() => variant = Some(*v),
            _ => return Err(USAGE.to_owned()),
        }
    }
    let base = format!("{}-{}", b.file.board, b.file.revision);
    let mut images: Vec<(String, &str, String, Vec<&str>)> = Vec::new();
    match variant {
        None => {
            images.push((format!("{base}-app"), APP, base.clone(), vec![]));
            images.push((format!("{base}-boot"), BOOT, base.clone(), vec![]));
        }
        Some((_, feature)) => {
            let suffix = feature.strip_prefix("bench-").unwrap_or(feature);
            let dir = format!("{base}-{suffix}");
            images.push((format!("{base}-app-{suffix}"), APP, dir, vec![feature]));
        }
    }
    let mut built = Vec::new();
    for (image, package, dir, features) in &images {
        let mut cmd = cargo(&b, "build", package, features, dir);
        if locked {
            cmd.arg("--locked");
        }
        run(cmd)?;
        built.push(format!("{image} {}", elf(&b, dir, package).display()));
    }
    for line in built {
        println!("{line}");
    }
    Ok(())
}

/// Clippy over the app and the bootloader as the board builds them.
fn clippy(name: &str, rev: &str) -> Result<(), String> {
    let b = board(name, rev)?;
    let dir = format!("{}-{}", b.file.board, b.file.revision);
    for package in [APP, BOOT] {
        let mut cmd = cargo(&b, "clippy", package, &[], &dir);
        cmd.args(["--", "-D", "warnings"]);
        run(cmd)?;
    }
    Ok(())
}

/// Writes the app over a WCH-LinkE (the target's runner, `wlink flash`).
fn flash(name: &str, rev: &str) -> Result<(), String> {
    let b = board(name, rev)?;
    let dir = format!("{}-{}", b.file.board, b.file.revision);
    run(cargo(&b, "run", APP, &[], &dir))
}
