#![no_main]
#![no_std]

use cortex_m_rt::entry;
use embedded_hal::digital::InputPin;
use microbit::{Board, hal::Timer, display::blocking::Display};
use panic_rtt_target as _;
use rtt_target::rtt_init_print;

const L_ARR: [[u8; 5]; 5] = [
  [0, 0, 1, 0, 0],
  [0, 1, 0, 0, 0],
  [1, 1, 1, 1, 1],
  [0, 1, 0, 0, 0],
  [0, 0, 1, 0, 0],
];
const R_ARR: [[u8; 5]; 5] = [
  [0, 0, 1, 0, 0],
  [0, 0, 0, 1, 0],
  [1, 1, 1, 1, 1],
  [0, 0, 0, 1, 0],
  [0, 0, 1, 0, 0],
];
const NEUTRAL: [[u8; 5]; 5] = [
  [0, 0, 0, 0, 0],
  [0, 0, 0, 0, 0],
  [1, 1, 1, 1, 1],
  [0, 0, 0, 0, 0],
  [0, 0, 0, 0, 0],
];
const BOTH: [[u8; 5]; 5] = [
  [0, 0, 0, 0, 0],
  [0, 1, 0, 1, 0],
  [1, 1, 1, 1, 1],
  [0, 1, 0, 1, 0],
  [0, 0, 0, 0, 0],
];

#[entry]
fn main() -> ! {
  rtt_init_print!();
  let board = Board::take().unwrap();
  let mut timer = Timer::new(board.TIMER0);

  let mut display = Display::new(board.display_pins);

  // Configure btns
  let mut btn_a = board.buttons.button_a;
  let mut btn_b = board.buttons.button_b;

  loop {
    match (btn_a.is_low().unwrap(), btn_b.is_low().unwrap()) {
      (true, false) => display.show(&mut timer, L_ARR, 10),
      (false, true) => display.show(&mut timer, R_ARR, 10),
      (false, false) => display.show(&mut timer, NEUTRAL, 10),
      (true, true) => display.show(&mut timer, BOTH, 10)
    }
  }
}