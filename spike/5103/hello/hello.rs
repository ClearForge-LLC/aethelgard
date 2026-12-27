// AET-WO-5103: a bare UART hello for the STM32F405 (RM0090): USART1 at 0x40011000,
// SR at +0x00 (TXE bit 7), DR at +0x04, CR1 at +0x0C (UE bit 13, TE bit 3); RM0090 §30.6.1-30.6.4.
// No clock setup: Renode's model needs none. Run 1 lacked the CR1 write, and the model dropped every byte.
#![no_std]
#![no_main]
use core::ptr::{read_volatile, write_volatile};

const USART1: usize = 0x4001_1000;

#[no_mangle]
pub extern "C" fn reset() -> ! {
    unsafe { write_volatile((USART1 + 0x0C) as *mut u32, (1 << 13) | (1 << 3)) };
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
