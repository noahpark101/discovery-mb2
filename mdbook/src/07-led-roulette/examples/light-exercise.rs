#![no_main]
#![no_std]

use cortex_m_rt::entry;
use microbit::{board::Board, display::blocking::Display, hal::Timer};
use panic_rtt_target as _;
use rtt_target::rtt_init_print;

#[entry]
fn main() -> ! {
    rtt_init_print!();

    let board = Board::take().unwrap();
    let mut timer = Timer::new(board.TIMER0);
    let mut display = Display::new(board.display_pins);
    let mut light_it_all = [
        [1, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
    ];
    let nbors = [[0,1], [1,0], [0,-1], [-1,0]];
    let (mut cur_led, mut prev_led) = ((0, 0), (0, 0));
    let mut cur_nbor = 0;
    let (row_lim, col_lim) = (light_it_all.len() - 1, light_it_all[0].len() - 1);

    loop {
        light_it_all[prev_led.0][prev_led.1] = 0;

        if (cur_nbor == 0 && prev_led.1 == col_lim) || 
            (cur_nbor == 1 && prev_led.0 == row_lim) || 
            (cur_nbor == 2 && prev_led.1 == 0) ||
            (cur_nbor == 3 && prev_led.0 == 0) {

            cur_nbor = (cur_nbor + 1) % nbors.len();
        }
        
        prev_led = cur_led;
        cur_led.0 = (cur_led.0 as isize + nbors[cur_nbor][0]) as usize;
        cur_led.1 = (cur_led.1 as isize + nbors[cur_nbor][1]) as usize;

        light_it_all[cur_led.0][cur_led.1] = 1;

        // Show light_it_all for 30ms. Note that a copy, not reference, of the board matrix is passed to display.show()
        display.show(&mut timer, light_it_all, 30);
        // Clear the display again
        display.clear();
    }
}
