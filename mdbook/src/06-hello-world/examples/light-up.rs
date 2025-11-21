#![no_main]
#![no_std]

use cortex_m_rt::entry;
use nrf52833_hal::{gpio, pac};
use panic_halt as _;

#[entry]
fn main() -> ! {
    // We're working at the level of the nrf52833-hal crate
    let peripherals = pac::Peripherals::take().unwrap();
    let p0 = gpio::p0::Parts::new(peripherals.P0);
    
    // Turn on P0.21 (outputs 3.3V)
    let _row1 = p0.p0_21.into_push_pull_output(gpio::Level::High);
    // Turn off P0.28 (accepts the voltage)
    let _col1 = p0.p0_28.into_push_pull_output(gpio::Level::Low);

    #[allow(clippy::empty_loop)]
    loop {}
}
