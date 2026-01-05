#![no_std]
#![no_main]

extern crate esp_backtrace;

use embedded_hal::delay::DelayNs;
use esp_hal::{
    delay::Delay,
    rmt::Rmt,
    time::Rate,
};
use esp_hal_smartled::SmartLedsAdapter;
use palette::{FromColor, Hsv, Srgb};
use smart_leds::{SmartLedsWrite, RGB8};

#[esp_hal::main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Use Rate::from_mhz() to avoid type ambiguity (fugit vs esp-hal types)
    // 80 MHz is the standard RMT source frequency
    let rmt = Rmt::new(peripherals.RMT, Rate::from_mhz(80)).unwrap();

    // Buffer for SmartLED RMT data
    const BUFFER_SIZE: usize = 64;
    let mut rmt_buffer = [esp_hal::rmt::PulseCode::default(); BUFFER_SIZE];

    // Initialize SmartLED adapter
    // Note: If rmt.channel0 fails, try checking documentation for your specific chip's RMT channels
    let mut led = SmartLedsAdapter::new(rmt.channel0, peripherals.GPIO15, &mut rmt_buffer);

    let mut delay = Delay::new();

    let mut hue = 0.0;

    loop {
        let hsv = Hsv::new(hue, 1.0, 1.0);
        let rgb: Srgb = Srgb::from_color(hsv);

        let r = (rgb.red * 255.0) as u8;
        let g = (rgb.green * 255.0) as u8;
        let b = (rgb.blue * 255.0) as u8;

        let color = [RGB8::new(r, g, b)];

        // Write color to LED
        let _ = led.write(color.iter().cloned());

        delay.delay_ms(20);

        hue += 1.0;
        if hue >= 360.0 {
            hue = 0.0;
        }
    }
}
