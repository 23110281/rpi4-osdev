#![no_std]

use crate::mb::{mbox_call, MBOX, MBOX_CH_PROP};
use crate::terminal::{VGAPAL, FONT, FONT_HEIGHT, FONT_WIDTH, FONT_BPG, FONT_BPL, FONT_NUMGLYPHS};
use core::ptr::{write_volatile};

pub static mut WIDTH: u32 = 0;
pub static mut HEIGHT: u32 = 0;
pub static mut PITCH: u32 = 0;
pub static mut ISRGB: u32 = 0;
pub static mut FB: *mut u8 = 0 as *mut u8;

/// Initialize the framebuffer by filling the mailbox and calling the mailbox property channel.
pub fn fb_init() {
    unsafe {
        // Fill mailbox buffer using the AlignedMbox wrapper: MBOX.0[..]
        MBOX.0[0] = 35 * 4; // length in bytes
        MBOX.0[1] = 0; // MBOX_REQUEST

        MBOX.0[2] = 0x48003; // MBOX_TAG_SETPHYWH
        MBOX.0[3] = 8;
        MBOX.0[4] = 0;
        MBOX.0[5] = 1920;
        MBOX.0[6] = 1080;

        MBOX.0[7]  = 0x48004; // MBOX_TAG_SETVIRTWH
        MBOX.0[8]  = 8;
        MBOX.0[9]  = 8;
        MBOX.0[10] = 1920;
        MBOX.0[11] = 1080;

        MBOX.0[12] = 0x48009; // MBOX_TAG_SETVIRTOFF
        MBOX.0[13] = 8;
        MBOX.0[14] = 8;
        MBOX.0[15] = 0;
        MBOX.0[16] = 0;

        MBOX.0[17] = 0x48005; // MBOX_TAG_SETDEPTH
        MBOX.0[18] = 4;
        MBOX.0[19] = 4;
        MBOX.0[20] = 32; // depth

        MBOX.0[21] = 0x48006; // MBOX_TAG_SETPXLORDR
        MBOX.0[22] = 4;
        MBOX.0[23] = 4;
        MBOX.0[24] = 1; // RGB

        MBOX.0[25] = 0x40001; // MBOX_TAG_GETFB
        MBOX.0[26] = 8;
        MBOX.0[27] = 8;
        MBOX.0[28] = 4096; // FrameBufferInfo.pointer (request value)
        MBOX.0[29] = 0;    // FrameBufferInfo.size

        MBOX.0[30] = 0x40008; // MBOX_TAG_GETPITCH
        MBOX.0[31] = 4;
        MBOX.0[32] = 4;
        MBOX.0[33] = 0; // pitch

        MBOX.0[34] = 0; // MBOX_TAG_LAST

        // Call mailbox and check response
        if mbox_call(MBOX_CH_PROP) == 1 && MBOX.0[20] == 32 && MBOX.0[28] != 0 {
            // convert GPU address to ARM address
            MBOX.0[28] &= 0x3FFF_FFFF;
            WIDTH = MBOX.0[10];
            HEIGHT = MBOX.0[11];
            PITCH = MBOX.0[33];
            ISRGB = MBOX.0[24];
            FB = (MBOX.0[28] as usize as *mut u8);
        }
    }
}

#[inline(always)]
unsafe fn write_u32_to_fb(offset: usize, val: u32) {
    let p = (FB as usize + offset) as *mut u32;
    write_volatile(p, val);
}

pub fn draw_pixel(x: i32, y: i32, attr: u8) {
    unsafe {
        let offs = (y as usize * PITCH as usize) + (x as usize * 4);
        let color = VGAPAL[(attr & 0x0f) as usize];
        write_u32_to_fb(offs, color);
    }
}

pub fn draw_rect(x1: i32, y1: i32, x2: i32, y2: i32, attr: u8, fill: bool) {
    let mut y = y1;
    while y <= y2 {
        let mut x = x1;
        while x <= x2 {
            if (x == x1 || x == x2) || (y == y1 || y == y2) {
                draw_pixel(x, y, attr);
            } else if fill {
                draw_pixel(x, y, (attr & 0xf0) >> 4);
            }
            x += 1;
        }
        y += 1;
    }
}

pub fn draw_line(x1: i32, y1: i32, x2: i32, y2: i32, attr: u8) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let mut x = x1;
    let mut y = y1;
    let mut p = 2 * dy - dx;

    while x < x2 {
        if p >= 0 {
            draw_pixel(x, y, attr);
            y += 1;
            p = p + 2 * dy - 2 * dx;
        } else {
            draw_pixel(x, y, attr);
            p = p + 2 * dy;
        }
        x += 1;
    }
}

pub fn draw_circle(x0: i32, y0: i32, radius: i32, attr: u8, fill: bool) {
    let mut x = radius;
    let mut y = 0;
    let mut err = 0;

    while x >= y {
        if fill {
            draw_line(x0 - y, y0 + x, x0 + y, y0 + x, (attr & 0xf0) >> 4);
            draw_line(x0 - x, y0 + y, x0 + x, y0 + y, (attr & 0xf0) >> 4);
            draw_line(x0 - x, y0 - y, x0 + x, y0 - y, (attr & 0xf0) >> 4);
            draw_line(x0 - y, y0 - x, x0 + y, y0 - x, (attr & 0xf0) >> 4);
        }
        draw_pixel(x0 - y, y0 + x, attr);
        draw_pixel(x0 + y, y0 + x, attr);
        draw_pixel(x0 - x, y0 + y, attr);
        draw_pixel(x0 + x, y0 + y, attr);
        draw_pixel(x0 - x, y0 - y, attr);
        draw_pixel(x0 + x, y0 - y, attr);
        draw_pixel(x0 - y, y0 - x, attr);
        draw_pixel(x0 + y, y0 - x, attr);

        if err <= 0 {
            y += 1;
            err += 2 * y + 1;
        }

        if err > 0 {
            x -= 1;
            err -= 2 * x + 1;
        }
    }
}

pub fn draw_char(ch: u8, x: i32, y: i32, attr: u8) {
    let idx = if (ch as usize) < FONT_NUMGLYPHS { ch as usize } else { 0 };
    let glyph = &FONT[idx];

    for i in 0..FONT_HEIGHT {
        for j in 0..FONT_WIDTH {
            let mask = 1u8 << j;
            let col = if (glyph[i] & mask) != 0 { attr & 0x0f } else { (attr & 0xf0) >> 4 };
            draw_pixel(x + j as i32, y + i as i32, col);
        }
    }
}

pub fn draw_string(mut x: i32, mut y: i32, s: &str, attr: u8) {
    for &b in s.as_bytes() {
        match b {
            b'\r' => { x = 0; }
            b'\n' => { x = 0; y += FONT_HEIGHT as i32; }
            _ => {
                draw_char(b, x, y, attr);
                x += FONT_WIDTH as i32;
            }
        }
    }
}
