//! Fade — blød op/ned-fading af den indbyggede LED på GPIO8 (ESP32-C3 Super Mini)
//! Bruger LEDC-peripheralen (LED Controller) til hardware-PWM.

#![no_std]
#![no_main]

mod app_desc;

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    ledc::{
        channel::{self, ChannelIFace},
        timer::{self, TimerIFace},
        LSGlobalClkSource, Ledc, LowSpeed,
    },
    prelude::*,
};

#[esp_hal::entry]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // LEDC = "LED Controller" — ESP32s hardware-PWM-enhed.
    // LowSpeed er den eneste tilstand på ESP32-C3 (ingen HighSpeed).
    let mut ledc = Ledc::new(peripherals.LEDC);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);

    // En timer styrer PWM-frekvensen. 5 kHz er hurtig nok til at
    // undgå synligt flimmer og langsom nok til præcis duty-cycle.
    let mut timer0 = ledc.get_timer::<LowSpeed>(timer::Number::Timer0);
    timer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty8Bit, // 256 trin (2^8)
            clock_source: timer::LSClockSource::APBClk,
            frequency: 5u32.kHz(),
        })
        .unwrap();

    // En kanal kobler en timer til en konkret GPIO-pin.
    // duty_pct = startværdi i procent (0–100).
    let mut channel0 = ledc.get_channel(channel::Number::Channel0, peripherals.GPIO8);
    channel0
        .configure(channel::config::Config {
            timer: &timer0,
            duty_pct: 0,
            pin_config: channel::config::PinConfig::PushPull,
        })
        .unwrap();

    let delay = Delay::new();

    loop {
        // Rust-range 0u8..=100 er inklusiv i begge ender.
        // .rev() vender iteratoren om — ingen ny allocation, bare en iterator-adapter.
        for duty in 0u8..=100 {
            channel0.set_duty(duty).unwrap();
            delay.delay_millis(10u32); // 10 ms × 101 trin = ~1 sek. op
        }
        for duty in (0u8..=100).rev() {
            channel0.set_duty(duty).unwrap();
            delay.delay_millis(10u32); // ~1 sek. ned
        }
    }
}
