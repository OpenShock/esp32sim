//! Boards wired for the classic ESP32.
//!
//! - `NoBoard`: a bare module (`none`, `bare`, `esp32dev`), nothing on the pins, console only
//! - `esp32dev-loopback`: the SPI loopback fixture in `crate::spi`

pub fn make_board(name: &str) -> Option<esp_soc::Board> {
    match name {
        "none" | "bare" | "esp32dev" => Some(Box::new(esp_soc::NoBoard)),
        _ => crate::spi::make_board(name),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn classic_boards_reject_s3_names() {
        for name in ["none", "bare", "esp32dev", "esp32dev-loopback"] { assert!(super::make_board(name).is_some()); }
        for name in ["custom", "waveshare-lcd4b", "atech14", "ttgo-tdisplay"] { assert!(super::make_board(name).is_none()); }
    }
}
