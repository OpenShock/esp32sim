//! The ESP32-S3 boards OpenShock firmware is built for, by the pins their `Firmware/boards/*.defaults`
//! give: a WS2812 status LED, a plain status LED, or both. The radio needs nothing here: its pin is
//! configured at run time, and every RMT transmission reaches the host raw (`esp_soc::rmt_log`).
//! The E-Stop is an input with the firmware's pull-up; a host presses it by driving its pin low.

use super::BoardModel;
use esp_soc::devices::ws2812::Ws2812Chain;

/// One board: its name, the WS2812's pin and the plain LED's pin.
pub struct Pins { pub name: &'static str, pub ws2812: Option<u8>, pub led: Option<u8> }

pub const BOARDS: &[Pins] = &[
    Pins { name: "openshock-core-v1", ws2812: Some(48), led: Some(35) },
    Pins { name: "openshock-core-v2", ws2812: Some(14), led: Some(13) },
    Pins { name: "seeed-xiao-esp32s3", ws2812: None, led: Some(21) },
    Pins { name: "waveshare-esp32-s3-zero", ws2812: Some(21), led: None },
    Pins { name: "wemos-lolin-s3-mini", ws2812: Some(47), led: None },
    Pins { name: "wemos-lolin-s3", ws2812: Some(38), led: None },
];

/// The page sees `leds()`: the WS2812's pixel first, then the plain LED as white or black.
pub struct OpenShockBoard {
    pins: &'static Pins,
    chain: Ws2812Chain,
    led_on: bool,
    leds: Vec<[u8; 3]>,
    updates: u64,
}

impl OpenShockBoard {
    pub fn new(pins: &'static Pins) -> Self {
        let n = usize::from(pins.ws2812.is_some()) + usize::from(pins.led.is_some());
        OpenShockBoard { pins, chain: Ws2812Chain::new(1), led_on: false, leds: vec![[0; 3]; n], updates: 0 }
    }
    fn refresh(&mut self) {
        let mut i = 0;
        if self.pins.ws2812.is_some() { self.leds[0] = self.chain.leds[0]; i = 1; }
        if self.pins.led.is_some() { self.leds[i] = if self.led_on { [255; 3] } else { [0; 3] }; }
        self.updates += 1;
    }
}

impl BoardModel for OpenShockBoard {
    fn name(&self) -> &'static str { self.pins.name }
    fn gpio_changes(&mut self, changes: &[(u8, bool)]) {
        let Some(led) = self.pins.led else { return };
        if let Some(&(_, level)) = changes.iter().rev().find(|(pin, _)| *pin == led) {
            if level != self.led_on { self.led_on = level; self.refresh(); }
        }
    }
    fn rmt_frame(&mut self, pin: u8, bits: &[bool]) {
        if Some(pin) == self.pins.ws2812 { self.chain.from_bits(bits); self.refresh(); }
    }
    fn leds(&self) -> Option<(&[[u8; 3]], u64)> { (!self.leds.is_empty()).then_some((&self.leds[..], self.updates)) }
    fn report(&self) -> String {
        format!("[emu] {}: {} LED updates, WS2812 {:?}, LED {}\n", self.pins.name, self.updates, self.chain.leds[0], if self.led_on { "on" } else { "off" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_v2_shows_the_ws2812_then_the_plain_led() {
        let mut b = super::super::make_board("openshock-core-v2").unwrap();
        let byte = |v: u8| (0..8).rev().map(move |i| v >> i & 1 != 0);
        let bits: Vec<bool> = byte(0x10).chain(byte(0x20)).chain(byte(0x30)).collect();   // G, R, B on the wire
        b.rmt_frame(14, &bits);
        b.gpio_changes(&[(13, true)]);
        let (leds, updates) = b.leds().unwrap();
        assert_eq!(leds.len(), 2);
        assert_eq!(leds[1], [255; 3]);
        assert_ne!(leds[0], [0; 3]);
        assert_eq!(updates, 2);
        b.rmt_frame(1, &[true, false]);   // the radio's pin is not the LED's
        assert_eq!(b.leds().unwrap().1, 2);
    }
}
