#![no_std]
#![no_main]

use panic_halt as _;
use tinyboot_ch32_rt as _;

tinyboot_ch32::boot::boot_version!(compat = include!(concat!(env!("OUT_DIR"), "/board_compat.rs")));

use tinyboot_ch32::boot::prelude::*;
use tinyboot_ch32::pac::{
    FLASH, RCC,
    rcc::vals::{Hpre, Pllsrc, Sw},
};

fn init_48mhz_hsi_pll() {
    FLASH.actlr().modify(|w| w.set_latency(2));

    RCC.cfgr0().modify(|w| {
        w.set_pllsrc(Pllsrc::HSI);
        w.set_hpre(Hpre::DIV1);
    });

    RCC.ctlr().modify(|w| w.set_pllon(true));
    while !RCC.ctlr().read().pllrdy() {}

    RCC.cfgr0().modify(|w| w.set_sw(Sw::PLL));
    while RCC.cfgr0().read().sws() != Sw::PLL {}
}

#[unsafe(export_name = "main")]
fn main() -> ! {
    init_48mhz_hsi_pll();

    // The board config's `[bus]` and `[boot]`: the bus pin, its drive, the
    // default rate, the frame payload and how servos share the bus.
    let transport = Usart::new(&include!(concat!(env!("OUT_DIR"), "/boot_usart.rs")));
    const PAYLOAD: usize = include!(concat!(env!("OUT_DIR"), "/boot_payload.rs"));
    tinyboot_ch32::boot::run_with_payload::<PAYLOAD>(
        transport,
        BootCtl::new(),
        include!(concat!(env!("OUT_DIR"), "/boot_addressing.rs")),
    );
}
