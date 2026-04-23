//! Blinky — blinker den indbyggede LED på GPIO8 (ESP32-C3 Super Mini)

#![no_std]  // Ingen Rust standardbibliotek — vi er på bare metal
#![no_main] // Vi definerer selv entry point

mod app_desc; // App descriptor krævet af ESP bootloader og espflash 4.x

use esp_backtrace as _; // Giver os en panic handler (crash-rapportering)
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output},
};

#[esp_hal::entry]
fn main() -> ! {
    // Initialiser alle hardware-periferienheder
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // GPIO8 = den indbyggede blå LED på ESP32-C3 Super Mini
    // Level::Low = LED er slukket ved opstart
    let mut led = Output::new(peripherals.GPIO8, Level::Low);

    let delay = Delay::new();

    // `loop` i Rust = uendelig løkke (der er ingen OS til at afslutte programmet)
    loop {
        led.toggle();                  // Skift LED tænd/sluk
        delay.delay_millis(250u32);    // Vent 250 millisekunder
    }
}
