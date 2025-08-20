#![no_std]
#![no_main]

mod io;
mod mb;
mod terminal;
mod fb;

use fb::fb_init;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn main() -> ! {
    fb_init();
    fb::draw_rect(150, 150, 400, 400, 0x03, false);
    fb::draw_string(100, 100, "hai!", 0x0f);
    loop {}
}
