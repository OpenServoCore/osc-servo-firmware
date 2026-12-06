use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let out_dir = std::env::var("OUT_DIR").unwrap();

    // The bus setup and the compatibility key come from the board config
    // the app is built from, so the bootloader accepts only that board's
    // images.
    let board = board_config();
    let boot = osc_board_spec::emit_boot_config(&board).unwrap_or_else(|e| fail(&e));
    let chip = osc_board_spec::read_chip(&board).unwrap_or_else(|e| fail(&e));
    for (name, text) in [
        ("boot_usart.rs", boot.usart),
        ("boot_payload.rs", boot.payload_bytes),
        ("boot_addressing.rs", boot.addressing),
        ("board_compat.rs", boot.compat),
    ] {
        std::fs::write(format!("{out_dir}/{name}"), text).expect("write the boot config");
    }

    let memory = Path::new(&manifest_dir).join(format!("../chips/{}/boot.x", chip.family));
    std::fs::copy(&memory, format!("{out_dir}/memory.x")).expect("copy the boot's memory map");
    println!("cargo:rerun-if-changed={}", memory.display());

    println!("cargo:rustc-link-search={out_dir}");
    println!("cargo:rustc-link-arg=-Ttb-boot.x");
    println!("cargo:rustc-link-arg=-Ttb-run-mode.x");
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
