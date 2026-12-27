// AET-WO-5103: a bare UART hello for the STM32F405 (RM0090): USART1 at 0x40011000,
// SR at +0x00 (TXE bit 7), DR at +0x04. No clock setup: Renode's model needs none.
#![no_std]
#![no_main]
use core::ptr::{read_volatile, write_volatile};

const USART1: usize = 0x4001_1000;

#[no_mangle]
pub extern "C" fn reset() -> ! {
    for &b in b"AET-5103 F405 HELLO\r\n" {
        unsafe {
            while read_volatile((USART1) as *const u32) & (1 << 7) == 0 {}
            write_volatile((USART1 + 4) as *mut u32, b as u32);
        }
    }
    loop {}
}

#[link_section = ".vectors"]
#[no_mangle]
pub static VECTORS: [unsafe extern "C" fn() -> !; 1] = [reset];

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
