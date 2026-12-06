use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let out_dir = std::env::var("OUT_DIR").unwrap();

    // The board's facts (driver-pattern sec 2.6): `run!` takes the literal,
    // `app_version!` the compatibility key.
    let board = board_config();
    let generated = osc_board_spec::emit_board_config(&board).unwrap_or_else(|e| fail(&e));
    let chip = osc_board_spec::read_chip(&board).unwrap_or_else(|e| fail(&e));
    std::fs::write(format!("{out_dir}/board_config.rs"), generated.config)
        .expect("write board_config.rs");
    std::fs::write(format!("{out_dir}/board_compat.rs"), generated.compat)
        .expect("write board_compat.rs");
    std::fs::write(format!("{out_dir}/board_name.rs"), generated.board)
        .expect("write board_name.rs");

    let memory = Path::new(&manifest_dir).join(format!("../chips/{}/app.x", chip.family));
    std::fs::copy(&memory, format!("{out_dir}/memory.x")).expect("copy the app's memory map");
    println!("cargo:rerun-if-changed={}", memory.display());

    println!("cargo:rustc-link-search={out_dir}");
    println!("cargo:rustc-link-arg=-Ttb-app.x");
    println!("cargo:rustc-link-arg=-Ttb-run-mode.x");
    // Saved-config slot bases; the fragment ships from
    // osc-servo-ch32's build.rs, which also adds its search path.
    println!("cargo:rustc-link-arg=-Tosc-config.x");

    if std::env::var("CARGO_FEATURE_DEFMT").is_ok() {
        println!("cargo:rustc-link-arg=-Tdefmt.x");
    }
}

/// The board config `OSC_BOARD` names; `cargo xtask build` sets it.
fn board_config() -> PathBuf {
    println!("cargo:rerun-if-env-changed=OSC_BOARD");
    let Some(path) = std::env::var_os("OSC_BOARD") else {
        fail(&"OSC_BOARD is unset: build the images with `cargo xtask build <board> <rev>`")
    };
    let path = PathBuf::from(path);
    println!("cargo:rerun-if-changed={}", path.display());
    path
}

fn fail(e: &dyn std::fmt::Display) -> ! {
    eprintln!("{e}");
    std::process::exit(1)
}
