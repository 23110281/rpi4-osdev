#![no_std]

use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{compiler_fence, Ordering};

pub const PERIPHERAL_BASE: usize = 0x3F00_0000;

pub const GPFSEL0: usize   = PERIPHERAL_BASE + 0x0020_000;
pub const GPSET0: usize    = PERIPHERAL_BASE + 0x0020_01C;
pub const GPCLR0: usize    = PERIPHERAL_BASE + 0x0020_028;
pub const GPPUD: usize     = PERIPHERAL_BASE + 0x0020_094;
pub const GPPUDCLK0: usize = PERIPHERAL_BASE + 0x0020_098;
pub const GPPUDCLK1: usize = PERIPHERAL_BASE + 0x0020_09C;

pub const GPIO_MAX_PIN: u32       = 53;
pub const GPIO_FUNCTION_OUT: u32  = 1;
pub const GPIO_FUNCTION_ALT5: u32 = 2;
pub const GPIO_FUNCTION_ALT3: u32 = 7;

pub const Pull_None: u32 = 0;
pub const Pull_Down: u32 = 1;
pub const Pull_Up: u32   = 2;

/// MMIO write: write `val` to `reg` (address)
#[inline(always)]
pub unsafe fn mmio_write(reg: usize, val: u32) {
    write_volatile(reg as *mut u32, val);
}

/// MMIO read: read u32 from address `reg`
#[inline(always)]
pub unsafe fn mmio_read(reg: usize) -> u32 {
    read_volatile(reg as *const u32)
}

/// Generic bit-field writer for gpio-like registers
pub fn gpio_call(pin_number: u32, value: u32, base: usize, field_size: u32, field_max: u32) -> u32 {
    let field_mask: u32 = ((1u32 << field_size) - 1) as u32;

    if pin_number > field_max { return 0; }
    if value > field_mask { return 0; }

    let num_fields = 32u32 / field_size;
    let reg = base + (((pin_number / num_fields) as usize) * 4);
    let shift = (pin_number % num_fields) * field_size;

    unsafe {
        let mut curval = mmio_read(reg);
        curval &= !(field_mask << shift);
        curval |= value << shift;
        mmio_write(reg, curval);
    }

    1
}

pub fn gpio_set(pin_number: u32, value: u32) -> u32 {
    gpio_call(pin_number, value, GPSET0, 1, GPIO_MAX_PIN)
}

pub fn gpio_clear(pin_number: u32, value: u32) -> u32 {
    gpio_call(pin_number, value, GPCLR0, 1, GPIO_MAX_PIN)
}

pub fn gpio_pull(pin_number: u32, value: u32) -> u32 {
    if pin_number > GPIO_MAX_PIN { return 0; }
    if value > 2 { return 0; }

    unsafe {
        mmio_write(GPPUD, value);

        // small delay loop: either keep inline asm or use compiler_fence
        for _ in 0..150 {
            // If your toolchain supports inline asm, use:
            core::arch::asm!("nop");
            // OR use this low-level barrier if you cannot use asm:
            // compiler_fence(Ordering::SeqCst);
        }

        if pin_number < 32 {
            mmio_write(GPPUDCLK0, 1u32 << pin_number);
        } else {
            mmio_write(GPPUDCLK1, 1u32 << (pin_number - 32));
        }

        for _ in 0..150 {
            core::arch::asm!("nop");
            // compiler_fence(Ordering::SeqCst);
        }

        mmio_write(GPPUD, 0);
        if pin_number < 32 {
            mmio_write(GPPUDCLK0, 0);
        } else {
            mmio_write(GPPUDCLK1, 0);
        }
    }

    1
}

pub fn gpio_function(pin_number: u32, value: u32) -> u32 {
    gpio_call(pin_number, value, GPFSEL0, 3, GPIO_MAX_PIN)
}

pub fn gpio_use_as_alt3(pin_number: u32) {
    gpio_pull(pin_number, Pull_None);
    gpio_function(pin_number, GPIO_FUNCTION_ALT3);
}

pub fn gpio_use_as_alt5(pin_number: u32) {
    gpio_pull(pin_number, Pull_None);
    gpio_function(pin_number, GPIO_FUNCTION_ALT5);
}

pub fn gpio_init_output_pin_with_pull_none(pin_number: u32) {
    gpio_pull(pin_number, Pull_None);
    gpio_function(pin_number, GPIO_FUNCTION_OUT);
}

pub fn gpio_set_pin_output_bool(pin_number: u32, on_or_off: bool) {
    if on_or_off {
        gpio_set(pin_number, 1);
    } else {
        gpio_clear(pin_number, 1);
    }
}
