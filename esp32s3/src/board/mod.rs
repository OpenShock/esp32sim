//! Boards around the ESP32-S3. The SoC model emits generic events (GPIO edges, RMT symbol
//! streams, SPI bytes, LCD_CAM frames, I2S samples); a `BoardModel` interprets them as the
//! devices wired to the pins. The device models live in `esp_soc::devices`; a bare module with
//! devices wired by `--device` is `esp_soc::board::ConfigurableBoard` (`--board custom`).
//!
//! - `NoBoard`: a bare module, nothing on the pins (any ESP32-S3 firmware, console only)
pub use esp_soc::board::{Board, BoardEdge, BoardModel, NoBoard, VirtualCycle};

/// Board by name: `none` (alias `bare`), the bare module.
pub fn make_board(name: &str) -> Option<Board> {
    match name {
        "none" | "bare" => Some(Box::new(NoBoard)),
        _ => None,
    }
}
