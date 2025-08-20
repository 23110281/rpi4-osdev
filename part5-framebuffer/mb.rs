#![no_std]

use crate::io::{mmio_read, mmio_write, PERIPHERAL_BASE};

#[repr(align(16))]
pub struct AlignedMbox(pub [u32; 36]);

/* The static mailbox buffer, guaranteed 16-byte aligned */
pub static mut MBOX: AlignedMbox = AlignedMbox([0u32; 36]);

pub const VIDEOCORE_MBOX: usize = PERIPHERAL_BASE + 0x0000_B880;
pub const MBOX_READ: usize      = VIDEOCORE_MBOX + 0x0;
pub const MBOX_POLL: usize      = VIDEOCORE_MBOX + 0x10;
pub const MBOX_SENDER: usize    = VIDEOCORE_MBOX + 0x14;
pub const MBOX_STATUS: usize    = VIDEOCORE_MBOX + 0x18;
pub const MBOX_CONFIG: usize    = VIDEOCORE_MBOX + 0x1C;
pub const MBOX_WRITE: usize     = VIDEOCORE_MBOX + 0x20;

pub const MBOX_RESPONSE: u32 = 0x8000_0000;
pub const MBOX_FULL: u32     = 0x8000_0000;
pub const MBOX_EMPTY: u32    = 0x4000_0000;

pub const MBOX_CH_PROP: u8 = 8;

/// Call the mailbox. returns 1 on success, 0 otherwise
pub fn mbox_call(ch: u8) -> u32 {
    unsafe {
        // address of the mailbox buffer; ensure upper bits masked and channel in lower 4 bits
        let addr = (&MBOX as *const AlignedMbox as usize) & !0xF;
        let r = (addr as u32) | ((ch as u32) & 0xF);

        // Wait until we can write
        while (mmio_read(MBOX_STATUS) & MBOX_FULL) != 0 {}

        // Write the address of our buffer to the mailbox with the channel appended
        mmio_write(MBOX_WRITE, r);

        loop {
            // Is there a reply?
            while (mmio_read(MBOX_STATUS) & MBOX_EMPTY) != 0 {}

            // Is it a reply to our message?
            let read_val = mmio_read(MBOX_READ);
            if r == read_val {
                // check MBOX[1] == MBOX_RESPONSE
                return if MBOX.0[1] == MBOX_RESPONSE { 1 } else { 0 };
            }
        }
    }
}
