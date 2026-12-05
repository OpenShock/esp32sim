//! Boards around the ESP32-C6. The SoC model emits generic events (GPIO edges, RMT symbol
//! streams, SPI bytes); a `BoardModel` interprets them as the devices wired to the pins.
//!
//! - `NoBoard`: a bare module, nothing on the pins (any ESP32-C6 firmware, console only)
pub use esp_soc::board::{Board, BoardEdge, BoardModel, NoBoard, VirtualCycle};

/// Board by name: `none` (alias `bare`), the bare module.
pub fn make_board(name: &str) -> Option<Board> {
    match name {
        "none" | "bare" => Some(Box::new(NoBoard)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_c6_boards_are_named_and_the_others_are_not() {
        for name in ["none", "bare"] {
            assert!(super::make_board(name).is_some(), "{name}");
        }
        for name in ["atech14", "waveshare-lcd4b", "waveshare-c6-lcd147", "xiao-esp32c6"] {
            assert!(super::make_board(name).is_none(), "{name}");
        }
    }
}
